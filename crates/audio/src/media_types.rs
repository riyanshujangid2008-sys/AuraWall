/// Playback state mapped to Wallpaper Engine's documented media event integers
/// (`PLAYBACK_STOPPED = 0`, `PLAYBACK_PLAYING = 1`, `PLAYBACK_PAUSED = 2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaPlaybackState {
    /// No active media session or playback stopped (`0`).
    #[default]
    Stopped = 0,
    /// Media is actively playing (`1`).
    Playing = 1,
    /// Media is paused (`2`).
    Paused = 2,
}

impl MediaPlaybackState {
    /// Returns the integer state value expected by Wallpaper Engine's
    /// `mediaPlaybackChanged(event.state)` and `wallpaperRegisterMediaStatusListener`.
    #[must_use]
    pub const fn as_we_u32(self) -> u32 {
        self as u32
    }
}

/// Snapshot of currently playing media metadata, playback state, and timeline.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MediaMetadataSnapshot {
    /// Track title (`event.title`).
    pub title: String,
    /// Track artist (`event.artist`).
    pub artist: String,
    /// Subtitle (`event.subTitle`).
    pub sub_title: String,
    /// Album title (`event.albumTitle`).
    pub album_title: String,
    /// Album artist (`event.albumArtist`).
    pub album_artist: String,
    /// Current playback state (`0=Stopped`, `1=Playing`, `2=Paused`).
    pub state: MediaPlaybackState,
    /// Current playback position in seconds (`wallpaperRegisterMediaTimelineListener`).
    pub position_sec: f64,
    /// Total track duration in seconds (`wallpaperRegisterMediaTimelineListener`).
    pub duration_sec: f64,
}

impl MediaMetadataSnapshot {
    /// Returns `true` if track metadata or playback state differs (ignoring timeline position ticks).
    #[must_use]
    pub fn metadata_or_state_differs(&self, other: &Self) -> bool {
        self.title != other.title
            || self.artist != other.artist
            || self.sub_title != other.sub_title
            || self.album_title != other.album_title
            || self.album_artist != other.album_artist
            || self.state != other.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_state_matches_scene_script_protocol() {
        assert_eq!(MediaPlaybackState::Stopped.as_we_u32(), 0);
        assert_eq!(MediaPlaybackState::Playing.as_we_u32(), 1);
        assert_eq!(MediaPlaybackState::Paused.as_we_u32(), 2);
    }

    #[test]
    fn metadata_change_detection_ignores_timeline_but_not_track_or_state_changes() {
        let before = MediaMetadataSnapshot {
            title: "First track".into(),
            state: MediaPlaybackState::Playing,
            position_sec: 10.0,
            duration_sec: 120.0,
            ..Default::default()
        };
        let mut after = before.clone();
        after.position_sec = 42.0;
        after.duration_sec = 121.0;
        assert!(!after.metadata_or_state_differs(&before));

        after.title = "Second track".into();
        assert!(after.metadata_or_state_differs(&before));

        after.title.clone_from(&before.title);
        after.state = MediaPlaybackState::Paused;
        assert!(after.metadata_or_state_differs(&before));
    }
}
