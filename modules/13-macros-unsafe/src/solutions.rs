//! Reference solutions for module 13. Try the exercises first!

#[macro_export]
macro_rules! max_of {
    ($x:expr $(,)?) => { $x };
    ($x:expr, $($rest:expr),+ $(,)?) => {{
        let first = $x;
        let rest = $crate::max_of!($($rest),+);
        if first > rest { first } else { rest }
    }};
}

#[macro_export]
macro_rules! hashmap {
    ($($k:expr => $v:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut map = ::std::collections::HashMap::new();
        $( map.insert($k, $v); )*
        map
    }};
}

#[macro_export]
macro_rules! count {
    (@unit $x:expr) => { () };
    ($($x:expr),* $(,)?) => {
        // Each argument is swapped for `()` by the `@unit` rule, so the original expressions never
        // appear in the expansion and therefore never run.
        <[()]>::len(&[$($crate::count!(@unit $x)),*])
    };
}

pub fn my_split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    assert!(mid <= len, "mid must be <= len");
    // SAFETY: `mid <= len` was just asserted, so [0, mid) and [mid, len) are both in bounds.
    // They are disjoint, so the two `&mut` slices never alias. Both derive from `slice`, whose
    // exclusive borrow lasts for the returned lifetime.
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

pub fn sum_via_pointer(values: &[i32]) -> i32 {
    let ptr = values.as_ptr();
    let mut sum = 0;
    for i in 0..values.len() {
        // SAFETY: `i < values.len()`, and a slice's pointer is valid and aligned for its whole length.
        sum += unsafe { *ptr.add(i) };
    }
    sum
}

/// # Safety
/// `ptr` must be non-null, aligned, and point to at least `idx + 1` initialised `i32`s.
pub unsafe fn read_at(ptr: *const i32, idx: usize) -> i32 {
    // SAFETY: the caller upholds the contract documented above.
    unsafe { *ptr.add(idx) }
}

pub fn safe_read(values: &[i32], idx: usize) -> Option<i32> {
    if idx < values.len() {
        // SAFETY: `idx` is in bounds of a live slice, whose pointer is non-null and aligned.
        Some(unsafe { read_at(values.as_ptr(), idx) })
    } else {
        None
    }
}

pub fn reverse_in_place_raw(values: &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();
    for i in 0..len / 2 {
        // SAFETY: `i < len / 2` implies `i` and `len - 1 - i` are distinct, in-bounds indices.
        unsafe { std::ptr::swap(ptr.add(i), ptr.add(len - 1 - i)) };
    }
}
