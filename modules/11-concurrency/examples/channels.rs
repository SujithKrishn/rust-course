//! Message passing with `std::sync::mpsc`.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[derive(Debug)]
enum Job {
    Square(u32),
    Shutdown,
}

fn main() {
    // 1. One producer, one consumer. `for` ends when the sender is dropped.
    let (tx, rx) = mpsc::channel();
    let producer = thread::spawn(move || {
        for i in 1..=3 {
            tx.send(format!("message {i}")).unwrap();
            thread::sleep(Duration::from_millis(5));
        }
        // `tx` is dropped here, which closes the channel.
    });
    for msg in rx {
        println!("got: {msg}");
    }
    producer.join().unwrap();

    // 2. Multiple producers: clone the sender. Drop the original or the loop never ends!
    let (tx, rx) = mpsc::channel();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send((id, id * 100)).unwrap();
        });
    }
    drop(tx); // <- the crucial line
    let mut results: Vec<_> = rx.iter().collect();
    results.sort(); // arrival order is nondeterministic, so sort for stable output
    println!("{results:?}");

    // 3. A worker that processes commands until told to stop.
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let (result_tx, result_rx) = mpsc::channel::<u32>();
    let worker = thread::spawn(move || {
        while let Ok(job) = job_rx.recv() {
            match job {
                Job::Square(n) => result_tx.send(n * n).unwrap(),
                Job::Shutdown => break,
            }
        }
        println!("worker shutting down");
    });
    for n in [2, 3, 4] {
        job_tx.send(Job::Square(n)).unwrap();
    }
    job_tx.send(Job::Shutdown).unwrap();
    worker.join().unwrap();
    println!("results: {:?}", result_rx.iter().collect::<Vec<_>>());

    // 4. Sending moves ownership: `big` can't be used after the send.
    let (tx, rx) = mpsc::channel();
    let big = vec![0u8; 1024];
    tx.send(big).unwrap();
    // println!("{}", big.len()); // <- error[E0382]: borrow of moved value
    println!("received {} bytes", rx.recv().unwrap().len());

    // 5. Bounded channel gives back-pressure: the producer blocks when the buffer is full.
    let (tx, rx) = mpsc::sync_channel::<u32>(2);
    let fast_producer = thread::spawn(move || {
        for i in 0..6 {
            tx.send(i).unwrap(); // blocks while 2 items are already queued
        }
    });
    thread::sleep(Duration::from_millis(20));
    println!("consumer drains: {:?}", rx.iter().collect::<Vec<_>>());
    fast_producer.join().unwrap();

    // 6. Non-blocking receive and timeouts.
    let (tx, rx) = mpsc::channel::<i32>();
    println!("try_recv on empty channel: {:?}", rx.try_recv());
    println!("recv_timeout: {:?}", rx.recv_timeout(Duration::from_millis(10)));
    drop(tx);
    println!("recv after all senders dropped: {:?}", rx.recv());
}
