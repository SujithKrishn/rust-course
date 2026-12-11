use m08_closures_iterators::exercises::*;

#[test]
fn apply_twice_works() {
    assert_eq!(apply_twice(|x| x + 3, 10), 16);
    assert_eq!(apply_twice(|x| x * x, 3), 81);
    let offset = 100; // closures may capture
    assert_eq!(apply_twice(|x| x - offset, 0), -200);
}

#[test]
fn adders_capture_their_argument() {
    let add5 = make_adder(5);
    let add_neg = make_adder(-2);
    assert_eq!(add5(1), 6);
    assert_eq!(add5(10), 15);
    assert_eq!(add_neg(1), -1);
}

#[test]
fn counters_keep_private_state() {
    let mut a = make_counter();
    let mut b = make_counter();
    assert_eq!(a(), 1);
    assert_eq!(a(), 2);
    assert_eq!(a(), 3);
    assert_eq!(b(), 1); // independent state
    assert_eq!(a(), 4);
}

#[test]
fn composition() {
    let inc_then_double = compose(|x: i32| x + 1, |x: i32| x * 2);
    assert_eq!(inc_then_double(5), 12);
    // Types may change along the way.
    let describe = compose(|n: usize| n * 2, |n: usize| format!("<{n}>"));
    assert_eq!(describe(21), "<42>");
    let len_then_even = compose(str::len, |n| n % 2 == 0);
    assert!(len_then_even("abcd"));
    assert!(!len_then_even("abc"));
}

#[test]
fn even_squares() {
    assert_eq!(sum_of_squares_of_evens(&[1, 2, 3, 4]), 20);
    assert_eq!(sum_of_squares_of_evens(&[1, 3, 5]), 0);
    assert_eq!(sum_of_squares_of_evens(&[]), 0);
    assert_eq!(sum_of_squares_of_evens(&[-2, 2]), 8);
}

#[test]
fn lengths_of_words() {
    assert_eq!(word_lengths("a bb  ccc\tdddd"), vec![1, 2, 3, 4]);
    assert_eq!(word_lengths(""), Vec::<usize>::new());
    assert_eq!(word_lengths("ünï"), vec![5]);
}

#[test]
fn running_totals() {
    assert_eq!(running_total(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
    assert_eq!(running_total(&[5, -5, 5]), vec![5, 0, 5]);
    assert_eq!(running_total(&[]), Vec::<i32>::new());
}

#[test]
fn top_values() {
    assert_eq!(top_n(&[5, 1, 9, 3, 9], 3), vec![9, 9, 5]);
    assert_eq!(top_n(&[1, 2], 5), vec![2, 1]);
    assert_eq!(top_n(&[1, 2, 3], 0), Vec::<i32>::new());
    assert_eq!(top_n(&[], 3), Vec::<i32>::new());
    // The input must not be modified.
    let original = [3, 1, 2];
    let _ = top_n(&original, 2);
    assert_eq!(original, [3, 1, 2]);
}

#[test]
fn dot_products() {
    assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), 32);
    assert_eq!(dot_product(&[1, 2, 3], &[1, 1]), 3); // shorter slice wins
    assert_eq!(dot_product(&[], &[1]), 0);
}

#[test]
fn lazy_fibonacci() {
    let first: Vec<u64> = fib_iter().take(10).collect();
    assert_eq!(first, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    assert_eq!(fib_iter().nth(50), Some(12_586_269_025));
    let even_sum: u64 = fib_iter().take_while(|&n| n < 4_000_000).filter(|n| n % 2 == 0).sum();
    assert_eq!(even_sum, 4_613_732);
}
