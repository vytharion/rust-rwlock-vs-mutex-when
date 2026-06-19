//! Lesson 4 — `tokio::sync::Mutex` and `tokio::sync::RwLock`.
//!
//! The async variants exist for one reason: their guards (`MutexGuard`,
//! `RwLockReadGuard`, `RwLockWriteGuard`) are `Send`, which means you can
//! HOLD a guard across an `.await` point without making your future `!Send`.
//!
//! Cost: every acquire becomes an `.await`, which means a poll + a wake-up
//! cycle through the runtime. On uncontended fast paths the tokio versions
//! are ~10x slower than `std::sync`. On contended paths they don't park the
//! OS thread, so the executor can keep doing other work.
//!
//! Heuristic:
//! - You never `.await` while holding the guard? → use `std::sync::Mutex`.
//! - You DO `.await` while holding the guard? → use `tokio::sync::Mutex`.

use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{Mutex as AsyncMutex, RwLock as AsyncRwLock};
use tokio::task::JoinSet;
use tokio::time::{sleep, Duration};

const TASKS: usize = 32;
const ROUNDS: u64 = 5_000;

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    println!("== tokio::sync::Mutex ==");
    bench_async_mutex().await;
    println!();
    println!("== tokio::sync::RwLock ==");
    bench_async_rwlock().await;
    println!();
    println!("== guard held across .await ==");
    held_across_await().await;
}

async fn bench_async_mutex() {
    let counter = Arc::new(AsyncMutex::new(0u64));
    let start = Instant::now();
    let mut set = JoinSet::new();
    for _ in 0..TASKS {
        let c = Arc::clone(&counter);
        set.spawn(async move {
            for _ in 0..ROUNDS {
                let mut g = c.lock().await;
                *g += 1;
            }
        });
    }
    while let Some(r) = set.join_next().await {
        r.expect("task panicked");
    }
    let elapsed = start.elapsed();
    let final_value = *counter.lock().await;
    let total = TASKS as u64 * ROUNDS;
    println!("tasks   : {}", TASKS);
    println!("rounds  : {}", ROUNDS);
    println!("final   : {} (expected {})", final_value, total);
    println!("elapsed : {:?}", elapsed);
    println!("ops/s   : {:.0}", total as f64 / elapsed.as_secs_f64());
}

async fn bench_async_rwlock() {
    let cache = Arc::new(AsyncRwLock::new(vec![0u64; 128]));
    let start = Instant::now();
    let mut set = JoinSet::new();
    // 30 readers, 2 writers — clear read-heavy split.
    for tid in 0..30 {
        let c = Arc::clone(&cache);
        set.spawn(async move {
            let mut acc = 0u64;
            for _ in 0..ROUNDS {
                let g = c.read().await;
                acc = acc.wrapping_add(g[tid % g.len()]);
            }
            std::hint::black_box(acc);
        });
    }
    for _ in 0..2 {
        let c = Arc::clone(&cache);
        set.spawn(async move {
            for i in 0..ROUNDS {
                let mut g = c.write().await;
                let len = g.len();
                let idx = (i as usize) % len;
                g[idx] = g[idx].wrapping_add(1);
            }
        });
    }
    while let Some(r) = set.join_next().await {
        r.expect("task panicked");
    }
    let elapsed = start.elapsed();
    let total = 32u64 * ROUNDS;
    println!("readers : 30 / writers : 2");
    println!("rounds  : {}", ROUNDS);
    println!("elapsed : {:?}", elapsed);
    println!("ops/s   : {:.0}", total as f64 / elapsed.as_secs_f64());
}

async fn held_across_await() {
    // Demonstrates: tokio::sync::Mutex lets you do this; std::sync::Mutex
    // would make the future !Send because MutexGuard is not Send.
    let m = Arc::new(AsyncMutex::new(String::from("hello")));
    let m2 = Arc::clone(&m);
    let handle = tokio::spawn(async move {
        let mut g = m2.lock().await;
        // Pretend we're calling an async I/O function while holding the lock.
        sleep(Duration::from_millis(5)).await;
        g.push_str(", world");
    });
    handle.await.expect("task panicked");
    println!("after held-across-await : {:?}", *m.lock().await);
}
