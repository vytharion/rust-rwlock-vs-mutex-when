//! Lesson 3 — sweep the read/write ratio and find the crossover point.
//!
//! For each ratio (read percent of total ops), we run two workloads against
//! the same data — once behind `Mutex`, once behind `RwLock` — using 16
//! worker threads and 50_000 ops/worker. We print throughput side by side.
//!
//! On most multi-core machines the crossover lands somewhere between 80%
//! and 95% reads: below that, `Mutex` is competitive (the RwLock read path
//! has more bookkeeping); above that, `RwLock`'s parallel readers dominate.

use rwlock_vs_mutex_when::time_it;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

const WORKERS: usize = 16;
const OPS_PER_WORKER: u64 = 50_000;

#[derive(Default)]
struct State {
    counter: u64,
    payload: Vec<u64>,
}

fn impl_mutex(read_pct: u8) -> f64 {
    let state = Arc::new(Mutex::new(State {
        counter: 0,
        payload: vec![0; 64],
    }));
    let result = time_it(|| {
        let mut handles = Vec::with_capacity(WORKERS);
        for tid in 0..WORKERS {
            let s = Arc::clone(&state);
            handles.push(thread::spawn(move || {
                let seed = (tid as u64).wrapping_mul(0x9E3779B97F4A7C15);
                for i in 0..OPS_PER_WORKER {
                    let r = (seed.wrapping_add(i).wrapping_mul(2654435761) % 100) as u8;
                    if r < read_pct {
                        let g = s.lock().expect("poisoned");
                        // Simulate a non-trivial read — sum the payload.
                        let mut acc = g.counter;
                        for v in g.payload.iter() {
                            acc = acc.wrapping_add(*v);
                        }
                        std::hint::black_box(acc);
                    } else {
                        let mut g = s.lock().expect("poisoned");
                        g.counter += 1;
                    }
                }
            }));
        }
        for h in handles {
            h.join().expect("worker panicked");
        }
        let total = WORKERS as u64 * OPS_PER_WORKER;
        let reads = total * read_pct as u64 / 100;
        let writes = total - reads;
        (reads, writes)
    });
    result.throughput_per_sec()
}

fn impl_rwlock(read_pct: u8) -> f64 {
    let state = Arc::new(RwLock::new(State {
        counter: 0,
        payload: vec![0; 64],
    }));
    let result = time_it(|| {
        let mut handles = Vec::with_capacity(WORKERS);
        for tid in 0..WORKERS {
            let s = Arc::clone(&state);
            handles.push(thread::spawn(move || {
                let seed = (tid as u64).wrapping_mul(0x9E3779B97F4A7C15);
                for i in 0..OPS_PER_WORKER {
                    let r = (seed.wrapping_add(i).wrapping_mul(2654435761) % 100) as u8;
                    if r < read_pct {
                        let g = s.read().expect("poisoned");
                        let mut acc = g.counter;
                        for v in g.payload.iter() {
                            acc = acc.wrapping_add(*v);
                        }
                        std::hint::black_box(acc);
                    } else {
                        let mut g = s.write().expect("poisoned");
                        g.counter += 1;
                    }
                }
            }));
        }
        for h in handles {
            h.join().expect("worker panicked");
        }
        let total = WORKERS as u64 * OPS_PER_WORKER;
        let reads = total * read_pct as u64 / 100;
        let writes = total - reads;
        (reads, writes)
    });
    result.throughput_per_sec()
}

fn main() {
    println!("read% | Mutex ops/s | RwLock ops/s | winner");
    println!("------|-------------|--------------|-------");

    let ratios = [50u8, 70, 80, 90, 95, 99];
    for r in ratios {
        // Run each twice and keep the better number — JIT / cache warmup.
        let m_a = impl_mutex(r);
        let m_b = impl_mutex(r);
        let m = m_a.max(m_b);
        let rw_a = impl_rwlock(r);
        let rw_b = impl_rwlock(r);
        let rw = rw_a.max(rw_b);
        let winner = if rw > m { "RwLock" } else { "Mutex" };
        println!(
            "{:>4}% | {:>11.0} | {:>12.0} | {}",
            r, m, rw, winner
        );
    }
    println!();
    println!("Crossover is machine-dependent. On a 10-core M-series Mac the");
    println!("RwLock pulls ahead around 90% reads. On a contended 4-core ARM");
    println!("box, expect the crossover closer to 95%.");
}
