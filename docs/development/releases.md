# Releases

Maintainer reference for how `agent-of-empires` ships: stable releases from `v*` tags, plus an optional daily nightly channel. Both publish GitHub releases on `metal-gabe/agent-of-empires`, which `aoe update` and `scripts/install.sh` read.

## Stable releases

Before tagging, set the tag's version in `Cargo.toml` and merge that to `main`; `release.yml` fails when the root `Cargo.toml` version differs from the tag. The binary reports `aoe-core`'s version, so keep the workspace crates' versions equal to the root's and `Cargo.lock` current.

Pushing a `vX.Y.Z` tag starts `release.yml`. It waits for approval when the `release` environment has required reviewers, runs `Deny advisories` (`cargo deny check advisories` on the tagged tree), and builds the platform binaries through `build-binaries.yml`, which smoke-runs each packaged binary (`.github/scripts/smoke-release-binary.sh`: version, completion, a loopback daemon answering `/api/sessions`, `list --json`) before uploading it. The GitHub release is created as a draft whose body is the version's `## [X.Y.Z]` section of `CHANGELOG.md`, or "No user-facing changes." when there is none. The `promote` job checks that exactly the four tarballs and their checksums are attached, verifies the checksums, and only then publishes it, once `Deny advisories` has not failed.

No sandbox image is published; users supply their own (see [Sandbox image](../guides/sandbox.md#sandbox-image)).

## Featured plugin pins

`cargo run -p aoe-featured-pins` pins every release above each plugin's newest pinned version in `plugins/featured.toml`: it lists the plugin repository's published stable GitHub Releases, clones each missing tag, and hashes the tree with the same `tree_hash` an install verifies against. It needs an authenticated `gh`. No workflow runs it; use `-- --only <plugin id>` for one plugin.

The hash records which tree an install must match; it is not itself the review. Read each pinned tree, diffed against that plugin's previously pinned release, before merging. The header of `plugins/featured.toml` states the same contract.

## Rebuilding an existing tag

Dispatch the release workflow with the existing tag, subject to the same release-environment approval:

```bash
gh workflow run release.yml -f tag=v1.18.0
```

Dispatch skips `Deny advisories`: an old tag's `deny.toml` predates today's ignores and would fail it. For the same reason, dispatching the tag is how to release a new tag held by an advisory published after tagging; fix or ignore the advisory on `main` afterwards.

A tag that predates the smoke script skips the smoke test with a notice. The build checks out the requested tag and reads `[toolchain].channel` from its `rust-toolchain.toml`. Numeric pins are preserved. Historical tags using `stable` install the current stable compiler through the external setup action, without requiring helper files in the old tree. Such rebuilds do not reproduce the original compiler version.

Rebuilding an already published tag re-drafts that release (a step before `Create Release` runs `gh release edit --draft`) until `promote` succeeds. The rebuild keeps the tag's latest status: it stays `/releases/latest` only if it was already, and an older tag never takes it over.

## Bad release

A release is published only after its binaries start and its checksums match, but a bad one can still ship. To pull it back:

1. Hide it: `gh release edit vX.Y.Z --draft` returns it to a draft, or `--prerelease` keeps it visible but off the stable channel.
2. Fix on `main`, bump `Cargo.toml`, and tag the fix the usual way. Do not move or reuse the bad tag.
3. Tell users which version to avoid and why, in the fixed release's notes and wherever the bad one was announced.

A failed `promote` job leaves the release as a draft on purpose. Rerun the release workflow for the tag (`gh workflow run release.yml -f tag=vX.Y.Z`), or delete the draft and rerun. Never undraft it by hand: that skips the asset and checksum checks.

## Nightly channel

`.github/workflows/nightly.yml` runs daily, and on `workflow_dispatch`. It skips when `main` has not moved since the last nightly. Otherwise it runs the release-profile tests (`release-profile-tests`, covering code that differs when `debug_assertions` is off), builds `main` through `build-binaries.yml` with the version stamped as `X.Y.(Z+1)-nightly.YYYYMMDD`, where `X.Y.Z` is the version in `Cargo.toml`, publishes a GitHub prerelease tagged `nightly-YYYYMMDD`, and deletes all but the newest `NIGHTLY_KEEP` nightlies with their tags. It does not need `release` environment approval. If a run for that commit is missing or cancelled, no ref names it once `main` moves, so re-dispatching cannot help: the next nightly, on the new tip, is the recovery.

The `arm64-tests` and `tmux-versions` jobs in the same file only run tests: linux arm64 lib, bins and seccomp staging tests, and the tmux module plus a live-input e2e subset on tmux 3.3a, 3.4 and 3.8. They ignore `NIGHTLY_ENABLED` and the skip check, publish nothing, and 3.3a (below the supported floor) is report-only.

A nightly's release body carries grouped changelog bullets, which is what the in-app What's New dialog shows when a nightly update is applied. `.github/scripts/nightly-notes.py` renders them from the `[changelog]` rules in `release-plz.toml` (which commits are listed and in which group) between the previous `nightly-*` tag and the built commit, or the last stable tag for the first nightly. Its bullet shape copies that section's `body` template, so a template change is a change to both. Author handles are omitted, since they would need one API call per commit.

The tag stays outside `v*` so `release.yml` ignores it, and the version sorts above the stable release it builds on. The update check follows the running binary's channel: stable builds only see stable releases and nightly builds only see nightlies. A nightly release's version is read from its name, `Agent of Empires vX.Y.Z-nightly.YYYYMMDD`, because its tag only carries the date.

Once a migration is merged to `main`, its number and behavior are frozen: nightly users have already run it.

### Enabling nightlies

The publish jobs do nothing until the `NIGHTLY_ENABLED` repository variable is `true`. If a tag ruleset blocks tag deletion, exclude `refs/tags/nightly-*` from it first, or the prune step fails. Then:

```bash
gh variable set NIGHTLY_ENABLED --body true -R metal-gabe/agent-of-empires
```

The first nightly appears after the next scheduled run, or `gh workflow run nightly.yml -R metal-gabe/agent-of-empires`. Once it is published, delete the "not published yet" note under Nightly Channel in `docs/installation.md`.

## Skill hubs

`aoe` ships a coding-agent management skill to two hubs from `contrib/`, and `cargo xtask check-skill` (run in CI) validates that both reference real CLI commands and follow each hub's frontmatter rules. Both are published by hand, so the in-repo copy is the source of truth and the hub copy drifts until you re-publish.

- **ClawHub** (`contrib/openclaw-skill/`): `clawhub publish contrib/openclaw-skill --slug aoe --name "Agent of Empires" --version X.Y.Z`. Its frontmatter must carry no top-level `version:`; ClawHub's `_meta.json` and the `--version` flag are the source of truth.
- **Hermes** (`contrib/hermes-skill/`) is PR-based. Its frontmatter must carry a `version:`. Bump it, then run `hermes skills publish contrib/hermes-skill --to github --repo NousResearch/hermes-agent` (needs the `hermes` CLI and a GitHub token with fork permissions). Cadence is on change, not every release.
