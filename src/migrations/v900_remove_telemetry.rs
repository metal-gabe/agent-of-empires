//! Migration v900: telemetry is gone, so drop its `[telemetry]` config section, the
//! `has_responded_to_telemetry` answer in `state.toml`, and the install id files.

use super::config_file;
use anyhow::Result;
use std::path::Path;
use tracing::{info, warn};

const RETIRED_STATE_KEY: &str = "has_responded_to_telemetry";
const RETIRED_FILES: [&str; 2] = ["telemetry.json", ".telemetry.lock"];

pub fn run() -> Result<()> {
    let app_dir = crate::session::get_app_dir()?;
    for path in config_file::all_configs(&app_dir)? {
        drop_section(&path)?;
    }
    drop_state_key(&crate::session::config::state_path()?)?;
    for name in RETIRED_FILES {
        remove_file(&app_dir.join(name))?;
    }
    Ok(())
}

/// A config that is not UTF-8 is left for the user to repair, like one that does not parse.
fn drop_section(path: &Path) -> Result<()> {
    match std::fs::read(path) {
        Ok(bytes) if std::str::from_utf8(&bytes).is_err() => {
            warn!(target: "migrations.v900", path = %path.display(), "Preserved a config that is not UTF-8; its telemetry section is ignored");

            Ok(())
        }
        Ok(_) => config_file::rewrite(path, |doc| doc.remove("telemetry").is_some()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Edits `state.toml` as plain TOML so an unrelated invalid value cannot block the
/// upgrade; a file that is not TOML keeps its bytes.
fn drop_state_key(path: &Path) -> Result<()> {
    let outcome = crate::session::LockedDataFile::open(path)?.update(
        |content| match content.parse::<toml::Table>() {
            Ok(table) => Ok(Some(table)),
            Err(error) => {
                warn!(target: "migrations.v900", path = %path.display(), %error, "Preserved unparseable state.toml; its telemetry answer is ignored");

                Ok(None)
            }
        },
        |state: &Option<toml::Table>| match state {
            Some(table) => Ok(toml::to_string_pretty(table)?),
            None => Ok(String::new()),
        },
        |state| -> std::result::Result<bool, std::convert::Infallible> {
            let Some(table) = state.as_mut() else {
                return Ok(false);
            };
            Ok(table.remove(RETIRED_STATE_KEY).is_some())
        },
    )?;
    if let Ok((true, _)) = outcome {
        info!(target: "migrations.v900", path = %path.display(), "dropped the telemetry answer");
    }
    Ok(())
}

fn remove_file(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => {
            info!(target: "migrations.v900", path = %path.display(), "removed a telemetry file");

            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}
