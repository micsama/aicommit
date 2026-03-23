use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::{self, Write};
use std::time::{Duration, Instant};
use crate::types::CommitMode;

fn read_key() -> Result<KeyCode> {
    loop {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                return Ok(code);
            }
        }
    }
}

pub fn confirm(prompt: &str, label: &str, double: bool) -> Result<bool> {
    println!("👉 {}\n   [{}] ✅ {}\n   [Esc/Q] 🛑 取消", prompt, if double { "Enter x2" } else { "Enter" }, label);
    enable_raw_mode()?;
    let mut count = 0;
    let mut last_press = Instant::now();
    let res = loop {
        let code = read_key()?;
        if double && last_press.elapsed() > Duration::from_secs(2) { count = 0; }
        last_press = Instant::now();
        match code {
            KeyCode::Enter => {
                count += 1;
                if !double || count >= 2 { break true; }
                print!("\r再按一次 [Enter] {}... ", label); io::stdout().flush()?;
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => break false,
            _ => {}
        }
    };
    disable_raw_mode()?; println!(); Ok(res)
}

pub fn select_mode(amend: bool) -> Result<Option<CommitMode>> {
    println!("👉 请选择：[Enter] 提交 | [A] 追加 (amend) | [Esc/Q] 取消");
    enable_raw_mode()?;
    let res = loop {
        match read_key()? {
            KeyCode::Enter => break Some(CommitMode::Commit),
            KeyCode::Char('a') | KeyCode::Char('A') if amend => break Some(CommitMode::Amend),
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => break None,
            _ => {}
        }
    };
    disable_raw_mode()?; println!(); Ok(res)
}
