//! HashMap, the entry API, sets, ordered maps and heaps.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    // Counting with the entry API.
    let text = "the quick brown fox jumps over the lazy dog the end";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    let mut pairs: Vec<_> = counts.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0))); // HashMap order is arbitrary, so sort for display
    println!("{:?}", &pairs[..3]);

    // Grouping values under a key.
    let mut by_initial: HashMap<char, Vec<&str>> = HashMap::new();
    for w in ["apple", "avocado", "banana", "blueberry", "cherry"] {
        by_initial.entry(w.chars().next().unwrap()).or_default().push(w);
    }
    let mut keys: Vec<_> = by_initial.keys().copied().collect();
    keys.sort();
    for k in keys {
        println!("{k}: {:?}", by_initial[&k]);
    }

    // get / insert / remove / contains.
    let mut stock: HashMap<String, u32> = HashMap::from([("apples".to_string(), 3)]);
    println!("{:?} {:?}", stock.get("apples"), stock.get("pears"));
    println!("insert returns old value: {:?}", stock.insert("apples".to_string(), 10));
    stock.entry("pears".to_string()).and_modify(|n| *n += 1).or_insert(1);
    println!("{} {:?}", stock.contains_key("pears"), stock.remove("apples"));

    // HashSet algebra.
    let a: HashSet<i32> = [1, 2, 3, 4].into();
    let b: HashSet<i32> = [3, 4, 5].into();
    let mut inter: Vec<_> = a.intersection(&b).copied().collect();
    let mut union: Vec<_> = a.union(&b).copied().collect();
    let mut diff: Vec<_> = a.difference(&b).copied().collect();
    inter.sort();
    union.sort();
    diff.sort();
    println!("∩ {inter:?}  ∪ {union:?}  a∖b {diff:?}");

    // BTreeMap keeps keys sorted and supports ranges.
    let mut tree = BTreeMap::new();
    for (k, v) in [(30, "thirty"), (10, "ten"), (20, "twenty"), (40, "forty")] {
        tree.insert(k, v);
    }
    println!("{tree:?}");
    println!("range 15..=30: {:?}", tree.range(15..=30).collect::<Vec<_>>());
    println!("first={:?} last={:?}", tree.first_key_value(), tree.last_key_value());

    // BinaryHeap is a max-heap; wrap in Reverse for a min-heap.
    let mut max_heap = BinaryHeap::from([3, 9, 4]);
    println!(
        "max-heap pops {:?}",
        std::iter::from_fn(|| max_heap.pop()).collect::<Vec<_>>()
    );
    let mut min_heap: BinaryHeap<Reverse<i32>> = [3, 9, 4].into_iter().map(Reverse).collect();
    println!(
        "min-heap pops {:?}",
        std::iter::from_fn(|| min_heap.pop().map(|Reverse(x)| x)).collect::<Vec<_>>()
    );

    // VecDeque: queue / deque.
    let mut q: VecDeque<_> = (1..=3).collect();
    q.push_back(4);
    q.push_front(0);
    println!("{q:?} pop_front={:?} pop_back={:?}", q.pop_front(), q.pop_back());
}
