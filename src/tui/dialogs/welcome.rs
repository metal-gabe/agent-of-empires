//! First-run screen. The answer goes to the Daemon's setup record. Consents are asked where
//! they apply, not here. Shown until it is seen or first run is finished or deferred.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::prelude::*;
use ratatui::widgets::*;

use super::DialogResult;
use crate::tui::components::hover::paint_hover_bg;
use crate::tui::styles::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Skip,
    Start,
}

/// Rows inside the border: intro, gap, where sessions run, gap, footer.
const BODY_ROWS: u16 = 5;

fn hover(frame: &mut Frame, area: Rect, on: bool, theme: &Theme) {
    if on {
        paint_hover_bg(frame, area, theme.selection);
    }
}

#[derive(Default)]
pub struct WelcomeDialog {
    targets: Vec<(Target, Rect)>,
    hovered: Option<Target>,
}

impl WelcomeDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> DialogResult<()> {
        match key.code {
            KeyCode::Esc => DialogResult::Cancel,
            KeyCode::Enter => DialogResult::Submit(()),
            _ => DialogResult::Continue,
        }
    }

    pub fn handle_hover(&mut self, col: u16, row: u16) -> bool {
        let hovered = super::hit(&self.targets, col, row);
        let changed = hovered != self.hovered;
        self.hovered = hovered;
        changed
    }

    /// `Some` when the click hit a control; `None` lets the caller swallow it.
    pub fn handle_click(&mut self, col: u16, row: u16) -> Option<DialogResult<()>> {
        let result = match super::hit(&self.targets, col, row)? {
            Target::Skip => DialogResult::Cancel,
            Target::Start => DialogResult::Submit(()),
        };
        Some(result)
    }

    pub fn wants_text_selection(&self) -> bool {
        false
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect, theme: &Theme) {
        let dialog_area = super::centered_rect(area, 74, BODY_ROWS + 4);
        frame.render_widget(Clear, dialog_area);
        let block =
            super::toned_dialog_block(" Welcome to Agent of Empires ", theme.accent, theme.accent);
        let inner = block.inner(dialog_area).inner(Margin::new(2, 1));
        frame.render_widget(block, dialog_area);
        self.targets.clear();
        if inner.height == 0 {
            return;
        }

        let text = Style::default().fg(theme.text);
        let dim = Style::default().fg(theme.dimmed);
        let accent = Style::default().fg(theme.accent).bold();
        // A short terminal keeps the footer on the last row and drops the rows it would cover.
        let footer_row = inner.height.min(BODY_ROWS) - 1;
        let row = |offset: u16| {
            (offset < footer_row).then_some(Rect {
                x: inner.x,
                y: inner.y + offset,
                width: inner.width,
                height: 1,
            })
        };
        let draw = |frame: &mut Frame, offset: u16, widget: Paragraph| {
            if let Some(rect) = row(offset) {
                frame.render_widget(widget, rect);
            }
        };

        draw(
            frame,
            0,
            Paragraph::new(Line::from(vec![
                Span::styled("Building blocks for your own software factory", text.bold()),
                Span::styled(", on this machine.", text),
            ])),
        );
        draw(
            frame,
            2,
            Paragraph::new(Line::from(vec![
                Span::styled(format!("{:<22}", "Here in the terminal"), accent),
                Span::styled("the agent's screen beside your session list", dim),
            ])),
        );

        let footer = Rect {
            y: inner.y + footer_row,
            height: 1,
            ..inner
        };
        let skip = "[Esc Skip]";
        let start = "[Enter Start →]";
        let skip_rect = Rect {
            width: (skip.chars().count() as u16).min(footer.width),
            ..footer
        };
        // Right-aligned, but never over Skip: a narrow footer clips Start instead, so each
        // click target is the label drawn there.
        let start_x = (footer.x + footer.width.saturating_sub(start.chars().count() as u16))
            .max(skip_rect.right() + 1)
            .min(footer.right());
        let start_rect = Rect {
            x: start_x,
            width: footer.right() - start_x,
            ..footer
        };
        frame.render_widget(Paragraph::new(skip).style(dim), skip_rect);
        frame.render_widget(Paragraph::new(start).style(accent), start_rect);
        hover(frame, skip_rect, self.hovered == Some(Target::Skip), theme);
        hover(
            frame,
            start_rect,
            self.hovered == Some(Target::Start),
            theme,
        );
        self.targets.push((Target::Skip, skip_rect));
        self.targets.push((Target::Start, start_rect));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::dialogs::test_keys::key;

    fn press(dialog: &mut WelcomeDialog, keys: &[KeyEvent]) -> DialogResult<()> {
        let mut last = DialogResult::Continue;
        for k in keys {
            last = dialog.handle_key(*k);
        }
        last
    }

    #[test]
    fn keys_pick_the_surface() {
        use KeyCode::*;
        for keys in [vec![key(Enter)], vec![key(Down), key(Up), key(Enter)]] {
            let result = press(&mut WelcomeDialog::new(), &keys);
            assert!(matches!(result, DialogResult::Submit(())), "{keys:?}");
        }
        assert!(matches!(
            press(&mut WelcomeDialog::new(), &[key(Esc)]),
            DialogResult::Cancel
        ));
    }
}
