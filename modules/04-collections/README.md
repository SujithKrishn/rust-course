# Module 04 — Collections and Strings

> **Goal:** know the standard collections, pick the right one, and handle text correctly.
> **Time:** ~3 hours · **Run examples:** `cargo run -p m04_collections --example hashmaps`

All std collections live on the **heap** and own their elements. They grow and shrink at runtime.

## 1. `Vec<T>` — the workhorse

```rust
let mut v: Vec<i32> = Vec::new();
let mut w = vec![1, 2, 3];         // macro
v.push(10);  v.extend([20, 30]);
let last = v.pop();                // Option<i32>
let third = w[2];                  // panics if out of bounds
let maybe = w.get(10);             // Option<&i32> — safe
w.insert(1, 99);  w.remove(0);  w.swap(0, 1);  w.truncate(2);  w.retain(|&x| x > 1);
w.sort();  w.sort_by_key(|x| std::cmp::Reverse(*x));  w.dedup();  w.reverse();
let pos = w.iter().position(|&x| x == 99);
let has = w.contains(&99);
```

* **Capacity vs length:** `Vec::with_capacity(n)` avoids repeated reallocation when you know the size.
* **Iteration** comes in three flavours — match the ownership mode you need:

```rust
for x in &v      { }   // &T   — read
for x in &mut v  { *x += 1; }   // &mut T — modify
for x in v       { }   // T    — consumes the vec
```

* Pushing may reallocate, which would invalidate references — so the borrow checker stops you
  holding `&v[0]` across a `push`.
* Slices: `&v[1..3]`, `v.chunks(2)`, `v.windows(2)`, `v.split_at(i)`, `v.iter().rev()`.
* Floats are not `Ord` (NaN!). Sort with `v.sort_by(|a, b| a.partial_cmp(b).unwrap())` or `f64::total_cmp`.

## 2. Strings

Two string types you'll use constantly:

| Type | Owns data? | Mutable? | Typical use |
|------|-----------|----------|-------------|
| `String` | yes (heap) | yes | building / storing text |
| `&str`   | no (borrowed slice) | no | parameters, literals, views |

Both are **UTF-8**. That has consequences:

* `s.len()` is **bytes**, not characters.
* You **cannot** index with `s[0]`. Why? Because "character" is ambiguous (byte? scalar? grapheme?)
  and indexing would hide an O(n) walk. Instead be explicit:

```rust
let s = "नमस्ते";
s.len();               // 18 bytes
s.chars().count();     // 6 Unicode scalar values
s.chars().nth(2);      // Some('स')
s.bytes();             // raw u8s
&s[0..3];              // "न" — slice by BYTE range on boundaries (panics otherwise)
// For grapheme clusters use the `unicode-segmentation` crate.
```

Common operations:

```rust
let mut s = String::new();
s.push('a'); s.push_str("bc"); s += "de";
let t = format!("{s}-{}", 42);             // doesn't take ownership of its args
let u = s.to_uppercase();   s.trim();   s.starts_with("ab");   s.contains("cd");
s.replace("a", "A");        s.split(',').collect::<Vec<_>>();  s.lines();
s.split_whitespace();       s.split_once('=');                 s.parse::<i32>();
s.char_indices();           s.find('c');                       s.is_empty();
```

* Concatenating with `+` **moves** the left operand: `let c = a + &b;` (a is gone).
* Convert: `&str → String` via `.to_string()`, `String::from`, `.to_owned()`, `.into()`;
  `String → &str` via `&s` or `s.as_str()`.

## 3. `HashMap<K, V>` and `HashSet<T>`

```rust
use std::collections::{HashMap, HashSet};

let mut scores: HashMap<String, u32> = HashMap::new();
scores.insert("ada".to_string(), 10);
scores.get("ada");                              // Option<&u32>
scores.contains_key("ada");
scores.remove("ada");

// The entry API: look up *and* insert in one hash.
*scores.entry("bob".to_string()).or_insert(0) += 5;
scores.entry("bob".into()).and_modify(|n| *n += 1).or_insert(1);
scores.entry("cy".into()).or_default();          // V: Default

for (name, score) in &scores { }                 // order is arbitrary!
let from_pairs: HashMap<_, _> = vec![("a", 1), ("b", 2)].into_iter().collect();
```

* Keys need `Eq + Hash`. `f64` does not qualify.
* Inserting an owned `String`/`Vec` **moves** it into the map. Borrowed keys must outlive the map.
* The default hasher (SipHash 1-3) is DoS-resistant but not the fastest; for trusted keys
  consider the `ahash`/`fxhash` crates.
* `HashSet<T>` is a `HashMap<T, ()>`: `insert` returns `bool`, plus `union`, `intersection`, `difference`.

## 4. Choosing a collection

| Need | Use |
|------|-----|
| Growable list, fast index & push/pop at the end | `Vec<T>` |
| Push/pop at **both** ends | `VecDeque<T>` |
| Key → value lookup, any order | `HashMap<K, V>` |
| Key → value, **sorted** keys / range queries | `BTreeMap<K, V>` |
| Membership / uniqueness | `HashSet<T>` (or `BTreeSet<T>` for sorted) |
| Always pop the biggest (priority queue) | `BinaryHeap<T>` (`Reverse` for min-heap) |
| Linked list | almost never — see *Learning Rust With Entirely Too Many Linked Lists* |
| Fixed size known at compile time | `[T; N]` |

```rust
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::cmp::Reverse;

let mut q = VecDeque::from([1, 2, 3]);
q.push_front(0); q.pop_back();

let mut heap = BinaryHeap::from([5, 1, 8]);
heap.pop();                                  // Some(8)
let mut min_heap = BinaryHeap::new();
min_heap.push(Reverse(5)); min_heap.push(Reverse(1));
let Reverse(smallest) = min_heap.pop().unwrap();

let mut sorted: BTreeMap<&str, i32> = BTreeMap::new();
sorted.insert("b", 2); sorted.insert("a", 1);
for (k, v) in sorted.range("a".."b") { }      // range query
```

## 5. Ownership reminders for collections

* `v.iter()` yields `&T`; `v.into_iter()` yields `T` (consumes).
* You can't move out of an index (`let s = v[0];` fails for `String`) — clone it, or `v.remove(0)`,
  `std::mem::take(&mut v[0])`, `v.swap_remove(0)`.
* Collect results: `let v2: Vec<_> = iter.collect();`, and `collect::<Result<Vec<_>, _>>()` turns an
  iterator of `Result`s into one `Result` (module 05).

## Examples

| File | Shows |
|------|-------|
| [`examples/vectors.rs`](examples/vectors.rs) | creation, access, mutation, iteration modes, sorting |
| [`examples/strings.rs`](examples/strings.rs) | UTF-8 facts, slicing, parsing, building |
| [`examples/hashmaps.rs`](examples/hashmaps.rs) | entry API, counting, grouping, sets, BTreeMap, heap |

## Exercises

```bash
cargo test -p m04_collections
```

1. `word_frequencies` — `HashMap` + entry API
2. `unique_sorted` — `BTreeSet`
3. `is_anagram` — normalise strings
4. `group_by_length` — `BTreeMap<usize, Vec<_>>`
5. `reverse_words` — iterator + `join`
6. `two_sum` — hash lookup in O(n)
7. `title_case` — `char` methods

## Check your understanding

<details><summary>1. Why does <code>let first = &amp;v[0]; v.push(1); println!("{first}");</code> not compile?</summary>

`push` may reallocate the buffer, leaving `first` dangling. The borrow checker sees the shared borrow still alive when `push` needs `&mut v`.
</details>

<details><summary>2. Why can't you write <code>s[0]</code> on a <code>String</code>?</summary>

Strings are UTF-8; a character can span 1–4 bytes, so a byte index isn't a character index. Use `.chars().nth(0)` or byte-range slicing on boundaries.
</details>

<details><summary>3. When is <code>BTreeMap</code> better than <code>HashMap</code>?</summary>

When you need sorted iteration or range queries, or deterministic ordering (e.g. in tests/output). It's O(log n) vs average O(1).
</details>

<details><summary>4. What does <code>*map.entry(k).or_insert(0) += 1</code> do?</summary>

Finds the slot for `k` (inserting `0` if absent), returns `&mut V`, and increments it — one hash lookup, no double-borrow trouble.
</details>
