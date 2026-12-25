//! Keeps the computer from falling asleep during long work. The screen may still turn off.

/// While this exists, Windows does not sleep by itself. The user can still send it to sleep. It belongs to the thread
/// that made it, so it cannot be sent to another one.
pub struct StayAwake(std::marker::PhantomData<*const ()>);

impl StayAwake {
    pub fn new() -> Self {
        #[cfg(windows)]
        {
            use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
            // SAFETY: a plain call without pointers. When it fails, the computer only sleeps as usual.
            unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
        }
        Self(std::marker::PhantomData)
    }
}

impl Drop for StayAwake {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS};
            // SAFETY: as above.
            unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};

    #[test]
    fn the_computer_may_sleep_again_afterwards() {
        // Returns what was asked for before.
        let before = || unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
        let awake = StayAwake::new();
        assert_eq!(before(), ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
        drop(awake);
        assert_eq!(before(), ES_CONTINUOUS);
    }
}
