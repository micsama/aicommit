use anyhow::Result;
use dialoguer::{Select, theme::ColorfulTheme};
use crate::types::CommitMode;

pub fn confirm(prompt: &str, double: bool) -> Result<bool> {
    let items = vec!["✅ 确定", "🛑 取消"];
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .items(&items)
        .default(0)
        .interact()?;
    
    if selection == 0 && double {
        let second_selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("⚠️  请再次确认（防止误操作）")
            .items(&["🚀 确认发送", "🔙 返回"])
            .default(0)
            .interact()?;
        return Ok(second_selection == 0);
    }
    Ok(selection == 0)
}

pub fn select_mode(amend: bool) -> Result<Option<CommitMode>> {
    let mut items = vec!["✨ 提交 (commit)"];
    if amend { items.push("🛠️ 追加 (amend)"); }
    items.push("🛑 取消");

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("请选择提交方式")
        .default(0)
        .items(&items)
        .interact_opt()?;

    match selection {
        Some(0) => Ok(Some(CommitMode::Commit)),
        Some(1) if amend => Ok(Some(CommitMode::Amend)),
        _ => Ok(None),
    }
}
