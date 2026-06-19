//! Lesson 1 — shared counter behind `std::sync::Mutex`.
//!
//! Eight worker threads each bump a shared counter 100_000 times. The lock
//! is held only for the duration of the increment, so contention shows up
//! as wall-clock time growing roughly linearly with thread count.

use rwlock_vs_mutex_when::time_it;
use std::sync::{Arc, Mutex};
use std::thread;

const WORKERS: usize = 8;
const INCREMENTS_PER_WORKER: u64 = 100_000;

fn main() {
    let counter = Arc::new(Mutex::new(0u64));

    let result = time_it(|| {
        let mut handles = Vec::with_capacity(WORKERS);
        for _ in 0..WORKERS {
            let c = Arc::clone(&counter);
            handles.push(thread::spawn(move || {
                for _ in 0..INCREMENTS_PER_WORKER {
                    let mut guard = c.lock().expect("mutex poisoned");
                    *guard += 1;
                    // guard drops at end of scope — lock released here.
                }
            }));
        }
        for h in handles {
            h.join().expect("worker panicked");
        }
        let total_writes = WORKERS as u64 * INCREMENTS_PER_WORKER;
        (0, total_writes)
    });

    let final_value = *counter.lock().unwrap();
    let expected = WORKERS as u64 * INCREMENTS_PER_WORKER;

    println!("workers           : {}", WORKERS);
    println!("increments/worker : {}", INCREMENTS_PER_WORKER);
    println!("final value       : {} (expected {})", final_value, expected);
    println!("elapsed           : {:?}", result.elapsed);
    println!("throughput        : {:.0} ops/s", result.throughput_per_sec());

    assert_eq!(final_value, expected, "lost updates — Mutex should serialize all writes");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutex_counter_never_loses_updates() {
        let counter = Arc::new(Mutex::new(0u64));
        let mut handles = Vec::new();
        for _ in 0..4 {
            let c = Arc::clone(&counter);
            handles.push(thread::spawn(move || {
                for _ in 0..1000 {
                    *c.lock().unwrap() += 1;
                }
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(*counter.lock().unwrap(), 4 * 1000);
    }
}
