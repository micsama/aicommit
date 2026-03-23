use anyhow::{Result, anyhow};
use futures_util::StreamExt;
use std::io::{self, Write};

use crate::types::{ChatRequest, ChatResponseChunk, Message};

pub async fn ai_generate_commit_streaming(
    base_url: &str,
    model_name: &str,
    api_key: &str,
    diff_content: &str,
    recent_commits: &str,
) -> Result<String> {
    let client = reqwest::Client::new();
    let history_block = if recent_commits.trim().is_empty() {
        String::new()
    } else {
        format!("\n<RecentCommits>\n{}\n</RecentCommits>\n", recent_commits)
    };
    let prompt = format!(
        r#"你是资深软件工程师与 Git 提交规范维护者。你的任务：根据 <GitDiff> 生成且仅生成 1 条符合 Conventional Commits 的 commit message。

硬性输出约束（必须遵守）：
- 只输出 commit message 本体；不要解释、不要引用、不要代码块、不要前后空行。
- 不要输出多个候选；不要输出标题如“Commit message:”。

格式规范：
1) 主题行必须是：type(scope): 中文主题
   - type ∈ {{feat, fix, refactor, perf, docs, test, build, chore}}
   - scope：优先取“主要变更所在的顶级目录/模块名”（如 src, cli, tests）；不清晰则省略 scope（写成 `type: ...`）。
2) 中文主题 ≤ 52 字，动词开头，描述最关键的行为变化或目的；避免“更新 / 修改”等空词。
3) 正文（可选）：若 diff 非常小则不要正文；否则在空一行后用 `- ` 列表，最多 3 条：
   - 说明关键改动、动机或影响；必要时点名文件 / 函数 / 接口名。
4) 严禁捏造：只允许陈述从 diff 可直接推断的事实；不确定就不写。
5) RecentCommits：仅当能明确判断与当前提交存在关联（如同一模块的连续修复、回滚或跟进）时，才在正文中提及一次；否则忽略。

type 选择规则（按优先级）：
- 修复 bug、错误行为、崩溃、回归：fix
- 新增用户可见能力、新接口、新命令、新行为：feat
- 仅重构且不改变行为（重命名、抽象、移动代码）：refactor
- 仅性能或资源占用改进：perf
- 仅文档：docs
- 仅测试：test
- 构建、依赖、CI、打包：build
- 其他杂项（格式化、无关清理、注释、工具脚本）：chore

{history_block}

<GitDiff>
{diff}
</GitDiff>"#,
        diff = diff_content,
        history_block = history_block
    );

    let payload = ChatRequest {
        model: model_name.to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: prompt,
        }],
        temperature: 0.7,
        stream: true,
    };

    let response = client
        .post(base_url)
        .header("Authorization", format!("Bearer {}", api_key))
        .json(&payload)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let err_body = response.text().await?;
        return Err(anyhow!("API 响应错误 ({}): {}", status, err_body));
    }

    let mut stream = response.bytes_stream();
    let mut full_content = String::new();
    let mut buffer = String::new();

    println!("\n🤖 AI 正在思考并生成提交信息...\n{}\n", "=".repeat(30));

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res?;
        let text = String::from_utf8_lossy(&chunk);
        buffer.push_str(&text);

        while let Some(line_end) = buffer.find('\n') {
            let line = buffer[..line_end].trim().to_string();
            buffer.drain(..=line_end);

            if line.starts_with("data: ") {
                let json_str = &line[6..];
                if json_str.trim() == "[DONE]" {
                    break;
                }

                match serde_json::from_str::<ChatResponseChunk>(json_str) {
                    Ok(resp) => {
                        if let Some(choice) = resp.choices.get(0) {
                            if let Some(content) = &choice.delta.content {
                                print!("{}", content);
                                io::stdout().flush()?;
                                full_content.push_str(content);
                            }
                        }
                    }
                    Err(_) => {
                        // 忽略解析失败的块（例如 [DONE] 之后可能有的杂质）
                    }
                }
            }
        }
    }
    println!("\n{}\n", "=".repeat(30));

    if full_content.is_empty() {
        return Err(anyhow!("AI 未返回任何内容"));
    }
    Ok(full_content.trim().to_string())
}
