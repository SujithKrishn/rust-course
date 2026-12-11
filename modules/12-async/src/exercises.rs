//! Module 12 exercises. Replace every `todo!()` and make `cargo test -p m12_async` pass.
//!
//! Tests use real (short) sleeps and compare elapsed time with generous margins.
#![allow(unused_variables, unused_imports)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::{Semaphore, mpsc};
use tokio::time::{sleep, timeout};

/// Wait 10 ms (use `tokio::time::sleep`), then return `a + b`.
pub async fn add_later(a: i32, b: i32) -> i32 {
    todo!()
}

/// PROVIDED: simulates a slow lookup (50 ms). Don't change it.
pub async fn fetch_one(id: u32) -> String {
    sleep(Duration::from_millis(50)).await;
    format!("item-{id}")
}

/// Fetch every id **concurrently** and return the results **in input order**.
/// With 10 ids this must take roughly 50 ms, not 500 ms.
/// Hint: `tokio::spawn` each `fetch_one`, then await the handles in order.
pub async fn fetch_all(ids: Vec<u32>) -> Vec<String> {
    todo!()
}

/// Simulate work that takes `work_ms` and give up after `limit_ms`.
/// * finishes in time -> `Ok("done")`
/// * too slow         -> `Err("timed out")`
pub async fn with_timeout(work_ms: u64, limit_ms: u64) -> Result<&'static str, &'static str> {
    todo!()
}

/// Spawn a producer task that sends `0..n` through a bounded `mpsc` channel (capacity 4),
/// and collect everything on the receiving side. Return what was received, in order.
pub async fn producer_consumer(n: u32) -> Vec<u32> {
    todo!()
}

/// Start two timers (`a_ms` and `b_ms`) and report which finishes first: `"a"` or `"b"`.
/// Hint: `tokio::select!`.
pub async fn race(a_ms: u64, b_ms: u64) -> &'static str {
    todo!()
}

/// Spawn `tasks` tasks that each hold a `Semaphore` permit for ~20 ms, with at most `limit`
/// permits available. Track how many tasks run at the same time and return the **maximum**
/// observed. With enough tasks that is exactly `limit`.
pub async fn limited_concurrency(tasks: usize, limit: usize) -> usize {
    todo!()
}
