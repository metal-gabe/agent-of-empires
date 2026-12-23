# Agent of Empires design system

This is the visual source of truth for the TUI and the brand. Color is shared
with browser clients and plugin pages through theme TOML.

## Direction

AoE is a dense developer tool with an industrial, warm identity. It should feel
terminal-native and deliberately crafted, with amber or copper accents and
restrained decoration.

Avoid generic developer-tool styling: purple gradients, centered page layouts,
uniform icon-card grids, decorative motion, and excessive rounding.

## Brand

The brand palette is amber or copper against warm navy, with muted teal as a
secondary accent:

| Role | Main | Supporting |
| --- | --- | --- |
| Brand | `#d97706` | `#fbbf24`, `#b45309`, `#92400e` |
| Accent | `#0d9488` | `#14b8a6`, `#0f766e` |
| Dark surfaces | `#0f172a` | `#020617`, `#1e293b`, `#334155` |
| Light surfaces | `#f8fafc` | `#ffffff`, `#e2e8f0` |
| Success | `#22c55e` | |
| Warning | `#f59e0b` | |
| Error | `#ef4444` | |

The logo is a pair of stacked amber terminal windows. Keep its colors fixed to
the brand even when product surfaces use a different theme.

## Theme system

Themes are flat TOML palettes. Builtins live in `themes/builtin/`; user themes
live in the app directory under `themes/`. The schema and loader are in
`src/theme/themes.rs`. Optional metadata selects dark or light appearance
and a Shiki syntax theme.

The TUI reads `Theme` directly. The Daemon maps it to `ResolvedTheme`
(`/api/themes/{name}`), whose CSS variables give browser clients and plugin
pages surfaces, semantic status colors, syntax highlighting, and terminal ANSI
colors. Derived ramps follow background luminance and invert for light themes.
Primary and secondary text meet WCAG AAA (7:1) against every surface and dim
text meets AA (4.5:1); the projection in `src/theme/resolved.rs` lifts each
role until it does.

Adding a builtin theme requires its TOML file and one `BUILTIN_THEMES` entry.
Keep optional fields backwards-compatible for user themes. ANSI colors are
derived from semantic fields rather than declared separately.

## TUI

- Preserve list density and the status glyph system.
- Keep runtime status separate from shortcuts; Tips yield to critical hints and compact to their icon when space is tight.
- Show the model in use in the structured view status line beside usage and toggles, read from the session's `Model` config option so it follows a model switch instead of a fixed label.
- Use rounded block borders.
- Keep one character of horizontal padding in the list and preview panels.
- Adjacent list and preview panels share one separator, never a double border.
- Passive split panes only observe: use a reliable captured cursor to choose the viewport without resizing shared panes or discarding captured history.
- Dialogs remain boxed and manage their own internal spacing.
- Prefer geometric text symbols over emoji where column width must be stable.

If a visual change requires an exception, update this document with the new
rule as part of the change.
