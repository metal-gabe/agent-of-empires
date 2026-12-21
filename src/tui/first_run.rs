//! The TUI half of first run: it records the welcome answers in the Daemon's setup record.

async fn patch_setup(body: serde_json::Value) -> Result<(), String> {
    let endpoint = crate::acp::client::locate_daemon()
        .await
        .map_err(|e| e.to_string())?;
    crate::acp::client::HttpClient::new(endpoint)
        .map_err(|e| e.to_string())?
        .mutate(reqwest::Method::PATCH, "/api/setup", Some(body))
        .await
        .map(drop)
        .map_err(|e| e.to_string())
}

/// Record first-run answers without blocking the UI. A failure is only logged: the
/// local state file already ended first run.
pub(crate) fn report(body: serde_json::Value) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    runtime.spawn(async move {
        if let Err(error) = patch_setup(body).await {
            tracing::warn!(target: "tui.first_run", %error, "saving first-run answers failed");
        }
    });
}

/// Record the welcome's Terminal pick without blocking the UI.
pub(crate) fn report_terminal_pick(project_path: String) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    runtime.spawn(record_terminal_pick(patch_setup, project_path));
}

/// Save the folder, then finish setup. Separate patches: a refused `finished` (the Daemon
/// sees no agent yet, as with only the bundled adapter) must not drop the folder, and only
/// then does `deferred` end web first run, so a finished setup never reads as left early.
async fn record_terminal_pick<F, Fut>(mut save: F, project_path: String)
where
    F: FnMut(serde_json::Value) -> Fut,
    Fut: std::future::Future<Output = Result<(), String>>,
{
    if let Err(error) = save(serde_json::json!({ "project_path": project_path })).await {
        tracing::warn!(target: "tui.first_run", %error, "saving the first session's folder failed");
    }
    let Err(error) = save(serde_json::json!({ "finished": true })).await else {
        return;
    };
    tracing::info!(target: "tui.first_run", %error, "setup not finished, deferring it");
    if let Err(error) = save(serde_json::json!({ "deferred": true })).await {
        tracing::warn!(target: "tui.first_run", %error, "deferring setup failed");
    }
}
