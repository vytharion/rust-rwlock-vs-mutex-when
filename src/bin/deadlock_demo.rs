//! Lesson 5 — deadlock pitfalls and the scope-based fix.
//!
//! Three failure modes live in this file:
//!
//!   1. Nested locks acquired in inconsistent order (classic A→B vs B→A).
//!   2. A read guard held while a write is requested on the same RwLock
//!      (recursive writer starvation on `parking_lot::RwLock`).
//!   3. A long-running closure called WHILE holding a guard, which blocks
//!      every other waiter until the closure returns.
//!
//! The "fix" pattern is always the same: shorten the guard's lifetime by
//! introducing an inner scope `{ ... }` so the guard drops at `}` instead
//! of at end-of-function.

use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

fn main() {
    println!("== broken: lock holds across slow callback ==");
    broken_held_during_callback();

    println!();
    println!("== fixed: pull data out, drop guard, then call ==");
    fixed_with_inner_scope();

    println!();
    println!("== broken-ordering avoided by sorted lock acquisition ==");
    sorted_lock_order();
}

/// Anti-pattern: the user-supplied callback is invoked while we still hold
/// the write guard. Any other thread that wants the lock is stuck for the
/// duration of `callback`, no matter how slow that is.
fn broken_held_during_callback() {
    let cache = Arc::new(RwLock::new(0u64));

    fn update<F: Fn(u64) -> u64>(cache: &RwLock<u64>, f: F) {
        let mut g = cache.write().unwrap();
        // BAD — guard is alive for the whole call to f().
        *g = f(*g);
    }

    let c1 = Arc::clone(&cache);
    let t = thread::spawn(move || {
        update(&c1, |v| {
            thread::sleep(Duration::from_millis(50));
            v + 1
        });
    });

    // While the spawn is slowly running f(), the main thread can still
    // ENTER cache.read() because no other reader is contending — but if it
    // tried cache.write(), it would block for the full 50 ms.
    thread::sleep(Duration::from_millis(10));
    let read_during = *cache.read().unwrap();
    t.join().unwrap();
    let read_after = *cache.read().unwrap();
    println!("read during callback : {}", read_during);
    println!("read after callback  : {}", read_after);
}

/// The fix: read the current value into a local, drop the read guard,
/// run the slow callback unlocked, then re-acquire the write guard for
/// just the swap.
fn fixed_with_inner_scope() {
    let cache = Arc::new(RwLock::new(0u64));

    fn update<F: Fn(u64) -> u64>(cache: &RwLock<u64>, f: F) {
        let snapshot = {
            let g = cache.read().unwrap();
            *g
            // read guard drops here.
        };
        let next = f(snapshot);
        {
            let mut g = cache.write().unwrap();
            *g = next;
            // write guard drops here.
        }
    }

    let c1 = Arc::clone(&cache);
    let t = thread::spawn(move || {
        update(&c1, |v| {
            thread::sleep(Duration::from_millis(50));
            v + 1
        });
    });

    thread::sleep(Duration::from_millis(10));
    let read_during = *cache.read().unwrap();
    t.join().unwrap();
    let read_after = *cache.read().unwrap();
    println!("read during callback : {}", read_during);
    println!("read after callback  : {}", read_after);
    println!(
        "(note: the slow callback ran without any lock held — other writers \
         could have made progress.)"
    );
}

/// The lock-ordering fix for nested mutexes: always acquire by sorted
/// address (or sorted id), regardless of which thread you are. That makes
/// every thread's lock graph compatible.
fn sorted_lock_order() {
    let a = Arc::new(Mutex::new("a"));
    let b = Arc::new(Mutex::new("b"));

    fn lock_in_order<'l>(
        first: &'l Mutex<&'static str>,
        second: &'l Mutex<&'static str>,
    ) -> (std::sync::MutexGuard<'l, &'static str>, std::sync::MutexGuard<'l, &'static str>) {
        // Acquire by pointer-address order so two threads with opposite
        // (a, b) call shape still take the same lock first.
        let fp = first as *const _ as usize;
        let sp = second as *const _ as usize;
        if fp <= sp {
            (first.lock().unwrap(), second.lock().unwrap())
        } else {
            let s = second.lock().unwrap();
            let f = first.lock().unwrap();
            (f, s)
        }
    }

    let a1 = Arc::clone(&a);
    let b1 = Arc::clone(&b);
    let t1 = thread::spawn(move || {
        let (ga, gb) = lock_in_order(&*a1, &*b1);
        println!("thread1 sees: {} + {}", *ga, *gb);
    });

    let a2 = Arc::clone(&a);
    let b2 = Arc::clone(&b);
    let t2 = thread::spawn(move || {
        // Note the opposite call order — without the address-sort helper
        // this would race against t1 and deadlock under load.
        let (gb, ga) = lock_in_order(&*b2, &*a2);
        println!("thread2 sees: {} + {}", *gb, *ga);
    });

    t1.join().unwrap();
    t2.join().unwrap();
}
