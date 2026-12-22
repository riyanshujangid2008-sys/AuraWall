//! Native libmpv playback is not implemented on this platform.

use std::path::Path;
use std::sync::Arc;

use crate::{Result, VideoError};

#[derive(Debug)]
pub enum MpvLibrary {}

impl MpvLibrary {
    pub fn load(_explicit_override: Option<&Path>) -> Result<Arc<Self>> {
        Err(VideoError::UnsupportedPlatform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_playback_is_unsupported() {
        for explicit_path in [None, Some(Path::new("libmpv.so"))] {
            let error = MpvLibrary::load(explicit_path).unwrap_err();
            assert!(matches!(error, VideoError::UnsupportedPlatform));
            assert_eq!(
                error.to_string(),
                "native video playback is unsupported on this platform"
            );
        }
    }
}
