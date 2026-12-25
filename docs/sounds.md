# Sound Effects

AoE can play a sound when a session changes state (start, running, waiting, idle, error), on the machine running aoe, in a browser client, or both. The sounds are built into aoe, so there is nothing to install, and you can swap in your own files for the machine running aoe. Turn them on in the TUI's Settings (Notifications), or in `config.toml`:

```toml
[sound]
enabled = true            # off by default
server_enabled = true     # play status sounds on the machine running aoe
browser_enabled = true    # play status sounds in a browser client
server_volume = 1.0       # 0.1 to 1.5
on_idle = "coins"         # also on_{start,running,waiting,error}; see Custom sounds
browser_volume = 1.0      # 0.1 to 1.5
browser_scope = "all"     # all, other_sessions or hidden_tab
server_idle_enabled = true    # also server_{start,running,waiting,error}_enabled
browser_idle_enabled = true   # also browser_{approval,waiting,error}_enabled
```

A profile's `[sound]` section overrides the global one.

```bash
aoe sounds test           # play the built-in idle sound on this machine
aoe sounds test error     # or start, running, waiting, approval
aoe sounds test coins     # or any custom sound from the sounds folder
```

## Custom sounds

The sounds folder holds your own `.wav` and `.ogg` files: `~/.config/agent-of-empires/sounds/` on Linux and `~/.agent-of-empires/sounds/` on macOS, inside the app directory aoe uses (debug builds use their own). aoe never changes files you put there.

```bash
aoe sounds install        # copy the bundled CC0 pack into the folder, skipping files already there
aoe sounds list           # list the custom sounds and print the folder
```

Set `on_start`, `on_running`, `on_waiting`, `on_idle` or `on_error` in `[sound]` to a file name from the folder, without its extension (a name with `.wav` or `.ogg` also works), and the daemon plays that file for the event instead of the built-in sound. An unset or blank value plays the built-in sound. If the named file is missing or unreadable, the built-in sound plays instead and the daemon logs a warning the first time. The daemon reads the folder on its own machine, so put the files there.

Custom files apply to server playback only. Browser cues name the event, and a browser client plays its own sound for it.

`aoe sounds test <name>` plays an event's built-in sound when `<name>` is an event name, and otherwise the custom file with that name. An event name wins over a custom file with the same name, so `aoe sounds test idle` always plays the built-in idle sound.

## Playback

Status sounds play in two places, each with its own switch under the master `enabled`:

- **Server** (`server_enabled`): the aoe daemon plays them on its own machine, from the `on_*` custom files when set, through `afplay` on macOS and `aplay` or `paplay` on Linux (`apt install alsa-utils pulseaudio-utils`). They play whether you use the TUI, another client, or neither, and use the `[sound]` settings of each session's profile. A TUI connected to a daemon on another machine plays nothing locally; the sounds play on that machine, so use a browser client to hear them where you sit. Audio does not work over SSH.
- **Browser** (`browser_enabled`): the Daemon sends `sound_due` cues for the waiting, idle and error sounds over `GET /api/sessions/status/ws`, and a browser client plays them, plus an approval chime when a pending approval or question lands. Use this when `aoe serve` runs on a remote box. Start and running stay server-only. AoE does not ship a browser client now.

A waiting, idle or error status has to hold for a moment (5s for waiting, 2s for idle and error) before it sounds, on both targets, so a flapping session stays quiet. An idle that follows a stopped or starting status (a resume, a launch reaching its prompt, or a cancelled retry) ended no turn, so it is silent on both targets. Sessions that are archived, snoozed, ignored or trashed stay silent, and so do sessions you have muted for push notifications (`notify_on_*` set to false). Waiting, idle or error sounds that come due together play once per profile.

Each event has an on/off switch per target (under Advanced in settings), all on by default. `browser_scope` tells a browser client which sessions to sound: `other_sessions` stays silent for the session open in that tab, and `hidden_tab` sounds only while the tab is hidden. The browser targets use the settings of the profile `aoe serve` runs under.

If a browser client runs on the same machine as aoe, both targets play each sound; turn off `server_enabled` or `browser_enabled`.

If nothing plays on the server, run `aoe sounds test` there. The daemon logs its first playback failure as a warning in `aoe logs`; `aoe log-level debug` logs every one.

The built-in sounds and the pack `aoe sounds install` writes are from the CC0 [80 CC0 RPG SFX](https://opengameart.org/content/80-cc0-rpg-sfx) pack by SubspaceAudio (public domain; no attribution required).
