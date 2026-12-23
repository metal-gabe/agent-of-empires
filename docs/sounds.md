# Sound Effects

AoE can play a sound when a session changes state (start, running, waiting, idle, error), on the machine running aoe, in a browser client, or both. The sounds are built into aoe, so there is nothing to install. Turn them on in the TUI's Settings (Notifications), or in `config.toml`:

```toml
[sound]
enabled = true            # off by default
server_enabled = true     # play status sounds on the machine running aoe
browser_enabled = true    # play status sounds in a browser client
server_volume = 1.0       # 0.1 to 1.5
browser_volume = 1.0      # 0.1 to 1.5
browser_scope = "all"     # all, other_sessions or hidden_tab
server_idle_enabled = true    # also server_{start,running,waiting,error}_enabled
browser_idle_enabled = true   # also browser_{approval,waiting,error}_enabled
```

A profile's `[sound]` section overrides the global one.

```bash
aoe sounds test           # play the idle sound on this machine
aoe sounds test error     # or start, running, waiting, approval
```

## Playback

Status sounds play in two places, each with its own switch under the master `enabled`:

- **Server** (`server_enabled`): the aoe daemon plays them on its own machine, through `afplay` on macOS and `aplay` or `paplay` on Linux (`apt install alsa-utils pulseaudio-utils`). They play whether you use the TUI, another client, or neither, and use the `[sound]` settings of each session's profile. A TUI connected to a daemon on another machine plays nothing locally; the sounds play on that machine, so use a browser client to hear them where you sit. Audio does not work over SSH.
- **Browser** (`browser_enabled`): the Daemon sends `sound_due` cues for the waiting, idle and error sounds over `GET /api/sessions/status/ws`, and a browser client plays them, plus an approval chime when a pending approval or question lands. Use this when `aoe serve` runs on a remote box. Start and running stay server-only. AoE does not ship a browser client now.

A waiting, idle or error status has to hold for a moment (5s for waiting, 2s for idle and error) before it sounds, on both targets, so a flapping session stays quiet. An idle that follows a stopped or starting status (a resume, a launch reaching its prompt, or a cancelled retry) ended no turn, so it is silent on both targets. Sessions that are archived, snoozed, ignored or trashed stay silent, and so do sessions you have muted for push notifications (`notify_on_*` set to false). Waiting, idle or error sounds that come due together play once per profile.

Each event has an on/off switch per target (under Advanced in settings), all on by default. `browser_scope` tells a browser client which sessions to sound: `other_sessions` stays silent for the session open in that tab, and `hidden_tab` sounds only while the tab is hidden. The browser targets use the settings of the profile `aoe serve` runs under.

If a browser client runs on the same machine as aoe, both targets play each sound; turn off `server_enabled` or `browser_enabled`.

If nothing plays on the server, run `aoe sounds test` there. The daemon logs its first playback failure as a warning in `aoe logs`; `aoe log-level debug` logs every one.

The sounds are from the CC0 [80 CC0 RPG SFX](https://opengameart.org/content/80-cc0-rpg-sfx) pack by SubspaceAudio (public domain; no attribution required).
