# Diff View

The diff view reviews what a session changed: the files it touched and a syntax-highlighted diff for each. It opens with `D` from the session list.

## What is compared

The diff runs against the base branch, resolved per repo: that repo's [base override](#base-override), then the branch its worktree was forked from, then `diff.default_branch`, then auto-detection. Auto-detection considers every configured remote, so a fork plus `upstream` layout compares against the branch point rather than a stale fork main. When the base resolves to a local branch strictly behind its `origin/` counterpart, the diff compares against the remote tip, so upstream commits you have not pulled are not shown as session changes.

Each entry carries a status letter: `A` added, `M` modified, `D` deleted, `R` renamed, `C` copied, `?` untracked, `U` unmerged. Binary files and files too large to render inline show a header and stats with no hunk body.

## In the TUI

| Key | Action |
|-----|--------|
| `j` / `k` or arrows | Move between files |
| `PgUp` / `PgDn`, wheel | Scroll the diff |
| `g` / `G` | Jump to top / bottom |
| `s` | Toggle split and unified layout |
| `b` | Change the base branch |
| `e` or `Enter` | Open the file in `$EDITOR` (vim or nano otherwise) |
| `y` | Copy the file's repo-relative path |
| `r` | Refresh |
| `?` / `Esc` | Help / close |

The diff refreshes automatically after you save and exit the editor.

Base changes save through the Daemon for the original session and profile. The TUI shows pending or rejected saves instead of writing local session storage. A stale selection, unavailable runtime, or read-only policy refuses the save. Reconnect and select the base again to retry; changes are not replayed automatically.

## Raw file routes

The Daemon serves a changed file's raw bytes at `GET /api/sessions/<id>/diff/file/raw?path=<repo-relative-path>`, and any file in the session's working directory at `GET /api/sessions/<id>/file/raw`. Files an agent cites outside the session's repo open only when that agent read or wrote them during this session. Both responses:

- are capped at **50 MiB**; a larger file is answered `413 Payload Too Large`
  rather than being read into memory. The cap is enforced on the read itself,
  so a file that grows mid-request cannot slip past it;
- are confined, but not identically. The diff route is confined to the
  selected repo's worktree with no provenance fallback: an absolute path or a
  `..` segment is a `400`, and a file deleted from the worktree is a `404`. The
  `file/raw` route is confined like the file viewer, so the session root, any
  workspace member and any file the agent read or wrote during this session
  open, and a path outside them is a `403`; an absolute path or a touched path
  outside the repo opens there while the diff route refuses it;
- always carry `X-Content-Type-Options: nosniff`;
- are sent as `Content-Disposition: attachment` for every type a browser would
  not render in a tab, and additionally for every *scriptable* type (HTML, SVG,
  XML, and the JavaScript/ECMAScript family), which is also re-typed as
  `application/octet-stream`, so a scriptable artifact never renders as a
  document on the Daemon's origin.

Session artifacts written by an agent into the session's artifact directory
(`GET /api/sessions/<id>/artifacts/<path>`) are served under the same rules:
the same 50 MiB cap, the same `nosniff`, the same attachment-forcing, and
confinement to that session's artifact directory.

### Split view

Split layout shows old on the left and new on the right, with an aligned placeholder opposite a pure addition or deletion. The TUI stores the choice in `[diff].split_view` and falls back to unified on a narrow pane.

## Base override

Override the branch a repo diffs against when the eventual PR target differs from the project default (stacked PRs, a hotfix off `release/*`, a renamed branch). The override is sticky across restarts and changes only the comparison, never the worktree.

- **TUI**: press `b` in the diff view.
- **CLI**: `aoe session set-base <session> <branch>`, or `--clear` to drop it. In a multi-repo workspace pass `--repo <name>`; without it the command lists the repos and exits.
- **API**: `PATCH /api/sessions/{id}/diff-base`; see the [API reference](../api.md#patch-apisessionsiddiff-base).

## Configuration

```toml
[diff]
default_branch = "main"   # auto-detected when unset
context_lines = 3
split_view = false
```

To see the same changes while editing, use your editor's gutter integration: [vim-gitgutter](https://github.com/airblade/vim-gitgutter) or [vim-signify](https://github.com/mhinz/vim-signify), [git-gutter](https://github.com/emacsorphanage/git-gutter) for Emacs, [GitGutter](https://packagecontrol.io/packages/GitGutter) for Sublime Text. VS Code has it built in.
