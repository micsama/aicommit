mod ai;
mod config;
mod git;
mod terminal;
mod types;

use anyhow::{anyhow, Result};
use arboard::Clipboard;
use crossterm::terminal::disable_raw_mode;
use std::env;
use std::process::Command;

use crate::ai::ai_generate_commit_streaming;
use crate::config::{MAX_DIFF_CHARS, RECENT_COMMITS_LIMIT};
use crate::git::{
    check_unadded_files, collect_target_files, diff_base_for_mode, extract_supported_unadded_files,
    get_diff_payload, get_recent_commit_messages, git_add_files, git_has_head,
};
use crate::terminal::{
    confirm_with_double_enter, confirm_with_single_enter, select_commit_mode,
};
use crate::types::{CommitMode, DiffBase};

fn truncate_diff_content(diff_content: &str, stat_summary: &str) -> (String, bool) {
    if diff_content.chars().count() <= MAX_DIFF_CHARS {
        return (diff_content.to_string(), false);
    }

    let mut truncated = String::new();
    let mut count = 0;
    for ch in diff_content.chars() {
        if count >= MAX_DIFF_CHARS {
            break;
        }
        truncated.push(ch);
        count += 1;
    }

    truncated
        .push_str("\n\n[TRUNCATED] diff 过大，已截断，仅供参考。建议按文件拆分提交或缩小 diff。\n");
    if !stat_summary.trim().is_empty() {
        truncated.push_str("\n[STAT]\n");
        truncated.push_str(stat_summary);
        truncated.push('\n');
    }

    (truncated, true)
}

fn handle_empty_stage() -> Result<bool> {
    println!("⚠️ 暂存区(Staged)为空，没什么好提交的。");
    let status_output = check_unadded_files()?;
    let candidates = extract_supported_unadded_files(&status_output);

    if candidates.is_empty() {
        if status_output.trim().is_empty() {
            println!("👉 未检测到任何变更，请先修改代码或运行 `git add`。");
        } else {
            println!("👉 未发现符合自动添加条件的文件，请手动执行 `git add` 后重试。");
        }
        return Ok(false);
    }

    println!("\n📁 检测到以下支持类型文件尚未 git add:");
    for file in &candidates {
        println!("   - {}", file);
    }

    if confirm_with_single_enter("需要自动执行 git add 这些文件吗？", "确认")? {
        git_add_files(&candidates)?;
        println!("✅ 已执行: git add {}", candidates.join(" "));
        Ok(true)
    } else {
        println!("ℹ️ 已跳过自动 git add，可手动处理后重新运行。");
        Ok(false)
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // 优雅处理 Ctrl+C
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        let _ = disable_raw_mode(); // 确保退出时恢复终端状态
        println!("\n\n👋 收到中断信号，程序已退出。");
        std::process::exit(0);
    });

    let base_url =
        env::var("TOOL_BASE_URL").map_err(|_| anyhow!("请设置环境变量 'TOOL_BASE_URL'"))?;
    let model_name =
        env::var("TOOL_MODEL_NAME").map_err(|_| anyhow!("请设置环境变量 'TOOL_MODEL_NAME'"))?;
    let api_key = env::var("TOOL_API_KEY").map_err(|_| anyhow!("请设置环境变量 'TOOL_API_KEY'"))?;

    println!("🔍 正在扫描代码变更...");

    loop {
        let staged_files = collect_target_files(DiffBase::Staged)?;
        if staged_files.is_empty() {
            if !handle_empty_stage()? {
                return Ok(());
            }
            continue;
        }

        let amend_available = git_has_head()?;
        let mode = match select_commit_mode(amend_available)? {
            Some(mode) => mode,
            None => return Ok(()),
        };

        let base = diff_base_for_mode(mode)?;
        let diff_info = match get_diff_payload(base)? {
            Some(info) => info,
            None => {
                println!("👉 未检测到符合类型的变更，请确认暂存文件类型是否受支持。");
                return Ok(());
            }
        };

        println!("\n📊 变更统计:\n{}\n", diff_info.stat);

        let (diff_payload, truncated) = truncate_diff_content(&diff_info.diff, &diff_info.stat);
        if truncated {
            println!("⚠️ diff 过大，已截断后再请求 AI。");
        }

        let recent_commits = get_recent_commit_messages(RECENT_COMMITS_LIMIT)?;
        if !recent_commits.is_empty() {
            println!(
                "🧾 已加载最近 {} 条提交记录，供 AI 参考。",
                RECENT_COMMITS_LIMIT
            );
        }

        let commit_msg = ai_generate_commit_streaming(
            &base_url,
            &model_name,
            &api_key,
            &diff_payload,
            &recent_commits,
        )
        .await?;

        let mut clipboard = Clipboard::new()?;
        clipboard.set_text(commit_msg.clone())?;
        println!("📋 信息已自动复制到剪贴板。");

        let confirm_label = match mode {
            CommitMode::Commit => "提交",
            CommitMode::Amend => "amend 提交",
        };

        if confirm_with_double_enter("确认提交？", confirm_label)? {
            let mut command = Command::new("git");
            match mode {
                CommitMode::Commit => {
                    command.args(["commit", "-m", &commit_msg]);
                }
                CommitMode::Amend => {
                    command.args(["commit", "--amend", "-m", &commit_msg]);
                }
            }
            let status = command.status()?;

            if status.success() {
                match mode {
                    CommitMode::Commit => println!("🎉 提交成功！工作辛苦了！"),
                    CommitMode::Amend => println!("🎉 已通过 amend 更新提交！"),
                }
            } else {
                println!("❌ Git 提交发生错误。");
            }
        } else {
            println!("🚫 已取消提交，你可以手动从剪贴板粘贴。");
        }
        break;
    }
    Ok(())
}
