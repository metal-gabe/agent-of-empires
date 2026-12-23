//! Migration v903: drop a blank `[sandbox] default_image` from every `config.toml`. Blank used
//! to mean the automatic image, which this fork does not publish; in a profile it would now hide
//! the global image. A profile that loses it inherits the global image; any other value stays.

use super::config_file;
use anyhow::Result;
use std::path::Path;
use tracing::{info, warn};

pub fn run() -> Result<()> {
    let app_dir = crate::session::get_app_dir()?;
    for path in config_file::all_configs(&app_dir)? {
        drop_blank_image(&path)?;
    }
    Ok(())
}

/// A config that is not UTF-8 is left for the user to repair, like one that does not parse.
fn drop_blank_image(path: &Path) -> Result<()> {
    match std::fs::read(path) {
        Ok(bytes) if std::str::from_utf8(&bytes).is_err() => {
            warn!(target: "migrations.v903", path = %path.display(), "Preserved a config that is not UTF-8; its sandbox image is kept");

            Ok(())
        }
        Ok(_) => config_file::rewrite(path, |doc| {
            let Some(sandbox) = doc.get_mut("sandbox").and_then(toml::Value::as_table_mut) else {
                return false;
            };
            let is_blank = sandbox
                .get("default_image")
                .and_then(toml::Value::as_str)
                .is_some_and(|image| image.trim().is_empty());
            if !is_blank {
                return false;
            }
            sandbox.remove("default_image");
            info!(target: "migrations.v903", path = %path.display(), "removed a blank sandbox default_image");

            true
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}
