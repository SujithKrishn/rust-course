//! The five unsafe superpowers, and how to wrap them in safe APIs.

use std::ffi::{CString, c_char};
use std::mem::MaybeUninit;
use std::slice;

// ---- FFI: declare C functions (edition 2024 requires `unsafe extern`) -------------------------
unsafe extern "C" {
    /// Marked `safe`: any i32 is a valid argument, so callers need no `unsafe`.
    safe fn abs(input: i32) -> i32;
    fn strlen(s: *const c_char) -> usize;
}

// ---- Superpower 3: mutable statics (shown for completeness - prefer atomics!) --------------------
static mut LEGACY_COUNTER: u32 = 0;

fn bump_legacy_counter() {
    // SAFETY: this example is single-threaded, so there are no data races.
    unsafe {
        LEGACY_COUNTER += 1; // direct place access; taking `&LEGACY_COUNTER` is denied in edition 2024
    }
}

// ---- Superpower 4: unsafe traits ---------------------------------------------------------------
/// # Safety
/// Implementors promise that the all-zero bit pattern is a valid value of the type.
unsafe trait Zeroable: Sized {
    fn zeroed() -> Self {
        // SAFETY: guaranteed by the trait contract above.
        unsafe { std::mem::zeroed() }
    }
}

// SAFETY: integers and floats are valid when all bits are zero.
unsafe impl Zeroable for u64 {}
unsafe impl Zeroable for f32 {}

// ---- Superpower 5: unions -----------------------------------------------------------------------
#[repr(C)]
union IntOrFloat {
    int: u32,
    float: f32,
}

// ---- Superpower 2: an unsafe fn with a documented contract ----------------------------------------
/// Read the `idx`th element behind `ptr` without any bounds check.
///
/// # Safety
/// `ptr` must be non-null, aligned, and point to at least `idx + 1` initialised `i32`s.
unsafe fn read_unchecked(ptr: *const i32, idx: usize) -> i32 {
    // SAFETY: forwarded to the caller, per the contract above.
    unsafe { *ptr.add(idx) }
}

/// The safe wrapper: validates the invariant, then makes the unsafe call.
fn read_checked(values: &[i32], idx: usize) -> Option<i32> {
    if idx < values.len() {
        // SAFETY: `idx` is in bounds, and a slice's pointer is valid and aligned.
        Some(unsafe { read_unchecked(values.as_ptr(), idx) })
    } else {
        None
    }
}

/// A safe abstraction over unsafe code: this is how the standard library's `split_at_mut` works.
fn my_split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();
    assert!(mid <= len, "mid must be <= len");
    // SAFETY: the ranges [0, mid) and [mid, len) are in bounds and disjoint, so two
    // `&mut` slices never alias each other.
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

/// Exposing Rust to C: stable symbol name + C calling convention.
#[unsafe(no_mangle)]
pub extern "C" fn add_from_c(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    // 1. Raw pointers: creating is safe, dereferencing is not.
    let mut num = 5;
    let r1 = &raw const num;
    let r2 = &raw mut num;
    // SAFETY: both pointers come from `num`, which is alive, aligned and not otherwise borrowed here.
    unsafe {
        *r2 += 10;
        println!("through raw pointers: {} {}", *r1, *r2);
    }

    // A pointer to an arbitrary address is "valid to create" but certainly not to read:
    let _wild = 0x1234 as *const i32; // never dereference this!

    // 2. Calling C.
    println!("abs(-7) via libc = {}", abs(-7)); // `safe fn`: no unsafe block needed
    let text = CString::new("hello, ffi").unwrap();
    // SAFETY: `text` is a valid NUL-terminated C string that outlives the call.
    let len = unsafe { strlen(text.as_ptr()) };
    println!("strlen = {len}");

    // 2b. Our own unsafe fn, plus its safe wrapper.
    let data = [10, 20, 30];
    println!("{:?} {:?}", read_checked(&data, 1), read_checked(&data, 9));

    // 2c. split_at_mut: two mutable halves of one slice.
    let mut v = [1, 2, 3, 4, 5, 6];
    let (left, right) = my_split_at_mut(&mut v, 2);
    left[0] = 100;
    right[0] = 300;
    println!("{v:?}");

    // 3. Mutable static.
    bump_legacy_counter();
    bump_legacy_counter();
    // SAFETY: single-threaded; copying the value out creates no reference.
    let counter = unsafe { LEGACY_COUNTER };
    println!("legacy counter = {counter}");

    // 4. Unsafe trait.
    println!("zeroed: {} {}", u64::zeroed(), f32::zeroed());

    // 5. Union: reinterpret bits (safe alternative: f32::to_bits).
    let u = IntOrFloat { float: 1.0 };
    // SAFETY: every bit pattern is a valid u32.
    let bits = unsafe { u.int };
    println!("1.0f32 bits = {bits:#010x}  (safe way: {:#010x})", 1.0f32.to_bits());

    // MaybeUninit: initialise piece by piece without UB.
    let mut slot = MaybeUninit::<u32>::uninit();
    slot.write(7);
    // SAFETY: we just initialised it.
    println!("maybe-uninit = {}", unsafe { slot.assume_init() });

    // transmute is a last resort. It is only sound when the bits are a *valid* value of the target.
    #[repr(u8)]
    #[derive(Debug)]
    enum Level {
        Low = 1,
        High = 2,
    }
    // SAFETY: 2 is a declared discriminant of `Level`. (Transmuting 3 would be undefined behaviour!)
    let level = unsafe { std::mem::transmute::<u8, Level>(2) };
    println!("transmuted level = {level:?} / {:?}", Level::Low);
    let _ = Level::High;

    println!("add_from_c(2, 3) = {}", add_from_c(2, 3));
}
