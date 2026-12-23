# Push notifications

The Daemon can send Web Push notifications when an agent wants your attention. It delivers them to browser subscriptions that a browser client registers through the Daemon's API; AoE does not ship a browser client now, so nothing subscribes unless you run one.

## What triggers one

Three status events, each independently toggleable in Settings and overridable per session: **Waiting** (the session holds that status for five seconds), **Idle** (a long job settles), and **Error**. An Idle that follows Stopped or Starting (a resume, a launch reaching its prompt, or a cancelled retry) ended no turn and sends nothing. A 60-second per-session cooldown prevents re-buzzing when a session flickers.

Two more, **approval** and **question** ([AskUserQuestion](structured-view/controls.md#questions-askuserquestion)), wait `web.notify_wait_for_response_secs` seconds for you to answer in AoE before they fire (10 by default, `0` notifies immediately), then bypass the suppression rules below. Answering within the window sends no push. A session that stops, is trashed or is deleted during the window sends nothing either, since the request no longer has a device that can settle it.

Status notifications are suppressed while you are using aoe. Keyboard, paste, or mouse input in a TUI suppresses pushes for 30 seconds across every device. An unattended TUI does not silence your phone, and background polling does not count as foregrounded. A browser client can also report a foreground device: session notifications then go to that device when it has a matching subscription, and to every subscriber otherwise. Approval and question alerts notify every subscriber.

### Plugins

A plugin with the `notifications` capability can send notifications too, for example when it has a question for you. The title starts with the plugin's name, and a newer one about the same thing replaces it. They follow the same rule as status notifications while you are using aoe, unless the plugin sends a message without a toast: that one comes as a system notification even then. A plugin is limited to 10 in 10 minutes.

To silence one plugin, add its id to `web.notify_muted_plugins` (TUI Settings, Notifications, or the config file). This applies at once, and the plugin's toasts in aoe still show. Nothing is sent in read-only mode.

## A stable HTTPS origin first

Push requires HTTPS, and a subscription is bound to the origin it was made from. Plain `aoe serve --remote` falls back to a Cloudflare quick tunnel whose URL rotates on every restart, so use a Tailscale Funnel or a named Cloudflare tunnel instead. See [Remote access](guides/daemon.md#remote-access) for the setup; aoe prints a notice whenever it falls back to a quick tunnel.

## How it works

Standard Web Push over VAPID: the server holds a long-lived keypair, each browser registers a subscription with its push service through `/api/push/subscribe`, and payloads are encrypted end to end, so the relay cannot read session titles or URLs. Subscriptions are bound to your bearer token and dropped when it rotates past its grace period; with `--remote` the token rotates every four hours. Payloads carry the origin recorded at subscribe time, so after changing `--host`, `--port`, or your remote URL, subscribe again.

Operators can disable push server-wide with `web.notifications_enabled = false` (TUI Settings, Notifications, or the config file). `/api/push/*` then returns 404 and nothing is delivered. Existing subscriptions persist, and re-enabling resumes delivery after a server restart. If `push.vapid.json` is deleted, existing subscriptions are bound to the old key and must be made again.
