//! Wire contract for a session's live pane stream (`/sessions/{id}/live-ws`).
//!
//! `the_wire_is_what_both_clients_parse` pins the names and values.
//! `server::live_ws` documents the transport. Field names are the wire's:
//! `altScreen` and `mouseSgr` are camelCase, while `size_owner` and `is_owner`
//! are snake_case. Neither can be tidied without breaking a deployed client.

use serde::{Deserialize, Serialize};

/// Cursor position on the window grid. Clients must not add a composite
/// origin to it a second time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveCursor {
    pub x: u16,
    pub y: u16,
}

/// Pane 0's rectangle inside a composited window, `null` for a single pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivePane0 {
    pub cols: u16,
    pub rows: u16,
    pub left: u16,
    pub top: u16,
}

/// The pane state every content message carries.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivePaneMeta {
    /// Rows of live screen at the end of `content`; the rest is history.
    pub rows: u16,
    /// Lines in the pane's scrollback.
    pub history: u32,
    pub cursor: Option<LiveCursor>,
    /// Full-screen app: no scrollback to widen, the wheel belongs to the app.
    pub alt_screen: bool,
    /// The app asked for mouse button reports.
    pub mouse: bool,
    /// SGR (1006) mouse encoding rather than legacy X10.
    pub mouse_sgr: bool,
    pub pane0: Option<LivePane0>,
    /// Rows of the window, after this message applies, whose line continues on
    /// the next row (a soft wrap), ascending. Absent when none do, or when the
    /// transport cannot tell (a composited split window).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrapped: Vec<u32>,
}

/// Why a connection is on the capture fallback, when the daemon can say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveTransportReason {
    /// Another process already owns this pane's `pipe-pane`.
    PipeOwned,
}

/// Which kind of window holds a session's size-owner lock, from its owner id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveOwnerKind {
    /// A Web dashboard live view (`live-*`).
    Web,
    /// A TUI in live mode (`tui-*`).
    Tui,
}

impl LiveOwnerKind {
    /// The kind behind a size-owner id, or `None` for an id no known window uses.
    pub fn from_owner_id(owner_id: &str) -> Option<Self> {
        if owner_id.starts_with("live-") {
            Some(Self::Web)
        } else if owner_id.starts_with("tui-") {
            Some(Self::Tui)
        } else {
            None
        }
    }
}

/// Daemon to client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum LiveServerMessage {
    /// The whole window: history lines first, then the last `meta.rows` lines
    /// of live screen.
    #[serde(rename = "frame")]
    Frame {
        seq: u64,
        content: String,
        #[serde(flatten)]
        meta: LivePaneMeta,
    },
    /// Rows that changed against the message numbered `base`, after `shift`
    /// rows scrolled off the top.
    #[serde(rename = "patch")]
    Patch {
        seq: u64,
        base: u64,
        shift: usize,
        lines: Vec<(usize, String)>,
        #[serde(flatten)]
        meta: LivePaneMeta,
    },
    /// Whether this viewer owns the session's size. A non-owner also gets the
    /// holder's kind when its id names one.
    #[serde(rename = "size_owner")]
    SizeOwner {
        is_owner: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        owner: Option<LiveOwnerKind>,
    },
    /// The Daemon could not confirm delivery of all bytes in an input frame.
    #[serde(rename = "input_unconfirmed")]
    InputUnconfirmed,
    /// An OSC 52 copy from the pane, for the viewer's own clipboard.
    #[serde(rename = "clipboard")]
    Clipboard { text: String },
    /// `false` is the capture fallback, which cannot suppress a half-drawn repaint.
    #[serde(rename = "transport")]
    Transport {
        grid: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<LiveTransportReason>,
    },
}

/// Client to daemon. Binary messages are pane input and carry no envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum LiveClientMessage {
    /// Claim the size lock and set the pane's grid.
    #[serde(rename = "resize")]
    Resize { cols: u16, rows: u16 },
    /// Total capture window, history included.
    #[serde(rename = "window")]
    Window { lines: usize },
    /// Fast while the viewer is interacting, idle otherwise.
    #[serde(rename = "cadence")]
    Cadence { fast: bool },
    /// Take the lock only if it is vacant, without resizing or displacing a
    /// live owner.
    #[serde(rename = "claim_if_vacant")]
    ClaimIfVacant,
    /// Take over from a live holder.
    #[serde(rename = "claim")]
    Claim,
    /// `deflate` switches frames to the compressed binary stream; `patch`
    /// enables row patches.
    #[serde(rename = "caps")]
    Caps {
        #[serde(default)]
        deflate: bool,
        #[serde(default)]
        patch: bool,
    },
    /// Patch continuity is lost; send a full frame.
    #[serde(rename = "resync")]
    Resync,
    /// Text for tmux's paste path; `submit` presses Enter after it.
    #[serde(rename = "paste")]
    Paste {
        text: String,
        #[serde(default)]
        submit: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta() -> LivePaneMeta {
        LivePaneMeta {
            rows: 24,
            history: 40,
            cursor: Some(LiveCursor { x: 3, y: 1 }),
            alt_screen: true,
            mouse: true,
            mouse_sgr: true,
            pane0: Some(LivePane0 {
                cols: 40,
                rows: 10,
                left: 41,
                top: 0,
            }),
            wrapped: vec![0, 5],
        }
    }

    /// The names are read by a TypeScript client that cannot fail at compile
    /// time on a rename, so they are pinned here.
    #[test]
    fn the_wire_is_what_both_clients_parse() {
        let cases: Vec<(LiveServerMessage, serde_json::Value)> = vec![
            (
                LiveServerMessage::Frame {
                    seq: 7,
                    content: "hi\n".into(),
                    meta: meta(),
                },
                serde_json::json!({
                    "type": "frame", "seq": 7, "content": "hi\n",
                    "rows": 24, "history": 40, "cursor": {"x": 3, "y": 1},
                    "altScreen": true, "mouse": true, "mouseSgr": true,
                    "pane0": {"cols": 40, "rows": 10, "left": 41, "top": 0},
                    "wrapped": [0, 5],
                }),
            ),
            (
                LiveServerMessage::Patch {
                    seq: 8,
                    base: 7,
                    shift: 2,
                    lines: vec![(0, "a".into())],
                    meta: LivePaneMeta {
                        rows: 24,
                        ..LivePaneMeta::default()
                    },
                },
                serde_json::json!({
                    "type": "patch", "seq": 8, "base": 7, "shift": 2, "lines": [[0, "a"]],
                    "rows": 24, "history": 0, "cursor": null,
                    "altScreen": false, "mouse": false, "mouseSgr": false,
                    "pane0": null,
                }),
            ),
            (
                LiveServerMessage::SizeOwner {
                    is_owner: false,
                    owner: None,
                },
                serde_json::json!({"type": "size_owner", "is_owner": false}),
            ),
            (
                LiveServerMessage::SizeOwner {
                    is_owner: false,
                    owner: Some(LiveOwnerKind::Tui),
                },
                serde_json::json!({"type": "size_owner", "is_owner": false, "owner": "tui"}),
            ),
            (
                LiveServerMessage::Clipboard {
                    text: "copied\n".into(),
                },
                serde_json::json!({"type": "clipboard", "text": "copied\n"}),
            ),
            (
                LiveServerMessage::Transport {
                    grid: true,
                    reason: None,
                },
                serde_json::json!({"type": "transport", "grid": true}),
            ),
            (
                LiveServerMessage::Transport {
                    grid: false,
                    reason: Some(LiveTransportReason::PipeOwned),
                },
                serde_json::json!({"type": "transport", "grid": false, "reason": "pipe_owned"}),
            ),
        ];
        for (message, expected) in cases {
            assert_eq!(
                serde_json::to_value(&message).unwrap(),
                expected,
                "{message:?}"
            );
            let decoded: LiveServerMessage = serde_json::from_value(expected).unwrap();
            assert_eq!(decoded, message);
        }
    }

    #[test]
    fn the_control_messages_are_what_the_daemon_accepts() {
        let cases: Vec<(LiveClientMessage, serde_json::Value)> = vec![
            (
                LiveClientMessage::Resize { cols: 80, rows: 24 },
                serde_json::json!({"type": "resize", "cols": 80, "rows": 24}),
            ),
            (
                LiveClientMessage::Window { lines: 2000 },
                serde_json::json!({"type": "window", "lines": 2000}),
            ),
            (
                LiveClientMessage::Cadence { fast: true },
                serde_json::json!({"type": "cadence", "fast": true}),
            ),
            (
                LiveClientMessage::ClaimIfVacant,
                serde_json::json!({"type": "claim_if_vacant"}),
            ),
            (
                LiveClientMessage::Claim,
                serde_json::json!({"type": "claim"}),
            ),
            (
                LiveClientMessage::Caps {
                    deflate: true,
                    patch: true,
                },
                serde_json::json!({"type": "caps", "deflate": true, "patch": true}),
            ),
            (
                LiveClientMessage::Resync,
                serde_json::json!({"type": "resync"}),
            ),
            (
                LiveClientMessage::Paste {
                    text: "x".into(),
                    submit: true,
                },
                serde_json::json!({"type": "paste", "text": "x", "submit": true}),
            ),
        ];
        for (message, expected) in cases {
            assert_eq!(
                serde_json::to_value(&message).unwrap(),
                expected,
                "{message:?}"
            );
            let decoded: LiveClientMessage = serde_json::from_value(expected).unwrap();
            assert_eq!(decoded, message);
        }
    }
}
