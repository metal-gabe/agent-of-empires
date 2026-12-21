//! Migration v901: CityHall is gone, so drop its cached config bundle and the MCP servers
//! it marked `_aoe.managed_by = "cityhall"` in the global `mcp.json`. Its git credential
//! and SSH key files stay, since git config may still point at them.

use anyhow::Result;
use serde_json::{Map, Value};
use std::path::Path;
use tracing::{info, warn};

const BUNDLE_CACHE_FILE: &str = "cityhall-bundle.toml";
const MCP_FILE: &str = "mcp.json";
const RETIRED_OWNER: &str = "cityhall";

pub fn run() -> Result<()> {
    let app_dir = crate::session::get_app_dir()?;
    remove_file(&app_dir.join(BUNDLE_CACHE_FILE))?;
    drop_managed_servers(&app_dir.join(MCP_FILE))
}

fn remove_file(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => {
            info!(target: "migrations.v901", path = %path.display(), "removed the CityHall bundle cache");

            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// A file that is not UTF-8 or not a JSON object keeps its bytes.
fn drop_managed_servers(path: &Path) -> Result<()> {
    match std::fs::read(path) {
        Ok(bytes) if std::str::from_utf8(&bytes).is_err() => {
            warn!(target: "migrations.v901", path = %path.display(), "Preserved an mcp.json that is not UTF-8; its CityHall servers are kept");

            return Ok(());
        }
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    }
    let outcome = crate::session::LockedDataFile::open(path)?.update(
        |content| match serde_json::from_str::<Value>(content) {
            Ok(Value::Object(root)) => Ok(Some(root)),
            Ok(_) => {
                warn!(target: "migrations.v901", path = %path.display(), "Preserved an mcp.json that is not a JSON object; its CityHall servers are kept");

                Ok(None)
            }
            Err(error) => {
                warn!(target: "migrations.v901", path = %path.display(), %error, "Preserved unparseable mcp.json; its CityHall servers are kept");

                Ok(None)
            }
        },
        |root: &Option<Map<String, Value>>| match root {
            Some(root) => Ok(serde_json::to_string_pretty(root)?),
            None => Ok(String::new()),
        },
        |root| -> std::result::Result<Vec<String>, std::convert::Infallible> {
            let Some(servers) = root
                .as_mut()
                .and_then(|root| root.get_mut("mcpServers"))
                .and_then(Value::as_object_mut)
            else {
                return Ok(Vec::new());
            };
            let mut removed = Vec::new();
            servers.retain(|name, entry| {
                let is_managed = entry
                    .get("_aoe")
                    .and_then(|marker| marker.get("managed_by"))
                    .and_then(Value::as_str)
                    == Some(RETIRED_OWNER);
                if is_managed {
                    removed.push(name.clone());
                }
                !is_managed
            });
            Ok(removed)
        },
    )?;
    let Ok((removed, _)) = outcome;
    if !removed.is_empty() {
        info!(target: "migrations.v901", path = %path.display(), servers = ?removed, "dropped CityHall-managed MCP servers");
    }
    Ok(())
}
