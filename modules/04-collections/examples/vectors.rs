//! `Vec<T>`: creating, accessing, mutating, iterating and sorting.

fn main() {
    let mut v = vec![5, 3, 8, 1];
    v.push(9);
    v.extend([2, 7]);
    println!("{v:?} len={} cap>={}", v.len(), v.capacity());

    // Safe vs panicking access.
    println!(
        "v[1]={} get(100)={:?} first={:?} last={:?}",
        v[1],
        v.get(100),
        v.first(),
        v.last()
    );

    // Insert / remove / retain.
    v.insert(0, 100);
    let removed = v.remove(1);
    v.retain(|&x| x != 1);
    println!("removed {removed}, now {v:?}");

    // Three iteration modes.
    let mut total = 0;
    for x in &v {
        total += x; // &i32 auto-derefs for +=
    }
    for x in &mut v {
        *x *= 2;
    }
    println!("total before doubling = {total}, after = {v:?}");

    // Sorting.
    v.sort();
    println!("sorted: {v:?}");
    v.sort_by_key(|&x| std::cmp::Reverse(x));
    println!("descending: {v:?}");
    v.dedup();

    let mut words = vec!["pear", "fig", "banana", "kiwi"];
    words.sort_by_key(|w| w.len());
    println!("by length: {words:?}");

    let mut floats: Vec<f64> = vec![2.5, -1.0, 9.75, 0.0];
    floats.sort_by(|a, b| a.total_cmp(b));
    println!("floats: {floats:?}");

    // Slices of a vector.
    let nums: Vec<i32> = (1..=10).collect();
    println!("chunks(4): {:?}", nums.chunks(4).collect::<Vec<_>>());
    println!(
        "windows(3) sums: {:?}",
        nums.windows(3).map(|w| w.iter().sum::<i32>()).collect::<Vec<_>>()
    );
    println!("binary_search(7) = {:?}", nums.binary_search(&7));

    // Drain moves a range out.
    let mut d = vec![1, 2, 3, 4, 5];
    let middle: Vec<i32> = d.drain(1..4).collect();
    println!("drained {middle:?}, left {d:?}");

    // Vec of Strings: can't move out of an index, but can clone or take.
    let mut names = vec![String::from("ada"), String::from("grace")];
    let cloned = names[0].clone();
    let taken = std::mem::take(&mut names[1]);
    println!("{cloned} {taken} {names:?}");
}
