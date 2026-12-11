//! Implementing `Iterator`, `DoubleEndedIterator`, and `IntoIterator` for your own types.

use std::iter;

/// Yields `start, start + step, ...` strictly below `end`.
struct Range2 {
    next: i32,
    end: i32,
    step: i32,
}

impl Iterator for Range2 {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        if self.next >= self.end {
            return None;
        }
        let current = self.next;
        self.next += self.step;
        Some(current)
    }
}

/// A playlist that can be iterated by reference, mutably, or by value.
struct Playlist {
    songs: Vec<String>,
}

impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.into_iter()
    }
}

impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter()
    }
}

/// Counts from `lo` up to and including `hi`, from both ends.
struct Span {
    lo: u32,
    hi: u32,
}

impl Iterator for Span {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.lo > self.hi {
            return None;
        }
        let v = self.lo;
        self.lo += 1;
        Some(v)
    }
}

impl DoubleEndedIterator for Span {
    fn next_back(&mut self) -> Option<u32> {
        if self.lo > self.hi {
            return None;
        }
        let v = self.hi;
        if self.hi == 0 {
            // Avoid underflow: mark the span as exhausted.
            self.lo = 1;
        } else {
            self.hi -= 1;
        }
        Some(v)
    }
}

fn main() {
    let r = Range2 {
        next: 0,
        end: 20,
        step: 5,
    };
    println!("{:?}", r.collect::<Vec<_>>());

    // Adaptors are free once you implement `next`.
    let total: i32 = Range2 {
        next: 1,
        end: 100,
        step: 7,
    }
    .filter(|n| n % 2 == 1)
    .sum();
    println!("{total}");

    let playlist = Playlist {
        songs: vec!["intro".into(), "verse".into(), "outro".into()],
    };
    for song in &playlist {
        // by reference: playlist still usable afterwards
        print!("{song} ");
    }
    println!();
    let upper: Vec<String> = playlist.into_iter().map(|s| s.to_uppercase()).collect(); // by value
    println!("{upper:?}");

    println!("{:?}", Span { lo: 1, hi: 5 }.rev().collect::<Vec<_>>());
    let mut both = Span { lo: 1, hi: 6 };
    println!(
        "{:?} {:?} {:?} {:?}",
        both.next(),
        both.next_back(),
        both.next(),
        both.next_back()
    );

    // One-off iterators without a struct.
    let mut state = 1u32;
    let powers_of_two: Vec<u32> = iter::from_fn(|| {
        let v = state;
        state *= 2;
        (v < 100).then_some(v)
    })
    .collect();
    println!("{powers_of_two:?}");

    let collatz: Vec<u64> = iter::successors(Some(6u64), |&n| match n {
        1 => None,
        n if n % 2 == 0 => Some(n / 2),
        n => Some(3 * n + 1),
    })
    .collect();
    println!("{collatz:?}");

    let pattern: String = iter::repeat_n("ab", 3).chain(iter::once("!")).collect();
    println!("{pattern}");
}
