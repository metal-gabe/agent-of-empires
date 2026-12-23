# Modes, Approvals & Model Controls

A structured-view session is steered by its permission mode, which decides what runs without asking, by approval cards, which gate the rest, and by model and reasoning-effort options when the adapter advertises them. For the surrounding UI, see [Interface](interface.md).

## Permission modes and YOLO

A session runs in one of the modes its adapter advertises. For `claude-agent-acp` the typical set is:

| Mode | Meaning |
|------|---------|
| `default` | Every Write/Edit/Bash routes through an approval card. |
| `auto` | Claude decides which actions need approval. The default for a new session on `claude-agent-acp` 0.101.0+ when no mode is configured. |
| `acceptEdits` | Edit-kind tools auto-approved; Bash and unknown tools still prompt. |
| `bypassPermissions` | All tools auto-approved (YOLO). |
| `plan` | Read-only; the agent drafts a plan but runs no side-effectful tools. |

Other adapters report their own ids (Gemini's `auto_edit` and `yolo` map onto `acceptEdits` and `bypassPermissions`).

YOLO sessions are unaffected by Auto. To keep Manual, set `mode = "default"` under `[acp.acp_defaults.claude]` or set `permissions.defaultMode: "default"` or `disableAutoMode: "disable"` in Claude settings. A model without Auto support starts in `default`.

`[session] yolo_mode_default`, or the new session dialog's yolo option, asks the adapter to start in `bypassPermissions`. This is best-effort: if the adapter refuses, an amber notice appears and the session keeps whatever mode it landed in. `claude-agent-acp` offers `bypassPermissions` only when `aoe serve` was launched with `ALLOW_BYPASS=1` in its environment; without it, use `acceptEdits` or approve as you go.

## Approvals

When the agent wants to run a tool that needs approval, a card appears. The Daemon classifies each request as **benign** (read, search, list) or **destructive** (`rm -rf`, `git push --force`, writes to system paths), and the TUI shows a destructive warning on the latter.

```toml
[acp]
approval_timeout_secs = 300              # a pending approval auto-cancels after this
destructive_require_double_confirm = true
```

The card clears as soon as your decision is accepted, and resolving one that already settled (a concurrent decision, or the watchdog) clears it quietly instead of erroring. An expired approval sends the agent a structured cancellation, so it usually asks again.

Some agents put a **question** in the permission options rather than an allow/deny vocabulary (pi's `ask_user_question` sends one `allow_once` option per answer). The daemon spots that (every option carries the same kind, so there is no allow/deny meaning to read) and renders the labels as one button each. **Dismiss** cancels the request rather than answering it, so the agent is never handed an answer you did not pick, and a destructive tool keeps its warning on every answer that would run it. Lists mixing kinds stay on the Allow / Always / Deny buttons.

### Approving from the TUI home list

Select a structured session and press `a` to answer its first pending approval without entering the transcript. The dialog shows the session, tool, target, and any destructive warning; long text is elided, so open the structured view when you need the full request. `a` allows, `A` allows always, `d` denies; arrows or Tab select a button, Enter submits, Escape closes without answering. Requests whose options are answers rather than allow/deny send you to the structured view, so the home action never picks an answer implicitly.

## Questions (AskUserQuestion)

Some agents ask a structured question mid-turn rather than guessing. The daemon advertises the ACP elicitation capability in both modes (form and url), so with `claude-agent-acp` the built-in `AskUserQuestion` tool renders as a question card, and an MCP server attached to the agent can collect arbitrary structured input through the same card.

- Questions can be **single-choice** or **multi-choice**, each with a free-text "Other" answer. MCP forms can add **text**, **number** and **integer** fields and yes/no fields, pre-filled with any default the agent supplies.
- Submitting sends your answers and the turn continues. **Skip** answers nothing and leaves a short note; **Cancel** aborts the tool call.
- Your answer is recorded in the transcript as your turn, so the history shows what you chose.
- In the TUI a URL request never opens anything by itself. A toast and a status-line hint mark it pending. `a` in the transcript pane opens a picker with the full URL and the agent's message. Enter on **Open link** opens it in the browser and confirms with `open`, **Decline** declines, and Esc dismisses the picker and leaves the request pending. A failed open toasts and leaves the request pending. After a disconnect or lag, Open keeps the picker open until fresh session state arrives and asks you to try again.
- Required fields and every schema constraint (selection min/max, text length, pattern, numeric range) are enforced by the daemon, so a stale or malformed answer never reaches the agent.

The TUI answers the common case natively: when every required question is single-select, `a` in the transcript pane opens a picker per question and submits the choices (the free-text box is omitted). Forms with required text, multi-select, or number fields can be answered through the Daemon's API, and `s` / `c` skip or cancel, so a TUI-only session never stalls on a question.

## Notifications and sound

When an approval lands, two channels can fire:

- **Web push**, tagged per request (`acp-approval-<session>:<nonce>`), deep-linking back to the session. It waits `web.notify_wait_for_response_secs` for an answer in AoE, then, unlike status pushes, is not suppressed when a client is active. See [Push notifications](../push-notifications.md).
- **Client sound**: a browser client can play an approval chime whenever pending approvals go from zero to non-zero (`[sound] browser_approval_enabled`). It plays client-side because `aoe serve` often runs on a remote box. See [Sound effects](../sounds.md).

## Model and reasoning effort

When the adapter advertises them, a session has a model option and a reasoning-effort option. `claude-agent-acp` v0.39.0+ advertises a model selector for every session, and a reasoning-effort selector when the current model reports `supportsEffort`. Set them on a running session with `aoe acp set-option <id> <config_id> <value>`, or set per-agent defaults under `[acp.acp_defaults.<agent>]`; see [Launch command and session naming](../structured-view.md#launch-command-and-session-naming). Adapters advertising neither have no options to set, by design.

A rejected switch (rate limit, transient error) shows an amber non-blocking notice with the adapter's reason, which clears when a later snapshot reports the requested value. How the two underlying ACP channels are normalized is in [Structured View Internals](../development/internals/structured-view.md#permission-modes-and-model-channels).

## Sign-in

When the Agent reports it isn't signed in, run the Agent's sign-in command (the TUI shows it), then restart the Agent so it reads the new sign-in. To use an API key instead, set it (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`) where `aoe serve` runs, restart `aoe serve`, which reads its environment only at start, then restart the Agent: the running Agent keeps the environment it started with across a daemon restart. [Provider credentials](../structured-view.md#provider-credentials) lists the keys each adapter receives, in a Container too.

## Session persistence

Workers and transcripts outlive an `aoe serve` restart, a closed laptop, and a reconnect: in-flight turns continue and the next daemon reattaches. To actually terminate a worker, use `aoe acp stop <session>` (graceful) or `aoe acp kill` (force). For agents that support session restoration (Claude today) the model keeps its context across restarts too, so a follow-up like "what did we just decide?" still works. The mechanics are in [Structured View Internals](../development/internals/structured-view.md#worker-lifecycle).
