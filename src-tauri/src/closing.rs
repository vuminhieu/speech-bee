//! Guards window closing so unsaved text in the frontend can be flushed first.
//! Closing is intercepted in Rust rather than JS `onCloseRequested` so a frozen frontend
//! can never trap the window open: if the page does not acknowledge within 3 seconds, Rust closes anyway.

use std::{
    sync::{Mutex, MutexGuard},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State, Window, WindowEvent};

use crate::app_log;

/// Event emitted to the frontend when the user tries to close the window.
const CLOSE_ASKED: &str = "close-asked";

/// How long Rust waits for the frontend to call `close_heard` before forcing the window closed.
const HEAR_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Default)]
struct Inner {
    /// Frontend has attached its `close-asked` listener and is ready to handle close requests.
    ready: bool,
    /// Monotonic counter so stale timeout tasks from earlier close clicks are ignored.
    asked: u64,
    /// Frontend called `close_heard` for the latest close request.
    heard: bool,
    /// Closing is explicitly allowed (from `close_app` or timeout fallback).
    allowed: bool,
}

impl Inner {
    fn mark_ready(&mut self) {
        self.ready = true;
    }

    fn page_reloading(&mut self) {
        self.ready = false;
        self.heard = false;
        // Invalidate any pending timeout task from before the reload.
        self.asked = self.asked.wrapping_add(1);
    }

    /// Returns `Some(ticket)` when closing must be intercepted and asked of the frontend,
    /// or `None` when the window should close immediately.
    fn on_close_requested(&mut self) -> Option<u64> {
        if self.allowed || !self.ready {
            return None;
        }
        self.asked = self.asked.wrapping_add(1);
        self.heard = false;
        Some(self.asked)
    }

    fn mark_heard(&mut self) {
        self.heard = true;
    }

    fn allow_close(&mut self) {
        self.allowed = true;
    }

    /// Returns `true` when the timeout for `ticket` expired without acknowledgement and Rust must force-close.
    fn on_timeout(&mut self, ticket: u64) -> bool {
        if self.allowed || !self.ready || self.asked != ticket || self.heard {
            return false;
        }
        self.allowed = true;
        true
    }
}

#[derive(Default)]
pub struct Closing(Mutex<Inner>);

impl Closing {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Called from `on_page_load` (`PageLoadEvent::Started`) so a reloading page never blocks closing.
    pub fn page_reloading(&self) {
        self.lock().page_reloading();
    }
}

/// Hook for `tauri::Builder::on_window_event`.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let app = window.app_handle();
    let Some(closing) = app.try_state::<Closing>() else {
        return;
    };
    let Some(ticket) = closing.lock().on_close_requested() else {
        return;
    };

    if let Err(err) = app.emit(CLOSE_ASKED, ()) {
        app_log::note("close", &format!("cannot ask window to save before closing: {err}"));
        closing.lock().allow_close();
        return;
    }

    api.prevent_close();

    let window = window.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(HEAR_TIMEOUT).await;
        let should_close = window
            .app_handle()
            .try_state::<Closing>()
            .is_some_and(|state| state.lock().on_timeout(ticket));
        if should_close {
            app_log::note("close", "frontend did not acknowledge close request within 3s; closing window");
            if let Err(err) = window.close() {
                app_log::note("close", &format!("failed to close window after timeout: {err}"));
            }
        }
    });
}

/// Called by the frontend once its `close-asked` listener is active.
#[tauri::command]
pub fn close_guard_ready(closing: State<'_, Closing>) {
    closing.lock().mark_ready();
}

/// Called immediately by the frontend when it receives `close-asked`, cancelling the 3-second freeze fallback.
#[tauri::command]
pub fn close_heard(closing: State<'_, Closing>) {
    closing.lock().mark_heard();
}

/// Called by the frontend once unsaved text is stored (or the user chose to close anyway).
/// Closes the window via the normal path so `RunEvent::Exit` cleans up TTS, SQLite, and logs.
#[tauri::command]
pub fn close_app(app: AppHandle, closing: State<'_, Closing>) {
    closing.lock().allow_close();
    if let Some(window) = app.get_webview_window("main") {
        if let Err(err) = window.close() {
            app_log::note("close", &format!("failed to close main window: {err}"));
        }
        return;
    }
    for window in app.webview_windows().values() {
        let _ = window.close();
    }
}

/// Brings the main window back on screen if it was minimized when a close-save dialog needs user input.
#[tauri::command]
pub fn reveal_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_immediately_before_frontend_is_ready() {
        let mut state = Inner::default();
        assert_eq!(state.on_close_requested(), None);
    }

    #[test]
    fn intercepts_once_ready_and_ignores_timeout_after_heard() {
        let mut state = Inner::default();
        state.mark_ready();

        let ticket = state.on_close_requested().expect("should intercept close");
        state.mark_heard();
        assert!(!state.on_timeout(ticket));
        assert!(!state.allowed);
    }

    #[test]
    fn forces_close_when_timeout_expires_without_heard() {
        let mut state = Inner::default();
        state.mark_ready();

        let ticket = state.on_close_requested().expect("should intercept close");
        assert!(state.on_timeout(ticket));
        assert!(state.allowed);
        // Subsequent close triggered by `window.close()` passes straight through.
        assert_eq!(state.on_close_requested(), None);
        // Duplicate timeout firing does not trigger a second close.
        assert!(!state.on_timeout(ticket));
    }

    #[test]
    fn second_close_click_invalidates_old_timeout_and_rearms_freeze_guard() {
        let mut state = Inner::default();
        state.mark_ready();

        let first = state.on_close_requested().expect("first close intercepted");
        state.mark_heard();

        // User clicks X again while error dialog is open; `heard` resets so a newly frozen UI still closes in 3s.
        let second = state.on_close_requested().expect("second close intercepted");
        assert_ne!(first, second);
        assert!(!state.on_timeout(first));
        assert!(state.on_timeout(second));
        assert_eq!(state.on_close_requested(), None);
    }

    #[test]
    fn allow_close_lets_window_close_and_cancels_pending_timeout() {
        let mut state = Inner::default();
        state.mark_ready();

        let ticket = state.on_close_requested().expect("should intercept close");
        state.allow_close();
        assert!(!state.on_timeout(ticket));
        assert_eq!(state.on_close_requested(), None);
    }

    #[test]
    fn page_reload_disables_guard_and_invalidates_previous_ticket() {
        let mut state = Inner::default();
        state.mark_ready();

        let ticket = state.on_close_requested().expect("should intercept close");
        state.page_reloading();
        assert!(!state.on_timeout(ticket));
        assert_eq!(state.on_close_requested(), None);
    }
}
