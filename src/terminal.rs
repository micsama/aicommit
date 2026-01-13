use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::{self, Write};
use std::time::{Duration, Instant};

use crate::config::DOUBLE_KEY_TIMEOUT_SECS;
use crate::types::CommitMode;

struct RawModeGuard;

impl RawModeGuard {
    fn enable() -> Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

fn read_key_blocking() -> Result<KeyCode> {
    loop {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                return Ok(code);
            }
        }
    }
}

/// 核心交互逻辑：双击 Enter 确认，双击 Esc/Q 取消
pub fn confirm_with_double_enter(prompt: &str, confirm_label: &str) -> Result<bool> {
    println!("👉 {}", prompt);
    println!("   [Enter x2] ✅ {}", confirm_label);
    println!("   [Esc/Q x2] 🛑 取消并退出");

    let _raw_mode = RawModeGuard::enable()?;

    let mut enter_count = 0;
    let mut exit_count = 0;
    let mut last_key_time = Instant::now();

    let result = loop {
        let code = read_key_blocking()?;
        if last_key_time.elapsed() > Duration::from_secs(DOUBLE_KEY_TIMEOUT_SECS) {
            enter_count = 0;
            exit_count = 0;
        }
        last_key_time = Instant::now();

        match code {
            KeyCode::Enter => {
                enter_count += 1;
                exit_count = 0;
                if enter_count >= 2 {
                    break Ok(true);
                }
                print!("\r再按一次 [Enter] {}... ", confirm_label);
                io::stdout().flush()?;
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                exit_count += 1;
                enter_count = 0;
                if exit_count >= 2 {
                    break Ok(false);
                }
                print!("\r再按一次 [Esc/Q] 取消... ");
                io::stdout().flush()?;
            }
            _ => {}
        }
    };

    println!();
    result
}

/// 单击 Enter 确认，Esc/Q 取消
pub fn confirm_with_single_enter(prompt: &str, confirm_label: &str) -> Result<bool> {
    println!("👉 {}", prompt);
    println!("   [Enter] ✅ {}", confirm_label);
    println!("   [Esc/Q] 🛑 取消并退出");

    let _raw_mode = RawModeGuard::enable()?;

    let result = loop {
        let code = read_key_blocking()?;
        match code {
            KeyCode::Enter => break Ok(true),
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => break Ok(false),
            _ => {}
        }
    };

    println!();
    result
}

/// 单击选择提交模式，Esc/Q 直接返回 None
pub fn select_commit_mode(amend_available: bool) -> Result<Option<CommitMode>> {
    println!("👉 请选择提交方式：");
    println!("   [Enter] ✅ 提交");
    if amend_available {
        println!("   [A] 🛠️ 追加到上次提交 (amend)");
    } else {
        println!("   [A] 🛠️ amend 暂不可用（无历史提交）");
    }
    println!("   [Esc/Q] 🛑 取消并退出");

    let _raw_mode = RawModeGuard::enable()?;

    let result = loop {
        let code = read_key_blocking()?;
        match code {
            KeyCode::Enter => break Ok(Some(CommitMode::Commit)),
            KeyCode::Char('a') | KeyCode::Char('A') if amend_available => {
                break Ok(Some(CommitMode::Amend));
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => break Ok(None),
            _ => {}
        }
    };

    println!();
    result
}
