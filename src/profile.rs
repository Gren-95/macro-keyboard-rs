//! The user's bindings, kept on disk because the keypad cannot be read back.

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::binding::{Binding, LAYER_COUNT};

/// Size of the keypad as drawn on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layout {
    pub keys: u8,
    pub columns: u8,
    pub knobs: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub layout: Layout,
    /// Bindings of each layer by control ID.
    pub layers: [BTreeMap<u8, Binding>; LAYER_COUNT],
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            layout: Layout {
                keys: 12,
                columns: 4,
                knobs: 2,
            },
            layers: Default::default(),
        }
    }
}

pub fn default_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", "macro-keyboard-rs")
        .map(|dirs| dirs.config_dir().join("profile.json"))
}

/// A missing file is a first start and gives the default profile.
pub fn load(path: &Path) -> io::Result<Profile> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Profile::default()),
        Err(error) => Err(error),
    }
}

/// Writes a sibling file first, so a crash cannot leave half a profile.
pub fn save(path: &Path, profile: &Profile) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let partial = path.with_extension("json.part");
    fs::write(&partial, serde_json::to_vec_pretty(profile)?)?;
    fs::rename(&partial, path)
}

/// Moves an unreadable profile out of the way of the next save.
pub fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let target = path.with_extension("unreadable.json");
    fs::rename(path, &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::binding::{MediaKey, MouseAction, ScrollModifier, Step};
    use crate::keycodes::Modifiers;

    fn temp_path(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("macro-keyboard-rs-{}-{name}", std::process::id()));
        dir.join("profile.json")
    }

    #[test]
    fn should_load_what_was_saved() {
        let path = temp_path("roundtrip");
        let mut profile = Profile::default();
        let steps = vec![Step {
            modifiers: Modifiers(3),
            key: 4,
        }];
        profile.layers[0].insert(1, Binding::Keys(steps));
        profile.layers[1].insert(13, Binding::Media(MediaKey::VolumeDown));
        profile.layers[2].insert(
            2,
            Binding::Mouse(MouseAction::ScrollUp(ScrollModifier::Ctrl)),
        );

        save(&path, &profile).unwrap();
        assert_eq!(load(&path).unwrap(), profile);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn should_start_empty_without_a_file() {
        assert_eq!(load(&temp_path("missing")).unwrap(), Profile::default());
    }

    #[test]
    fn should_keep_an_unreadable_profile() {
        let path = temp_path("broken");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not json").unwrap();

        assert!(load(&path).is_err());
        let kept = set_aside(&path).unwrap();
        assert_eq!(fs::read_to_string(kept).unwrap(), "{ not json");
        assert!(!path.exists());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
