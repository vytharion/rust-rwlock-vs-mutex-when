//! Shared utilities for the worked examples.
//!
//! Each binary in `src/bin/` demonstrates one specific scenario. This lib
//! crate exposes a tiny `Workload` helper used by both the binaries and
//! the criterion benchmark to keep timing logic consistent.

use std::time::{Duration, Instant};

/// Result of a workload run.
#[derive(Debug, Clone, Copy)]
pub struct WorkloadResult {
    pub elapsed: Duration,
    pub reads: u64,
    pub writes: u64,
}

impl WorkloadResult {
    pub fn throughput_per_sec(&self) -> f64 {
        let ops = (self.reads + self.writes) as f64;
        ops / self.elapsed.as_secs_f64()
    }
}

/// Run a closure and measure wall-clock time.
pub fn time_it<F: FnOnce() -> (u64, u64)>(f: F) -> WorkloadResult {
    let start = Instant::now();
    let (reads, writes) = f();
    WorkloadResult {
        elapsed: start.elapsed(),
        reads,
        writes,
    }
}
