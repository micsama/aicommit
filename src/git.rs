use anyhow::{Context, Result, anyhow};
use std::process::Command;

use crate::config::matches_supported_extension;
use crate::types::{CommitMode, DiffBase, DiffPayload};

fn run_git(args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .context("执行 git 命令失败")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("git {} 失败: {}", args.join(" "), err));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn git_has_head() -> Result<bool> {
    Ok(Command::new("git").args(["rev-parse", "--verify", "HEAD"]).status()?.success())
}

pub fn git_has_parent() -> Result<bool> {
    Ok(Command::new("git").args(["rev-parse", "--verify", "HEAD^"]).status()?.success())
}

pub fn extract_supported_unadded_files() -> Vec<String> {
    run_git(&["status", "--short"])
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            if line.len() > 3 && (line.starts_with("??") || line.chars().nth(1) != Some(' ')) {
                let path = line[3..].trim();
                if matches_supported_extension(path) {
                    return Some(path.to_string());
                }
            }
            None
        })
        .collect()
}

pub fn get_diff_payload(mode: CommitMode) -> Result<Option<DiffPayload>> {
    let base = match mode {
        CommitMode::Commit => DiffBase::Staged,
        CommitMode::Amend => if git_has_parent()? { DiffBase::Parent } else { DiffBase::Root },
    };

    let prefix = match base {
        DiffBase::Staged => vec!["diff", "--cached"],
        DiffBase::Parent => vec!["diff", "--cached", "HEAD^"],
        DiffBase::Root => vec!["diff", "--cached", "--root"],
    };

    // 1. 获取文件列表看有没有变更
    let mut name_args = prefix.clone();
    name_args.push("--name-only");
    let names = run_git(&name_args)?;
    if names.is_empty() { return Ok(None); }

    // 2. 一次性获取 diff 和 stat (减少 Git 调用)
    let mut diff_args = prefix.clone();
    diff_args.push("--");
    let diff = run_git(&diff_args)?;

    let mut stat_args = prefix.clone();
    stat_args.extend(["--stat", "--color=always", "--"]);
    let stat = run_git(&stat_args)?;

    Ok(Some(DiffPayload { diff, stat }))
}

pub fn git_add_all(files: &[String]) -> Result<()> {
    let mut args = vec!["add"];
    args.extend(files.iter().map(|s| s.as_str()));
    run_git(&args)?;
    Ok(())
}

pub fn get_recent_commits(limit: usize) -> String {
    run_git(&["log", "-n", &limit.to_string(), "--pretty=format:%h %s"]).unwrap_or_default()
}
