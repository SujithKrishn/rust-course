//! Futures are lazy; `.await` is sequential; `join!` is concurrent.

use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn fetch(name: &str, ms: u64) -> String {
    sleep(Duration::from_millis(ms)).await;
    format!("{name} done after {ms}ms")
}

async fn double(x: u32) -> u32 {
    x * 2
}

#[tokio::main]
async fn main() {
    // 1. Creating a future runs nothing.
    let lazy = fetch("lazy", 50);
    println!("future created, nothing has happened yet");
    println!("{}", lazy.await); // now it runs

    // 2. Awaiting one after another is sequential.
    let start = Instant::now();
    let a = fetch("a", 100).await;
    let b = fetch("b", 100).await;
    println!("sequential: {a} / {b} in ~{}ms", start.elapsed().as_millis());

    // 3. join! drives both at the same time: total time ~= the slowest.
    let start = Instant::now();
    let (a, b) = tokio::join!(fetch("a", 100), fetch("b", 100));
    println!("join!     : {a} / {b} in ~{}ms", start.elapsed().as_millis());

    // 4. try_join! short-circuits on the first Err.
    let parse = |s: &'static str| async move { s.parse::<i32>() };
    let ok = tokio::try_join!(parse("1"), parse("2"));
    let err = tokio::try_join!(parse("1"), parse("x"));
    println!(
        "try_join!: {ok:?} / {}",
        if err.is_err() { "failed fast" } else { "ok" }
    );

    // 5. async blocks and closures that return futures.
    let block = async {
        let x = double(10).await;
        x + 1
    };
    println!("async block = {}", block.await);

    // 6. Futures are plain values: build them first, run them together later.
    let (x, y, z) = tokio::join!(double(1), double(2), double(3));
    println!("{x} {y} {z}");

    // 7. Several futures of the *same* type can live in a Vec and be awaited in turn.
    let pending: Vec<_> = (1..=3).map(double).collect();
    let mut results = Vec::new();
    for fut in pending {
        results.push(fut.await);
    }
    println!("{results:?}");
}
