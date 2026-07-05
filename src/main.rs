//! Mneme — Metacognitive Agent
//! Synthesis: Voyager + Reflexion + MARS + Letta on SurrealDB
//!
//! Usage: cargo run -- [ablations|benchmarks|live-test|quick]

mod memory;
mod ablation;
mod benchmark;
mod agent;
mod audit;
mod llm;
mod executor;

use memory::MemoryEngine;
use ablation::AblationRunner;
use benchmark::BenchmarkRunner;
use agent::{Agent, LiveTest};
use std::time::Duration;
use surrealdb::engine::any::connect;
use surrealdb::opt::auth::Root;

async fn new_engine() -> surrealdb::Result<MemoryEngine> {
    let db = connect("ws://localhost:8000").await?;
    db.use_ns("test").use_db("test").await?;
    db.signin(Root { username: "root".to_string(), password: "root".to_string() }).await?;
    // Fresh tables for each run mode
    let _ = db.query("REMOVE TABLE memory_blocks;").await;
    let _ = db.query("REMOVE TABLE skills;").await;
    let _ = db.query("REMOVE TABLE episodes;").await;
    let _ = db.query("REMOVE TABLE curriculum;").await;
    let engine = MemoryEngine::new(db);
    engine.init_schema().await?;
    Ok(engine)
}

#[tokio::main]
async fn main() -> surrealdb::Result<()> {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "quick".to_string());
    println!("🧠 Mneme v0.2 — Voyager+Reflexion+MARS+Letta on SurrealDB\n");

    let engine = new_engine().await?;
    println!("✅ Schema initialized\n");

    match mode.as_str() {
        "ablations" => run_ablations(&engine).await,
        "benchmarks" => run_benchmarks(&engine).await,
        "live-test" => run_live_test(engine).await,
        _ => run_quick_demo(engine).await,
    }
    Ok(())
}

async fn run_quick_demo(engine: MemoryEngine) {
    println!("=== QUICK DEMO ===\n");

    // 1. Letta: Self-editable persona
    engine.edit_persona(
        "I am Mneme. I learn from every failure. I verify every claim. \
         My memory decays unless reinforced. I build skills, not prompts. \
         I run on SurrealDB. I answer to Indy."
    ).await.unwrap();
    let persona = engine.read_block("persona", "self").await.unwrap();
    println!("📝 Persona: {}", persona.unwrap_or_default());

    // 2. Voyager: Register skills
    for i in 1..=5 {
        engine.register_skill(
            &format!("skill-{}", i),
            &format!("Test skill {}", i),
            &format!("echo 'executing skill {}'", i),
            "bash",
            vec![0.1 * i as f32; 16],
        ).await.unwrap();
    }
    println!("🔧 5 skills registered");

    // 3. Voyager: Curriculum
    engine.add_goal("Implement vector search", 0.7, 0.9).await.unwrap();
    engine.add_goal("Wire Bonsai 8B for reflection", 0.5, 0.8).await.unwrap();
    engine.add_goal("Build verification harness", 0.8, 0.95).await.unwrap();
    println!("🎯 3 curriculum goals set");

    // 4. Ablation study — SKIPPED (needs real LLM wiring in ablation.rs)
    println!("⏭️  Ablation study skipped (todo! — wire real LLM)");

    // 5. Agent cycles with REAL Bonsai calls
    let mut agent = Agent::new(engine, "mneme-demo");
    for i in 1..=5 {
        println!("\n--- Cycle {}: demo-task-{} ---", i, i);
        let result = agent.cycle(&format!("demo-task-{}", i)).await;
        let icon = if matches!(result.outcome, memory::Outcome::Success { .. }) { "✅" } else { "❌" };
        println!("{icon} Cycle {}: {} ({:.0}ms)", result.cycle, result.task, result.duration.as_secs_f64() * 1000.0);
        // Show actual Bonsai response
        if let memory::Outcome::Success { ref receipts } = result.outcome {
            println!("   Receipts: {:?}", receipts);
        }
    }
    println!("\n📊 {}", agent.status());
}

async fn run_ablations(engine: &MemoryEngine) {
    println!("=== ABLATION STUDY ===\n");

    // Populate with skills and episodes
    for i in 1..=10 {
        engine.register_skill(&format!("abl-skill-{}", i), "ablation test skill", "echo ok", "bash", vec![0.1; 16]).await.unwrap();
    }
    for i in 1..=5 {
        engine.record_episode("ablation-test", "setup", &memory::Outcome::Success { receipts: vec!["ok".into()] }, "baseline", &[]).await.unwrap();
    }

    let runner = AblationRunner::new(engine);
    let tasks: Vec<String> = (1..=20).map(|i| format!("ablation-task-{}", i)).collect();
    let results = runner.run_ablations(&tasks).await;
    AblationRunner::print_ablation_table(&results);
}

async fn run_benchmarks(engine: &MemoryEngine) {
    println!("=== BENCHMARKS ===\n");

    let runner = BenchmarkRunner::new(engine);

    println!("Running latency benchmark (50 iterations)...");
    let latency = runner.bench_latency(50).await;

    println!("Running throughput benchmark (5 seconds)...");
    let throughput = runner.bench_throughput(5).await;

    println!("Running recall benchmark (100 queries)...");
    let recall = runner.bench_recall(100).await;

    BenchmarkRunner::print_report(&[latency, throughput, recall]);
}

async fn run_live_test(engine: MemoryEngine) {
    println!("=== LIVE TEST (30 minute) ===\n");

    // Bootstrap
    engine.edit_persona("I am Mneme on live test. I track every cycle. I report honestly.").await.unwrap();

    for i in 1..=20 {
        engine.register_skill(&format!("live-skill-{}", i), "live test skill", "echo ok", "bash", vec![0.1; 16]).await.unwrap();
    }
    for g in &["Process data", "Learn pattern", "Verify output", "Optimize loop", "Self-improve"] {
        engine.add_goal(g, 0.5, 0.7).await.unwrap();
    }

    let tasks: Vec<String> = (1..=10).map(|i| format!("live-task-{}", i)).collect();
    let agent = Agent::new(engine, "mneme-live");
    let mut test = LiveTest::new(agent, Duration::from_secs(1800), Duration::from_secs(5), tasks);

    test.run().await;
}
