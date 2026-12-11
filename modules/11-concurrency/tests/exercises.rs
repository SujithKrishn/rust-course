use m11_concurrency::exercises::*;

#[test]
fn parallel_sum_matches_sequential() {
    let data: Vec<u64> = (1..=10_000).collect();
    let expected: u64 = data.iter().sum();
    for threads in [0, 1, 2, 3, 7, 16, 64] {
        assert_eq!(parallel_sum(&data, threads), expected, "threads = {threads}");
    }
}

#[test]
fn parallel_sum_edge_cases() {
    assert_eq!(parallel_sum(&[], 4), 0);
    assert_eq!(parallel_sum(&[42], 4), 42);
    assert_eq!(parallel_sum(&[1, 2, 3], 2), 6);
}

#[test]
fn mutex_counter_has_no_lost_updates() {
    assert_eq!(count_with_mutex(8, 2_000), 16_000);
    assert_eq!(count_with_mutex(1, 10), 10);
    assert_eq!(count_with_mutex(0, 10), 0);
    assert_eq!(count_with_mutex(4, 0), 0);
}

#[test]
fn atomic_counter_has_no_lost_updates() {
    assert_eq!(count_with_atomic(8, 5_000), 40_000);
    assert_eq!(count_with_atomic(0, 10), 0);
    assert_eq!(count_with_atomic(3, 0), 0);
}

#[test]
fn pipeline_squares_in_order() {
    assert_eq!(pipeline(vec![1, 2, 3, 4]), vec![1, 4, 9, 16]);
    assert_eq!(pipeline(vec![-3, 0, 5]), vec![9, 0, 25]);
    assert_eq!(pipeline(vec![]), Vec::<i32>::new());
    let many: Vec<i32> = (0..500).collect();
    let expected: Vec<i32> = many.iter().map(|n| n * n).collect();
    assert_eq!(pipeline(many), expected);
}

#[test]
fn word_counts_merge_across_chunks() {
    let chunks = vec![
        "the quick brown fox".to_string(),
        "The lazy dog and THE fox".to_string(),
        String::new(),
        "dog".to_string(),
    ];
    let counts = parallel_word_count(chunks);
    assert_eq!(counts["the"], 3);
    assert_eq!(counts["fox"], 2);
    assert_eq!(counts["dog"], 2);
    assert_eq!(counts["quick"], 1);
    assert_eq!(counts.len(), 7); // the quick brown fox lazy dog and
    assert!(parallel_word_count(vec![]).is_empty());
}

#[test]
fn worker_pool_processes_every_job_exactly_once() {
    let jobs: Vec<u64> = (1..=100).collect();
    let expected: Vec<u64> = jobs.iter().map(|n| n * n).collect();
    for workers in [0, 1, 4, 16] {
        assert_eq!(pool_square(jobs.clone(), workers), expected, "workers = {workers}");
    }
    assert_eq!(pool_square(vec![], 3), Vec::<u64>::new());
    assert_eq!(pool_square(vec![5, 5, 5], 2), vec![25, 25, 25]); // duplicates are kept
}
