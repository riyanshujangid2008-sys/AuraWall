//! Linux XDG base directories and native Steam installation locations.

use std::path::{Path, PathBuf};

fn resolve_home(value: Option<PathBuf>, home: Option<&Path>, fallback: &str) -> Option<PathBuf> {
    value
        .filter(|p| p.is_absolute())
        .or_else(|| home.filter(|p| p.is_absolute()).map(|p| p.join(fallback)))
}

fn xdg_home(variable: &str, fallback: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    resolve_home(
        std::env::var_os(variable).map(PathBuf::from),
        home.as_deref(),
        fallback,
    )
}

/// User configuration base directory.
pub fn config_home() -> Option<PathBuf> {
    xdg_home("XDG_CONFIG_HOME", ".config")
}

/// User data base directory.
pub fn data_home() -> Option<PathBuf> {
    xdg_home("XDG_DATA_HOME", ".local/share")
}

/// User cache base directory.
pub fn cache_home() -> Option<PathBuf> {
    xdg_home("XDG_CACHE_HOME", ".cache")
}

pub(crate) fn steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(data) = data_home() {
        roots.push(data.join("Steam"));
    }
    if let Some(home) = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        roots.extend([
            home.join(".local/share/Steam"),
            home.join(".steam/steam"),
            home.join(".steam/root"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        ]);
    }
    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xdg_paths_use_absolute_overrides_or_home_defaults() {
        let home = Path::new("/home/test");
        for fallback in [".config", ".local/share", ".cache"] {
            assert_eq!(
                resolve_home(Some("/custom".into()), Some(home), fallback),
                Some("/custom".into())
            );
            for invalid in [None, Some("".into()), Some("relative".into())] {
                assert_eq!(
                    resolve_home(invalid, Some(home), fallback),
                    Some(home.join(fallback))
                );
            }
        }
        assert_eq!(resolve_home(None, None, ".cache"), None);
    }
}
