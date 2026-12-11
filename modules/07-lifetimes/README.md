# Module 07 — Lifetimes

> **Goal:** read and write lifetime annotations with confidence, and understand *why* the compiler asks for them.
> **Time:** ~3 hours · **Run examples:** `cargo run -p m07_lifetimes --example lifetimes`

Lifetimes are the part of Rust people fear most, yet they are a small idea:

> A **lifetime** is the region of code for which a reference is valid.
> Annotations don't change how long anything lives — they **describe relationships** between
> references so the compiler can verify that no reference outlives its data.

Most of the time the compiler infers them. You only write them when it can't.

## 1. The problem lifetimes solve

```rust
let r;
{
    let x = 5;
    r = &x;          // borrow of `x`
}                    // x dropped here
println!("{r}");     // error[E0597]: `x` does not live long enough
```

The borrow checker compares the lifetime of the borrow (`'r`, extends to the `println!`) with the lifetime of
the data (`'x`, ends at `}`) and rejects `'r` outliving `'x`.

## 2. Annotation syntax

```rust
&i32         // a reference (lifetime inferred)
&'a i32      // a reference with explicit lifetime 'a
&'a mut i32  // mutable reference with lifetime 'a
```

Names are conventionally `'a`, `'b`, … or short and meaningful (`'src`, `'input`).
They are declared in angle brackets, like generic types:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

Read it as: *"for some lifetime `'a`, both inputs live at least as long as `'a`, and the output is valid for `'a`."*
In practice `'a` becomes **the shorter of the two input lifetimes**.

```rust
let a = String::from("long string");
let result;
{
    let b = String::from("xyz");
    result = longest(&a, &b);   // 'a = lifetime of `b` (the shorter one)
}
println!("{result}");           // error[E0597]: `b` does not live long enough
```

### Why does the function need annotations at all?

Without them, the compiler can't tell whether the returned reference comes from `x` or `y`, and the
*caller* needs to know to check the result isn't used after the right input dies. The signature is a **contract**:
the body is verified against it, and the callers are verified against it — nobody needs to read the body.

If the output is derived from only one input, only annotate that one:

```rust
fn first<'a>(x: &'a str, _y: &str) -> &'a str { x }
```

You can never return a reference to a local variable — that's a dangling reference no annotation can fix.
Return an owned value (`String`) instead.

## 3. Lifetime elision rules

The compiler fills in lifetimes for you when these three rules produce an unambiguous answer:

1. Each reference parameter gets its **own** lifetime.
2. If there is **exactly one** input lifetime, it is assigned to all output references.
3. If one of the inputs is `&self` / `&mut self`, **its** lifetime is assigned to all output references.

```rust
fn first_word(s: &str) -> &str                 // = fn first_word<'a>(s: &'a str) -> &'a str      (rule 2)
fn name(&self) -> &str                         // = fn name<'s>(&'s self) -> &'s str               (rule 3)
fn longest(x: &str, y: &str) -> &str           // ERROR: two inputs, no self: ambiguous
```

## 4. Structs that hold references

A struct holding a reference must say how long that reference is valid:

```rust
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn level(&self) -> i32 { 3 }
    fn part(&self) -> &'a str { self.part }          // returns the *original* lifetime, not &self's
    fn announce(&self, msg: &str) -> &str { self.part } // rule 3: tied to &self
}

let novel = String::from("Call me Ishmael. Some years ago...");
let first = novel.split('.').next().unwrap();
let e = Excerpt { part: first };    // e cannot outlive `novel`
```

Notice the difference in `part` vs `announce`: returning `&'a str` lets the caller keep the slice even after
the `Excerpt` itself is dropped — it only depends on the underlying text. (Exercise 3 tests exactly this.)

Many types are better **owning** their data (`String` instead of `&str`) to avoid lifetime parameters;
use borrowed fields when you want zero-copy parsers, iterators and views.

## 5. `'static`

`'static` means "valid for the entire program".

* String literals are `&'static str` (they live in the binary).
* `T: 'static` as a **bound** means "T contains no non-static borrows" — it can be owned data (`String`, `Vec<i32>`).
  Thread spawning requires it: `thread::spawn(f)` needs `F: 'static` since the thread may outlive the caller.
* When the compiler suggests `'static` to silence an error, it's *usually* the wrong fix. Ask which
  reference is actually dangling.

## 6. Lifetime bounds and variance

```rust
struct Ref<'a, T: 'a>(&'a T);          // T must outlive 'a  (usually inferred nowadays)
fn f<'long: 'short, 'short>(..)        // 'long outlives 'short
```

* `&'long T` can be used where `&'short T` is expected (references are **covariant** in their lifetime).
* `&mut T` is **invariant** in `T`, which is what prevents unsound tricks with mutable references.

### Higher-ranked trait bounds (HRTB)

```rust
fn call_with_ref<F>(f: F) where F: for<'a> Fn(&'a str) -> &'a str { ... }
```

"`F` works for *any* lifetime `'a`." You'll see this with closures taking references; it's usually inferred.

## 7. Common errors and how to read them

| Error | Meaning | Typical fix |
|-------|---------|-------------|
| `E0106 missing lifetime specifier` | elision couldn't decide | add `<'a>` to the signature / struct |
| `E0597 borrowed value does not live long enough` | reference outlives its data | extend the owner's scope, or clone/return owned |
| `E0515 cannot return reference to local variable` | dangling return | return an owned value |
| `E0499 / E0502` | conflicting borrows | restructure; shorten a borrow; split borrows |
| `E0373 closure may outlive the current function` | closure borrows a local | `move` the closure |

## Examples

| File | Shows |
|------|-------|
| [`examples/lifetimes.rs`](examples/lifetimes.rs) | `longest`, elision, picking between two lifetimes, `'static` |
| [`examples/struct_refs.rs`](examples/struct_refs.rs) | structs and iterators that borrow; zero-copy parsing |

## Exercises

```bash
cargo test -p m07_lifetimes
```

1. `longest` — annotate a two-input function
2. `longest_line` — rely on elision
3. `Highlighter<'a>` — a struct that borrows text; methods return `&'a str`
4. `Words<'a>` — a hand-written iterator that yields borrowed slices
5. `Config::parse` — zero-copy parsing into a borrowing struct

## Check your understanding

<details><summary>1. Do lifetime annotations change how long data lives?</summary>

No. They only describe relationships between references; the borrow checker uses them to validate your code.
</details>

<details><summary>2. Why does <code>fn pick(a: &amp;str, b: &amp;str) -&gt; &amp;str</code> fail to compile?</summary>

Two input references and no `self`: elision rule 2 doesn't apply and rule 3 doesn't either, so the output lifetime is ambiguous. Add `<'a>` and tie it to the input(s) it can come from.
</details>

<details><summary>3. What does <code>T: 'static</code> mean?</summary>

`T` holds no references shorter than `'static`. Owned types such as `String` and `Vec<u8>` satisfy it; `&'a str` for a local `'a` does not.
</details>

<details><summary>4. In <code>impl&lt;'a&gt; Excerpt&lt;'a&gt; { fn part(&amp;self) -&gt; &amp;'a str }</code>, how is the result different from returning <code>&amp;str</code>?</summary>

The elided version would be tied to the borrow of `&self`. Returning `&'a str` ties it to the original text, so it can outlive the `Excerpt`.
</details>
