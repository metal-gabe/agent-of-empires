//! What answering the first-run welcome writes and does.
use super::*;
use crate::session::config::Config;
use crate::tui::dialogs::DialogResult;

/// Every answer, Skip included, marks the welcome seen.
#[test]
#[serial]
fn welcome_answers_route_the_first_session() {
    for result in [DialogResult::Submit(()), DialogResult::Cancel] {
        let (_temp, _guard) = test_home();
        let mut view = test_view(Some("test"));
        let case = format!("{result:?}");

        let action = view.apply_welcome_result(result);

        assert!(Config::load().unwrap().app_state.has_seen_welcome, "{case}");
        assert!(!matches!(action, Some(Action::Quit)), "{case}");
    }
}
