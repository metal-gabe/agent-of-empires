//! Settings navigation and field placement for the TUI.

use super::FieldDescriptor;

#[derive(Debug, Clone, Copy)]
pub struct SettingsGroup {
    pub label: &'static str,
    pub pages: &'static [SettingsPage],
}

#[derive(Debug, Clone, Copy)]
pub struct SettingsPage {
    pub id: &'static str,
    pub label: &'static str,
    pub replaces: &'static [&'static str],
    /// Sections whose fields this page renders.
    pub sections: &'static [&'static str],
    /// Sections the page renders that [`page_for_descriptor`] does not place.
    pub tui_sections: &'static [&'static str],
    /// Where the page's other settings live.
    pub notice: Option<&'static str>,
}

const fn page(id: &'static str, label: &'static str) -> SettingsPage {
    SettingsPage {
        id,
        label,
        replaces: &[],
        sections: &[],
        tui_sections: &[],
        notice: None,
    }
}

pub const TRASH_FIELDS: &[&str] = &[
    "delete_to_trash",
    "confirm_delete",
    "trash_retention_minutes",
];

pub static SETTINGS_GROUPS: &[SettingsGroup] = &[
    SettingsGroup {
        label: "Appearance",
        pages: &[
            SettingsPage {
                sections: &["theme"],
                ..page("theme", "Theme")
            },
            SettingsPage {
                replaces: &["panels", "diff"],
                tui_sections: &["diff"],
                ..page("layout", "Layout")
            },
        ],
    },
    SettingsGroup {
        label: "Notifications",
        pages: &[SettingsPage {
            replaces: &["sound"],
            sections: &["sound", "web"],
            ..page("notifications", "Notifications")
        }],
    },
    SettingsGroup {
        label: "Access",
        pages: &[SettingsPage {
            tui_sections: &["auth"],
            ..page("security", "Security")
        }],
    },
    SettingsGroup {
        label: "Agents & tools",
        pages: &[
            SettingsPage {
                replaces: &["mcp"],
                sections: &["mcp"],
                notice: Some("Add, edit, remove and turn MCP servers on or off with `aoe mcp`."),
                ..page("mcp-servers", "MCP servers")
            },
            SettingsPage {
                tui_sections: &["skills"],
                notice: Some("Add, edit, adopt and sync skills with `aoe skill`."),
                ..page("skills", "Skills")
            },
            page("plugins", "Plugins"),
        ],
    },
    SettingsGroup {
        label: "New Sessions",
        pages: &[
            SettingsPage {
                replaces: &["session", "structured-view"],
                sections: &["session", "acp"],
                ..page("defaults", "Defaults")
            },
            SettingsPage {
                replaces: &["worktree"],
                sections: &["worktree"],
                ..page("worktrees", "Worktrees")
            },
            SettingsPage {
                sections: &["sandbox"],
                ..page("sandbox", "Sandbox")
            },
        ],
    },
    SettingsGroup {
        label: "Sessions",
        pages: &[
            SettingsPage {
                notice: Some(
                    "Create or delete a Profile in the Profiles picker (P), or rename one with `aoe profile rename`. Its description can be edited here.",
                ),
                ..page("profiles", "Profiles")
            },
            SettingsPage {
                tui_sections: &["status_hooks"],
                ..page("hooks", "Hooks")
            },
            SettingsPage {
                replaces: &["systemd"],
                sections: &["systemd"],
                ..page("idle-and-sleep", "Idle & sleep")
            },
            page("trash", "Trash"),
        ],
    },
    SettingsGroup {
        label: "Terminal",
        pages: &[
            page("tui-keys-and-live-send", "TUI keys & live-send"),
            SettingsPage {
                sections: &["tmux"],
                ..page("tmux", "Tmux")
            },
        ],
    },
    SettingsGroup {
        label: "System",
        pages: &[
            SettingsPage {
                sections: &["updates", "serve"],
                ..page("updates", "Updates")
            },
            SettingsPage {
                replaces: &["logging"],
                sections: &["logging"],
                ..page("logs", "Logs")
            },
        ],
    },
];

pub fn settings_page(id: &str) -> Option<&'static SettingsPage> {
    SETTINGS_GROUPS
        .iter()
        .flat_map(|group| group.pages)
        .find(|page| page.id == id)
}

/// Resolve a current page id or the id it replaced.
pub fn resolve_page_id(id: &str) -> Option<&'static str> {
    if let Some(page) = settings_page(id) {
        return Some(page.id);
    }
    SETTINGS_GROUPS
        .iter()
        .flat_map(|group| group.pages)
        .find(|page| page.replaces.contains(&id))
        .map(|page| page.id)
}

/// The page that renders a descriptor, leaving out the pages' `tui_sections`.
pub fn page_for_descriptor(descriptor: &FieldDescriptor) -> Option<&'static str> {
    if let Some(page) = descriptor.web_tab.as_deref().and_then(resolve_page_id) {
        return Some(page);
    }
    if descriptor.section == "session" && TRASH_FIELDS.contains(&descriptor.field.as_str()) {
        return Some("trash");
    }
    if descriptor.section.starts_with("plugin:") {
        return Some("plugins");
    }
    SETTINGS_GROUPS
        .iter()
        .flat_map(|group| group.pages)
        .find(|page| page.sections.contains(&descriptor.section.as_str()))
        .map(|page| page.id)
}

/// The page id used by the TUI, `tui_sections` included.
pub fn tui_page_for_descriptor(descriptor: &FieldDescriptor) -> Option<&'static str> {
    page_for_descriptor(descriptor).or_else(|| {
        SETTINGS_GROUPS
            .iter()
            .flat_map(|group| group.pages)
            .find(|page| page.tui_sections.contains(&descriptor.section.as_str()))
            .map(|page| page.id)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::config::settings_schema::descriptor;
    use std::collections::HashSet;

    #[test]
    fn page_ids_and_groups_are_unique_and_nonempty() {
        let mut ids = HashSet::new();
        for group in SETTINGS_GROUPS {
            assert!(!group.pages.is_empty(), "{}", group.label);
            for page in group.pages {
                assert!(ids.insert(page.id), "duplicate page {}", page.id);
                assert!(settings_page(page.id).is_some());
                for old in page.replaces {
                    assert_eq!(resolve_page_id(old), Some(page.id));
                }
            }
        }
    }

    #[test]
    fn page_for_descriptor_handles_web_tab_and_trash() {
        let overridden = descriptor("theme", "idle_decay_minutes").unwrap();
        assert_eq!(page_for_descriptor(overridden), Some("layout"));
        let trash = descriptor("session", "delete_to_trash").unwrap();
        assert_eq!(page_for_descriptor(trash), Some("trash"));
        let plain = descriptor("theme", "name").unwrap();
        assert_eq!(page_for_descriptor(plain), Some("theme"));
    }

    #[test]
    fn terminal_only_sections_have_a_corresponding_tui_page() {
        for (path, page) in [
            ("diff.split_view", "layout"),
            ("skills.auto_propagate", "skills"),
            ("status_hooks.enabled", "hooks"),
            ("auth.persist_sessions", "security"),
        ] {
            let (section, field) = path.split_once('.').unwrap();
            let d = descriptor(section, field).unwrap();
            assert_eq!(page_for_descriptor(d), None, "{path}");
            assert_eq!(tui_page_for_descriptor(d), Some(page), "{path}");
        }
    }
}
