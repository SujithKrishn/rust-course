//! Reference solutions for module 12. Try the exercises first!

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::{Semaphore, mpsc};
use tokio::time::{sleep, timeout};

pub async fn add_later(a: i32, b: i32) -> i32 {
    sleep(Duration::from_millis(10)).await;
    a + b
}

pub async fn fetch_one(id: u32) -> String {
    sleep(Duration::from_millis(50)).await;
    format!("item-{id}")
}

pub async fn fetch_all(ids: Vec<u32>) -> Vec<String> {
    // Spawn everything first so all lookups run concurrently...
    let handles: Vec<_> = ids.into_iter().map(|id| tokio::spawn(fetch_one(id))).collect();
    // ...then await the handles in order to preserve input order.
    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        results.push(handle.await.expect("fetch task panicked"));
    }
    results
}

pub async fn with_timeout(work_ms: u64, limit_ms: u64) -> Result<&'static str, &'static str> {
    let work = async {
        sleep(Duration::from_millis(work_ms)).await;
        "done"
    };
    timeout(Duration::from_millis(limit_ms), work)
        .await
        .map_err(|_elapsed| "timed out")
}

pub async fn producer_consumer(n: u32) -> Vec<u32> {
    let (tx, mut rx) = mpsc::channel::<u32>(4);
    let producer = tokio::spawn(async move {
        for i in 0..n {
            tx.send(i).await.expect("receiver dropped");
        }
        // `tx` dropped here => the channel closes => `recv` returns None.
    });
    let mut received = Vec::new();
    while let Some(value) = rx.recv().await {
        received.push(value);
    }
    producer.await.expect("producer panicked");
    received
}

pub async fn race(a_ms: u64, b_ms: u64) -> &'static str {
    tokio::select! {
        _ = sleep(Duration::from_millis(a_ms)) => "a",
        _ = sleep(Duration::from_millis(b_ms)) => "b",
    }
}

pub async fn limited_concurrency(tasks: usize, limit: usize) -> usize {
    let semaphore = Arc::new(Semaphore::new(limit));
    let in_flight = Arc::new(AtomicUsize::new(0));
    let max_seen = Arc::new(AtomicUsize::new(0));

    let handles: Vec<_> = (0..tasks)
        .map(|_| {
            let semaphore = Arc::clone(&semaphore);
            let in_flight = Arc::clone(&in_flight);
            let max_seen = Arc::clone(&max_seen);
            tokio::spawn(async move {
                let _permit = semaphore.acquire_owned().await.expect("semaphore closed");
                let now = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
                max_seen.fetch_max(now, Ordering::SeqCst);
                sleep(Duration::from_millis(20)).await;
                in_flight.fetch_sub(1, Ordering::SeqCst);
            })
        })
        .collect();

    for handle in handles {
        handle.await.expect("task panicked");
    }
    max_seen.load(Ordering::SeqCst)
}
