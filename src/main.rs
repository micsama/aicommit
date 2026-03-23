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
static CHECK: Emoji<'_, '_> = Emoji("✅ ", "");
static SPARKLES: Emoji<'_, '_> = Emoji("✨ ", "");
static FOLDER: Emoji<'_, '_> = Emoji("📁 ", "");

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
    let mode = loop {
        let diff_info = get_diff_payload(CommitMode::Commit)?;
        if let Some(info) = diff_info {
            println!("\n📊 {}", style("变更统计:").bold());
            println!("{}", info.stat);
            if let Some(m) = select_mode(git_has_head()?)? { break m; }
            return Ok(());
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

    let info = get_diff_payload(mode)?.ok_or(anyhow!("未发现变更"))?;
    let msg = ai_generate_commit_streaming(
        &url, &model, &key, 
        &truncate_diff(&info.diff, &info.stat), 
        &get_recent_commits(RECENT_COMMITS_LIMIT)
    ).await?;

    if let Ok(mut cb) = Clipboard::new() {
        cb.set_text(msg.clone()).ok();
        println!("\n📋 {}", style("已自动复制到剪贴板。").green().italic());
    }

    if confirm("确认提交？", true)? {
        let args = match mode {
            CommitMode::Amend => vec!["commit", "--amend", "-m", &msg],
            CommitMode::Commit => vec!["commit", "-m", &msg],
        };
        if Command::new("git").args(args).status()?.success() {
            println!("\n{} {}", SPARKLES, style("提交成功！工作辛苦了！").bold().green());
        } else {
            println!("\n❌ {}", style("Git 提交失败。").bold().red());
        }
    }
    Ok(())
}
