//! DSPs, DSP groups, and DSP status (see `specs/E2-DSP_Connection/DataStructure.md`).

use std::net::Ipv4Addr;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// Name of the built-in group that always contains every DSP of the show.
pub const ALL_GROUP: &str = "All";

/// Default TCP port of a Lasergraph DSP.
pub const DEFAULT_PORT: u16 = 8210;

pub(super) const MAX_NAME_CHARS: usize = 40;

/// A Lasergraph DSP that receives commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Dsp {
    pub name: String,
    pub ip_address: String,
    pub port: u16,
}

impl Dsp {
    /// Creates a DSP on the default port `8210`.
    pub fn new(name: impl Into<String>, ip_address: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ip_address: ip_address.into(),
            port: DEFAULT_PORT,
        }
    }

    /// Checks the fields that do not depend on other DSPs.
    pub(super) fn validate(&self) -> Result<(), String> {
        validate_name(&self.name)?;
        if !is_valid_ip_address(&self.ip_address) {
            return Err(format!(
                "ip_address \"{}\" is not an IPv4 address",
                self.ip_address
            ));
        }
        if self.port == 0 {
            return Err("port must be between 1 and 65535".into());
        }
        Ok(())
    }
}

/// A named set of DSPs that a command button sends to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DspGroup {
    pub name: String,
    /// `name`s of the DSPs in this group.
    pub dsps: Vec<String>,
}

impl DspGroup {
    /// Creates a group without DSPs.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            dsps: Vec::new(),
        }
    }
}

/// The latest result of a check or send for one DSP; not persisted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum DspStatus {
    #[default]
    Unknown,
    Checking,
    Ok,
    Failed {
        /// Cause of the failure.
        error: String,
        failed_at: SystemTime,
    },
}

impl DspStatus {
    /// A failure with its cause, at the current time.
    pub fn failed(error: impl Into<String>) -> Self {
        Self::Failed {
            error: error.into(),
            failed_at: SystemTime::now(),
        }
    }
}

/// The status of all DSPs together, shown by the status dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverallStatus {
    /// Every DSP is `"ok"`.
    Ok,
    /// At least one DSP is `"failed"`.
    Failed,
    /// No DSPs, or some are `"unknown"` or `"checking"` and none failed.
    Unknown,
}

impl OverallStatus {
    /// Combines the status of every DSP of the show.
    pub fn of<'a>(statuses: impl IntoIterator<Item = &'a DspStatus>) -> Self {
        let mut any = false;
        let mut all_ok = true;
        for status in statuses {
            any = true;
            match status {
                DspStatus::Failed { .. } => return Self::Failed,
                DspStatus::Ok => {}
                DspStatus::Unknown | DspStatus::Checking => all_ok = false,
            }
        }
        if any && all_ok {
            Self::Ok
        } else {
            Self::Unknown
        }
    }
}

/// Checks a DSP or group name: 1–40 characters and not `All`.
pub(super) fn validate_name(name: &str) -> Result<(), String> {
    let chars = name.chars().count();
    if chars == 0 {
        return Err("name is required".into());
    }
    if chars > MAX_NAME_CHARS {
        return Err(format!(
            "name \"{name}\" is longer than {MAX_NAME_CHARS} characters"
        ));
    }
    if name.eq_ignore_ascii_case(ALL_GROUP) {
        return Err(format!("name \"{name}\" is reserved"));
    }
    Ok(())
}

/// An IPv4 address in dotted-decimal notation, e.g. `192.168.1.100`.
pub(super) fn is_valid_ip_address(ip_address: &str) -> bool {
    ip_address.parse::<Ipv4Addr>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_dsp_uses_default_port() {
        assert_eq!(Dsp::new("A", "10.0.0.1").port, 8210);
    }

    #[test]
    fn name_limits() {
        assert!(validate_name("").is_err());
        assert!(validate_name(&"x".repeat(40)).is_ok());
        assert!(validate_name(&"ä".repeat(40)).is_ok());
        assert!(validate_name(&"x".repeat(41)).is_err());
        assert!(validate_name("All").is_err());
        assert!(validate_name("all").is_err());
        assert!(validate_name("Allison").is_ok());
    }

    #[test]
    fn ip_address_accepts_ipv4() {
        for ip_address in ["192.168.1.100", "10.0.0.1", "127.0.0.1", "255.255.255.255"] {
            assert!(is_valid_ip_address(ip_address), "{ip_address}");
        }
    }

    #[test]
    fn ip_address_rejects_everything_else() {
        for ip_address in [
            "",
            "256.1.1.1",
            "1.2.3",
            "1.2.3.4.5",
            "192.168.1.",
            " 10.0.0.1",
            "localhost",
            "dsp.local",
            "::1",
        ] {
            assert!(!is_valid_ip_address(ip_address), "{ip_address}");
        }
    }

    #[test]
    fn port_zero_is_invalid() {
        let mut dsp = Dsp::new("A", "10.0.0.1");
        assert!(dsp.validate().is_ok());
        dsp.port = 0;
        assert!(dsp.validate().is_err());
    }

    #[test]
    fn status_starts_unknown() {
        assert_eq!(DspStatus::default(), DspStatus::Unknown);
    }

    #[test]
    fn overall_status() {
        use DspStatus::*;
        let failed = DspStatus::failed("timed out");
        let of = |statuses: &[DspStatus]| OverallStatus::of(statuses);
        assert_eq!(of(&[]), OverallStatus::Unknown, "no DSPs");
        assert_eq!(of(&[Ok, Ok]), OverallStatus::Ok);
        assert_eq!(of(&[Ok, failed.clone()]), OverallStatus::Failed);
        assert_eq!(of(&[Checking, failed]), OverallStatus::Failed);
        assert_eq!(of(&[Ok, Unknown]), OverallStatus::Unknown);
        assert_eq!(of(&[Ok, Checking]), OverallStatus::Unknown);
    }
}
