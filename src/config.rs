pub const INCLUDE_EXTENSIONS: &[&str] = &[
    ".py", ".rs", ".js", ".ts", ".go", ".cpp", ".c", "toml", "lua", "nu",
];
pub const MAX_DIFF_CHARS: usize = 20_000;
pub const RECENT_COMMITS_LIMIT: usize = 5;

pub fn matches_supported_extension(path: &str) -> bool {
    INCLUDE_EXTENSIONS.iter().any(|ext| path.ends_with(ext))
}

pub fn truncate_diff(diff: &str, stat: &str) -> String {
    if diff.chars().count() <= MAX_DIFF_CHARS { return diff.to_string(); }
    let mut res: String = diff.chars().take(MAX_DIFF_CHARS).collect();
    res.push_str("\n\n[TRUNCATED] diff 过大已截断。\n[STAT]\n");
    res.push_str(stat);
    res
}
