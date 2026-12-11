pub mod aur;
pub mod editor;
pub mod emoji;
pub mod fonts;
pub mod mcp;
pub mod packages;
pub mod shell;
pub mod state;
pub mod system;

use anyhow::{Context, Result};
use std::process::Command;

pub fn run_command(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("failed to execute: {} {}", program, args.join(" ")))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(anyhow::anyhow!("command failed: {}", stderr.trim()))
    }
}
