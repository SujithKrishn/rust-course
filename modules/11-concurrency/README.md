# Module 11 — Fearless Concurrency

> **Goal:** write multi-threaded programs where the *compiler* rules out data races.
> **Time:** ~4 hours · **Run examples:** `cargo run -p m11_concurrency --example shared_state`

Rust's pitch: ownership and the type system that give you memory safety **also** give you thread safety.
Many concurrency bugs become **compile errors** instead of 3 a.m. heisenbugs.

## 1. Threads

```rust
use std::thread;

let handle = thread::spawn(|| {
    println!("hello from a new OS thread");
    42
});
let result = handle.join().unwrap();      // wait for the thread; Err(_) if it panicked
```

* Each `std::thread` is a real OS thread (1:1). Spawning is relatively expensive — use pools for many small jobs.
* `thread::spawn` requires the closure to be **`'static`** (it may outlive the caller), so it can't borrow locals.
  Use `move` to transfer ownership into the thread:

```rust
let v = vec![1, 2, 3];
let h = thread::spawn(move || println!("{v:?}"));   // `v` now belongs to the thread
h.join().unwrap();
```

### Scoped threads — borrow without `'static`

`thread::scope` guarantees all spawned threads finish before it returns, so they **may borrow** local data:

```rust
let mut data = vec![1, 2, 3, 4];
let (left, right) = data.split_at_mut(2);
thread::scope(|s| {
    s.spawn(|| left.iter_mut().for_each(|x| *x *= 10));
    s.spawn(|| right.iter_mut().for_each(|x| *x += 1));
});                       // automatically joined here
```

This is the right tool for data-parallel work on slices.

## 2. Message passing (channels)

> "Do not communicate by sharing memory; share memory by communicating." — Go proverb, equally valid here.

```rust
use std::sync::mpsc;                    // multiple producer, single consumer

let (tx, rx) = mpsc::channel();
let tx2 = tx.clone();                   // clone the sender for another producer
thread::spawn(move || tx.send("from A").unwrap());
thread::spawn(move || tx2.send("from B").unwrap());

for msg in rx.iter().take(2) { println!("{msg}"); }  // or: for msg in rx { }   (ends when ALL senders dropped)
```

* Sending **moves** the value: after `tx.send(x)`, `x` is gone, so the sender can't race with the receiver.
* `rx.recv()` blocks; `try_recv()` doesn't; `recv_timeout(d)` waits up to `d`.
* A `for msg in rx` loop ends when every `Sender` has been dropped — forgetting to `drop(tx)` in the main
  thread is the classic "my program hangs" bug.
* `mpsc::sync_channel(n)` is **bounded**: `send` blocks when full (back-pressure).
* For multi-consumer channels or select-style APIs, use the `crossbeam-channel` crate.

## 3. Shared state: `Mutex` and `Arc`

```rust
use std::sync::{Arc, Mutex};

let counter = Arc::new(Mutex::new(0));
let handles: Vec<_> = (0..8).map(|_| {
    let counter = Arc::clone(&counter);               // each thread gets its own owner
    thread::spawn(move || {
        for _ in 0..1000 { *counter.lock().unwrap() += 1; }
    })
}).collect();
for h in handles { h.join().unwrap(); }
assert_eq!(*counter.lock().unwrap(), 8000);
```

* **`Mutex<T>`** owns the data; the only way to touch it is `lock()`, which returns a `MutexGuard`.
  The lock is released when the guard is dropped — you literally *can't forget to unlock* or access data unlocked.
* **`Arc<T>`** = atomically ref-counted `Rc`: shared ownership across threads. (`Rc` is not thread-safe — the compiler refuses it.)
* **Poisoning:** if a thread panics while holding a lock, the mutex is *poisoned*; `lock()` returns `Err`.
  `unwrap()` propagates the panic; `.unwrap_or_else(|e| e.into_inner())` recovers the data.
* **Keep critical sections short.** Never hold a guard across a slow operation (I/O, `join`, another lock).
* **`RwLock<T>`**: many readers *or* one writer. Worth it only when reads dominate.
* **`Condvar`**: block until a condition becomes true (paired with a `Mutex`).
* **Deadlocks are still possible** (A locks 1 then 2; B locks 2 then 1). Rust prevents data races, *not* logic errors
  like deadlock. Always lock in a consistent order, or use a single lock.

## 4. Atomics

For simple shared counters/flags, atomics avoid locks entirely:

```rust
use std::sync::atomic::{AtomicUsize, AtomicBool, Ordering};
static HITS: AtomicUsize = AtomicUsize::new(0);
HITS.fetch_add(1, Ordering::Relaxed);
```

`Ordering` says how operations on *other* memory may be reordered around the atomic one:
`Relaxed` (just atomicity — fine for counters), `Acquire`/`Release` (publish data from one thread to another),
`SeqCst` (strongest, simplest to reason about, the safe default when unsure).

## 5. `Send` and `Sync` — how the compiler knows

Two **marker traits**, automatically derived from a type's fields:

* `T: Send` — it's safe to **move** a `T` to another thread.
* `T: Sync` — it's safe to **share** `&T` between threads (equivalently `&T: Send`).

`Rc<T>` is neither (non-atomic count). `RefCell<T>` and `Cell<T>` are `Send` but not `Sync`.
`Arc<T>` is `Send + Sync` only if `T` is. `MutexGuard` isn't `Send`. Raw pointers are neither.
`thread::spawn` demands `F: Send + 'static`, which is why this fails to compile:

```rust
let rc = Rc::new(5);
thread::spawn(move || println!("{rc}"));   // error[E0277]: `Rc<i32>` cannot be sent between threads safely
```

## 6. Choosing a strategy

| Situation | Reach for |
|-----------|-----------|
| Split a big slice/collection across cores | `thread::scope`, or **`rayon`** (`par_iter()`) |
| Pipeline / producer-consumer | channels |
| Shared counter / flag | atomics |
| Shared structure with occasional updates | `Arc<Mutex<T>>` / `Arc<RwLock<T>>` |
| Immutable shared data | `Arc<T>` (no lock needed!) |
| Thousands of concurrent I/O tasks | **async** (Module 12), not threads |
| Run once, lazily, globally | `OnceLock`, `LazyLock` |

## 7. Pitfalls checklist

* Forgetting to `join` — the main thread exiting kills detached threads.
* Holding a `MutexGuard` while calling code that locks the same mutex → **deadlock** (std mutexes aren't re-entrant).
* `lock().unwrap()` in a loop on a poisoned mutex cascades panics — decide your poisoning policy.
* Unbounded channels can grow without limit if the consumer is slower than the producer.
* Output interleaving: `println!` locks stdout per call, so lines don't tear, but ordering across threads is nondeterministic.
  Never write tests that depend on thread scheduling order — make results *deterministic* (e.g. sort, or join in order).
* Prefer immutable sharing + message passing over shared mutable state when you can.

## Examples

| File | Shows |
|------|-------|
| [`examples/threads.rs`](examples/threads.rs) | `spawn`, `join`, `move`, return values, panics, `scope` |
| [`examples/channels.rs`](examples/channels.rs) | `mpsc`, multiple producers, worker pipeline, `sync_channel` |
| [`examples/shared_state.rs`](examples/shared_state.rs) | `Arc<Mutex>`, `RwLock`, atomics, `Condvar`, a deadlock-free pattern |

## Exercises

```bash
cargo test -p m11_concurrency
```

1. `parallel_sum` — scoped threads over chunks
2. `count_with_mutex` — `Arc<Mutex<usize>>`
3. `count_with_atomic` — the lock-free version
4. `pipeline` — a worker thread fed through channels
5. `parallel_word_count` — fan-out, then merge
6. `pool_square` — a worker pool sharing one job queue

## Check your understanding

<details><summary>1. Why does <code>thread::spawn(|| println!("{v:?}"))</code> fail for a local <code>v</code>?</summary>

The closure borrows `v`, but the thread might outlive the function that owns `v`. Use `move`, or `thread::scope` if you want to borrow.
</details>

<details><summary>2. What's the difference between <code>Rc</code> and <code>Arc</code>?</summary>

`Arc` uses atomic increments so it's safe across threads; `Rc` is cheaper but not `Send`/`Sync`, so the compiler forbids sharing it between threads.
</details>

<details><summary>3. How does <code>Mutex&lt;T&gt;</code> make "forgetting to lock" impossible?</summary>

The data lives *inside* the mutex. The only way to reach it is `lock()`, which returns a guard; there's no other path to the `T`.
</details>

<details><summary>4. Why might <code>for msg in rx</code> never finish?</summary>

A `Sender` is still alive (often the original `tx` that you forgot to `drop` in the spawning thread), so the channel never closes.
</details>
