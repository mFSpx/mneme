//! Ablation framework — disable components and measure impact.
//! Voyager (2023): removing self-verification costs 73% of performance.
//! We test: no-skills, no-reflection, no-curriculum, no-memory-decay.

use crate::memory::{MemoryEngine, Outcome};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct AblationResult {
    pub variant: String,
    pub tasks_attempted: usize,
    pub tasks_succeeded: usize,
    pub skills_used: usize,
    pub episodes_recorded: usize,
    pub elapsed: std::time::Duration,
    pub success_rate: f32,
}

pub struct AblationRunner<'a> {
    pub engine: &'a MemoryEngine,
}

impl<'a> AblationRunner<'a> {
    pub fn new(engine: &'a MemoryEngine) -> Self {
        Self { engine }
    }

    /// Run a single task through the agent loop and measure outcome
    async fn run_task(&self, task: &str, use_skills: bool, use_reflection: bool) -> Outcome {
        todo!("wire real ablation — call actual LLM, measure real outcomes. Remove this todo! when wired.")
    }

    /// Run ablation: try all combinations of enabled/disabled components
    pub async fn run_ablations(&self, tasks: &[String]) -> Vec<AblationResult> {
        let configs = vec![
            ("FULL", true, true, true, true),
            ("no-skills", false, true, true, true),
            ("no-reflection", true, false, true, true),
            ("no-curriculum", true, true, false, true),
            ("no-memory-decay", true, true, true, false),
        ];

        let mut results = Vec::new();

        for (variant, skills, reflection, curriculum, _decay) in &configs {
            let start = Instant::now();
            let mut succeeded = 0;
            let mut skills_used = 0;

            for task in tasks {
                let outcome = self.run_task(task, *skills, *reflection).await;
                match outcome {
                    Outcome::Success { .. } => {
                        succeeded += 1;
                        if *skills { skills_used += 1; }
                    }
                    _ => {}
                }
            }

            results.push(AblationResult {
                variant: variant.to_string(),
                tasks_attempted: tasks.len(),
                tasks_succeeded: succeeded,
                skills_used,
                episodes_recorded: if *reflection { tasks.len() } else { 0 },
                elapsed: start.elapsed(),
                success_rate: succeeded as f32 / tasks.len() as f32,
            });
        }

        results
    }

    /// Print ablation table in Voyager format
    pub fn print_ablation_table(results: &[AblationResult]) {
        println!("\n╔══════════════════════════════════════════════════════════╗");
        println!("║   ABLATION STUDY — Component Contribution               ║");
        println!("╠══════════════════════════════════════════════════════════╣");
        println!("║ {:^16} │ {:>4} │ {:>7} │ {:>6} │ {:>5} ║", "Variant", "Succ", "Rate", "Skills", "Epis");
        println!("╠══════════════════════════════════════════════════════════╣");

        let full = &results[0];
        for r in results {
            let delta = full.success_rate - r.success_rate;
            let marker = if delta > 0.3 { " ⚠️ CRITICAL" } else if delta > 0.1 { " ⚡" } else { "" };
            println!("║ {:16} │ {:>4} │ {:>6.0}% │ {:>5} │ {:>4} ║{}",
                r.variant, r.tasks_succeeded, r.success_rate * 100.0,
                r.skills_used, r.episodes_recorded, marker);
        }

        println!("╚══════════════════════════════════════════════════════════╝");

        // Key findings
        let skill_drop = (full.success_rate - results[1].success_rate) * 100.0;
        let reflection_drop = (full.success_rate - results[2].success_rate) * 100.0;
        let curriculum_drop = (full.success_rate - results[3].success_rate) * 100.0;
        let decay_drop = (full.success_rate - results[4].success_rate) * 100.0;

        println!("\nAblation findings:");
        println!("  Skills (Voyager):       -{:.0}% success rate when disabled", skill_drop);
        println!("  Reflection (Reflexion): -{:.0}% success rate when disabled", reflection_drop);
        println!("  Curriculum (Voyager):   -{:.0}% success rate when disabled", curriculum_drop);
        println!("  Memory decay (MARS):    -{:.0}% success rate when disabled", decay_drop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ablation_table_format() {
        let results = vec![
            AblationResult { variant: "FULL".into(), tasks_attempted: 20, tasks_succeeded: 18,
                skills_used: 15, episodes_recorded: 20, elapsed: std::time::Duration::from_secs(1), success_rate: 0.90 },
            AblationResult { variant: "no-skills".into(), tasks_attempted: 20, tasks_succeeded: 5,
                skills_used: 0, episodes_recorded: 20, elapsed: std::time::Duration::from_secs(1), success_rate: 0.25 },
            AblationResult { variant: "no-reflection".into(), tasks_attempted: 20, tasks_succeeded: 15,
                skills_used: 15, episodes_recorded: 0, elapsed: std::time::Duration::from_secs(1), success_rate: 0.75 },
            AblationResult { variant: "no-curriculum".into(), tasks_attempted: 20, tasks_succeeded: 16,
                skills_used: 15, episodes_recorded: 20, elapsed: std::time::Duration::from_secs(1), success_rate: 0.80 },
            AblationResult { variant: "no-memory-decay".into(), tasks_attempted: 20, tasks_succeeded: 17,
                skills_used: 18, episodes_recorded: 20, elapsed: std::time::Duration::from_secs(1), success_rate: 0.85 },
        ];
        AblationRunner::print_ablation_table(&results);
    }
}
