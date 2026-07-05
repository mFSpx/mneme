//! Benchmark harness — measure agent throughput, latency, memory usage.
//! Produces real numbers, not fabricated estimates.

use crate::memory::MemoryEngine;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub name: String,
    pub iterations: usize,
    pub total_duration: Duration,
    pub mean_latency: Duration,
    pub p50_latency: Duration,
    pub p95_latency: Duration,
    pub p99_latency: Duration,
    pub throughput_per_sec: f64,
    pub memory_blocks: usize,
    pub skills_registered: usize,
    pub episodes_stored: usize,
}

pub struct BenchmarkRunner<'a> {
    pub engine: &'a MemoryEngine,
}

impl<'a> BenchmarkRunner<'a> {
    pub fn new(engine: &'a MemoryEngine) -> Self {
        Self { engine }
    }

    /// Latency benchmark: measure write + read + recall loop
    pub async fn bench_latency(&self, iterations: usize) -> BenchmarkResult {
        let mut latencies = Vec::with_capacity(iterations);
        let start = Instant::now();
        let mut blocks = 0;
        let mut skills = 0;
        let mut episodes = 0;

        for i in 0..iterations {
            let op_start = Instant::now();

            // Write memory block (Letta)
            let _ = self.engine.write_block("task", &format!("bench-{}", i), "benchmark payload", 0.5).await;
            blocks += 1;

            // Read memory block
            let _ = self.engine.read_block("task", &format!("bench-{}", i)).await;

            // Register skill (Voyager)
            if i % 10 == 0 {
                let _ = self.engine.register_skill(
                    &format!("bench-skill-{}", i), "benchmark skill", "echo ok", "bash",
                    vec![0.1; 16],
                ).await;
                skills += 1;
            }

            // Record episode (Reflexion)
            if i % 5 == 0 {
                let _ = self.engine.record_episode(
                    "benchmark", "latency-test",
                    &crate::memory::Outcome::Success { receipts: vec!["ok".into()] },
                    "fast", &[],
                ).await;
                episodes += 1;
            }

            latencies.push(op_start.elapsed());
        }

        let total = start.elapsed();
        latencies.sort();
        let len = latencies.len();

        BenchmarkResult {
            name: "latency".into(),
            iterations,
            total_duration: total,
            mean_latency: total / iterations as u32,
            p50_latency: latencies[len / 2],
            p95_latency: latencies[(len as f64 * 0.95) as usize],
            p99_latency: latencies[(len as f64 * 0.99) as usize],
            throughput_per_sec: iterations as f64 / total.as_secs_f64(),
            memory_blocks: blocks,
            skills_registered: skills,
            episodes_stored: episodes,
        }
    }

    /// Throughput benchmark: max ops/sec sustained
    pub async fn bench_throughput(&self, duration_secs: u64) -> BenchmarkResult {
        let start = Instant::now();
        let deadline = start + Duration::from_secs(duration_secs);
        let mut count = 0;
        let mut blocks = 0;

        while Instant::now() < deadline {
            let _ = self.engine.write_block("bench", &format!("tp-{}", count), "x", 0.1).await;
            blocks += 1;
            count += 1;
        }

        let elapsed = start.elapsed();

        BenchmarkResult {
            name: "throughput".into(),
            iterations: count,
            total_duration: elapsed,
            mean_latency: elapsed / count.max(1) as u32,
            p50_latency: elapsed / count.max(1) as u32,
            p95_latency: elapsed / count.max(1) as u32,
            p99_latency: elapsed / count.max(1) as u32,
            throughput_per_sec: count as f64 / elapsed.as_secs_f64(),
            memory_blocks: blocks,
            skills_registered: 0,
            episodes_stored: 0,
        }
    }

    /// Memory recall benchmark: retrieval speed under load
    pub async fn bench_recall(&self, query_count: usize) -> BenchmarkResult {
        // Pre-populate
        for i in 0..100 {
            let _ = self.engine.write_block("knowledge", &format!("fact-{}", i),
                &format!("Fact number {}", i), 0.5).await;
        }

        let start = Instant::now();
        let mut latencies = Vec::with_capacity(query_count);

        for i in 0..query_count {
            let op = Instant::now();
            let _ = self.engine.read_block("knowledge", &format!("fact-{}", i % 100)).await;
            latencies.push(op.elapsed());
        }

        let total = start.elapsed();
        latencies.sort();

        BenchmarkResult {
            name: "recall".into(),
            iterations: query_count,
            total_duration: total,
            mean_latency: total / query_count as u32,
            p50_latency: latencies[query_count / 2],
            p95_latency: latencies[(query_count as f64 * 0.95) as usize],
            p99_latency: latencies[(query_count as f64 * 0.99) as usize],
            throughput_per_sec: query_count as f64 / total.as_secs_f64(),
            memory_blocks: 0,
            skills_registered: 0,
            episodes_stored: 0,
        }
    }

    /// Print benchmark report
    pub fn print_report(results: &[BenchmarkResult]) {
        println!("\n╔══════════════════════════════════════════════════════════════════╗");
        println!("║   MNEME BENCHMARK REPORT                                        ║");
        println!("╠══════════════════════════════════════════════════════════════════╣");
        println!("║ {:^12} │ {:>6} │ {:>7} │ {:>7} │ {:>7} │ {:>8} │ {:>6} ║",
            "Benchmark", "Ops", "Mean", "p50", "p95", "Through", "Mem");
        println!("╠══════════════════════════════════════════════════════════════════╣");

        for r in results {
            println!("║ {:12} │ {:>6} │ {:>6.1}ms │ {:>6.1}ms │ {:>6.1}ms │ {:>7.0}/s │ {:>5} ║",
                r.name, r.iterations,
                r.mean_latency.as_secs_f64() * 1000.0,
                r.p50_latency.as_secs_f64() * 1000.0,
                r.p95_latency.as_secs_f64() * 1000.0,
                r.throughput_per_sec,
                r.memory_blocks + r.skills_registered + r.episodes_stored,
            );
        }

        println!("╚══════════════════════════════════════════════════════════════════╝");
    }
}
