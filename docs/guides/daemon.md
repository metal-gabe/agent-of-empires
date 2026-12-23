# Daemon and remote access

The Daemon (`aoe serve`) owns your sessions' runtime state and serves the REST and WebSocket API that the TUI, the CLI, plugins and the [MCP server](mcp-control.md) use. Terminal sessions run in tmux and structured sessions use persistent workers, so a Client that disconnects or crashes does not stop the work.

Every flag is listed in the [`aoe serve` reference](../cli/reference.md#aoe-serve); endpoints are in the [HTTP API reference](../api.md). This guide covers how the pieces fit together.

## Starting and stopping

`aoe` starts or reuses the local Daemon on its own, so you only run `aoe serve` to change how it is reachable or to manage it directly.

```bash
aoe serve                 # Start in the background, HTTP on 127.0.0.1 only
aoe serve --foreground    # Stay attached to this terminal
aoe serve --status        # PID, mode, URLs and log path; non-zero if none runs
aoe serve --restart       # Restart with the recorded launch policy
aoe serve --stop          # Stop the background or foreground Daemon
aoe serve --core-only     # Private local API only, no TCP listener
```

`aoe daemon start|stop|status|restart` are the same controls under another name. `--daemon` is deprecated: the Daemon already starts in the background. `--no-open` is accepted for compatibility and does nothing.

`--core-only` serves only the owner-verified Unix socket that the TUI and CLI use. An explicit `aoe serve` without it replaces a managed core-only Daemon with one that also listens on TCP, leaving terminal sessions running, and keeps the previous launch so `aoe serve --rollback` can restore it. `--restart` replays the recorded launch, including its exposure flags; it does not re-read the `[serve]` settings. A failed replacement has no automatic fallback: use `--rollback`. Restart and rollback refuse before stopping the running Daemon if a credential it needs, such as its passphrase, cannot be recovered.

In the TUI, `R` opens Connections, which shows the Daemon's state and lets you start, restart or stop its HTTP access. If the Daemon is outdated after an upgrade, `r` there restarts it in place; see [Upgrades and recovery](../upgrading.md).

## Binding and ports

The Daemon listens on `127.0.0.1:8080` by default (debug builds use 8081). Change the port with `--port`, the `AOE_SERVE_PORT` environment variable, or `[serve] port` (see [Serve settings](configuration.md#serve)). `--host 0.0.0.0` binds every interface for LAN or VPN access, subject to the [plaintext gate](#plaintext-refusal).

`aoe url` prints the live URL of a running Daemon, `aoe url --all` every labeled URL, and `aoe url --token-only` just its token, for scripts.

## Authentication

The TUI and local CLI use the Unix socket, which trusts processes of the same OS user and needs no token or passphrase. Everything below applies to TCP callers. TCP loopback is not treated as the owner: a sandbox container or another local user can reach `127.0.0.1`.

- **Token** (`--auth=token`, the default): a random 256-bit token generated at startup and stored in `serve.token` in the app directory. Send it as `Authorization: Bearer <token>`; the other transports are in [Authentication](../api.md#authentication). In `--remote` mode the token rotates every four hours with a five-minute grace period; a `--tailnet` token is reused across restarts.
- **Passphrase** (`--passphrase`, `--passphrase-stdin` or `AOE_SERVE_PASSPHRASE`): adds a login wall on top of the token, or replaces it with `--auth=passphrase`. Prefer `--passphrase-stdin`, since a flag value shows in shell history and process listings. `POST /api/login` exchanges the passphrase for a login session bound to a per-device secret the client presents on each request, so a leaked cookie alone is not enough.
- **No auth** (`--auth=none` or `--no-auth`): only with `--behind-proxy` or `--tailnet`, where something in front of the Daemon authenticates.

`--auth=passphrase` on a non-loopback bind also needs `--behind-proxy` or `--tailnet`. Public `--remote` tunnels require token auth plus a passphrase of at least 8 characters.

Login sessions and passkeys are managed through the API:

- `GET /api/login/status`, `POST /api/logout`, `GET /api/devices` (signed-in devices), `DELETE /api/login/sessions/{id}` (revoke one) and `POST /api/login/logout-all`.
- Passkeys need a passphrase to be configured, HTTPS or `localhost`, and an allowlisted origin; a passkey works only on the origin it was enrolled on. Enrol with `POST /api/passkeys/register/start` and `/finish`, sign in with `POST /api/login/passkey/start` and `/finish`, and list or delete with `GET /api/passkeys` and `DELETE /api/passkeys/{id}`.
- Sensitive writes need step-up: `POST /api/login/elevate` confirms the passphrase for 15 minutes. Passkey sign-in does not satisfy step-up. Revoking devices and adding or removing passkeys are gated this way, as are settings that could plant code in the next session, such as the `sandbox` and `worktree` sections.

Login sessions are kept in an owner-only file in the app directory, so signed-in devices survive a restart. Set `auth.persist_sessions = false` to require a new login after every restart. Changing the passphrase drops every login session and passkey.

`aoe acp attach` and other CLI commands can reach a Daemon on another machine with `AOE_DAEMON_URL` plus `AOE_DAEMON_TOKEN` or `AOE_DAEMON_PASSPHRASE`; see [Cross-machine attach](../structured-view.md#cross-machine-attach).

## Remote access

### Tunnel (`--remote`)

`aoe serve --remote` exposes the Daemon over a public HTTPS tunnel, choosing in this order:

1. **Named Cloudflare tunnel** with `--tunnel-name` and `--tunnel-url`, for a stable hostname on your domain:

   ```bash
   cloudflared tunnel create my-tunnel
   # Add a CNAME: aoe.example.com -> <tunnel-id>.cfargotunnel.com
   aoe serve --remote --tunnel-name my-tunnel --tunnel-url aoe.example.com
   ```

2. **Tailscale Funnel**, when `tailscale` is installed and logged in, for a stable `https://<machine>.<tailnet>.ts.net` URL. Enable [Funnel](https://login.tailscale.com/f/funnel) and grant the node the `funnel` nodeAttr in your tailnet ACL. `--funnel-port 8443` or `10000` (or `[serve] funnel_port`) uses another public port, so a second Daemon on the machine can have its own. AoE refuses to replace Funnel or tailnet-only Serve config it did not create, and removes only its own route. A running Daemon re-checks the route every minute and withdraws the URL while another server holds it. `--no-tailscale` skips this step.
3. **Cloudflare quick tunnel**, the fallback, which needs [`cloudflared`](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/) but no account. Its URL changes on every restart.

### Tailnet only (`--tailnet`)

`aoe serve --tailnet` publishes `https://<machine>.<tailnet>.ts.net` with `tailscale serve`, not Funnel, so only devices in your tailnet reach it. The Daemon binds loopback, treats the connection as TLS-terminated and allows the `.ts.net` host automatically. HTTPS certificates must be enabled for the tailnet. AoE refuses to start when port 443 already has Serve or Funnel config, and removes its route on stop. If a crash leaves the route behind, clear it with `tailscale serve --https=443 off`.

### Behind a reverse proxy (`--behind-proxy`)

When Traefik, nginx, Caddy or similar terminates TLS and forwards to a loopback `aoe serve`, use `--behind-proxy`. Cookies then carry `Secure`, and the rate limiter keys by the client IP from `X-Forwarded-For`, trusted only when the socket peer is loopback. It spawns no tunnel and requires at least one `--allowed-host`:

```bash
printf '%s\n' "$AOE_PASSPHRASE" | aoe serve \
  --host 127.0.0.1 --port 42041 \
  --auth=passphrase --passphrase-stdin \
  --behind-proxy \
  --allowed-host aoe.example.com
```

The proxy must set `X-Forwarded-For` and `X-Forwarded-Proto: https`.

### Allowed hosts and origins

To block DNS rebinding, the Daemon checks `Host` and any browser `Origin` before authentication and answers `403` to ones it does not recognize. It trusts loopback names, its concrete bind address, routable IP literals and its own tunnel hostnames. Add a hostname with `--allowed-host` (for a reverse proxy, a custom tunnel, or a name such as a MagicDNS host on a `0.0.0.0` bind), and a full `--allowed-origin https://host:port` only for a nonstandard port. Both flags are repeatable and replayed by `--restart`.

### Plaintext refusal

Plain HTTP from a non-loopback peer gets `426` before authentication, so tokens and passphrases never cross a network in the clear. A tunnel or TLS proxy in front of a loopback bind is unaffected. Binding directly to a LAN or VPN address needs `--dangerously-allow-plaintext-remote`, which applies to that bind only and is logged at every start. Use it only when the network itself is encrypted, such as WireGuard or a tailnet.

## Running as a service

Under a service manager, run `aoe serve --foreground` with no exposure flags. `aoe serve` already stays in the foreground when `NOTIFY_SOCKET` is set, when it runs as PID 1, or under a launchd job; any other supervisor or container entrypoint, including an init such as `tini`, must pass `--foreground`. Substitute the absolute path from `command -v aoe`, and make sure the service's `PATH` includes `tmux` and your agents.

systemd, in `~/.config/systemd/user/aoe.service`, enabled with `systemctl --user enable --now aoe.service`:

```ini
[Unit]
Description=Agent of Empires daemon

[Service]
Type=notify
ExecStart=/path/to/aoe serve --foreground
Restart=on-failure
KillMode=process

[Install]
WantedBy=default.target
```

`Type=notify` works because the Daemon sends `READY=1` once its listeners and workers are up. `KillMode=process` keeps a tmux server the Daemon started alive across `systemctl --user stop` and `restart`; alternatively drop it and use a dedicated `tmux.socket_name` (see [systemd](configuration.md#systemd)). Wrappers such as `cargo run` need `NotifyAccess=all`.

launchd, in `~/Library/LaunchAgents/com.agentofempires.daemon.plist`, loaded with `launchctl bootstrap gui/$(id -u) "$HOME/Library/LaunchAgents/com.agentofempires.daemon.plist"`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.agentofempires.daemon</string>
  <key>ProgramArguments</key><array><string>/path/to/aoe</string><string>serve</string><string>--foreground</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>
</dict>
</plist>
```

Control a manager-owned Daemon with `systemctl --user` or `launchctl`, not `aoe daemon`: a stop through aoe leaves the unit inactive, and `aoe daemon start` would run a second, unmanaged Daemon. Give a debug build its own unit name or label.

## Security model

**TCP access is terminal access.** Anyone who authenticates can send keystrokes to your sessions, which run as your user. `--read-only` serves reads only and refuses every write with `403 read_only`.

- The Unix socket trusts the same OS user; TCP callers always authenticate, loopback included, unless a proxy or tailnet does it for them.
- Five rejected credentials of one kind from an IP lock that IP out for 15 minutes.
- Settings that map names to host commands, such as agent commands and status-hook commands, are local-only: the API refuses to change them, so edit them in the TUI or the config file.
- At startup the Daemon removes `AOE_SERVE_PASSPHRASE`, `AOE_DAEMON_TOKEN` and `AOE_DAEMON_PASSPHRASE` from its own environment and from a running tmux server's, so new sessions do not inherit them. Agents running as your user can still read `serve.token` and `serve.passphrase` in the app directory.
- Responses carry `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff` and `Referrer-Policy: no-referrer`.

Safe patterns: the default loopback bind; `--remote` with a passphrase; `--tailnet`; a TLS reverse proxy with `--behind-proxy` and a passphrase. Refused: `--auth=none` without a proxy or tailnet, reduced auth on `--remote`, and plain HTTP to a LAN bind without the explicit opt-out.
