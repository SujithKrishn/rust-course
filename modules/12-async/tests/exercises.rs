use m12_async::exercises::*;
use std::time::{Duration, Instant};

#[tokio::test]
async fn add_later_adds() {
    assert_eq!(add_later(2, 3).await, 5);
    assert_eq!(add_later(-1, 1).await, 0);
}

#[tokio::test]
async fn add_later_actually_waits() {
    let start = Instant::now();
    add_later(1, 1).await;
    assert!(start.elapsed() >= Duration::from_millis(9), "should sleep for ~10ms");
}

#[tokio::test]
async fn fetch_all_keeps_order() {
    let out = fetch_all(vec![3, 1, 2]).await;
    assert_eq!(out, vec!["item-3", "item-1", "item-2"]);
    assert!(fetch_all(vec![]).await.is_empty());
}

#[tokio::test]
async fn fetch_all_is_concurrent() {
    let start = Instant::now();
    let out = fetch_all((0..10).collect()).await;
    let elapsed = start.elapsed();
    assert_eq!(out.len(), 10);
    // Sequential execution would take >= 500 ms.
    assert!(
        elapsed < Duration::from_millis(300),
        "took {elapsed:?}; fetches must run concurrently"
    );
}

#[tokio::test]
async fn timeouts() {
    assert_eq!(with_timeout(10, 500).await, Ok("done"));
    assert_eq!(with_timeout(500, 10).await, Err("timed out"));
}

#[tokio::test]
async fn timeout_does_not_wait_for_the_slow_work() {
    let start = Instant::now();
    let r = with_timeout(2_000, 20).await;
    assert_eq!(r, Err("timed out"));
    assert!(
        start.elapsed() < Duration::from_millis(500),
        "must give up at the limit"
    );
}

#[tokio::test]
async fn producer_and_consumer() {
    assert_eq!(producer_consumer(0).await, Vec::<u32>::new());
    assert_eq!(producer_consumer(3).await, vec![0, 1, 2]);
    // More items than the channel capacity: requires the consumer to drain concurrently.
    let big = producer_consumer(100).await;
    assert_eq!(big, (0..100).collect::<Vec<_>>());
}

#[tokio::test]
async fn race_picks_the_faster_timer() {
    assert_eq!(race(10, 300).await, "a");
    assert_eq!(race(300, 10).await, "b");
}

#[tokio::test]
async fn semaphore_caps_concurrency() {
    assert_eq!(limited_concurrency(8, 3).await, 3);
    assert_eq!(limited_concurrency(5, 1).await, 1);
    assert_eq!(limited_concurrency(2, 10).await, 2); // fewer tasks than permits
    assert_eq!(limited_concurrency(0, 3).await, 0);
}
