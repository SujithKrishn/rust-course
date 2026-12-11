//! Reference solutions for module 11. Try the exercises first!

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

pub fn parallel_sum(data: &[u64], threads: usize) -> u64 {
    if data.is_empty() {
        return 0;
    }
    let threads = threads.max(1);
    let chunk_size = data.len().div_ceil(threads);
    thread::scope(|scope| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .map(|chunk| scope.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

pub fn count_with_mutex(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    *counter.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    // Edition 2024: the guard temporary is dropped at the end of the tail expression, so this is fine.
    *counter.lock().unwrap()
}

pub fn count_with_atomic(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..per_thread {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    counter.load(Ordering::SeqCst)
}

pub fn pipeline(inputs: Vec<i32>) -> Vec<i32> {
    let (job_tx, job_rx) = mpsc::channel::<i32>();
    let (result_tx, result_rx) = mpsc::channel::<i32>();

    let worker = thread::spawn(move || {
        for n in job_rx {
            result_tx.send(n * n).unwrap();
        }
        // `result_tx` is dropped here, closing the results channel.
    });

    for n in inputs {
        job_tx.send(n).unwrap();
    }
    drop(job_tx); // closes the job channel so the worker's loop ends

    let results: Vec<i32> = result_rx.iter().collect();
    worker.join().unwrap();
    results
}

pub fn parallel_word_count(chunks: Vec<String>) -> HashMap<String, usize> {
    let handles: Vec<_> = chunks
        .into_iter()
        .map(|chunk| {
            thread::spawn(move || {
                let mut counts: HashMap<String, usize> = HashMap::new();
                for word in chunk.split_whitespace() {
                    *counts.entry(word.to_lowercase()).or_insert(0) += 1;
                }
                counts
            })
        })
        .collect();

    let mut total: HashMap<String, usize> = HashMap::new();
    for handle in handles {
        for (word, n) in handle.join().unwrap() {
            *total.entry(word).or_insert(0) += n;
        }
    }
    total
}

pub fn pool_square(jobs: Vec<u64>, workers: usize) -> Vec<u64> {
    let workers = workers.max(1);
    let (job_tx, job_rx) = mpsc::channel::<u64>();
    let (result_tx, result_rx) = mpsc::channel::<u64>();
    let job_rx = Arc::new(Mutex::new(job_rx));

    let handles: Vec<_> = (0..workers)
        .map(|_| {
            let job_rx = Arc::clone(&job_rx);
            let result_tx = result_tx.clone();
            thread::spawn(move || {
                loop {
                    // Hold the lock only while waiting for the next job, not while processing it.
                    let job = job_rx.lock().unwrap().recv();
                    match job {
                        Ok(n) => result_tx.send(n * n).unwrap(),
                        Err(_) => break, // queue closed and drained
                    }
                }
            })
        })
        .collect();
    drop(result_tx); // only the workers' clones remain

    for job in jobs {
        job_tx.send(job).unwrap();
    }
    drop(job_tx);

    let mut results: Vec<u64> = result_rx.iter().collect();
    for handle in handles {
        handle.join().unwrap();
    }
    results.sort_unstable();
    results
}
