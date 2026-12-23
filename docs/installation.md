# Installation

**Prerequisites:** [tmux](https://github.com/tmux/tmux/wiki) 3.4 or newer. Older tmux is best effort: AoE falls back to polling instead of the live terminal stream (see [Live mode](guides/live-mode.md)). Docker (or another container runtime) is optional, for [sandboxing](guides/sandbox.md).

[Node.js](https://nodejs.org/) is needed only for:

- Structured view adapters that run on Node: 22 or newer, and 22.6 or newer for adapters that ship sources (`aoe acp doctor --fix` can download a private copy). Agents with native ACP, such as `opencode acp` and `gemini --acp`, need no adapter.
- Plugins with a Node worker.

The prebuilt Linux binaries need glibc 2.28 or newer; the install script checks this before downloading. Building from source needs Rust 1.95 or newer and a C toolchain for native dependencies; a stock `cc` covers most platforms, and targets without pre-generated AWS-LC bindings also need CMake.

Intel macOS (`x86_64-apple-darwin`) binaries are built but not tested in CI.

## Install script

Linux and macOS, from the fork's GitHub releases:

```bash
curl -fsSL https://raw.githubusercontent.com/metal-gabe/agent-of-empires/vanilla/scripts/install.sh | bash
```

To install a specific release tag, pass `--version`:

```bash
curl -fsSL https://raw.githubusercontent.com/metal-gabe/agent-of-empires/vanilla/scripts/install.sh | bash -s -- --version v1.30.0
```

## Build from Source

```bash
git clone --branch vanilla https://github.com/metal-gabe/agent-of-empires
cd agent-of-empires && cargo build --release
```

The default-enabled `vendored` feature selects OpenSSL and SQLite vendoring.

For system libraries, install `pkg-config` and compatible libgit2, OpenSSL and SQLite development packages. SQLite must provide JSON functions. Then build with vendoring disabled and system libgit2 required:

```bash
LIBGIT2_NO_VENDOR=1 cargo build --release --no-default-features --features default-plugins
```

`--no-default-features` disables all defaults; explicitly selecting `default-plugins` retains that default feature selection independently of `vendored`. `LIBGIT2_NO_VENDOR=1` fails the build if compatible system libgit2 is unavailable, instead of falling back to a source build. Other native dependencies are unaffected, and system libgit2 may still link OpenSSL transitively. The passkey sign-in dependency also links OpenSSL, which then comes from the system.

A source build leaves the binary at `target/release/aoe`. Verify any install with `aoe --version`.

## Cargo

```bash
cargo install --locked --git https://github.com/metal-gabe/agent-of-empires --branch vanilla agent-of-empires
```

This builds the `agent-of-empires` package and installs its `aoe` binary into `~/.cargo/bin`. The source build prerequisites above apply.

## Nix

```bash
nix run github:metal-gabe/agent-of-empires/vanilla
```

The flake's default package provides `aoe`; install it with `nix profile install github:metal-gabe/agent-of-empires/vanilla`.

## Not available yet

These channels are not published for this fork yet:

- **crates.io:** not available yet.
- **mise:** not available yet.
- **Homebrew:** not available yet.

## Updating

```bash
aoe update
```

`aoe update` detects how aoe was installed (the install script, Nix, or Cargo) and dispatches to the right mechanism. For Nix and Cargo it prints the manual command instead, since those need external tooling. A Nix profile install updates with `nix profile upgrade agent-of-empires` (see `nix profile list` for the entry name); if aoe comes from a flake input, run `nix flake update <input>` (your flake's name for aoe) and rebuild your system or home-manager configuration. On an install-script install, `aoe update --version <tag>` installs one exact release, for example to step back after a bad update; a release that migrated your data can make stepping back fail, so back up your app directory first. In the TUI, press `u` while the update bar is visible to run the same flow, or `Ctrl+x` to dismiss the bar.

If you installed shell completions as a static file, regenerate it afterwards so it picks up new commands and flags; see [Shell completions](guides/shell-completions.md) for the always-fresh setup that avoids this.

If an upgrade stops at a schema or Daemon check, see [Upgrades and recovery](upgrading.md).

## Uninstalling

```bash
aoe uninstall
```

It prompts before removing the binary, the app data directory, and the tmux settings.
