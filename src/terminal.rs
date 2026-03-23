use anyhow::Result;
use dialoguer::{Confirm, Select, theme::ColorfulTheme};
use crate::types::CommitMode;

pub fn confirm(prompt: &str, double: bool) -> Result<bool> {
    let suffix = if double { " (需要二次确认)" } else { "" };
    let res = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt(format!("{}{}", prompt, suffix))
        .default(true)
        .interact()?;
    
    if res && double {
        return Ok(Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("⚠️ 确定吗？请再确认一次")
            .interact()?);
    }
    Ok(res)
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
