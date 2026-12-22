//! Errors for unsupported desktop hosting platforms.

/// Native desktop hosting is not implemented on this platform.
#[derive(Debug)]
pub enum DesktopHostError {
    UnsupportedPlatform,
}

impl std::fmt::Display for DesktopHostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("native desktop wallpaper hosting is unsupported on this platform")
    }
}

impl std::error::Error for DesktopHostError {}

pub type Result<T> = std::result::Result<T, DesktopHostError>;
