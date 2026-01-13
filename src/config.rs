// 配置区
pub const INCLUDE_EXTENSIONS: &[&str] = &[
    ".py", ".rs", ".js", ".ts", ".go", ".cpp", ".c", "toml", "lua", "nu",
];
pub const MAX_DIFF_CHARS: usize = 20_000;
pub const RECENT_COMMITS_LIMIT: usize = 5;
pub const DOUBLE_KEY_TIMEOUT_SECS: u64 = 2;

pub fn matches_supported_extension(path: &str) -> bool {
    INCLUDE_EXTENSIONS.iter().any(|ext| path.ends_with(ext))
}
