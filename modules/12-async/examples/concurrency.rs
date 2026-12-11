//! `spawn`, `JoinSet`, `select!`, `timeout`, cancellation and `spawn_blocking`.

use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

async fn work(id: u32, ms: u64) -> u32 {
    sleep(Duration::from_millis(ms)).await;
    id * 10
}

#[tokio::main]
async fn main() {
    // 1. spawn: starts immediately, runs on the runtime's workers, returns a JoinHandle.
    let h1 = tokio::spawn(work(1, 30));
    let h2 = tokio::spawn(work(2, 10));
    println!("spawned results: {} {}", h1.await.unwrap(), h2.await.unwrap());

    // 2. Spawned tasks must be 'static: use `move` and owned data.
    let name = String::from("ferris");
    let greeting = tokio::spawn(async move { format!("hello {name}") }).await.unwrap();
    println!("{greeting}");

    // 3. JoinSet: a dynamic group; results arrive in *completion* order.
    let mut set = JoinSet::new();
    for (id, ms) in [(1, 60), (2, 20), (3, 40)] {
        set.spawn(work(id, ms));
    }
    let mut finished = Vec::new();
    while let Some(res) = set.join_next().await {
        finished.push(res.unwrap());
    }
    println!("completion order: {finished:?}");

    // 4. select!: first branch to complete wins; the other is dropped.
    tokio::select! {
        v = work(1, 200) => println!("slow won: {v}"),
        v = work(2, 20) => println!("fast won: {v}"),
    }

    // 5. timeout wraps any future.
    match timeout(Duration::from_millis(30), work(3, 500)).await {
        Ok(v) => println!("finished {v}"),
        Err(_) => println!("timed out"),
    }

    // 6. Cancellation: abort a task, and `join` tells you it was cancelled.
    let long = tokio::spawn(work(9, 10_000));
    sleep(Duration::from_millis(10)).await;
    long.abort();
    match long.await {
        Err(e) if e.is_cancelled() => println!("task was cancelled"),
        other => println!("unexpected: {other:?}"),
    }

    // 7. A panic inside a task is contained and surfaced through JoinError.
    let boom = tokio::spawn(async {
        if true {
            panic!("boom")
        }
    });
    println!("panicked task => is_panic = {}", boom.await.unwrap_err().is_panic());

    // 8. Blocking / CPU-heavy work goes to the blocking pool, never the async workers.
    let sum = tokio::task::spawn_blocking(|| (1..=5_000_000u64).sum::<u64>())
        .await
        .unwrap();
    println!("blocking sum = {sum}");

    // 9. Run many concurrently and keep input order by awaiting handles in order.
    let handles: Vec<_> = (0..5).map(|i| tokio::spawn(work(i, 50 - i as u64 * 10))).collect();
    let mut ordered = Vec::new();
    for h in handles {
        ordered.push(h.await.unwrap());
    }
    println!("input order kept: {ordered:?}");
}
