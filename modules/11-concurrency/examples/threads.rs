//! Spawning, joining, moving data into threads, panics, and scoped threads.

use std::thread;
use std::time::Duration;

fn main() {
    // 1. spawn + join, with a return value.
    let handle = thread::spawn(|| {
        let mut sum = 0u64;
        for i in 1..=1_000_000u64 {
            sum += i;
        }
        sum
    });
    println!("sum computed on another thread = {}", handle.join().unwrap());

    // 2. `move` transfers ownership of captured data to the thread.
    let words = ["alpha", "beta", "gamma"];
    let handle = thread::spawn(move || words.iter().map(|w| w.len()).sum::<usize>());
    println!("total letters = {}", handle.join().unwrap());

    // 3. Many threads, results collected in spawn order => deterministic output.
    let handles: Vec<_> = (0..4)
        .map(|id| {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(10 * (4 - id)));
                id * id
            })
        })
        .collect();
    let squares: Vec<u64> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!("squares = {squares:?}");

    // 4. A panic in a thread doesn't take down the program; `join` reports it.
    let doomed = thread::Builder::new().name("doomed".into()).spawn(|| {
        if true {
            panic!("worker exploded");
        }
    });
    match doomed.unwrap().join() {
        Ok(()) => println!("worker finished"),
        Err(_) => println!("worker panicked, but main carries on"),
    }

    // 5. Scoped threads can *borrow* local data, no `move`, no Arc.
    let mut numbers = vec![1, 2, 3, 4, 5, 6];
    let total: i32 = numbers.iter().sum();
    let (left, right) = numbers.split_at_mut(3);
    thread::scope(|s| {
        s.spawn(|| left.iter_mut().for_each(|x| *x *= 10));
        s.spawn(|| right.iter_mut().for_each(|x| *x += 100));
        println!("(scope threads can read `total` too: {total})");
    }); // both joined here
    println!("numbers = {numbers:?}");

    // 6. Scoped threads can also return values.
    let text = String::from("the quick brown fox jumps over the lazy dog");
    let (a, b) = text.split_at(text.len() / 2);
    let (na, nb) = thread::scope(|s| {
        let ha = s.spawn(|| a.chars().filter(|c| "aeiou".contains(*c)).count());
        let hb = s.spawn(|| b.chars().filter(|c| "aeiou".contains(*c)).count());
        (ha.join().unwrap(), hb.join().unwrap())
    });
    println!("vowels: {na} + {nb} = {}", na + nb);

    println!(
        "available parallelism: {:?}",
        thread::available_parallelism().map(|n| n.get())
    );
}
