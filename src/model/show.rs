//! The show and its show file (see `specs/E4-Show_Files/DataStructure.md`).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::button::{CommandButton, Grid};
use super::dsp::{ALL_GROUP, Dsp, DspGroup, validate_name};
use super::file::{FileError, parse, write_atomic};

/// Format version written to show files.
pub const SHOW_FILE_VERSION: i64 = 1;

/// File extension of show files, without the dot.
pub const SHOW_FILE_EXTENSION: &str = "lgshow";

const DEFAULT_NAME: &str = "Untitled Show";
const MAX_NAME_CHARS: usize = 80;

/// A show: its DSPs, groups, grid size, and buttons in grid order.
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

        for (i, button) in self.buttons.iter().enumerate() {
            let context = |error: String| format!("button {} \"{}\": {error}", i + 1, button.label);
            button.validate().map_err(context)?;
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

[[buttons]]
label = "Blackout"
commands = ["root"]
color = "#e5484d"
group = "All"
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
