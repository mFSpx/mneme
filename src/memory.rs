//! Mneme memory module — Voyager skill library + Reflexion episodic critique
//! + Letta self-editable blocks + MARS decay curve
//!
//! All four systems synthesized into one SurrealDB-backed memory engine.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use surrealdb::Surreal;
use surrealdb::engine::any::Any;
use uuid::Uuid;

pub type Db = Surreal<Any>;

// ═══════════════════════════════════════════════════════════════════════
// MEMORY BLOCK (Letta) — self-editable, first-class tool call target
// ═══════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryBlock {
    pub id: String,
    pub kind: String,        // persona | user | task | environment | skill
    pub label: String,
    pub content: String,
    pub importance: f32,     // 0.0-1.0, affects MARS decay rate
    pub access_count: u32,
    pub last_accessed: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub decay_at: Option<DateTime<Utc>>,
    pub parent_id: Option<String>,
}

// ═══════════════════════════════════════════════════════════════════════
// SKILL (Voyager) — executable code, embedding-retrieved, verified
// ═══════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub code: String,
    pub language: String,
    pub embedding: Vec<f32>,
    pub success_count: u32,
    pub failure_count: u32,
    pub last_used: DateTime<Utc>,
    pub verified: bool,         // Voyager's 73% — self-verification passed
    pub dependencies: Vec<String>,
    pub created_from: Option<String>, // Episode ID (Reflexion origin)
}

// ═══════════════════════════════════════════════════════════════════════
// EPISODE (Reflexion) — experience + outcome + linguistic self-critique
// ═══════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Episode {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub task: String,
    pub action: String,
    pub outcome: Outcome,
    pub self_critique: String,
    pub lessons: Vec<String>,
    pub skill_produced: Option<String>,
    pub reinforcement_count: u32,  // MARS: decays without reinforcement
    pub decay_factor: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Outcome {
    Success { receipts: Vec<String> },
    Failure { error: String, root_cause: Option<String> },
    Partial { completed: Vec<String>, blocked: Vec<String> },
}

// ═══════════════════════════════════════════════════════════════════════
// CURRICULUM ENTRY (Voyager) — exploration-maximizing goal
// ═══════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurriculumGoal {
    pub id: String,
    pub goal: String,
    pub difficulty: f32,
    pub prerequisites: Vec<String>,
    pub exploration_value: f32,
    pub attempted: bool,
    pub completed: bool,
    pub score: Option<f32>,
}

// ═══════════════════════════════════════════════════════════════════════
// MEMORY ENGINE — all four systems wired together
// ═══════════════════════════════════════════════════════════════════════

pub struct MemoryEngine {
    db: Db,
}

impl MemoryEngine {
    pub fn new(db: Db) -> Self {
        Self { db }
    }

    pub async fn init_schema(&self) -> surrealdb::Result<()> {
        self.db.query(r#"
            DEFINE TABLE memory_blocks;
            DEFINE FIELD kind ON memory_blocks TYPE string;
            DEFINE FIELD label ON memory_blocks TYPE string;
            DEFINE FIELD content ON memory_blocks TYPE string;
            DEFINE FIELD importance ON memory_blocks TYPE float DEFAULT 0.5;
            DEFINE FIELD access_count ON memory_blocks TYPE int DEFAULT 0;
            DEFINE FIELD last_accessed ON memory_blocks TYPE datetime DEFAULT time::now();
            DEFINE FIELD created_at ON memory_blocks TYPE datetime DEFAULT time::now();
            DEFINE FIELD decay_at ON memory_blocks TYPE option<datetime>;
            DEFINE FIELD parent_id ON memory_blocks TYPE option<string>;
            DEFINE INDEX idx_mem_kind_label ON memory_blocks FIELDS kind, label;
            DEFINE INDEX idx_mem_decay ON memory_blocks FIELDS decay_at;

            DEFINE TABLE skills;
            DEFINE FIELD name ON skills TYPE string;
            DEFINE FIELD description ON skills TYPE string;
            DEFINE FIELD code ON skills TYPE string;
            DEFINE FIELD language ON skills TYPE string;
            DEFINE FIELD embedding ON skills TYPE array<float>;
            DEFINE FIELD success_count ON skills TYPE int DEFAULT 0;
            DEFINE FIELD failure_count ON skills TYPE int DEFAULT 0;
            DEFINE FIELD last_used ON skills TYPE datetime DEFAULT time::now();
            DEFINE FIELD verified ON skills TYPE bool DEFAULT false;
            DEFINE FIELD dependencies ON skills TYPE option<array<string>>;
            DEFINE FIELD created_from ON skills TYPE option<string>;
            DEFINE INDEX idx_skill_name ON skills FIELDS name UNIQUE;

            DEFINE TABLE episodes;
            DEFINE FIELD timestamp ON episodes TYPE datetime DEFAULT time::now();
            DEFINE FIELD task ON episodes TYPE string;
            DEFINE FIELD action ON episodes TYPE string;
            DEFINE FIELD self_critique ON episodes TYPE string DEFAULT '';
            DEFINE FIELD lessons ON episodes TYPE option<array<string>>;
            DEFINE FIELD skill_produced ON episodes TYPE option<string>;
            DEFINE FIELD reinforcement_count ON episodes TYPE int DEFAULT 0;
            DEFINE FIELD decay_factor ON episodes TYPE float DEFAULT 1.0;
            DEFINE INDEX idx_ep_ts ON episodes FIELDS timestamp;

            DEFINE TABLE curriculum;
            DEFINE FIELD goal ON curriculum TYPE string;
            DEFINE FIELD difficulty ON curriculum TYPE float DEFAULT 0.5;
            DEFINE FIELD prerequisites ON curriculum TYPE option<array<string>>;
            DEFINE FIELD exploration_value ON curriculum TYPE float DEFAULT 0.5;
            DEFINE FIELD attempted ON curriculum TYPE bool DEFAULT false;
            DEFINE FIELD completed ON curriculum TYPE bool DEFAULT false;
            DEFINE FIELD score ON curriculum TYPE option<float>;
            DEFINE INDEX idx_cur_explore ON curriculum FIELDS exploration_value;
        "#).await?;
        Ok(())
    }

    // ─── LETTA: Self-Editable Memory Blocks ──────────────────────────

    pub async fn write_block(&self, kind: &str, label: &str, content: &str, importance: f32) -> surrealdb::Result<String> {
        let id = Uuid::new_v4().to_string();
        let tid = format!("memory_blocks:⟨{}⟩", id);
        let ttl = (importance * 86400.0 * 30.0) as i64;
        self.db.query(format!(
            "CREATE {tid} SET kind = '{k}', label = '{l}', content = '{c}', \
             importance = {imp}, access_count = 0, last_accessed = time::now(), \
             created_at = time::now(), decay_at = time::now() + {ttl}s;",
            tid = tid, k = kind, l = label, c = content.replace('\'', "\\'"),
            imp = importance, ttl = ttl
        )).await?;
        Ok(id)
    }

    /// Read + MARS-reinforce on access
    pub async fn read_block(&self, kind: &str, label: &str) -> surrealdb::Result<Option<String>> {
        let mut result = self.db.query(format!(
            "SELECT content, created_at FROM memory_blocks \
             WHERE kind = '{k}' AND label = '{l}' \
             AND (decay_at IS NONE OR decay_at > time::now()) \
             ORDER BY created_at DESC LIMIT 1;",
            k = kind, l = label
        )).await?;
        let blocks: Vec<HashMap<String, serde_json::Value>> = result.take(0)?;
        if blocks.first().is_some() {
            // MARS: reinforce
            self.db.query(format!(
                "UPDATE memory_blocks SET access_count += 1, last_accessed = time::now(), \
                 decay_at = time::now() + (importance * 30d) \
                 WHERE kind = '{k}' AND label = '{l}';",
                k = kind, l = label
            )).await?;
            Ok(blocks[0].get("content").and_then(|v| v.as_str()).map(String::from))
        } else {
            Ok(None)
        }
    }

    /// Letta's killer feature: agent edits its own persona block
    pub async fn edit_persona(&self, content: &str) -> surrealdb::Result<()> {
        let existing = self.read_block("persona", "self").await?;
        if existing.is_some() {
            self.db.query(format!(
                "UPDATE memory_blocks SET content = '{c}', last_accessed = time::now() \
                 WHERE kind = 'persona' AND label = 'self';",
                c = content.replace('\'', "\\'")
            )).await?;
        } else {
            self.write_block("persona", "self", content, 1.0).await?;
        }
        Ok(())
    }

    /// List all blocks of a kind
    pub async fn list_blocks(&self, kind: &str) -> surrealdb::Result<Vec<MemoryBlock>> {
        let mut result = self.db.query(format!(
            "SELECT * FROM memory_blocks WHERE kind = '{k}' ORDER BY created_at DESC;", k = kind
        )).await?;
        let raw: Vec<serde_json::Value> = result.take(0)?;
        Ok(raw.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
    }

    // ─── VOYAGER: Skill Library ──────────────────────────────────────

    pub async fn register_skill(
        &self, name: &str, desc: &str, code: &str, lang: &str, embedding: Vec<f32>
    ) -> surrealdb::Result<String> {
        let id = Uuid::new_v4().to_string();
        let tid = format!("skills:⟨{}⟩", id);
        let emb = serde_json::to_string(&embedding).unwrap_or_default();
        self.db.query(format!(
            "CREATE {tid} SET name = '{n}', description = '{d}', code = '{c}', \
             language = '{l}', embedding = {e}, success_count = 0, failure_count = 0, \
             last_used = time::now(), verified = false;",
            tid = tid, n = name, d = desc.replace('\'', "\\'"),
            c = code.replace('\'', "\\'"), l = lang, e = emb
        )).await?;
        Ok(id)
    }

    /// Cosine similarity between two embeddings
    pub fn cosine_sim(a: &[f32], b: &[f32]) -> f32 {
        let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
        let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        if mag_a == 0.0 || mag_b == 0.0 { 0.0 } else { dot / (mag_a * mag_b) }
    }

    /// Voyager retrieval: skills by embedding similarity
    pub async fn retrieve_skills_similar(&self, query_emb: &[f32], limit: usize) -> surrealdb::Result<Vec<(Skill, f32)>> {
        let mut result = self.db.query("SELECT * FROM skills;").await?;
        let raw: Vec<serde_json::Value> = result.take(0)?;

        let mut skills: Vec<(Skill, f32)> = Vec::new();
        for v in &raw {
            // Extract fields manually from JSON to avoid deserialization bugs
            let name = v.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let code = v.get("code").and_then(|c| c.as_str()).unwrap_or("");
            let desc = v.get("description").and_then(|d| d.as_str()).unwrap_or("");
            let lang = v.get("language").and_then(|l| l.as_str()).unwrap_or("bash");
            let verified = v.get("verified").and_then(|x| x.as_bool()).unwrap_or(false);
            let success = v.get("success_count").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            let failure = v.get("failure_count").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            let id = v.get("id").and_then(|i| i.as_str()).unwrap_or("").to_string();

            // Parse embedding array
            let emb: Vec<f32> = v.get("embedding")
                .and_then(|e| e.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect())
                .unwrap_or_default();

            if name.is_empty() || emb.is_empty() {
                continue;
            }

            let sim = Self::cosine_sim(query_emb, &emb);

            skills.push((Skill {
                id,
                name: name.to_string(),
                description: desc.to_string(),
                code: code.to_string(),
                language: lang.to_string(),
                embedding: emb,
                success_count: success,
                failure_count: failure,
                last_used: chrono::Utc::now(),
                verified,
                dependencies: vec![],
                created_from: None,
            }, sim));
        }

        skills.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        skills.truncate(limit);
        Ok(skills)
    }

    pub async fn get_skill(&self, name: &str) -> surrealdb::Result<Option<Skill>> {
        let mut result = self.db.query(format!(
            "SELECT * FROM skills WHERE name = '{n}' LIMIT 1;", n = name
        )).await?;
        let raw: Vec<serde_json::Value> = result.take(0)?;
        let v = match raw.first() {
            Some(v) => v,
            None => return Ok(None),
        };

        let skill_name = v.get("name").and_then(|n| n.as_str()).unwrap_or("");
        if skill_name.is_empty() { return Ok(None); }

        Ok(Some(Skill {
            id: v.get("id").and_then(|i| i.as_str()).unwrap_or("").to_string(),
            name: skill_name.to_string(),
            description: v.get("description").and_then(|d| d.as_str()).unwrap_or("").to_string(),
            code: v.get("code").and_then(|c| c.as_str()).unwrap_or("").to_string(),
            language: v.get("language").and_then(|l| l.as_str()).unwrap_or("bash").to_string(),
            embedding: v.get("embedding").and_then(|e| e.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect())
                .unwrap_or_default(),
            success_count: v.get("success_count").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
            failure_count: v.get("failure_count").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
            last_used: chrono::Utc::now(),
            verified: v.get("verified").and_then(|x| x.as_bool()).unwrap_or(false),
            dependencies: vec![],
            created_from: None,
        }))
    }

    pub async fn verify_skill(&self, skill_id: &str) -> surrealdb::Result<()> {
        self.db.query(format!("UPDATE skills:⟨{id}⟩ SET verified = true;", id = skill_id)).await?;
        Ok(())
    }

    pub async fn record_skill_result(&self, skill_id: &str, success: bool) -> surrealdb::Result<()> {
        let f = if success { "success_count" } else { "failure_count" };
        self.db.query(format!(
            "UPDATE skills:⟨{id}⟩ SET {f} += 1, last_used = time::now();", id = skill_id, f = f
        )).await?;
        Ok(())
    }

    // ─── REFLEXION: Episodic Memory ──────────────────────────────────

    pub async fn record_episode(
        &self, task: &str, action: &str, outcome: &Outcome,
        critique: &str, lessons: &[String],
    ) -> surrealdb::Result<String> {
        let id = Uuid::new_v4().to_string();
        let tid = format!("episodes:⟨{}⟩", id);
        let oc = serde_json::to_string(outcome).unwrap_or_default();
        let ll = serde_json::to_string(&lessons).unwrap_or_default();
        self.db.query(format!(
            "CREATE {tid} SET timestamp = time::now(), task = '{t}', action = '{a}', \
             outcome = {o}, self_critique = '{sc}', lessons = {ls}, \
             reinforcement_count = 0, decay_factor = 1.0;",
            tid = tid, t = task.replace('\'', "\\'"), a = action.replace('\'', "\\'"),
            o = oc, sc = critique.replace('\'', "\\'"), ls = ll
        )).await?;
        Ok(id)
    }

    /// Reflexion recall: episodes matching task substring
    pub async fn recall_episodes(&self, task_hint: &str, limit: usize) -> surrealdb::Result<Vec<Episode>> {
        let mut result = self.db.query(format!(
            "SELECT * FROM episodes WHERE task CONTAINS '{t}' ORDER BY timestamp DESC LIMIT {l};",
            t = task_hint, l = limit
        )).await?;
        let raw: Vec<serde_json::Value> = result.take(0)?;
        Ok(raw.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
    }

    pub async fn all_episodes(&self, limit: usize) -> surrealdb::Result<Vec<Episode>> {
        let mut result = self.db.query(format!(
            "SELECT * FROM episodes ORDER BY timestamp DESC LIMIT {l};", l = limit
        )).await?;
        let raw: Vec<serde_json::Value> = result.take(0)?;
        Ok(raw.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect())
    }

    /// MARS: reinforce an episode (bump decay_factor)
    pub async fn reinforce_episode(&self, episode_id: &str) -> surrealdb::Result<()> {
        self.db.query(format!(
            "UPDATE episodes:⟨{id}⟩ SET reinforcement_count += 1, decay_factor *= 0.9;", id = episode_id
        )).await?;
        Ok(())
    }

    /// MARS: count episodes below decay threshold
    pub async fn decayed_count(&self, threshold: f32) -> surrealdb::Result<usize> {
        let mut result = self.db.query(format!(
            "SELECT count() FROM episodes WHERE decay_factor < {t} GROUP ALL;", t = threshold
        )).await?;
        let counts: Vec<serde_json::Value> = result.take(0)?;
        Ok(counts.first().and_then(|c| c.get("count").and_then(|v| v.as_u64())).unwrap_or(0) as usize)
    }

    // ─── VOYAGER: Automatic Curriculum ───────────────────────────────

    pub async fn add_goal(&self, goal: &str, difficulty: f32, exploration: f32) -> surrealdb::Result<String> {
        let id = Uuid::new_v4().to_string();
        let tid = format!("curriculum:⟨{}⟩", id);
        self.db.query(format!(
            "CREATE {tid} SET goal = '{g}', difficulty = {d}, \
             exploration_value = {ev}, attempted = false, completed = false;",
            tid = tid, g = goal.replace('\'', "\\'"), d = difficulty, ev = exploration
        )).await?;
        Ok(id)
    }

    pub async fn next_goal(&self) -> surrealdb::Result<Option<CurriculumGoal>> {
        let mut result = self.db.query(
            "SELECT *, exploration_value, difficulty FROM curriculum \
             WHERE attempted = false ORDER BY exploration_value DESC, difficulty ASC LIMIT 1;"
        ).await?;
        let raw: Vec<serde_json::Value> = result.take(0)?;
        Ok(raw.first().and_then(|v| serde_json::from_value(v.clone()).ok()))
    }

    pub async fn complete_goal(&self, goal_id: &str, score: f32) -> surrealdb::Result<()> {
        self.db.query(format!(
            "UPDATE curriculum:⟨{id}⟩ SET attempted = true, completed = true, score = {s};",
            id = goal_id, s = score
        )).await?;
        Ok(())
    }

    /// Voyager ablation: how many goals would be discovered with vs without curriculum
    pub async fn goal_stats(&self) -> surrealdb::Result<(usize, usize)> {
        let mut r = self.db.query("SELECT count() FROM curriculum GROUP ALL;").await?;
        let v: Vec<serde_json::Value> = r.take(0)?;
        let total = v.first().and_then(|c| c.get("count").and_then(|v| v.as_u64())).unwrap_or(0) as usize;

        let mut r2 = self.db.query("SELECT count() FROM curriculum WHERE completed = true GROUP ALL;").await?;
        let v2: Vec<serde_json::Value> = r2.take(0)?;
        let completed = v2.first().and_then(|c| c.get("count").and_then(|v| v.as_u64())).unwrap_or(0) as usize;

        Ok((total, completed))
    }
}
