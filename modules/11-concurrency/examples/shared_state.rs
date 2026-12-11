//! `Arc<Mutex<T>>`, `RwLock`, atomics, `Condvar` and lock ordering.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread;
use std::time::Duration;

static GLOBAL_HITS: AtomicUsize = AtomicUsize::new(0);

fn main() {
    // 1. The canonical shared counter.
    let counter = Arc::new(Mutex::new(0u32));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..1_000 {
                    *counter.lock().unwrap() += 1; // guard dropped at the end of the statement
                }
            })
        })
        .collect();
    handles.into_iter().for_each(|h| h.join().unwrap());
    println!("mutex counter = {}", *counter.lock().unwrap());
    println!("strong count back to {}", Arc::strong_count(&counter));

    // 2. Shared map: do the work *outside* the lock, then lock briefly to publish.
    let results: Arc<Mutex<HashMap<u32, u64>>> = Arc::default();
    thread::scope(|s| {
        for n in 1..=5u32 {
            let results = Arc::clone(&results);
            s.spawn(move || {
                let factorial: u64 = (1..=n as u64).product(); // expensive part, no lock held
                results.lock().unwrap().insert(n, factorial);
            });
        }
    });
    let mut pairs: Vec<_> = results.lock().unwrap().iter().map(|(k, v)| (*k, *v)).collect();
    pairs.sort();
    println!("factorials = {pairs:?}");

    // 3. RwLock: many readers at once, writers exclusive.
    let config = Arc::new(RwLock::new(String::from("v1")));
    let readers: Vec<_> = (0..3)
        .map(|i| {
            let config = Arc::clone(&config);
            thread::spawn(move || {
                let value = config.read().unwrap();
                format!("reader {i} saw {}", *value).len()
            })
        })
        .collect();
    for r in readers {
        r.join().unwrap();
    }
    *config.write().unwrap() = String::from("v2");
    println!("config = {}", config.read().unwrap());

    // 4. Atomics: no lock needed for a counter or a flag.
    let stop = Arc::new(AtomicBool::new(false));
    let worker = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            let mut spins = 0u64;
            while !stop.load(Ordering::Acquire) {
                spins += 1;
                GLOBAL_HITS.fetch_add(1, Ordering::Relaxed);
                thread::yield_now();
            }
            spins > 0
        })
    };
    thread::sleep(Duration::from_millis(20));
    stop.store(true, Ordering::Release);
    println!("worker did some work: {}", worker.join().unwrap());
    println!("global hits > 0: {}", GLOBAL_HITS.load(Ordering::Relaxed) > 0);

    // 5. Condvar: sleep until another thread signals.
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let waiter = {
        let pair = Arc::clone(&pair);
        thread::spawn(move || {
            let (lock, cv) = &*pair;
            let mut ready = lock.lock().unwrap();
            while !*ready {
                ready = cv.wait(ready).unwrap(); // atomically unlocks while waiting
            }
            "woke up"
        })
    };
    thread::sleep(Duration::from_millis(10));
    {
        let (lock, cv) = &*pair;
        *lock.lock().unwrap() = true;
        cv.notify_one();
    }
    println!("condvar waiter: {}", waiter.join().unwrap());

    // 6. Poisoning: a panic while holding the lock marks the mutex as poisoned.
    let shared = Arc::new(Mutex::new(vec![1, 2, 3]));
    let s2 = Arc::clone(&shared);
    let _ = thread::spawn(move || {
        let _guard = s2.lock().unwrap();
        panic!("oops while holding the lock");
    })
    .join();
    println!("poisoned? {}", shared.is_poisoned());
    let recovered = shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("recovered data: {:?}", *recovered);

    // 7. Avoid deadlock: always take multiple locks in the same global order.
    let a = Arc::new(Mutex::new(1));
    let b = Arc::new(Mutex::new(2));
    let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));
    let t1 = thread::spawn(move || {
        let (x, y) = (a2.lock().unwrap(), b2.lock().unwrap()); // order: a then b
        *x + *y
    });
    let (a3, b3) = (Arc::clone(&a), Arc::clone(&b));
    let t2 = thread::spawn(move || {
        let (x, y) = (a3.lock().unwrap(), b3.lock().unwrap()); // same order: a then b
        *x * *y
    });
    println!("ordered locking: {} {}", t1.join().unwrap(), t2.join().unwrap());
}
