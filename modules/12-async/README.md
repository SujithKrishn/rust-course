# Module 12 — Async Rust

> **Goal:** understand what `async`/`.await` really are, and build concurrent I/O programs with Tokio.
> **Time:** ~4 hours · **Run examples:** `cargo run -p m12_async --example concurrency`

## 1. Why async?

Threads are great for CPU-bound parallelism, but each costs an OS thread (stack, scheduler entry).
A server with 50 000 mostly-idle connections shouldn't need 50 000 threads. **Async** lets a small
pool of threads juggle huge numbers of tasks that spend their time *waiting* (network, disk, timers).

|  | OS threads | Async tasks |
|---|-----------|-------------|
| Best for | CPU-bound work, simple blocking code | I/O-bound, massive concurrency |
| Switching | preemptive, by the OS | cooperative, at every `.await` |
| Cost per unit | ~MBs of stack | ~hundreds of bytes (a state machine) |
| Blocking calls | fine | **harmful** (stalls the whole executor thread) |

## 2. The core idea: futures are lazy state machines

```rust
async fn add_later(a: i32, b: i32) -> i32 {
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    a + b
}
```

* Calling `add_later(1, 2)` does **not run anything**. It returns a value implementing
  `Future<Output = i32>` — a compiler-generated state machine.
* `.await` means "run this future; if it isn't ready, **yield** to the executor and resume me when it is".
* Something must **poll** futures: an **executor/runtime**. Rust's standard library deliberately ships *none*
  (only the `Future` trait); you pick one — [**Tokio**](https://tokio.rs) is the de-facto standard
  (alternatives: `async-std`, `smol`, embedded `embassy`).

```rust
trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;   // Ready(v) | Pending
}
```

When a leaf future (a socket read, a timer) returns `Pending`, it registers a **waker**; when the OS says
"ready", the waker tells the executor to poll the task again. You almost never write `poll` yourself.

## 3. Tokio basics

```rust
#[tokio::main]                      // builds a runtime and blocks on `main`
async fn main() {
    let v = add_later(1, 2).await;  // sequential
    println!("{v}");
}
```

`#[tokio::main]` is sugar for creating a `Runtime` and calling `block_on`. Variants: `#[tokio::main(flavor = "current_thread")]`,
and `#[tokio::test]` for tests.

### Concurrency inside one task: `join!`

```rust
let (a, b) = tokio::join!(fetch("a"), fetch("b"));     // both run concurrently, wait for both
```

Writing `fetch("a").await; fetch("b").await;` is **sequential** — a very common beginner surprise.

### Concurrency across tasks: `spawn`

```rust
let handle = tokio::spawn(async move { expensive().await });   // starts running immediately
let out = handle.await.unwrap();                               // JoinHandle<T> -> Result<T, JoinError>
```

* Spawned futures must be `Send + 'static` (a task may move between worker threads and outlive the caller):
  use `move` and clone `Arc`s, don't borrow locals.
* `tokio::task::JoinSet` manages a dynamic group of tasks: `set.spawn(..)`, `while let Some(res) = set.join_next().await`.
* Dropping a `JoinHandle` **detaches** the task (it keeps running). Call `.abort()` to cancel.

### Racing and timeouts

```rust
tokio::select! {
    v = work()               => println!("finished: {v}"),
    _ = tokio::time::sleep(d) => println!("gave up"),      // the losing branch is DROPPED (cancelled)
}

let r = tokio::time::timeout(Duration::from_secs(1), work()).await;   // Result<T, Elapsed>
```

**Cancellation = dropping the future.** It stops at the next `.await` point, running destructors. Write code that
is *cancel-safe*: don't leave shared state half-updated across an `.await`.

## 4. Async-aware synchronisation

| Need | Tokio type |
|------|-----------|
| many → one messages | `tokio::sync::mpsc` (bounded `channel(n)`; `unbounded_channel()`) |
| request → response | `oneshot` |
| one → many broadcast | `broadcast` |
| latest-value watching | `watch` |
| shared mutable state | `tokio::sync::Mutex` / `RwLock` |
| limit concurrency | `Semaphore` |
| wait for N things | `Barrier`, `Notify` |

**`std::sync::Mutex` vs `tokio::sync::Mutex`:** use the *std* mutex for short critical sections that never `.await`
while locked (cheaper, and the usual right answer). Use Tokio's only when you must hold the guard **across** an `.await`.
Holding a std `MutexGuard` across `.await` makes the future `!Send` and may deadlock.

## 5. The #1 rule: never block the executor

```rust
async fn bad()  { std::thread::sleep(Duration::from_secs(1)); }          // stalls this worker thread!
async fn good() { tokio::time::sleep(Duration::from_secs(1)).await; }

// CPU-heavy or blocking-API work => move it off the async workers:
let r = tokio::task::spawn_blocking(|| heavy_hash(&data)).await?;
```

Symptoms of blocking in async: latency spikes, timeouts that fire late, "task starved" behaviour.
Use `tokio::fs`, `tokio::net`, `tokio::time` rather than their `std` counterparts inside async code.

## 6. A few more things you'll meet

* **`Pin`** — futures can be self-referential (a borrow across an `.await` points into the state machine), so they must
  not move once polled; `Pin<&mut F>` encodes that. `Box::pin(fut)` and `std::pin::pin!(fut)` are the usual tools.
* **Async in traits** — `async fn` in traits is stable (1.75+). For `dyn Trait` with async methods use the `async-trait` crate or return `Pin<Box<dyn Future>>`.
* **Streams** — async iterators: `tokio_stream`/`futures::Stream` (`while let Some(x) = stream.next().await`).
* **Recursion** — `async fn` can't recurse directly; box it: `fn f() -> Pin<Box<dyn Future<Output = T>>>`.
* **Ecosystem** — `reqwest` (HTTP client), `axum`/`actix-web` (servers), `sqlx` (databases), `tonic` (gRPC), `tracing` (logging).
* **Function colouring** — async and sync worlds are separate: you can't `.await` in a sync fn. Bridge with
  `Runtime::block_on` (sync → async) and `spawn_blocking` (async → sync).

## 7. Cheat sheet

| I want to… | Use |
|-----------|-----|
| run two awaits at once, same task | `tokio::join!` / `try_join!` |
| fire-and-await a background task | `tokio::spawn` + `JoinHandle` |
| a dynamic set of tasks | `JoinSet` |
| first-to-finish wins | `tokio::select!` |
| deadline | `tokio::time::timeout` |
| pause | `tokio::time::sleep` (**not** `thread::sleep`) |
| limit parallelism | `Semaphore` |
| bridge to blocking code | `spawn_blocking` |

## Examples

| File | Shows |
|------|-------|
| [`examples/basics.rs`](examples/basics.rs) | lazy futures, `.await`, sequential vs `join!`, timing |
| [`examples/concurrency.rs`](examples/concurrency.rs) | `spawn`, `JoinSet`, `select!`, `timeout`, `abort`, `spawn_blocking` |
| [`examples/channels.rs`](examples/channels.rs) | `mpsc`, `oneshot`, `broadcast`, `watch`, `Semaphore`, `Mutex` |

## Exercises

```bash
cargo test -p m12_async
```

1. `add_later` — your first `async fn`
2. `fetch_all` — run many futures concurrently, keep input order
3. `with_timeout` — `tokio::time::timeout`
4. `producer_consumer` — a bounded `mpsc` channel between tasks
5. `race` — `tokio::select!`
6. `limited_concurrency` — cap parallelism with a `Semaphore`

## Check your understanding

<details><summary>1. What does calling an <code>async fn</code> without <code>.await</code> do?</summary>

Nothing observable: it constructs a future (a state machine) that does no work until polled — usually by `.await`, `spawn`, or `block_on`.
</details>

<details><summary>2. Why does <code>a().await; b().await;</code> not run <code>a</code> and <code>b</code> concurrently?</summary>

The second statement isn't reached until the first completes. Use `join!(a(), b())` (or spawn both) for concurrency.
</details>

<details><summary>3. Why is <code>std::thread::sleep</code> bad inside <code>async fn</code>?</summary>

It blocks the OS worker thread, so every task scheduled on it stops making progress. `tokio::time::sleep` yields instead.
</details>

<details><summary>4. What happens to the losing branches of <code>select!</code>?</summary>

They are dropped, i.e. cancelled at their current `.await`. Make sure the work is cancel-safe.
</details>
