# Structured View Interface

The structured view renders in the TUI. This page covers how the TUI reaches the Daemon, the keybinds, and how the composer behaves. For setup, see [Structured view](../structured-view.md).

## The TUI and the Daemon

The TUI consumes the `aoe serve` daemon over its HTTP and WebSocket API, so the conversation log, pending approvals, and worker state stay in sync with every other client.

- Structured sessions show a `[structured]` badge in the TUI session list, and Enter opens the native view. `session.show_structured_badge = false` hides the badge and returns its width to the title and plugin row badges. The local TUI starts a same-host Daemon without a TCP listener at launch or on an explicit reconnect, unless `--no-autostart` or `AOE_NO_AUTOSTART=1` is set, and does not open without one. It reuses an existing daemon and never opens TCP. An explicit `AOE_DAEMON_URL` selects the remote daemon instead.
- Terminal sessions work too: the TUI attaches to the pane.
- Switching views keeps the worktree, files, and commits. Claude can resume its native transcript in terminal view only when AoE can bind the ACP ID to a shared native store. An explicit [native-store assertion](../guides/session-resume.md#pinning-or-resetting-a-conversation) can name another store. An ACP ID alone is not store provenance: an unresolved or unshared store is refused before worker teardown. A switch that explicitly chooses `conversation: fresh` starts a new conversation instead. Switching back can reload the Claude transcript. Other agents start fresh under the new view, except that a sandboxed session with a stopped container cannot switch to Terminal view (409 `sandboxed`): start the container first, then switch.
- A structured session with working subagents (running or awaiting input) lists them as display-only child rows under its row in the TUI session list, each with its state; a finished child leaves the list, and a click on one selects its session.
- A healthy structured session shows Idle or Active in the session list, observed through the ACP event stream rather than tmux pane probing.
- The local TUI and local `aoe acp` commands use the same-host daemon's owner-verified Unix socket, not TCP loopback. Kernel peer identity authorizes them without a bearer token or passphrase exchange, including with `--behind-proxy`. TCP loopback grants no local-owner exemption ([Authentication](../guides/daemon.md#authentication)). For explicitly configured TCP or remote endpoints, see [Cross-machine attach](../structured-view.md#cross-machine-attach).
- Same-UID processes are trusted. Namespace, tmux, and protocol checks reject accidental mismatches, not a malicious process running as that user; see the [native transport trust model](../api.md#authentication).

![A narrow TUI session list with the structured badge on, truncating a long title, and off, showing it in full](../assets/structured-view/structured-badge.png)

### TUI keybinds

The view opens with the composer ready. The transcript stays scrollable from the composer, a pending authorization opens a focused approval shelf above it, and the status line keeps the worker state and primary controls visible. The active session's agent, directory, and permission mode sit in a compact card in the upper left; user turns use a `›` gutter and agent replies a `•` gutter, so only modal decisions get a full-width border.

The approval shelf shows the request itself above its buttons: the command or path, which the title has to elide to one line, then the other arguments as `key: value` lines. A command that runs over several lines keeps them. The body is capped at five rows, or fewer on a short terminal, and anything dropped is counted in a `+N more` footer. The question popup shows the lead-in and the question's own detail above the options, plus the highlighted answer's description.

| Focus       | Key             | Action                                                |
| ----------- | --------------- | ----------------------------------------------------- |
| Composer    | `Enter`         | Send, or queue if the session cannot accept it yet |
| Composer    | `Shift+Enter`   | Insert a newline |
| Composer    | `@`             | Open the file-mention picker; keep typing to filter |
| Composer    | `/`             | Open the slash-command picker (start of an empty line) |
| Composer    | `Enter` (empty) | Retry draining the queue when idle |
| Composer    | `↑` / `↓`       | Recall queued prompts to edit (caret at start), or move the picker highlight |
| Composer    | `Ctrl+n` / `Ctrl+p` | Move the picker highlight |
| Composer    | `Enter` / `Tab` | Insert the highlighted command or file |
| Composer    | `Shift+Tab`     | Open the permission-mode picker |
| Composer    | `PgDn` / `PgUp` | Scroll the transcript ten lines |
| Composer    | `Esc`           | Dismiss the picker or queue recall; otherwise interrupt a running turn (no effect when idle) |
| Transcript  | `j` / `k`, arrows | Scroll a line |
| Transcript  | `PgDn` / `PgUp` | Scroll ten lines |
| Transcript  | `g` / `G`       | Jump to top / bottom |
| Transcript  | `i`             | Focus the composer |
| Transcript  | `Tab`           | Focus a pending approval card, or the composer when there is none |
| Transcript  | `m`             | Open the permission-mode picker |
| Transcript  | `t`             | Flip Fast mode or Ultracode, when the agent offers them |
| Transcript  | `e`             | Show every thought in full, or collapse to one preview line |
| Transcript  | `a`             | Answer a pending question (single-select forms) |
| Transcript  | `s` / `c`       | Skip / cancel a pending question |
| Transcript  | `o`             | Open this session's `/sessions/<id>/acp` link in a browser |
| Transcript  | `p`             | Open the plugin pane; `Esc` or `p` closes it |
| Transcript  | `x`             | Dismiss the oldest session notice |
| Transcript  | `Esc`           | Return focus to the composer |
| Approval    | `a` / `Shift+A` / `d` | Allow once / allow always / deny |
| Approval    | `Esc`           | Stop the in-flight turn |
| Any         | `Ctrl+C`        | Cancel the in-flight prompt |
| Any         | `Ctrl+Q`        | Leave the structured view |
| Any         | `Ctrl+O`        | Same as `o` |
| Any         | `Ctrl+X`        | Clear the prompts counted in the queue strip |
| Any         | `Ctrl+T`        | Stop the newest running subagent; the turn continues |
| Any         | Click the transcript | Focus the transcript |

`o` and `Ctrl+O` resolve that link against `AOE_DASHBOARD_URL` or the Daemon's address. The Daemon serves no page there, so they need a separate browser client.

Approval keys resolve only while the approval card has focus, so typing "always allow" into the composer can never approve a tool.

The **slash-command picker** appears once the composer holds a single-word slash query and the agent has advertised commands; `Enter` or `Tab` inserts `/{command} ` without sending, so you can add arguments. A query matching no command is left alone and sent verbatim. The **file-mention picker** (`@`) lists the session's workspace files, fetched once per session, and inserts the choice as `:file[<path>]`.

### What the TUI renders

Successful tool calls collapse to one line with their target and, for edits, added and removed line counts; running and failed calls stay expanded. The latest plan is pinned as a single progress summary rather than a new checklist per update. Agent messages render as styled markdown using text attributes only (bold, italic, dim), so they track your theme; syntax highlighting is deferred.

## Tool cards

Tool calls render per kind rather than as one generic line: an edit or write shows the path and a compact diff in your theme's diff colors, an execute shows the command and a bounded output preview, a read shows the path and a content preview, a delete shows the target. Diffs cap at 20 changed lines and previews at 12, with a "+N more" footer. A single patch touching several files shows each file in one card. Other kinds fall back to a generic one-liner.

When a tool returns images, audio, or resources the TUI shows a labelled placeholder rather than dropping them.

## Composer

Enter sends and Shift+Enter inserts a newline.

### Attachments

A prompt sent through the Daemon's API can carry attachments when the active agent advertises support, and can be attachment-only. `claude-agent-acp` advertises images and embedded resources; others vary. The server checks the capability and enforces size, count, and MIME limits, so an unsupported attachment comes back as an error rather than reaching the agent.

Attachments persist with the transcript and queue alongside the prompt text, so sending one mid-turn parks the whole message until the session resumes. Audio and embedded resources are stored and sent.

### Queued prompts

Queued prompts can drain between turns while background tasks or sub-agents continue running. A queued `/clear` waits for that background work to finish before resetting the conversation.

The composer keeps messages the session cannot accept yet:

1. **Mid-turn follow-up.** With a steerable agent (Claude Code on a supported `claude-agent-acp`, see [Troubleshooting](troubleshooting.md)) your message goes into the running turn, the same as typing ahead in the CLI, so nothing is queued and `aoe acp prompt` works mid-turn too. Without steering, while the agent compacts, or for a `/clear` or `/compact` command, the text lands in the **Queued (N)** strip and drains when the agent reports `Stopped`, joined into one combined prompt (a clear or compact command fires alone so it keeps its meaning).
2. **Inactive session.** While the WebSocket is reconnecting or the worker is stopped, submissions are still accepted and parked, and drain once both are back.
3. **Idle-dormant session.** The POST itself is the wake path: the server respawns the worker, holds the request until it is ready, then delivers it.

The daemon owns the queue, so any client reads the same entries and they survive a reconnect and leaving the view. Queued attachment bytes become eligible for periodic cleanup 24 hours after queueing; a drain batch is dropped unsent only when it has neither text nor remaining attachments, otherwise it is sent without the cleaned-up ones.

In the TUI, **Ctrl+X** clears the rows counted in the queue strip when you press it. Prompts queued after it stay queued.

With the composer empty and the caret at the start, press `↑` to pull the most recent queued prompt back in; `↑` and `↓` walk the queue and restore your draft once you step past the newest. The composer border title reads **Editing queued message N of M** while you recall, `Esc` abandons the edit, and sending updates that entry in place rather than queueing a duplicate.

### Held and scheduled messages

The Daemon can save a text message for a session and send it later, at a set time or when released, even with no client connected. A due message starts its own turn once the agent is idle. If the Daemon was down, it picks up due messages when it comes back. A stopped session must be started again before it can send. If delivery was interrupted and could not be confirmed, check the transcript before retrying. See [Held and scheduled structured prompts](../api.md#held-and-scheduled-structured-prompts).

## Stopping a turn

Stopping a turn (`Esc` or `Ctrl+C` in the TUI) sends a graceful cancel. Some tools (a monitor or `until` loop, a long blocking command) do not honor a graceful cancel and need a force stop.

Force stop restarts the worker and kills the whole command tree. The agent resumes from its saved transcript on the next prompt, but partial output from the tool in flight is lost, so reach for it only when a turn is genuinely wedged.
