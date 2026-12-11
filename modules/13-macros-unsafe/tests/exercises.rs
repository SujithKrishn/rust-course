use m13_macros_unsafe::exercises::*;
use m13_macros_unsafe::{count, hashmap, max_of};
use std::collections::HashMap;

// -------------------------------------------------------------------- macros

#[test]
fn max_of_numbers() {
    assert_eq!(max_of!(7), 7);
    assert_eq!(max_of!(1, 5, 3), 5);
    assert_eq!(max_of!(9, 2), 9);
    assert_eq!(max_of!(1, 2, 3, 4, 5, 4, 3,), 5); // trailing comma
    assert_eq!(max_of!(-1, -5), -1);
}

#[test]
fn max_of_other_types() {
    assert_eq!(max_of!(1.5, 2.5, 0.5), 2.5);
    assert_eq!(max_of!("apple", "pear", "fig"), "pear");
    assert_eq!(max_of!('a', 'z', 'm'), 'z');
}

#[test]
fn max_of_evaluates_each_argument_once() {
    let mut calls = 0;
    let mut next = |n: i32| {
        calls += 1;
        n
    };
    let m = max_of!(next(3), next(9), next(4));
    assert_eq!(m, 9);
    assert_eq!(calls, 3);
}

#[test]
#[allow(unused_variables)] // the unsolved placeholder macro ignores its later arguments
fn max_of_accepts_expressions() {
    let (a, b) = (3, 4);
    assert_eq!(max_of!(a * a, b + 100, 50 - 1), 104);
}

#[test]
fn hashmap_macro() {
    let m = hashmap! { "one" => 1, "two" => 2, "three" => 3 };
    assert_eq!(m.len(), 3);
    assert_eq!(m["two"], 2);

    let trailing = hashmap! { 1 => "a", 2 => "b", };
    assert_eq!(trailing[&2], "b");

    let empty: HashMap<String, i32> = hashmap! {};
    assert!(empty.is_empty());

    let computed = hashmap! { format!("k{}", 1) => 1 + 1 };
    assert_eq!(computed["k1"], 2);
}

#[test]
fn count_macro() {
    assert_eq!(count!(), 0);
    assert_eq!(count!(1), 1);
    assert_eq!(count!("a", "b", "c"), 3);
    assert_eq!(count!(1, 2, 3, 4, 5, 6, 7, 8,), 8);
}

#[test]
#[allow(unused_mut, unused_assignments)] // a correct `count!` never runs the assignment
fn count_does_not_evaluate_its_arguments() {
    let mut touched = false;
    let n = count!(
        {
            touched = true;
            1
        },
        2
    );
    assert_eq!(n, 2);
    assert!(!touched, "count! must not run the expressions");
}

// -------------------------------------------------------------------- unsafe

#[test]
fn split_at_mut_halves_are_independent() {
    let mut v = [1, 2, 3, 4, 5];
    let (left, right) = my_split_at_mut(&mut v, 2);
    assert_eq!(left, [1, 2]);
    assert_eq!(right, [3, 4, 5]);
    left[0] = 10;
    right[2] = 50;
    std::mem::swap(&mut left[1], &mut right[0]);
    assert_eq!(v, [10, 3, 2, 4, 50]);
}

#[test]
fn split_at_mut_boundaries() {
    let mut v = [1, 2, 3];
    let (a, b) = my_split_at_mut(&mut v, 0);
    assert!(a.is_empty());
    assert_eq!(b, [1, 2, 3]);
    let (a, b) = my_split_at_mut(&mut v, 3);
    assert_eq!(a, [1, 2, 3]);
    assert!(b.is_empty());
    let mut empty: [i32; 0] = [];
    let (a, b) = my_split_at_mut(&mut empty, 0);
    assert!(a.is_empty() && b.is_empty());
}

#[test]
#[should_panic(expected = "mid")]
fn split_at_mut_checks_bounds() {
    let mut v = [1, 2, 3];
    let _ = my_split_at_mut(&mut v, 4);
}

#[test]
fn pointer_sum() {
    assert_eq!(sum_via_pointer(&[]), 0);
    assert_eq!(sum_via_pointer(&[5]), 5);
    assert_eq!(sum_via_pointer(&[1, 2, 3, 4]), 10);
    assert_eq!(sum_via_pointer(&[-5, 5, -10]), -10);
}

#[test]
fn checked_and_unchecked_reads() {
    let v = [10, 20, 30];
    assert_eq!(safe_read(&v, 0), Some(10));
    assert_eq!(safe_read(&v, 2), Some(30));
    assert_eq!(safe_read(&v, 3), None);
    assert_eq!(safe_read(&[], 0), None);
    // SAFETY: index 1 is in bounds of `v`.
    assert_eq!(unsafe { read_at(v.as_ptr(), 1) }, 20);
}

#[test]
fn raw_reverse() {
    let mut v = [1, 2, 3, 4, 5];
    reverse_in_place_raw(&mut v);
    assert_eq!(v, [5, 4, 3, 2, 1]);
    let mut even = [1, 2, 3, 4];
    reverse_in_place_raw(&mut even);
    assert_eq!(even, [4, 3, 2, 1]);
    let mut one = [9];
    reverse_in_place_raw(&mut one);
    assert_eq!(one, [9]);
    let mut none: [i32; 0] = [];
    reverse_in_place_raw(&mut none);
}
