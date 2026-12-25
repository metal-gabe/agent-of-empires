//! Auto start: after a publish, or for a kind whose switch was just turned on,
//! starts the items of opted-in criteria through `start_suggestion`, the same
//! path a click takes.
//!
//! An item is started only when the Start button would need nothing from the
//! user: one linked project, no hooks review, no YOLO preset or always-YOLO agent.
//! Anything else stays a suggestion with a note. Each item is attempted at most
//! once; see `plugin::suggestions::auto`.
use std::collections::HashMap;

use super::*;

/// How the sweep logs and the note it saves begin.
const SKIPPED: &str = "Not auto started: ";

pub(crate) fn spawn(state: &Arc<AppState>) {
    let Some(host) = state.plugin_host.clone() else {
        return;
    };
    let state = state.clone();
    let shutdown = state.shutdown.clone();
    let runner = state.clone();
    runner
        .runtime
        .work
        .spawn("server.suggestions_auto_start", async move {
            // A publish starts a new refresh and refills every allowance; a
            // switch turned on sweeps its kind from what that refresh has left.
            let mut allowance = Allowance::default();
            let mut wakes = host.auto_start_wakes();
            loop {
                tokio::select! {
                    () = host.wait_suggestions_published() => {
                        sweep(&state, &mut allowance).await;
                    }
                    wake = wakes.recv() => match wake {
                        Ok((provider_id, criterion)) => {
                            sweep_pass(
                                &state,
                                &mut allowance,
                                Some((provider_id, criterion)),
                            )
                            .await;
                        }
                        // A dropped wake costs a delay, not a start: the next
                        // publish sweeps every kind.
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
                    },
                    () = shutdown.cancelled() => return,
                }
            }
        });
}

/// Sessions each criterion may still start in the current refresh, by
/// `(provider, criterion)`. A pass for one switch spends from it, so turning a
/// switch on never refills what a publish already spent.
#[derive(Default)]
pub(crate) struct Allowance(HashMap<(String, String), u32>);

impl Allowance {
    /// Left for `key`, `cap` until this refresh spends from it.
    fn left(&mut self, key: (String, String), cap: u32) -> &mut u32 {
        self.0.entry(key).or_insert(cap)
    }
}

/// What a prefill would need from the user, as the note saying so; `Ok` with the
/// Project's path when nothing.
fn eligible(
    prefill: &serde_json::Value,
    session: &crate::session::config::SessionConfig,
) -> Result<String, String> {
    let Some(path) = prefill["project"]["path"].as_str() else {
        return Err("no Project is linked to it".into());
    };
    let tool = prefill["tool"].as_str().unwrap_or_default();
    // An override replaces the plugin's command, and its launch declaration with it.
    let declared = session
        .agent_command_override
        .get(tool)
        .is_none_or(|command| command.trim().is_empty())
        .then(|| {
            crate::plugin::agent_integration::declared_agent(
                crate::plugin::registry(),
                tool,
                session
                    .custom_agents
                    .iter()
                    .filter(|(_, command)| !command.trim().is_empty())
                    .map(|(name, _)| name.as_str()),
            )
        })
        .flatten();
    let launch = declared
        .as_ref()
        .and_then(|agent| agent.contribution().launch.as_ref());
    // Either view, since the spawn may fall back from Structured to Terminal.
    let always_yolo = [
        crate::session::View::Terminal,
        crate::session::View::Structured,
    ]
    .into_iter()
    .any(|view| {
        crate::plugin::agent_integration::runs_always_yolo(
            launch,
            tool,
            view,
            &session.agent_acp_cmd,
            &session.agent_detect_as,
        )
    });
    if prefill["yolo"].as_bool().unwrap_or(false) {
        return Err("its preset runs the agent in YOLO mode, which needs your approval".into());
    }
    if always_yolo {
        return Err("its agent always runs in YOLO mode, which needs your approval".into());
    }
    if prefill["extra_projects"]
        .as_array()
        .is_some_and(|extras| !extras.is_empty())
    {
        return Err("more than one Project is linked to it".into());
    }
    Ok(path.to_string())
}

/// The settings an auto start launches its agent with: the profile's, with the
/// linked Project's repo config.
fn launch_session(
    profile: &str,
    prefill: &serde_json::Value,
) -> crate::session::config::SessionConfig {
    match prefill["project"]["path"].as_str() {
        Some(path) => crate::session::config::repo_config::resolve_config_with_repo_or_warn(
            profile,
            std::path::Path::new(path),
        ),
        None => crate::session::config::profile_config::resolve_config_or_warn(profile),
    }
    .session
}

/// What Start would need from the user, as the note saying so; `Ok` when nothing.
fn needs_nothing(
    host: &crate::plugin::host::PluginHost,
    provider: &Provider,
    id: &str,
    profile: &str,
) -> Result<(), String> {
    let prefill = match prefill_for(host, provider, id) {
        Ok(Some(Ok(prefill))) => prefill,
        Ok(Some(Err(PrepareRefusal::Stale))) | Ok(None) => {
            return Err("it is no longer open".into())
        }
        Ok(Some(Err(PrepareRefusal::PromptTooLong))) => {
            return Err(format!(
                "its prompt exceeds {} bytes",
                crate::session::MAX_INITIAL_PROMPT_BYTES
            ))
        }
        Ok(Some(Err(PrepareRefusal::Registry(error)))) => {
            return Err(format!("the projects could not be read ({error})"))
        }
        Err(error) => return Err(error.to_string()),
    };
    let path = eligible(&prefill, &launch_session(profile, &prefill))?;
    let review = super::super::sessions::review_start_trust(profile, std::path::Path::new(&path))
        .map_err(|error| error.to_string())?;
    if review.hooks_need_trust || review.mcp_need_trust {
        return Err("the project's hooks need a review first".into());
    }
    Ok(())
}

/// The error code and message of a refused or failed start.
async fn failure(response: axum::response::Response) -> (String, String) {
    let (status, body) = super::response_json(response).await;
    (
        body["error"].as_str().unwrap_or_default().to_string(),
        body["message"].as_str().map_or_else(
            || format!("the Session could not be created ({status})"),
            String::from,
        ),
    )
}

async fn run<T: Send + 'static>(
    host: &Arc<crate::plugin::host::PluginHost>,
    f: impl FnOnce(&rusqlite::Connection, &str) -> T + Send + 'static,
) -> Option<T> {
    let host = host.clone();
    match tokio::task::spawn_blocking(move || host.with_suggestions_db(f)).await {
        Ok(value) => Some(value),
        Err(error) => {
            tracing::warn!(target: "plugin.suggestions", %error, "auto start task failed");
            None
        }
    }
}

/// One pass over every provider with a criterion on auto start, as after a
/// publish, which starts a new refresh and so refills every allowance.
pub(crate) async fn sweep(state: &Arc<AppState>, allowance: &mut Allowance) {
    *allowance = Allowance::default();
    sweep_pass(state, allowance, None).await;
}

/// One pass over every criterion, or over `only` alone when a switch was just
/// turned on.
async fn sweep_pass(
    state: &Arc<AppState>,
    allowance: &mut Allowance,
    only: Option<(String, String)>,
) {
    if state.read_only {
        return;
    }
    let Some(host) = state.plugin_host.clone() else {
        return;
    };
    let profile = host.suggestions_profile();
    let Some(Ok(enabled)) = run(&host, suggestions::auto_starts).await else {
        return;
    };
    let Some(Ok(switched_on)) = run(&host, suggestions::enabled_providers).await else {
        return;
    };
    for provider in suggestions::providers() {
        if only
            .as_ref()
            .is_some_and(|(only_provider, _)| *only_provider != provider.id)
        {
            continue;
        }
        if !switched_on.contains(&provider.id) {
            tracing::debug!(
                target: "plugin.suggestions",
                provider = %provider.id, "auto start skipped: the provider is switched off"
            );
            continue;
        }
        // Every push wakes a sweep and a started session can push again, so no cap would bind.
        if provider.id == suggestions::AGENT_PROVIDER_ID {
            continue;
        }
        let mut criteria: Vec<(String, u32)> = enabled
            .iter()
            .filter(|((provider_id, _), _)| *provider_id == provider.id)
            .map(|((_, criterion), cap)| (criterion.clone(), *cap))
            .filter(|(criterion, _)| {
                only.as_ref()
                    .is_none_or(|(_, only_criterion)| only_criterion == criterion)
            })
            .collect();
        criteria.sort();
        if criteria.is_empty() {
            continue;
        }
        let mut skips: Vec<(String, String)> = Vec::new();
        for (criterion, cap) in &criteria {
            sweep_criterion(
                state,
                &host,
                &provider,
                &profile,
                (criterion, *cap),
                allowance,
                &mut skips,
            )
            .await;
        }
        // A pass for one kind leaves the notes the other kinds' last pass wrote.
        let (provider_id, prune) = (provider.id.clone(), only.is_none());
        run(&host, move |conn, profile| {
            suggestions::set_auto_skips(conn, profile, &provider_id, &skips, prune)
        })
        .await;
    }
}

async fn sweep_criterion(
    state: &Arc<AppState>,
    host: &Arc<crate::plugin::host::PluginHost>,
    provider: &Provider,
    profile: &str,
    (criterion, cap): (&str, u32),
    allowance: &mut Allowance,
    skips: &mut Vec<(String, String)>,
) {
    let candidates = {
        let (provider_id, criterion) = (provider.id.clone(), criterion.to_string());
        run(host, move |conn, profile| {
            let provider = find_provider(&provider_id)?;
            suggestions::auto_candidates(conn, profile, &provider, &criterion).ok()
        })
        .await
        .flatten()
        .unwrap_or_default()
    };
    let remaining = allowance.left((provider.id.clone(), criterion.to_string()), cap);
    for item in candidates {
        let checked = {
            let (host, provider, id, profile) = (
                host.clone(),
                find_provider(&provider.id),
                item.id.clone(),
                profile.to_string(),
            );
            tokio::task::spawn_blocking(move || match provider {
                Some(provider) => needs_nothing(&host, &provider, &id, &profile),
                None => Err("its plugin is no longer active".into()),
            })
            .await
        };
        let skip = match checked {
            Ok(Ok(())) if *remaining == 0 => {
                Some(format!("the limit of {cap} per refresh was reached"))
            }
            Ok(Ok(())) => None,
            Ok(Err(reason)) => Some(reason),
            Err(error) => Some(error.to_string()),
        };
        if let Some(reason) = skip {
            tracing::debug!(
                target: "plugin.suggestions",
                provider = %provider.id, item = %item.id, %reason, "auto start skipped"
            );
            skips.push((item.id, format!("{SKIPPED}{reason}")));
            continue;
        }
        // Recorded before the create: a crash or a failed create must not start it twice.
        let (provider_id, id) = (provider.id.clone(), item.id.clone());
        let claimed = run(host, move |conn, profile| {
            suggestions::claim_auto(conn, profile, &provider_id, &id).unwrap_or(false)
        })
        .await
        .unwrap_or(false);
        if !claimed {
            continue;
        }
        *remaining -= 1;
        let response = start_suggestion(
            State(state.clone()),
            Ok(Json(StartBody {
                expected_profile: None,
                provider_id: provider.id.clone(),
                id: item.id.clone(),
                project: None,
                approve_hooks: false,
                review_fingerprint: None,
            })),
        )
        .await;
        if response.status() == StatusCode::CREATED {
            tracing::debug!(
                target: "plugin.suggestions",
                provider = %provider.id, item = %item.id, "auto started"
            );
            continue;
        }
        let (code, reason) = failure(response).await;
        // Started by hand between the check and the create.
        if matches!(code.as_str(), "already_started" | "stale_suggestion") {
            continue;
        }
        tracing::debug!(
            target: "plugin.suggestions",
            provider = %provider.id, item = %item.id, %reason, "auto start failed"
        );
        let (provider_id, id) = (provider.id.clone(), item.id.clone());
        let note = format!("Auto start failed: {reason}. Start it by hand.");
        run(host, move |conn, profile| {
            suggestions::fail_auto(conn, profile, &provider_id, &id, &note)
        })
        .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A switch turned on mid-refresh spends what the last publish left; it does
    /// not hand the kind its cap again. Only a publish refills.
    #[test]
    fn an_allowance_last_a_refresh_and_a_publish_refills_it() {
        let key = (String::from("acme.github"), String::from("assigned"));
        let mut allowance = Allowance::default();
        *allowance.left(key.clone(), 3) -= 2;
        assert_eq!(
            *allowance.left(key.clone(), 3),
            1,
            "a second pass keeps the rest"
        );
        assert_eq!(
            *allowance.left(key.clone(), 5),
            1,
            "a cap change does not refill"
        );
        allowance = Allowance::default();
        assert_eq!(*allowance.left(key.clone(), 3), 3, "a publish refills");
    }

    /// An agent that always runs in YOLO mode is never started unattended, even
    /// when its preset leaves YOLO off. A plugin agent says so in its launch declaration.
    #[test]
    #[serial_test::serial]
    fn an_always_yolo_agent_is_not_auto_started() {
        let _reload = crate::plugin::ReloadRegistryOnDrop;
        let _home = crate::session::test_support::isolate_app_dir();
        crate::session::test_support::install_agent_plugin(
            "acme.yolo",
            "id = \"acme.yolo\"\nname = \"Y\"\nversion = \"1.0.0\"\napi_version = 21\n\
             [[agent_integrations]]\ntool = \"zzyolo\"\ncommand = \"zzyolo\"\n\
             [agent_integrations.launch.yolo]\nkind = \"always\"\n",
        );
        let prefill = |tool: &str| serde_json::json!({ "project": { "path": "/repo" }, "tool": tool, "yolo": false });
        let session = Default::default();
        assert!(eligible(&prefill("pi"), &session).is_err());
        assert!(eligible(&prefill("zzyolo"), &session).is_err());
        assert_eq!(eligible(&prefill("claude"), &session), Ok("/repo".into()));
    }
}
