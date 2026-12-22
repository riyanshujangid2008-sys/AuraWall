//! Live OS media monitoring is not implemented on this platform.

pub use crate::media_types::{MediaMetadataSnapshot, MediaPlaybackState};

#[derive(Debug)]
pub enum SmtcMediaMonitor {}

impl SmtcMediaMonitor {
    pub fn start() -> Result<Self, String> {
        Err("live media metadata monitoring is unsupported on this platform".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_monitor_is_unsupported() {
        assert!(
            SmtcMediaMonitor::start()
                .unwrap_err()
                .contains("unsupported")
        );
    }
}
