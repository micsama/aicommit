mod ai;
mod config;
mod git;
mod terminal;
mod types;

use anyhow::{anyhow, Result};
use arboard::Clipboard;
use console::{style, Emoji};
use crossterm::terminal::disable_raw_mode;
use std::env;
use std::process::Command;

use crate::ai::ai_generate_commit_streaming;
use crate::config::{RECENT_COMMITS_LIMIT, truncate_diff};
use crate::git::{extract_supported_unadded_files, get_diff_payload, git_add_all, git_has_head, get_recent_commits};
use crate::terminal::{confirm, select_mode};
use crate::types::CommitMode;

static LOOKING_GLASS: Emoji<'_, '_> = Emoji("🔍 ", "");
static SPARKLES: Emoji<'_, '_> = Emoji("✨ ", "");
static FOLDER: Emoji<'_, '_> = Emoji("📁 ", "");
static ROBOT: Emoji<'_, '_> = Emoji("🤖 ", "");

fn get_env(key: &str) -> Result<String> {
    env::var(key).map_err(|_| anyhow!("缺少环境变量 '{}'", key))
}

#[tokio::main]
async fn main() -> Result<()> {
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        let _ = disable_raw_mode();
        std::process::exit(0);
    });

    let (url, model, key) = (get_env("TOOL_BASE_URL")?, get_env("TOOL_MODEL_NAME")?, get_env("TOOL_API_KEY")?);

    println!("{} {}", LOOKING_GLASS, style("扫描代码变更...").cyan());
    
    // 1. 扫描与选择模式
    let (mode, initial_diff) = loop {
        if let Some(info) = get_diff_payload(CommitMode::Commit)? {
            println!("\n📊 {}", style("变更统计:").bold());
            println!("{}", info.stat);
            match select_mode(git_has_head()?)? {
                Some(CommitMode::Commit) => break (CommitMode::Commit, info),
                Some(CommitMode::Amend) => {
                    // 如果是 Amend，重新获取针对 Parent 的 Diff
                    let amend_info = get_diff_payload(CommitMode::Amend)?.ok_or(anyhow!("无法获取 Amend 变更"))?;
                    break (CommitMode::Amend, amend_info);
                }
                None => return Ok(()),
            }
        }

        let unadded = extract_supported_unadded_files();
        if unadded.is_empty() { 
            println!("{} {}", Emoji("👉", ""), style("无任何变更。").yellow()); 
            return Ok(()); 
        }
        
        println!("\n{} {}", FOLDER, style("发现未 add 文件:").bold());
        for f in &unadded { println!("   {}", f); }
        if !confirm("自动 git add 这些文件？", false)? { return Ok(()); }
        git_add_all(&unadded)?;
    };

    // 2. AI 生成内容
    println!("\n{} {}", ROBOT, style("AI 正在分析并生成提交信息...").magenta());
    let msg = ai_generate_commit_streaming(
        &url, &model, &key, 
        &truncate_diff(&initial_diff.diff, &initial_diff.stat), 
        &get_recent_commits(RECENT_COMMITS_LIMIT)
    ).await?;

    if let Ok(mut cb) = Clipboard::new() {
        cb.set_text(msg.clone()).ok();
        println!("\n📋 {}", style("已自动复制到剪贴板。").green().italic());
    }

    // 3. 提交确认
    if confirm("确认提交？", true)? {
        let args = match mode {
            CommitMode::Amend => vec!["commit", "--amend", "-m", &msg],
            CommitMode::Commit => vec!["commit", "-m", &msg],
        };
        if Command::new("git").args(args).status()?.success() {
            println!("\n{} {}", SPARKLES, style("提交成功！工作辛苦了！").bold().green());
        }
    }
    Ok(())
}
