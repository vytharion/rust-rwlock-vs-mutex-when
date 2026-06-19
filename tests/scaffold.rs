use rwlock_vs_mutex_when::time_it;

#[test]
fn scaffold_compiles_and_times() {
    let result = time_it(|| (10, 5));
    assert_eq!(result.reads, 10);
    assert_eq!(result.writes, 5);
    assert!(result.elapsed.as_nanos() > 0);
}

#[test]
fn throughput_is_positive() {
    let result = time_it(|| {
        std::thread::sleep(std::time::Duration::from_millis(5));
        (100, 0)
    });
    assert!(result.throughput_per_sec() > 0.0);
}
