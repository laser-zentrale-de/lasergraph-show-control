//! Command buttons and the button grid (see
//! `specs/E3-Command_Buttons/DataStructure.md`).

use serde::{Deserialize, Serialize};

use super::dsp::ALL_GROUP;

const MAX_LABEL_CHARS: usize = 40;
const MAX_COMMAND_LINES: usize = 100;
const MAX_LINE_CHARS: usize = 255;
const MAX_GRID_SIZE: u32 = 12;

/// A button that sends a command to a group of DSPs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CommandButton {
    pub label: String,
    /// The command lines, sent in order.
    pub commands: Vec<String>,
    /// Fill color in the format `#rrggbb`.
    pub color: String,
    /// `All` or the `name` of a `DspGroup`.
    pub group: String,
    /// The cell's row, 1 is the top row.
    pub row: u32,
    /// The cell's column, 1 is the left column.
    pub column: u32,
}

impl CommandButton {
    /// Creates a button in the top left cell that sends to the group `All`.
    pub fn new(label: impl Into<String>, commands: Vec<String>, color: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            commands,
            color: color.into(),
            group: ALL_GROUP.into(),
            row: 1,
            column: 1,
        }
    }

    /// Places the button in the cell at `row` and `column`.
    pub fn at(mut self, row: u32, column: u32) -> Self {
        self.row = row;
        self.column = column;
        self
    }

    /// Checks the fields that do not depend on the groups of the show.
    pub(super) fn validate(&self) -> Result<(), String> {
        let chars = self.label.chars().count();
        if chars == 0 {
            return Err("label is required".into());
        }
        if chars > MAX_LABEL_CHARS {
            return Err(format!("label is longer than {MAX_LABEL_CHARS} characters"));
        }
        if self.commands.is_empty() {
            return Err("commands needs at least one line".into());
        }
        if self.commands.len() > MAX_COMMAND_LINES {
            return Err(format!("commands has more than {MAX_COMMAND_LINES} lines"));
        }
        for (i, line) in self.commands.iter().enumerate() {
            if line.chars().count() > MAX_LINE_CHARS {
                return Err(format!(
                    "command line {} is longer than {MAX_LINE_CHARS} characters",
                    i + 1
                ));
            }
            if line.contains(['\n', '\r']) {
                return Err(format!("command line {} contains a line break", i + 1));
            }
        }
        if !is_valid_color(&self.color) {
            return Err(format!("color \"{}\" does not match #rrggbb", self.color));
        }
        Ok(())
    }
}

/// Problems with the fields of a button being edited; `None` means the field
/// is valid. Each problem is a sentence for the UI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ButtonFieldErrors {
    pub label: Option<String>,
    pub commands: Option<String>,
}

impl ButtonFieldErrors {
    pub fn is_empty(&self) -> bool {
        self.label.is_none() && self.commands.is_none()
    }
}

/// Splits the text of the `commands` field into lines; an empty text has no
/// lines.
pub fn command_lines(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_string())
        .collect()
}

/// Checks the `label` and `commands` text of a button being edited (E3 F2 S1).
pub fn check_button_fields(label: &str, commands: &str) -> ButtonFieldErrors {
    let chars = label.chars().count();
    let label = if chars == 0 {
        Some("Label is required.".into())
    } else if chars > MAX_LABEL_CHARS {
        Some(format!(
            "Label can have at most {MAX_LABEL_CHARS} characters."
        ))
    } else {
        None
    };
    let lines = command_lines(commands);
    let commands = if lines.is_empty() {
        Some("Commands need at least one line.".into())
    } else if lines.len() > MAX_COMMAND_LINES {
        Some(format!(
            "Commands can have at most {MAX_COMMAND_LINES} lines."
        ))
    } else {
        lines
            .iter()
            .position(|line| line.chars().count() > MAX_LINE_CHARS)
            .map(|i| format!("Line {} is longer than {MAX_LINE_CHARS} characters.", i + 1))
    };
    ButtonFieldErrors { label, commands }
}

/// The size of the button grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Grid {
    /// Number of cells per row.
    pub columns: u32,
    /// Number of rows of cells.
    pub rows: u32,
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            columns: 4,
            rows: 4,
        }
    }
}

impl Grid {
    /// Whether the cell at `row` and `column` lies inside the grid.
    pub fn contains(&self, row: u32, column: u32) -> bool {
        (1..=self.rows).contains(&row) && (1..=self.columns).contains(&column)
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        for (field, value) in [("columns", self.columns), ("rows", self.rows)] {
            if !(1..=MAX_GRID_SIZE).contains(&value) {
                return Err(format!("{field} must be between 1 and {MAX_GRID_SIZE}"));
            }
        }
        Ok(())
    }
}

/// Parses a grid `columns` or `rows` value; the error is a sentence for the
/// UI naming `field`.
pub fn parse_grid_size(field: &str, value: &str) -> Result<u32, String> {
    value
        .trim()
        .parse()
        .ok()
        .filter(|value| (1..=MAX_GRID_SIZE).contains(value))
        .ok_or_else(|| format!("{field} must be a number from 1 to {MAX_GRID_SIZE}."))
}

fn is_valid_color(color: &str) -> bool {
    color
        .strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn button() -> CommandButton {
        CommandButton::new("Intro", vec!["root".into()], "#03a9f4")
    }

    #[test]
    fn new_button_targets_all() {
        assert_eq!(button().group, "All");
        assert!(button().validate().is_ok());
    }

    #[test]
    fn label_limits() {
        let mut b = button();
        b.label = String::new();
        assert!(b.validate().is_err());
        b.label = "x".repeat(40);
        assert!(b.validate().is_ok());
        b.label = "x".repeat(41);
        assert!(b.validate().is_err());
    }

    #[test]
    fn command_limits() {
        let mut b = button();
        b.commands = vec![];
        assert!(b.validate().is_err());
        b.commands = vec![String::new(); 100];
        assert!(b.validate().is_ok(), "empty lines are allowed");
        b.commands = vec![String::new(); 101];
        assert!(b.validate().is_err());
        b.commands = vec!["x".repeat(255)];
        assert!(b.validate().is_ok());
        b.commands = vec!["x".repeat(256)];
        assert!(b.validate().is_err());
        b.commands = vec!["root\nfilm1".into()];
        assert!(b.validate().is_err());
        b.commands = vec!["root\r".into()];
        assert!(b.validate().is_err());
    }

    #[test]
    fn command_lines_keep_empty_lines() {
        assert!(command_lines("").is_empty());
        assert_eq!(command_lines("root"), ["root"]);
        assert_eq!(command_lines("a\r\n\nb"), ["a", "", "b"]);
        assert_eq!(command_lines("\n"), ["", ""]);
    }

    #[test]
    fn check_button_fields_names_the_problem() {
        assert!(check_button_fields("Intro", "root").is_empty());
        assert!(check_button_fields(&"x".repeat(40), "\n").is_empty());
        let errors = check_button_fields("", "");
        assert_eq!(errors.label.as_deref(), Some("Label is required."));
        assert_eq!(
            errors.commands.as_deref(),
            Some("Commands need at least one line.")
        );
        assert_eq!(
            check_button_fields(&"x".repeat(41), "a").label.as_deref(),
            Some("Label can have at most 40 characters.")
        );
        assert!(check_button_fields("a", &["x"; 100].join("\n")).is_empty());
        assert_eq!(
            check_button_fields("a", &["x"; 101].join("\n"))
                .commands
                .as_deref(),
            Some("Commands can have at most 100 lines.")
        );
        assert!(check_button_fields("a", &"x".repeat(255)).is_empty());
        assert_eq!(
            check_button_fields("a", &format!("a\n{}", "x".repeat(256)))
                .commands
                .as_deref(),
            Some("Line 2 is longer than 255 characters.")
        );
    }

    #[test]
    fn color_format() {
        assert!(is_valid_color("#03a9f4"));
        assert!(is_valid_color("#03A9F4"));
        for color in ["", "03a9f4", "#03a9f", "#03a9f40", "#03a9fg", "red"] {
            assert!(!is_valid_color(color), "{color}");
        }
    }

    #[test]
    fn parse_grid_size_accepts_1_to_12() {
        assert_eq!(parse_grid_size("Columns", "1"), Ok(1));
        assert_eq!(parse_grid_size("Columns", " 12 "), Ok(12));
        for value in ["", "0", "13", "-1", "x", "1.5"] {
            assert_eq!(
                parse_grid_size("Rows", value),
                Err("Rows must be a number from 1 to 12.".into()),
                "{value}"
            );
        }
    }

    #[test]
    fn grid_contains_its_cells() {
        let grid = Grid::default();
        assert!(grid.contains(1, 1) && grid.contains(4, 4));
        assert!(!grid.contains(0, 1) && !grid.contains(1, 0));
        assert!(!grid.contains(5, 1) && !grid.contains(1, 5));
    }

    #[test]
    fn grid_limits() {
        assert_eq!(
            Grid::default(),
            Grid {
                columns: 4,
                rows: 4
            }
        );
        assert!(
            Grid {
                columns: 1,
                rows: 12
            }
            .validate()
            .is_ok()
        );
        assert!(
            Grid {
                columns: 0,
                rows: 4
            }
            .validate()
            .is_err()
        );
        assert!(
            Grid {
                columns: 4,
                rows: 13
            }
            .validate()
            .is_err()
        );
    }
}
