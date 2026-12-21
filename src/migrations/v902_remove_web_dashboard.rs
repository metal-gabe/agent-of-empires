//! Migration v902: the web dashboard is gone, so drop its settings from every `config.toml`,
//! its synced UI state from `state.toml`, and the stored Speech connection.

use super::config_file;
use anyhow::Result;
use std::path::Path;
use tracing::{info, warn};

const RETIRED_KEYS: [(&str, &str); 7] = [
    ("web", "auto_open_diff_pane"),
    ("web", "auto_open_terminal_pane"),
    ("web", "auto_open_plugin_panes"),
    ("web", "show_sidebar_counts"),
    ("web", "mobile_key_bar"),
    ("theme", "web_name"),
    ("plugins", "aoe.web"),
];
const RETIRED_STATE_KEY: &str = "web_ui_state";
const SPEECH_FILE: &str = "speech.json";

pub fn run() -> Result<()> {
    let app_dir = crate::session::get_app_dir()?;
    for path in config_file::all_configs(&app_dir)? {
        drop_settings(&path)?;
    }
    drop_state_key(&crate::session::config::state_path()?)?;
    remove_file(&app_dir.join(SPEECH_FILE))
}

/// A config that is not UTF-8 is left for the user to repair, like one that does not parse.
fn drop_settings(path: &Path) -> Result<()> {
    match std::fs::read(path) {
        Ok(bytes) if std::str::from_utf8(&bytes).is_err() => {
            warn!(target: "migrations.v902", path = %path.display(), "Preserved a config that is not UTF-8; its web dashboard settings are ignored");

            Ok(())
        }
        Ok(_) => config_file::rewrite(path, |doc| {
            let mut is_changed = false;
            for (section, key) in RETIRED_KEYS {
                if let Some(table) = doc.get_mut(section).and_then(toml::Value::as_table_mut) {
                    is_changed |= table.remove(key).is_some();
                }
            }
            is_changed
        }),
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
                warn!(target: "migrations.v902", path = %path.display(), %error, "Preserved unparseable state.toml; its web dashboard state is ignored");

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
        info!(target: "migrations.v902", path = %path.display(), "dropped the web dashboard state");
    }
    Ok(())
}

fn remove_file(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => {
            info!(target: "migrations.v902", path = %path.display(), "removed the Speech connection");

            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}
