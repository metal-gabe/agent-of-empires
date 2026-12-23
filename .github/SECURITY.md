# Security policy

## Reporting a vulnerability

Report it privately through GitHub's private vulnerability reporting on [metal-gabe/agent-of-empires](https://github.com/metal-gabe/agent-of-empires/security/advisories/new): open the repository's Security tab and choose "Report a vulnerability". Do not open a public issue or pull request about a suspected vulnerability.

Include the aoe version and OS, the affected surface (TUI, CLI, Daemon API, sandbox or plugin), steps to reproduce, and the impact you expect.

## Supported versions

Only the latest release built from the default branch gets security fixes. Upgrade instead of waiting for a backport.

## Scope

In scope: aoe failing to enforce a boundary it promises, for example

- Daemon authentication, tokens and remote access (`aoe serve`; see the [Daemon guide](../docs/guides/daemon.md));
- [sandbox](../docs/guides/sandbox.md) container isolation;
- secrets reaching other processes, logs or disk;
- [plugin](../docs/development/internals/plugin-system.md) capability checks;
- stored session data.

Out of scope:

- an agent doing what it was asked, with the permissions you gave it;
- vulnerabilities in the agents themselves, such as Claude Code or Codex, which belong with their maintainers;
- access that a documented opt-in grants, such as `inherit_host_environment`.
