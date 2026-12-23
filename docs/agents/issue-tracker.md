# Issue tracker: none

This fork (`metal-gabe/agent-of-empires`) has GitHub Issues turned off, so issues and specs are not tracked on GitHub. Issue numbers such as `#5308` in older docs refer to the upstream project, not to this fork.

## When a skill says "publish to the issue tracker" or "fetch the relevant ticket"

Ask the user where the work is recorded and what to do instead. Do not create issues with `gh`.

## Pull requests as a triage surface

**PRs as a request surface: no.** _(Set to `yes` if this repo treats external PRs as feature requests; `/triage` reads this flag.)_

When set to `yes`, PRs run through the labels in [triage-labels.md](triage-labels.md), using `gh pr view <number> --comments`, `gh pr diff <number>`, `gh pr edit --add-label`/`--remove-label`, `gh pr comment` and `gh pr close`.
