//! System audio capture and other-application audio monitoring are not implemented.

#[derive(Debug)]
pub enum WasapiLoopbackCapture {}

impl WasapiLoopbackCapture {
    pub fn start() -> Result<Self, String> {
        Err("system audio loopback capture is unsupported on this platform".into())
    }
}

#[derive(Debug)]
pub enum OtherAudioMonitor {}

impl OtherAudioMonitor {
    pub fn start() -> Result<Self, String> {
        Err("other-application audio monitoring is unsupported on this platform".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_monitors_are_unsupported() {
        assert!(
            WasapiLoopbackCapture::start()
                .unwrap_err()
                .contains("unsupported")
        );
        assert!(
            OtherAudioMonitor::start()
                .unwrap_err()
                .contains("unsupported")
        );
    }
}
