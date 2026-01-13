use anyhow::{Context, Result, anyhow};
use std::process::Command;

use crate::config::matches_supported_extension;
use crate::types::{CommitMode, DiffBase, DiffPayload};

pub fn git_status_short_output() -> Result<String> {
    let output = Command::new("git").args(["status", "--short"]).output()?;
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn print_unadded_hint(status_output: &str) {
    if !status_output.trim().is_empty() {
        println!("\n💡 提示：检测到以下文件尚未 git add，它们不会被包含在提交信息中：");
        println!("{}", status_output);
    }
}

/// 检查是否有未 add 的文件
pub fn check_unadded_files() -> Result<String> {
    let stdout = git_status_short_output()?;
    print_unadded_hint(&stdout);
    Ok(stdout)
}

pub fn extract_supported_unadded_files(status_output: &str) -> Vec<String> {
    status_output
        .lines()
        .filter_map(|line| {
            if line.len() < 3 {
                return None;
            }
            let status = &line[..2];
            let is_unstaged = status == "??" || status.chars().nth(1).unwrap_or(' ') != ' ';
            if !is_unstaged {
                return None;
            }

            let path = line[3..].trim();
            if path.is_empty() || !matches_supported_extension(path) {
                return None;
            }
            Some(path.to_string())
        })
        .collect()
}

fn git_output(args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .context("执行 git 命令失败")?;
    if !output.status.success() {
        return Err(anyhow!("git 命令执行失败"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn git_output_with_files(args: &[&str], files: &[String]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .args(files)
        .output()
        .context("执行 git 命令失败")?;
    if !output.status.success() {
        return Err(anyhow!("git 命令执行失败"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn git_has_head() -> Result<bool> {
    let status = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .status()
        .context("执行 git rev-parse 失败")?;
    Ok(status.success())
}

pub fn git_has_parent() -> Result<bool> {
    let status = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD^"])
        .status()
        .context("执行 git rev-parse 失败")?;
    Ok(status.success())
}

fn diff_args_prefix(base: DiffBase) -> Vec<&'static str> {
    match base {
        DiffBase::Staged => vec!["diff", "--cached"],
        DiffBase::Parent => vec!["diff", "--cached", "HEAD^"],
        DiffBase::Root => vec!["diff", "--cached", "--root"],
    }
}

pub fn collect_target_files(base: DiffBase) -> Result<Vec<String>> {
    let mut args = diff_args_prefix(base);
    args.push("--name-only");
    let stdout = git_output(&args)?;
    let target_files: Vec<String> = stdout
        .lines()
        .filter(|line| matches_supported_extension(line))
        .map(|line| line.to_string())
        .collect();
    Ok(target_files)
}

pub fn get_diff_payload(base: DiffBase) -> Result<Option<DiffPayload>> {
    let target_files = collect_target_files(base)?;
    if target_files.is_empty() {
        return Ok(None);
    }

    let mut diff_args = diff_args_prefix(base);
    diff_args.push("--");
    let diff_content = git_output_with_files(&diff_args, &target_files)?;

    let mut stat_args = diff_args_prefix(base);
    stat_args.extend(["--stat", "--color=always", "--"]);
    let stat_summary = git_output_with_files(&stat_args, &target_files)?
        .trim()
        .to_string();

    Ok(Some(DiffPayload {
        diff: diff_content,
        stat: stat_summary,
    }))
}

pub fn diff_base_for_mode(mode: CommitMode) -> Result<DiffBase> {
    match mode {
        CommitMode::Commit => Ok(DiffBase::Staged),
        CommitMode::Amend => {
            if git_has_parent()? {
                Ok(DiffBase::Parent)
            } else {
                Ok(DiffBase::Root)
            }
        }
    }
}

pub fn git_add_files(files: &[String]) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    let status = Command::new("git")
        .arg("add")
        .args(files)
        .status()
        .context("执行 git add 失败")?;

    if status.success() {
        Ok(())
    } else {
        Err(anyhow!("git add 命令执行失败"))
    }
}

pub fn get_recent_commit_messages(limit: usize) -> Result<String> {
    let output = Command::new("git")
        .args(["log", "-n", &limit.to_string(), "--pretty=format:%h %s"])
        .output()
        .context("执行 git log 失败")?;

    if !output.status.success() {
        return Ok(String::new());
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
