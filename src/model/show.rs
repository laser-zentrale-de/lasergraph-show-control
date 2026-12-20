//! The show and its show file (see `specs/E4-Show_Files/DataStructure.md`).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::button::{CommandButton, Grid};
use super::dsp::{ALL_GROUP, DEFAULT_PORT, Dsp, DspGroup, is_valid_ip_address, validate_name};
use super::file::{FileError, parse, write_atomic};

/// Format version written to show files.
pub const SHOW_FILE_VERSION: i64 = 1;

/// File extension of show files, without the dot.
pub const SHOW_FILE_EXTENSION: &str = "lgshow";

const DEFAULT_NAME: &str = "Untitled Show";
const MAX_NAME_CHARS: usize = 80;

/// A show: its DSPs, groups, grid size, and buttons in their cells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Show {
    pub name: String,
    pub grid: Grid,
    #[serde(default)]
    pub dsps: Vec<Dsp>,
    /// The groups besides the built-in group `All`.
    #[serde(default)]
    pub groups: Vec<DspGroup>,
    #[serde(default)]
    pub buttons: Vec<CommandButton>,
}

impl Default for Show {
    /// An empty show named `Untitled Show` with a 4 × 4 grid.
    fn default() -> Self {
        Self {
            name: DEFAULT_NAME.into(),
            grid: Grid::default(),
            dsps: Vec::new(),
            groups: Vec::new(),
            buttons: Vec::new(),
        }
    }
}

/// The show file layout: the show with its format version first.
#[derive(Serialize)]
struct ShowFile<'a> {
    version: i64,
    #[serde(flatten)]
    show: &'a Show,
}

#[derive(Deserialize)]
struct VersionOnly {
    version: i64,
}

/// Problems with the fields of a DSP being edited; `None` means the field is
/// valid. Each problem is a sentence for the UI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DspFieldErrors {
    pub name: Option<String>,
    pub ip_address: Option<String>,
    pub port: Option<String>,
}

/// The problem with a show name for the UI, if any.
pub fn show_name_error(name: &str) -> Option<String> {
    name_error(name, MAX_NAME_CHARS)
}

/// The problem with a DSP or group name for the UI, ignoring other names.
fn name_error(name: &str, max_chars: usize) -> Option<String> {
    let chars = name.chars().count();
    if chars == 0 {
        return Some("Name is required.".into());
    }
    if chars > max_chars {
        return Some(format!("Name can have at most {max_chars} characters."));
    }
    None
}

/// The problem with a DSP or group name, or `None`; `taken` tells whether
/// another entry already has the name (case-insensitive).
fn member_name_error(name: &str, taken: bool, kind: &str) -> Option<String> {
    if let Some(error) = name_error(name, super::dsp::MAX_NAME_CHARS) {
        return Some(error);
    }
    if name.eq_ignore_ascii_case(ALL_GROUP) {
        return Some(format!("The name \"{ALL_GROUP}\" is reserved."));
    }
    if taken {
        return Some(format!("Another {kind} already has this name."));
    }
    None
}

impl Show {
    /// Reads and validates the show file at `path`.
    pub fn load(path: &Path) -> Result<Self, FileError> {
        Self::from_toml(&fs::read_to_string(path)?)
    }

    /// Writes the show to `path`, replacing the file only once it is complete.
    pub fn save(&self, path: &Path) -> Result<(), FileError> {
        write_atomic(path, &self.to_toml())
    }

    /// Parses and validates the contents of a show file.
    pub fn from_toml(text: &str) -> Result<Self, FileError> {
        let VersionOnly { version } = parse(text)?;
        if version > SHOW_FILE_VERSION {
            return Err(FileError::UnsupportedVersion(version));
        }
        if version < 1 {
            return Err(FileError::Invalid(format!("unknown version {version}")));
        }
        // Version 1 is the first format; older versions would be converted here.
        let show: Self = parse(text)?;
        show.validate().map_err(FileError::Invalid)?;
        Ok(show)
    }

    /// The contents of the show file for this show.
    pub fn to_toml(&self) -> String {
        let file = ShowFile {
            version: SHOW_FILE_VERSION,
            show: self,
        };
        toml::to_string(&file).expect("a show always serializes to TOML")
    }

    /// The DSPs of the group `name`; every DSP for `All`. `None` if the group
    /// does not exist.
    pub fn dsps_of_group(&self, name: &str) -> Option<Vec<&Dsp>> {
        if name == ALL_GROUP {
            return Some(self.dsps.iter().collect());
        }
        let group = self.groups.iter().find(|group| group.name == name)?;
        Some(
            self.dsps
                .iter()
                .filter(|dsp| group.dsps.contains(&dsp.name))
                .collect(),
        )
    }

    /// Checks the fields of a DSP being edited; `index` is the DSP being
    /// changed, `None` for a new one. Returns the DSP if every field is valid.
    pub fn check_dsp(
        &self,
        index: Option<usize>,
        name: &str,
        ip_address: &str,
        port: &str,
    ) -> Result<Dsp, DspFieldErrors> {
        let taken = self
            .dsps
            .iter()
            .enumerate()
            .any(|(i, dsp)| Some(i) != index && dsp.name.to_lowercase() == name.to_lowercase());
        let errors = DspFieldErrors {
            name: member_name_error(name, taken, "DSP"),
            ip_address: if ip_address.is_empty() {
                Some("IP address is required.".into())
            } else if !is_valid_ip_address(ip_address) {
                Some("Enter an IPv4 address, e.g. 192.168.1.100.".into())
            } else {
                None
            },
            port: if port.is_empty() {
                Some("Port is required.".into())
            } else if !port.parse::<u16>().is_ok_and(|port| port > 0) {
                Some("Port must be between 1 and 65535.".into())
            } else {
                None
            },
        };
        if errors != DspFieldErrors::default() {
            return Err(errors);
        }
        Ok(Dsp {
            name: name.into(),
            ip_address: ip_address.into(),
            port: port.parse().unwrap_or(DEFAULT_PORT),
        })
    }

    /// Adds a DSP (`index` is `None`) or replaces the DSP at `index`. A new
    /// name replaces the old one in every group.
    pub fn put_dsp(&mut self, index: Option<usize>, dsp: Dsp) {
        let Some(old) = index.and_then(|index| self.dsps.get_mut(index)) else {
            self.dsps.push(dsp);
            return;
        };
        let old_name = std::mem::replace(old, dsp.clone()).name;
        for member in self
            .groups
            .iter_mut()
            .flat_map(|group| group.dsps.iter_mut())
        {
            if *member == old_name {
                member.clone_from(&dsp.name);
            }
        }
    }

    /// Removes the DSP `name` from the show and from every group.
    pub fn remove_dsp(&mut self, name: &str) {
        self.dsps.retain(|dsp| dsp.name != name);
        for group in &mut self.groups {
            group.dsps.retain(|member| member != name);
        }
    }

    /// The problem with the name of a group being edited, or `None`; `index`
    /// is the group being changed, `None` for a new one.
    pub fn group_name_error(&self, index: Option<usize>, name: &str) -> Option<String> {
        let taken =
            self.groups.iter().enumerate().any(|(i, group)| {
                Some(i) != index && group.name.to_lowercase() == name.to_lowercase()
            });
        member_name_error(name, taken, "group")
    }

    /// Adds a group (`index` is `None`) or replaces the group at `index`. A
    /// new name replaces the old one in every button.
    pub fn put_group(&mut self, index: Option<usize>, group: DspGroup) {
        let Some(old) = index.and_then(|index| self.groups.get_mut(index)) else {
            self.groups.push(group);
            return;
        };
        let old_name = std::mem::replace(old, group.clone()).name;
        for button in &mut self.buttons {
            if button.group == old_name {
                button.group.clone_from(&group.name);
            }
        }
    }

    /// Removes the group `name`.
    pub fn remove_group(&mut self, name: &str) {
        self.groups.retain(|group| group.name != name);
    }

    /// The button in the cell at `row` and `column`.
    pub fn button_at(&self, row: u32, column: u32) -> Option<&CommandButton> {
        self.buttons
            .iter()
            .find(|button| button.row == row && button.column == column)
    }

    /// The first cell without a button, counted row by row from the top left.
    pub fn first_empty_cell(&self) -> Option<(u32, u32)> {
        (1..=self.grid.rows)
            .flat_map(|row| (1..=self.grid.columns).map(move |column| (row, column)))
            .find(|&(row, column)| self.button_at(row, column).is_none())
    }

    /// Puts `button` in its cell, replacing the button there.
    pub fn put_button(&mut self, button: CommandButton) {
        self.remove_button_at(button.row, button.column);
        self.buttons.push(button);
    }

    /// Removes the button in the cell at `row` and `column`; its cell becomes
    /// empty.
    pub fn remove_button_at(&mut self, row: u32, column: u32) {
        self.buttons
            .retain(|button| button.row != row || button.column != column);
    }

    /// Moves the button in cell `from` to cell `to`; a button in `to` takes
    /// cell `from`. Other buttons keep their cells. Cells are (`row`, `column`).
    pub fn move_button(&mut self, from: (u32, u32), to: (u32, u32)) {
        for button in &mut self.buttons {
            let cell = (button.row, button.column);
            let new_cell = if cell == from {
                to
            } else if cell == to {
                from
            } else {
                continue;
            };
            (button.row, button.column) = new_cell;
        }
    }

    /// Sets the number of `columns` (1–12) unless a button would lose its
    /// cell; the error is a sentence for the UI.
    pub fn set_grid_columns(&mut self, columns: u32) -> Result<(), String> {
        let grid = Grid {
            columns,
            ..self.grid
        };
        if let Some(button) = self.buttons.iter().find(|b| b.column > columns) {
            return Err(format!(
                "Button \u{201c}{}\u{201d} is in column {}.",
                button.label, button.column
            ));
        }
        grid.validate()?;
        self.grid = grid;
        Ok(())
    }

    /// Sets the number of `rows` (1–12) unless a button would lose its cell;
    /// the error is a sentence for the UI.
    pub fn set_grid_rows(&mut self, rows: u32) -> Result<(), String> {
        let grid = Grid { rows, ..self.grid };
        if let Some(button) = self.buttons.iter().find(|b| b.row > rows) {
            return Err(format!(
                "Button \u{201c}{}\u{201d} is in row {}.",
                button.label, button.row
            ));
        }
        grid.validate()?;
        self.grid = grid;
        Ok(())
    }

    /// The buttons that send to the group `name`.
    pub fn buttons_using_group(&self, name: &str) -> Vec<&CommandButton> {
        self.buttons
            .iter()
            .filter(|button| button.group == name)
            .collect()
    }

    /// Checks every field against its limits and that every reference resolves.
    pub fn validate(&self) -> Result<(), String> {
        let chars = self.name.chars().count();
        if chars == 0 {
            return Err("show name is required".into());
        }
        if chars > MAX_NAME_CHARS {
            return Err(format!(
                "show name is longer than {MAX_NAME_CHARS} characters"
            ));
        }
        self.grid.validate()?;

        let mut dsp_names = HashSet::new();
        for dsp in &self.dsps {
            dsp.validate()
                .map_err(|error| format!("DSP \"{}\": {error}", dsp.name))?;
            if !dsp_names.insert(dsp.name.to_lowercase()) {
                return Err(format!("DSP name \"{}\" is used twice", dsp.name));
            }
        }

        let mut group_names = HashSet::new();
        for group in &self.groups {
            let context = |error: String| format!("group \"{}\": {error}", group.name);
            validate_name(&group.name).map_err(context)?;
            if !group_names.insert(group.name.to_lowercase()) {
                return Err(format!("group name \"{}\" is used twice", group.name));
            }
            let mut members = HashSet::new();
            for dsp in &group.dsps {
                if !self.dsps.iter().any(|d| &d.name == dsp) {
                    return Err(context(format!("DSP \"{dsp}\" does not exist")));
                }
                if !members.insert(dsp) {
                    return Err(context(format!("DSP \"{dsp}\" is listed twice")));
                }
            }
        }

        let mut cells = HashSet::new();
        for (i, button) in self.buttons.iter().enumerate() {
            let context = |error: String| format!("button {} \"{}\": {error}", i + 1, button.label);
            button.validate().map_err(context)?;
            if !self.grid.contains(button.row, button.column) {
                return Err(context(format!(
                    "cell {}/{} is outside the grid",
                    button.row, button.column
                )));
            }
            if !cells.insert((button.row, button.column)) {
                return Err(context(format!(
                    "cell {}/{} is used twice",
                    button.row, button.column
                )));
            }
            if button.group != ALL_GROUP && !self.groups.iter().any(|g| g.name == button.group) {
                return Err(context(format!(
                    "group \"{}\" does not exist",
                    button.group
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_keep_their_cells() {
        let mut show = Show::default();
        assert_eq!(show.first_empty_cell(), Some((1, 1)));
        show.put_button(CommandButton::new("A", vec!["a".into()], "#03a9f4").at(1, 1));
        show.put_button(CommandButton::new("B", vec!["b".into()], "#03a9f4").at(1, 3));
        assert_eq!(show.first_empty_cell(), Some((1, 2)));

        show.put_button(CommandButton::new("C", vec!["c".into()], "#03a9f4").at(1, 1));
        assert_eq!(show.buttons.len(), 2);
        assert_eq!(show.button_at(1, 1).unwrap().label, "C");
        assert_eq!(show.button_at(1, 3).unwrap().label, "B");

        show.remove_button_at(1, 1);
        assert!(show.button_at(1, 1).is_none());
        assert_eq!(show.button_at(1, 3).unwrap().label, "B");

        show.grid = Grid {
            columns: 1,
            rows: 1,
        };
        show.buttons.clear();
        show.put_button(CommandButton::new("A", vec!["a".into()], "#03a9f4"));
        assert_eq!(show.first_empty_cell(), None);
    }

    #[test]
    fn moving_a_button_moves_or_swaps_only_the_two_cells() {
        let mut show = Show::default();
        show.put_button(CommandButton::new("A", vec!["a".into()], "#03a9f4").at(1, 1));
        show.put_button(CommandButton::new("B", vec!["b".into()], "#03a9f4").at(1, 2));
        show.put_button(CommandButton::new("C", vec!["c".into()], "#03a9f4").at(2, 1));

        show.move_button((1, 1), (3, 3));
        assert!(show.button_at(1, 1).is_none());
        assert_eq!(show.button_at(3, 3).unwrap().label, "A");

        show.move_button((3, 3), (1, 2));
        assert_eq!(show.button_at(1, 2).unwrap().label, "A");
        assert_eq!(show.button_at(3, 3).unwrap().label, "B");
        assert_eq!(show.button_at(2, 1).unwrap().label, "C");
        assert_eq!(show.buttons.len(), 3);
    }

    const EXAMPLE: &str = r##"
version = 1
name = "Summer Show"

[grid]
columns = 6
rows = 4

[[dsps]]
name = "Stage Left"
ip_address = "192.168.1.100"
port = 8210

[[dsps]]
name = "Stage Right"
ip_address = "192.168.1.101"
port = 8210

[[groups]]
name = "Stage"
dsps = ["Stage Left", "Stage Right"]

[[buttons]]
label = "Intro"
commands = ["root", "film1"]
color = "#03a9f4"
group = "Stage"
row = 1
column = 1

[[buttons]]
label = "Blackout"
commands = ["root"]
color = "#e5484d"
group = "All"
row = 4
column = 6
"##;

    fn example() -> Show {
        Show::from_toml(EXAMPLE).unwrap()
    }

    /// The example with `old` replaced by `new`, which must occur in it.
    fn example_with(old: &str, new: &str) -> String {
        assert!(EXAMPLE.contains(old), "{old}");
        EXAMPLE.replacen(old, new, 1)
    }

    fn invalid(text: &str) -> String {
        match Show::from_toml(text) {
            Err(FileError::Invalid(message)) => message,
            other => panic!("expected Invalid, got {other:?}"),
        }
    }

    #[test]
    fn new_show_is_empty() {
        let show = Show::default();
        assert_eq!(show.name, "Untitled Show");
        assert_eq!(
            show.grid,
            Grid {
                columns: 4,
                rows: 4
            }
        );
        assert!(show.dsps.is_empty());
        assert!(show.groups.is_empty());
        assert!(show.buttons.is_empty());
        assert!(show.validate().is_ok());
    }

    #[test]
    fn loads_the_spec_example() {
        let show = example();
        assert_eq!(show.name, "Summer Show");
        assert_eq!(
            show.grid,
            Grid {
                columns: 6,
                rows: 4
            }
        );
        assert_eq!(show.dsps[1].name, "Stage Right");
        assert_eq!(show.dsps[1].ip_address, "192.168.1.101");
        assert_eq!(show.groups[0].dsps, ["Stage Left", "Stage Right"]);
        let labels: Vec<_> = show.buttons.iter().map(|b| b.label.as_str()).collect();
        assert_eq!(labels, ["Intro", "Blackout"]);
        assert_eq!(show.buttons[0].commands, ["root", "film1"]);
        assert_eq!(show.buttons[0].color, "#03a9f4");
        assert_eq!(show.buttons[0].group, "Stage");
    }

    #[test]
    fn saved_show_loads_with_identical_content() {
        let show = example();
        let text = show.to_toml();
        assert!(text.starts_with("version = 1\n"), "{text}");
        assert_eq!(Show::from_toml(&text).unwrap(), show);
        assert_eq!(
            Show::from_toml(&Show::default().to_toml()).unwrap(),
            Show::default()
        );
    }

    #[test]
    fn saved_show_keeps_button_order() {
        let mut show = example();
        show.buttons.reverse();
        let loaded = Show::from_toml(&show.to_toml()).unwrap();
        assert_eq!(loaded.buttons[0].label, "Blackout");
        assert_eq!(loaded.buttons[1].label, "Intro");
    }

    #[test]
    fn optional_tables_default_to_empty() {
        let show =
            Show::from_toml("version = 1\nname = \"A\"\n[grid]\ncolumns = 1\nrows = 1\n").unwrap();
        assert!(show.dsps.is_empty() && show.groups.is_empty() && show.buttons.is_empty());
    }

    #[test]
    fn unknown_fields_are_ignored() {
        let text = example_with("rows = 4", "rows = 4\nspacing = 3").replacen(
            "port = 8210",
            "port = 8210\nnote = \"x\"",
            1,
        );
        assert_eq!(Show::from_toml(&text).unwrap(), example());
    }

    #[test]
    fn rejects_invalid_toml() {
        let Err(FileError::Parse(message)) = Show::from_toml("version = 1\nname = \n") else {
            panic!("expected Parse");
        };
        assert!(message.starts_with("line 2:"), "{message}");
        assert!(!message.contains('\n'), "{message}");
    }

    #[test]
    fn rejects_missing_or_wrongly_typed_fields() {
        for text in [
            example_with("version = 1\n", ""),
            example_with("name = \"Summer Show\"\n", ""),
            example_with("[grid]\ncolumns = 6\nrows = 4\n", ""),
            example_with("ip_address = \"192.168.1.100\"\n", ""),
            example_with("port = 8210", "port = \"8210\""),
            example_with("port = 8210", "port = 70000"),
            example_with("commands = [\"root\"]\n", ""),
            example_with("row = 4\n", ""),
            example_with("column = 6\n", ""),
        ] {
            assert!(
                matches!(Show::from_toml(&text), Err(FileError::Parse(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn rejects_newer_version() {
        let text = example_with("version = 1", "version = 2");
        assert!(matches!(
            Show::from_toml(&text),
            Err(FileError::UnsupportedVersion(2))
        ));
    }

    #[test]
    fn rejects_version_zero() {
        invalid(&example_with("version = 1", "version = 0"));
    }

    #[test]
    fn rejects_fields_out_of_limits() {
        let long = "x".repeat(81);
        for (old, new) in [
            ("name = \"Summer Show\"", "name = \"\""),
            ("name = \"Summer Show\"", &format!("name = \"{long}\"")),
            ("columns = 6", "columns = 13"),
            ("rows = 4", "rows = 0"),
            ("port = 8210", "port = 0"),
            (
                "ip_address = \"192.168.1.100\"",
                "ip_address = \"dsp.local\"",
            ),
            ("name = \"Stage Left\"", "name = \"All\""),
            ("name = \"Stage\"", "name = \"all\""),
            ("label = \"Intro\"", "label = \"\""),
            ("commands = [\"root\"]", "commands = []"),
            ("color = \"#e5484d\"", "color = \"red\""),
        ] {
            invalid(&example_with(old, new));
        }
    }

    #[test]
    fn rejects_buttons_without_a_cell_inside_the_grid() {
        for (old, new) in [
            ("row = 4\n", "row = 0\n"),
            ("row = 4\n", "row = 5\n"),
            ("column = 6\n", "column = 7\n"),
        ] {
            invalid(&example_with(old, new));
        }
    }

    #[test]
    fn rejects_two_buttons_in_one_cell() {
        let text = example_with("row = 4\ncolumn = 6", "row = 1\ncolumn = 1");
        assert!(invalid(&text).contains("used twice"));
    }

    #[test]
    fn button_at_finds_the_button_in_a_cell() {
        let show = example();
        assert_eq!(show.button_at(1, 1).unwrap().label, "Intro");
        assert_eq!(show.button_at(4, 6).unwrap().label, "Blackout");
        assert!(show.button_at(1, 2).is_none());
    }

    #[test]
    fn grid_size_keeps_every_button_in_its_cell() {
        let mut show = example();
        assert_eq!(show.set_grid_columns(12), Ok(()));
        assert_eq!(show.set_grid_rows(12), Ok(()));
        assert_eq!(show.set_grid_columns(6), Ok(()));
        assert_eq!(show.set_grid_rows(4), Ok(()));
        assert_eq!(
            show.set_grid_columns(5),
            Err("Button \u{201c}Blackout\u{201d} is in column 6.".into())
        );
        assert_eq!(
            show.set_grid_rows(3),
            Err("Button \u{201c}Blackout\u{201d} is in row 4.".into())
        );
        assert!(show.set_grid_columns(13).is_err());
        assert_eq!(
            show.grid,
            Grid {
                columns: 6,
                rows: 4
            }
        );
        assert_eq!(show.button_at(4, 6).unwrap().label, "Blackout");
    }

    #[test]
    fn rejects_duplicate_names_case_insensitive() {
        let message = invalid(&example_with(
            "name = \"Stage Right\"",
            "name = \"stage left\"",
        ));
        assert!(message.contains("used twice"), "{message}");
        let text = example_with(
            "[[buttons]]",
            "[[groups]]\nname = \"STAGE\"\ndsps = []\n\n[[buttons]]",
        );
        let message = invalid(&text);
        assert!(message.contains("used twice"), "{message}");
    }

    #[test]
    fn rejects_missing_references() {
        let message = invalid(&example_with(
            "dsps = [\"Stage Left\", \"Stage Right\"]",
            "dsps = [\"Stage Left\", \"Backstage\"]",
        ));
        assert!(
            message.contains("\"Backstage\" does not exist"),
            "{message}"
        );
        let message = invalid(&example_with("group = \"Stage\"", "group = \"Front\""));
        assert!(message.contains("\"Front\" does not exist"), "{message}");
    }

    #[test]
    fn rejects_dsp_listed_twice_in_a_group() {
        let message = invalid(&example_with(
            "dsps = [\"Stage Left\", \"Stage Right\"]",
            "dsps = [\"Stage Left\", \"Stage Left\"]",
        ));
        assert!(message.contains("listed twice"), "{message}");
    }

    #[test]
    fn allows_empty_group() {
        let text = example_with("dsps = [\"Stage Left\", \"Stage Right\"]", "dsps = []");
        assert!(Show::from_toml(&text).is_ok());
    }

    #[test]
    fn dsps_of_group() {
        let mut show = example();
        let names = |dsps: Option<Vec<&Dsp>>| -> Vec<String> {
            dsps.unwrap().iter().map(|dsp| dsp.name.clone()).collect()
        };
        assert_eq!(
            names(show.dsps_of_group("All")),
            ["Stage Left", "Stage Right"]
        );
        show.groups[0].dsps = vec!["Stage Right".into()];
        assert_eq!(names(show.dsps_of_group("Stage")), ["Stage Right"]);
        show.groups[0].dsps.clear();
        assert!(names(show.dsps_of_group("Stage")).is_empty());
        assert!(show.dsps_of_group("Front").is_none());
    }

    #[test]
    fn show_name_limits() {
        assert!(show_name_error("").is_some());
        assert!(show_name_error(&"x".repeat(80)).is_none());
        assert!(show_name_error(&"x".repeat(81)).is_some());
    }

    #[test]
    fn check_dsp_accepts_valid_fields() {
        let show = example();
        let dsp = show.check_dsp(None, "Back", "10.0.0.3", "8210").unwrap();
        assert_eq!(dsp, Dsp::new("Back", "10.0.0.3"));
        assert!(show.check_dsp(None, "Back", "10.0.0.1", "1").is_ok());
        assert!(show.check_dsp(None, "Back", "10.0.0.1", "65535").is_ok());
        // Keeping its own name, in any case, is fine.
        assert!(
            show.check_dsp(Some(0), "STAGE LEFT", "10.0.0.1", "1")
                .is_ok()
        );
    }

    #[test]
    fn check_dsp_names_each_problem() {
        let show = example();
        let errors = |name: &str, ip_address: &str, port: &str| {
            show.check_dsp(None, name, ip_address, port).unwrap_err()
        };
        for name in ["", &"x".repeat(41), "All", "all", "stage left"] {
            assert!(errors(name, "10.0.0.1", "1").name.is_some(), "{name}");
        }
        for ip_address in ["", "dsp.local", "256.0.0.1"] {
            assert!(
                errors("A", ip_address, "1").ip_address.is_some(),
                "{ip_address}"
            );
        }
        for port in ["", "0", "65536", "x", "-1"] {
            assert!(errors("A", "10.0.0.1", port).port.is_some(), "{port}");
        }
        let all = errors("", "", "");
        assert!(all.name.is_some() && all.ip_address.is_some() && all.port.is_some());
    }

    #[test]
    fn renaming_a_dsp_updates_its_groups() {
        let mut show = example();
        show.put_dsp(Some(0), Dsp::new("Front", "10.0.0.9"));
        assert_eq!(show.dsps[0], Dsp::new("Front", "10.0.0.9"));
        assert_eq!(show.groups[0].dsps, ["Front", "Stage Right"]);
        show.put_dsp(None, Dsp::new("New", "10.0.0.4"));
        assert_eq!(show.dsps.len(), 3);
        assert!(show.validate().is_ok());
    }

    #[test]
    fn removing_a_dsp_removes_it_from_its_groups() {
        let mut show = example();
        show.remove_dsp("Stage Left");
        assert_eq!(show.dsps.len(), 1);
        assert_eq!(show.groups[0].dsps, ["Stage Right"]);
        assert!(show.validate().is_ok());
    }

    #[test]
    fn group_name_errors() {
        let show = example();
        for name in ["", &"x".repeat(41), "All", "ALL", "stage"] {
            assert!(show.group_name_error(None, name).is_some(), "{name}");
        }
        assert!(show.group_name_error(None, "Front").is_none());
        assert!(show.group_name_error(Some(0), "STAGE").is_none());
    }

    #[test]
    fn renaming_a_group_updates_its_buttons() {
        let mut show = example();
        let mut group = DspGroup::new("Front");
        group.dsps = vec!["Stage Left".into()];
        show.put_group(Some(0), group.clone());
        assert_eq!(show.groups[0], group);
        assert_eq!(show.buttons[0].group, "Front");
        assert_eq!(show.buttons[1].group, "All");
        assert!(show.validate().is_ok());
    }

    #[test]
    fn buttons_using_and_removing_groups() {
        let mut show = example();
        let labels: Vec<_> = show
            .buttons_using_group("Stage")
            .iter()
            .map(|button| button.label.as_str())
            .collect();
        assert_eq!(labels, ["Intro"]);
        show.put_group(None, DspGroup::new("Empty"));
        assert!(show.buttons_using_group("Empty").is_empty());
        show.remove_group("Empty");
        assert_eq!(show.groups.len(), 1);
    }

    #[test]
    fn dsps_and_groups_are_saved_with_the_show() {
        let mut show = example();
        show.put_dsp(None, Dsp::new("Back", "10.0.0.3"));
        show.put_group(None, DspGroup::new("Rear"));
        assert_eq!(Show::from_toml(&show.to_toml()).unwrap(), show);
    }

    #[test]
    fn save_and_load_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("summer.lgshow");
        example().save(&path).unwrap();
        assert_eq!(Show::load(&path).unwrap(), example());
        let mut changed = example();
        changed.name = "Winter Show".into();
        changed.save(&path).unwrap();
        assert_eq!(Show::load(&path).unwrap(), changed);
        let files: Vec<_> = fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(files.len(), 1, "no temporary file is left behind");
    }

    #[test]
    fn load_missing_file_fails() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            Show::load(&dir.path().join("missing.lgshow")),
            Err(FileError::Io(_))
        ));
    }

    #[test]
    fn failed_save_keeps_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("show.lgshow");
        example().save(&path).unwrap();
        // A directory in place of the temporary file makes the write fail.
        fs::create_dir(dir.path().join("show.lgshow.tmp")).unwrap();
        assert!(Show::default().save(&path).is_err());
        assert_eq!(Show::load(&path).unwrap(), example());
    }
}
