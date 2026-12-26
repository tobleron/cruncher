//! The tests that move an environment variable run **one at a time** (task `00289`, found while that task's suite
//! ran).
//!
//! `DATA_CRUNCHER_*` variables are **process globals** and a test binary runs its tests on many threads, so two
//! tests moving the same variable at once decide the other's outcome by the scheduler rather than by the code. This
//! was measured, not anticipated: `titles::tests::with_the_flag_off_no_title_is_asked_for_and_the_run_is_unchanged`
//! **failed one run in four** on 2026-12-19 and passed every time it was run alone — and the variable it asserts on
//! is also moved by three tests in `topics.rs`, so the race is **cross-module** and no lock inside either module
//! closes it.
//!
//! Hence a module of its own: [`hold`] is taken from wherever the variable is moved, so the two modules that share
//! `DATA_CRUNCHER_GENERATE_TITLES` exclude each other. One lock covers every variable rather than one lock per name
//! — there are four names, the tests are milliseconds, and a per-name map would be machinery for a race that the
//! single lock already closes.
//!
//! `std` carries the mutex, so no dependency enters the workspace for a test's own ordering; `serial_test` would be
//! a new dev-dependency for the same effect.

use std::sync::{Mutex, MutexGuard};

/// The one lock.
static ENV: Mutex<()> = Mutex::new(());

/// **Hold the lock for the life of one test**, dropped when the guard goes out of scope:
///
/// ```ignore
/// let _flag = crate::env_serial::hold();
/// std::env::set_var("DATA_CRUNCHER_GENERATE_TITLES", "1");
/// ```
///
/// A poisoned lock is taken rather than propagated — a panic in one test leaves the variable as it was, which is the
/// state the next test expects, and failing the suite a second time over the first failure tells the reader nothing.
pub fn hold() -> MutexGuard<'static, ()> {
    ENV.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}