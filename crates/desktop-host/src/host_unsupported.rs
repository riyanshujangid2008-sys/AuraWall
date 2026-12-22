//! Placeholder for future native desktop hosting.

use crate::{DesktopHostError, Result};

/// No desktop hosting options are supported yet.
#[derive(Debug, Default)]
pub struct DesktopHostConfig {}

/// Native desktop host (not implemented on this platform).
#[derive(Debug)]
pub enum DesktopHost {}

impl DesktopHost {
    pub fn new(_config: DesktopHostConfig) -> Result<Self> {
        Err(DesktopHostError::UnsupportedPlatform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_host_reports_unsupported_platform() {
        let error = DesktopHost::new(DesktopHostConfig::default()).unwrap_err();
        assert!(matches!(error, DesktopHostError::UnsupportedPlatform));
        assert_eq!(
            error.to_string(),
            "native desktop wallpaper hosting is unsupported on this platform"
        );
    }
}
