//! Tokio's async-aware synchronisation primitives.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::{Mutex, Semaphore, broadcast, mpsc, oneshot, watch};
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    // 1. mpsc: bounded queue between tasks; `send().await` applies back-pressure.
    let (tx, mut rx) = mpsc::channel::<u32>(2);
    let producer = tokio::spawn(async move {
        for i in 1..=5 {
            tx.send(i).await.unwrap();
        }
    });
    let mut received = Vec::new();
    while let Some(v) = rx.recv().await {
        // loop ends when all senders are dropped
        received.push(v);
    }
    producer.await.unwrap();
    println!("mpsc: {received:?}");

    // 2. oneshot: a single reply to a single request.
    let (reply_tx, reply_rx) = oneshot::channel::<String>();
    tokio::spawn(async move {
        sleep(Duration::from_millis(10)).await;
        let _ = reply_tx.send("the answer is 42".to_string());
    });
    println!("oneshot: {}", reply_rx.await.unwrap());

    // 3. broadcast: every subscriber sees every message.
    let (btx, mut sub1) = broadcast::channel::<&'static str>(8);
    let mut sub2 = btx.subscribe();
    btx.send("hello").unwrap();
    btx.send("world").unwrap();
    println!(
        "broadcast sub1: {} {}",
        sub1.recv().await.unwrap(),
        sub1.recv().await.unwrap()
    );
    println!(
        "broadcast sub2: {} {}",
        sub2.recv().await.unwrap(),
        sub2.recv().await.unwrap()
    );

    // 4. watch: share the *latest* value (config reloads, shutdown flags).
    let (wtx, mut wrx) = watch::channel(0u32);
    let watcher = tokio::spawn(async move {
        let mut seen = Vec::new();
        while wrx.changed().await.is_ok() {
            seen.push(*wrx.borrow_and_update());
        }
        seen.last().copied()
    });
    for v in 1..=3 {
        wtx.send(v).unwrap();
        sleep(Duration::from_millis(5)).await;
    }
    drop(wtx);
    println!("watch last seen: {:?}", watcher.await.unwrap());

    // 5. async Mutex: fine to hold across `.await`.
    let shared = Arc::new(Mutex::new(Vec::<u32>::new()));
    let mut handles = Vec::new();
    for i in 0..4 {
        let shared = Arc::clone(&shared);
        handles.push(tokio::spawn(async move {
            let mut guard = shared.lock().await;
            guard.push(i);
            sleep(Duration::from_millis(1)).await; // holding the guard across an await is OK with tokio's Mutex
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    let mut v = shared.lock().await.clone();
    v.sort();
    println!("mutex: {v:?}");

    // 6. Semaphore: at most N tasks in the critical region.
    let sem = Arc::new(Semaphore::new(2));
    let in_flight = Arc::new(AtomicUsize::new(0));
    let max_seen = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..6 {
        let (sem, in_flight, max_seen) = (Arc::clone(&sem), Arc::clone(&in_flight), Arc::clone(&max_seen));
        handles.push(tokio::spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            let now = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            max_seen.fetch_max(now, Ordering::SeqCst);
            sleep(Duration::from_millis(10)).await;
            in_flight.fetch_sub(1, Ordering::SeqCst);
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    println!(
        "semaphore: max concurrently running = {}",
        max_seen.load(Ordering::SeqCst)
    );
}
