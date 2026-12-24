//! Keeps the engine and models in place while something uses them.

use tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Default)]
pub struct Activity(RwLock<()>);

impl Activity {
    /// Hold the guard while using the engine or a model. Waits while they are being replaced.
    pub async fn begin(&self) -> RwLockReadGuard<'_, ()> {
        self.0.read().await
    }

    /// Waits until nothing uses the engine or models, then keeps them unused.
    pub async fn pause(&self) -> RwLockWriteGuard<'_, ()> {
        self.0.write().await
    }

    /// Like `pause`, but gives up when something is running.
    pub fn try_pause(&self) -> Option<RwLockWriteGuard<'_, ()>> {
        self.0.try_write().ok()
    }
}
