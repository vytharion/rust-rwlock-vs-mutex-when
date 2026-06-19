//! Lesson 2 — `std::sync::RwLock` for a read-heavy configuration cache.
//!
//! Sixteen reader threads check a feature flag in a hot loop. One writer
//! thread flips the flag every 50 ms. Readers should run in parallel:
//! `RwLock::read` only blocks against the writer, not against other readers.

use rwlock_vs_mutex_when::time_it;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

const READER_THREADS: usize = 16;
const TEST_DURATION_MS: u64 = 500;
const WRITER_INTERVAL_MS: u64 = 50;

#[derive(Debug, Default, Clone)]
struct Config {
    flags: HashMap<String, bool>,
    version: u64,
}

fn main() {
    let mut initial = Config::default();
    initial.flags.insert("dark_mode".into(), true);
    initial.flags.insert("beta_search".into(), false);

    let config = Arc::new(RwLock::new(initial));
    let stop_at = Instant::now() + Duration::from_millis(TEST_DURATION_MS);

    let result = time_it(|| {
        let mut reader_handles = Vec::with_capacity(READER_THREADS);
        for tid in 0..READER_THREADS {
            let cfg = Arc::clone(&config);
            reader_handles.push(thread::spawn(move || {
                let mut my_reads: u64 = 0;
                while Instant::now() < stop_at {
                    let guard = cfg.read().expect("rwlock poisoned");
                    let _flag = guard.flags.get("dark_mode").copied().unwrap_or(false);
                    let _v = guard.version;
                    drop(guard);
                    my_reads += 1;
                }
                (tid, my_reads)
            }));
        }

        let writer_cfg = Arc::clone(&config);
        let writer = thread::spawn(move || {
            let mut my_writes: u64 = 0;
            while Instant::now() < stop_at {
                {
                    let mut guard = writer_cfg.write().expect("rwlock poisoned");
                    let current = guard.flags.get("dark_mode").copied().unwrap_or(false);
                    guard.flags.insert("dark_mode".into(), !current);
                    guard.version += 1;
                }
                thread::sleep(Duration::from_millis(WRITER_INTERVAL_MS));
                my_writes += 1;
            }
            my_writes
        });

        let mut total_reads: u64 = 0;
        for h in reader_handles {
            let (_tid, reads) = h.join().expect("reader panicked");
            total_reads += reads;
        }
        let total_writes = writer.join().expect("writer panicked");
        (total_reads, total_writes)
    });

    let final_version = config.read().unwrap().version;

    println!("reader threads    : {}", READER_THREADS);
    println!("test duration     : {} ms", TEST_DURATION_MS);
    println!("writer interval   : {} ms", WRITER_INTERVAL_MS);
    println!("final version     : {}", final_version);
    println!("total reads       : {}", result.reads);
    println!("total writes      : {}", result.writes);
    println!("read throughput   : {:.0} reads/s", result.reads as f64 / result.elapsed.as_secs_f64());
}
