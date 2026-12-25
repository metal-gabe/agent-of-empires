//! The sounds folder: custom `.wav` and `.ogg` files, and the CC0 pack
//! `aoe sounds install` writes there.

use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::SoundEvent;

const EXTENSIONS: [&str; 2] = ["wav", "ogg"];

/// The CC0 pack in `bundled_sounds/`, reusing the built-in sounds' bytes.
const PACK: [(&str, &[u8]); 10] = [
    (
        "chain.wav",
        include_bytes!("../../bundled_sounds/chain.wav"),
    ),
    (
        "coins.wav",
        include_bytes!("../../bundled_sounds/coins.wav"),
    ),
    ("error.wav", SoundEvent::Error.wav()),
    ("gem.wav", SoundEvent::Approval.wav()),
    ("idle.wav", SoundEvent::Idle.wav()),
    (
        "metal.wav",
        include_bytes!("../../bundled_sounds/metal.wav"),
    ),
    ("running.wav", SoundEvent::Running.wav()),
    (
        "spell.wav",
        include_bytes!("../../bundled_sounds/spell.wav"),
    ),
    ("start.wav", SoundEvent::Start.wav()),
    ("waiting.wav", SoundEvent::Waiting.wav()),
];

/// `sounds/` in the app dir. Its files are the user's, not migrated data.
pub fn sounds_dir() -> Option<PathBuf> {
    crate::session::get_app_dir().ok().map(|d| d.join("sounds"))
}

fn sound_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(OsStr::to_str)
                .is_some_and(|ext| EXTENSIONS.iter().any(|x| ext.eq_ignore_ascii_case(x)))
        })
        .collect();
    files.sort();
    files
}

/// The names of the `.wav` and `.ogg` files in `dir`, without extensions, sorted.
pub fn list_custom_sounds(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = sound_files(dir)
        .iter()
        .filter_map(|p| p.file_stem()?.to_str().map(str::to_owned))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The readable `.wav` or `.ogg` file in `dir` that `name` names, with or
/// without its extension.
pub fn find_custom_sound(dir: &Path, name: &str) -> Option<PathBuf> {
    let name = OsStr::new(name);
    sound_files(dir).into_iter().find(|p| {
        (p.file_stem() == Some(name) || p.file_name() == Some(name))
            && std::fs::File::open(p)
                .and_then(|f| f.metadata())
                .is_ok_and(|m| m.is_file())
    })
}

/// Writes each pack file `dir` lacks, never replacing one, and returns the
/// names written.
pub fn install_pack(dir: &Path) -> std::io::Result<Vec<&'static str>> {
    std::fs::create_dir_all(dir)?;
    let mut written = Vec::new();
    for (name, bytes) in PACK {
        let path = dir.join(name);
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path);
        match file {
            Ok(mut file) => {
                // A partial file would block every later install from fixing it.
                if let Err(e) = file.write_all(bytes) {
                    let _ = std::fs::remove_file(&path);
                    return Err(e);
                }
                written.push(name);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    Ok(written)
}
