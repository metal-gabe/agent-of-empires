//! Sound effects for Session status changes and approvals: built-in sounds,
//! and custom files from the sounds folder for host playback.

mod config;
mod discovery;
mod playback;

pub use config::{volume_from_option, volume_options, volume_to_index, SoundConfig};
pub use discovery::{find_custom_sound, install_pack, list_custom_sounds, sounds_dir};
pub use playback::{play_blocking, play_file_blocking};

use std::path::{Path, PathBuf};

use crate::session::Status;

/// One sound event. The Daemon plays the status ones on its host and cues
/// browser clients by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, clap::ValueEnum)]
pub enum SoundEvent {
    Start,
    Running,
    Waiting,
    Idle,
    Error,
    /// A Structured view Session asks for permission or a question; browser only.
    Approval,
}

impl SoundEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Idle => "idle",
            Self::Error => "error",
            Self::Approval => "approval",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        <Self as clap::ValueEnum>::from_str(name, false).ok()
    }

    pub fn for_status(status: Status) -> Option<Self> {
        match status {
            Status::Starting => Some(Self::Start),
            Status::Running => Some(Self::Running),
            Status::Waiting => Some(Self::Waiting),
            Status::Idle => Some(Self::Idle),
            Status::Error => Some(Self::Error),
            Status::Unknown | Status::Stopped | Status::Deleting | Status::Creating => None,
        }
    }

    /// The WAV bytes, from the CC0 pack in `bundled_sounds/`.
    pub const fn wav(self) -> &'static [u8] {
        match self {
            Self::Start => include_bytes!("../../bundled_sounds/start.wav"),
            Self::Running => include_bytes!("../../bundled_sounds/running.wav"),
            Self::Waiting => include_bytes!("../../bundled_sounds/waiting.wav"),
            Self::Idle => include_bytes!("../../bundled_sounds/idle.wav"),
            Self::Error => include_bytes!("../../bundled_sounds/error.wav"),
            Self::Approval => include_bytes!("../../bundled_sounds/gem.wav"),
        }
    }
}

/// The `on_*` file host playback plays for `event`. `Ok(None)` means none is
/// set and `Err` names a file `dir` lacks; both play the built-in sound.
fn custom_file<'a>(
    config: &'a SoundConfig,
    event: SoundEvent,
    dir: Option<&Path>,
) -> Result<Option<PathBuf>, &'a str> {
    let Some(name) = config.custom_name(event) else {
        return Ok(None);
    };
    dir.and_then(|d| find_custom_sound(d, name))
        .map(Some)
        .ok_or(name)
}

/// Plays `event` on this host at `config`'s server volume, from its `on_*`
/// file when one is set and readable.
pub fn play_on_host(event: SoundEvent, config: &SoundConfig) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WARNED: AtomicBool = AtomicBool::new(false);
    let custom = custom_file(config, event, sounds_dir().as_deref()).unwrap_or_else(|name| {
        if WARNED.swap(true, Ordering::Relaxed) {
            tracing::debug!(target: "sound.playback", sound = name, "Custom sound missing or unreadable, playing the built-in one");
        } else {
            tracing::warn!(target: "sound.playback", sound = name, "Custom sound missing or unreadable in the sounds folder, playing the built-in one");
        }
        None
    });
    playback::play(event, custom, config.server_volume);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_override_resolves_to_its_file_and_an_unset_event_to_the_built_in_sound() {
        let tmp = tempfile::TempDir::new().unwrap();
        std::fs::write(tmp.path().join("horn.ogg"), b"OggS").unwrap();
        let config: SoundConfig =
            toml::from_str("on_idle = \"horn\"\non_error = \"gone\"\non_waiting = \" \"").unwrap();
        let dir = Some(tmp.path());

        assert_eq!(
            custom_file(&config, SoundEvent::Idle, dir),
            Ok(Some(tmp.path().join("horn.ogg")))
        );
        for event in [SoundEvent::Start, SoundEvent::Waiting, SoundEvent::Approval] {
            assert_eq!(custom_file(&config, event, dir), Ok(None), "{event:?}");
        }
        assert_eq!(custom_file(&config, SoundEvent::Error, dir), Err("gone"));
    }
}
