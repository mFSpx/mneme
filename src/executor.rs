//! Skill executor — runs skill code that Bonsai selects.
//! Bonsai is a text model; it picks which skill to use. We execute it.

use std::process::Command;

/// Execute a skill by name and return stdout + stderr.
/// Supported languages: bash (shell), rust (cargo script), surrealql (surreal CLI)
pub struct SkillExecutor;

impl SkillExecutor {
    /// Run a skill's code. Returns (stdout, stderr, exit_code).
    pub fn execute(language: &str, code: &str, _args: &[String]) -> (String, String, i32) {
        match language {
            "bash" | "sh" => Self::run_shell(code),
            "rust" => Self::run_rust(code),
            "surrealql" => Self::run_surrealql(code),
            _ => (
                String::new(),
                format!("Unknown skill language: {}", language),
                1,
            ),
        }
    }

    fn run_shell(code: &str) -> (String, String, i32) {
        let output = Command::new("bash")
            .arg("-c")
            .arg(code)
            .output();

        match output {
            Ok(out) => (
                String::from_utf8_lossy(&out.stdout).to_string(),
                String::from_utf8_lossy(&out.stderr).to_string(),
                out.status.code().unwrap_or(-1),
            ),
            Err(e) => (
                String::new(),
                format!("Shell execution failed: {}", e),
                -1,
            ),
        }
    }

    fn run_rust(_code: &str) -> (String, String, i32) {
        // Rust code execution would need cargo-script or a temp project.
        // For now: not implemented. Skills default to bash.
        (
            String::new(),
            "Rust skill execution not yet implemented — use bash skills".to_string(),
            1,
        )
    }

    fn run_surrealql(_code: &str) -> (String, String, i32) {
        let output = Command::new("bash")
            .arg("-c")
            .arg(format!(
                "echo '{}' | ~/.surrealdb/surreal sql --endpoint ws://localhost:8000 --user root --pass root --ns test --db test 2>&1",
                _code.replace('\'', "\\'")
            ))
            .output();

        match output {
            Ok(out) => (
                String::from_utf8_lossy(&out.stdout).to_string(),
                String::from_utf8_lossy(&out.stderr).to_string(),
                out.status.code().unwrap_or(-1),
            ),
            Err(e) => (
                String::new(),
                format!("SurrealQL execution failed: {}", e),
                -1,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shell_execution() {
        let (out, err, code) = SkillExecutor::execute("bash", "echo hello world", &[]);
        assert_eq!(out.trim(), "hello world");
        assert!(err.is_empty());
        assert_eq!(code, 0);
    }

    #[test]
    fn test_shell_failure() {
        let (out, err, code) = SkillExecutor::execute("bash", "exit 42", &[]);
        assert_eq!(code, 42);
        assert!(out.is_empty());
    }

    #[test]
    fn test_unknown_language() {
        let (_, err, code) = SkillExecutor::execute("python", "print('hi')", &[]);
        assert_eq!(code, 1);
        assert!(err.contains("Unknown"));
    }
}
