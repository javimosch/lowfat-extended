use crate::level::Level;
use crate::tokens::estimate_tokens;
use regex::Regex;

/// A resolved pipeline set: normal chain + optional conditional chains.
#[derive(Debug, Clone)]
pub struct Pipeline {
    pub stages: Vec<PipelineStage>,
}

/// Conditional pipelines: different chains based on exit code or output patterns.
#[derive(Debug, Clone, Default)]
pub struct ConditionalPipelines {
    /// Default pipeline (always present).
    pub default: Option<Pipeline>,
    /// Pipeline when command exits non-zero.
    pub on_error: Option<Pipeline>,
    /// Pipeline when output is empty.
    pub on_empty: Option<Pipeline>,
    /// Pipeline when output exceeds token budget.
    pub on_large: Option<Pipeline>,
}

impl ConditionalPipelines {
    /// Select the right pipeline based on command result.
    pub fn select(&self, exit_code: i32, output: &str) -> Option<&Pipeline> {
        if exit_code != 0 {
            if let Some(ref p) = self.on_error {
                return Some(p);
            }
        }
        if output.is_empty() {
            if let Some(ref p) = self.on_empty {
                return Some(p);
            }
        }
        // "large" = > 1000 tokens
        if estimate_tokens(output) > 1000 {
            if let Some(ref p) = self.on_large {
                return Some(p);
            }
        }
        self.default.as_ref()
    }

    /// Whether any pipelines are configured.
    pub fn is_empty(&self) -> bool {
        self.default.is_none()
            && self.on_error.is_none()
            && self.on_empty.is_none()
            && self.on_large.is_none()
    }
}

/// A single stage in the pipeline.
/// Supports optional parameter via `name:param` syntax (e.g., `truncate:100`, `grep:^error`).
#[derive(Debug, Clone)]
pub struct PipelineStage {
    pub name: String,
    pub stage_type: StageType,
    /// Optional numeric parameter (e.g., line limit, token budget).
    pub param: Option<usize>,
    /// Optional string parameter (e.g., regex pattern for grep).
    pub pattern: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageType {
    /// Handled by `apply_builtin()`, runs in-process.
    Builtin,
    /// External plugin filter (discovered from ~/.lowfat/plugins/)
    Plugin,
}

impl Pipeline {
    /// Create a pipeline with just one filter (backwards-compatible default).
    pub fn single(filter_name: &str) -> Self {
        Pipeline {
            stages: vec![PipelineStage {
                name: filter_name.to_string(),
                stage_type: StageType::Plugin,
                param: None,
                pattern: None,
            }],
        }
    }

    /// Build a pipeline from pre-processors, main filter, and post-processors.
    pub fn from_parts(pre: &[String], filter_name: &str, post: &[String]) -> Self {
        let mut stages: Vec<PipelineStage> = pre.iter().map(|s| parse_pipeline_stage(s)).collect();
        stages.push(PipelineStage {
            name: filter_name.to_string(),
            stage_type: StageType::Plugin,
            param: None,
            pattern: None,
        });
        stages.extend(post.iter().map(|s| parse_pipeline_stage(s)));
        Pipeline { stages }
    }

    /// Parse a pipeline from a pipe-separated string.
    /// e.g., "strip-ansi | grep:^error | cut:1,3 | truncate:100"
    pub fn parse(spec: &str) -> Self {
        let stages = spec
            .split('|')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|raw| parse_pipeline_stage(raw))
            .collect();
        Pipeline { stages }
    }

    pub fn len(&self) -> usize {
        self.stages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }

    /// Format as display string. Shows params when present (e.g., "truncate:100", "grep:^error").
    pub fn display(&self) -> String {
        self.stages
            .iter()
            .map(|s| {
                if let Some(ref pat) = s.pattern {
                    format!("{}:{}", s.name, pat)
                } else if let Some(p) = s.param {
                    format!("{}:{}", s.name, p)
                } else {
                    s.name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" → ")
    }
}

/// Parse conditional pipelines from .lowfat config lines.
/// Supports:
///   pipeline.git = strip-ansi | git-compact | truncate
///   pipeline.git.error = strip-ansi | head
///   pipeline.git.empty = passthrough
///   pipeline.git.large = strip-ansi | git-compact | token-budget
pub fn parse_conditional_pipeline(
    lines: &[(String, String)],
) -> ConditionalPipelines {
    let mut cp = ConditionalPipelines::default();
    for (key, spec) in lines {
        match key.as_str() {
            "" => cp.default = Some(Pipeline::parse(spec)),
            "error" => cp.on_error = Some(Pipeline::parse(spec)),
            "empty" => cp.on_empty = Some(Pipeline::parse(spec)),
            "large" => cp.on_large = Some(Pipeline::parse(spec)),
            _ => {} // unknown condition, ignore
        }
    }
    cp
}

/// Parse a single stage spec string into a PipelineStage.
fn parse_pipeline_stage(raw: &str) -> PipelineStage {
    let spec = parse_stage_spec(raw);
    PipelineStage {
        stage_type: resolve_stage_type(&spec.name),
        name: spec.name,
        param: spec.param,
        pattern: spec.pattern,
    }
}

struct ParsedStage {
    name: String,
    param: Option<usize>,
    pattern: Option<String>,
}

/// Parse "name:param" into name + numeric or string param.
/// e.g., "truncate:100" → numeric param, "grep:^error" → string pattern
fn parse_stage_spec(spec: &str) -> ParsedStage {
    match spec.split_once(':') {
        Some((name, rest)) => {
            let name = name.trim().to_string();
            let rest = rest.trim();
            // Try numeric first, fall back to string pattern
            if let Ok(n) = rest.parse::<usize>() {
                ParsedStage { name, param: Some(n), pattern: None }
            } else {
                ParsedStage { name, param: None, pattern: Some(rest.to_string()) }
            }
        }
        None => ParsedStage { name: spec.trim().to_string(), param: None, pattern: None },
    }
}

/// Determine if a stage name is a built-in processor or an external plugin.
fn resolve_stage_type(name: &str) -> StageType {
    match name {
        "strip-ansi" | "truncate" | "token-budget" | "dedup-blank" | "normalize" | "head"
        | "tail" | "passthrough" | "redact-secrets" | "grep" | "grep-v" | "cut" | "sort"
        | "uniq" | "collapse" | "sample" | "shorten" | "line-number" | "reverse"
        | "json-grep" | "trim" | "first-word" | "join-lines" | "count" => {
            StageType::Builtin
        }
        _ => StageType::Plugin,
    }
}

// --- Built-in processors ---

/// Strip ANSI escape codes.
pub fn proc_strip_ansi(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&c) = chars.peek() {
                    chars.next();
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
                continue;
            }
        }
        result.push(ch);
    }
    result
}

/// Truncate text to N lines.
pub fn proc_truncate(text: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= max_lines {
        return text.to_string();
    }
    let mut result: String = lines[..max_lines].join("\n");
    result.push_str(&format!(
        "\n... ({} lines truncated)",
        lines.len() - max_lines
    ));
    result
}

/// Enforce a token budget.
pub fn proc_token_budget(text: &str, max_tokens: usize) -> String {
    let current = estimate_tokens(text);
    if current <= max_tokens {
        return text.to_string();
    }
    let ratio = max_tokens as f64 / current as f64;
    let target_chars = (text.len() as f64 * ratio) as usize;
    let mut result = text[..target_chars.min(text.len())].to_string();
    if let Some(pos) = result.rfind('\n') {
        result.truncate(pos);
    }
    let truncated_tokens = estimate_tokens(&result);
    result.push_str(&format!(
        "\n... (truncated to ~{} tokens from {})",
        truncated_tokens, current
    ));
    result
}

/// Remove consecutive blank lines (keep max 1).
pub fn proc_dedup_blank(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut prev_blank = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            if !prev_blank {
                result.push('\n');
                prev_blank = true;
            }
        } else {
            result.push_str(line);
            result.push('\n');
            prev_blank = false;
        }
    }
    result
}

/// Normalize whitespace: trim trailing spaces per line, collapse consecutive
/// blank lines, and strip leading/trailing blank lines from the whole output.
pub fn proc_normalize(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut prev_blank = false;

    for line in text.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            if !prev_blank && !result.is_empty() {
                result.push('\n');
                prev_blank = true;
            }
        } else {
            result.push_str(trimmed);
            result.push('\n');
            prev_blank = false;
        }
    }

    // Strip trailing blank lines
    while result.ends_with("\n\n") {
        result.pop();
    }
    result
}

/// Redact secrets via the configured ruleset — built-in defaults layered
/// with `redact.conf` (global + project). See [`crate::redact`].
pub fn proc_redact_secrets(text: &str) -> String {
    crate::redact::redact(text)
}

/// Keep or reject lines matching a regex pattern.
/// `invert = false` → grep (keep matches), `invert = true` → grep -v (reject matches).
pub fn proc_grep(text: &str, pattern: &str, invert: bool) -> String {
    let re = match Regex::new(pattern) {
        Ok(r) => r,
        Err(_) => return text.to_string(),
    };
    text.lines()
        .filter(|line| re.is_match(line) != invert)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Extract fields from each line. Unix `cut -f` compatible syntax:
///   1-indexed, supports ranges (N-M), open-ended (N-), and comma-separated lists.
///
/// Spec: `[delimiter;]fields`
///   `1,3`       — whitespace split, fields 1 and 3
///   `1-3`       — whitespace split, fields 1 through 3
///   `2-`        — field 2 to end
///   `:;1,3`     — colon delimiter, fields 1 and 3
///   `/;2-4`     — slash delimiter, fields 2 through 4
pub fn proc_cut(text: &str, spec: &str) -> String {
    let (delim, field_spec) = match spec.split_once(';') {
        Some((d, f)) => (Some(d), f),
        None => (None, spec),
    };

    // Parse field spec into list of (start, end) inclusive ranges.
    // end=usize::MAX means "to end of line".
    let ranges: Vec<(usize, usize)> = field_spec
        .split(',')
        .filter_map(|s| {
            let s = s.trim();
            if let Some((a, b)) = s.split_once('-') {
                let start = a.parse::<usize>().ok()?;
                let end = if b.is_empty() { usize::MAX } else { b.parse::<usize>().ok()? };
                Some((start, end))
            } else {
                let n = s.parse::<usize>().ok()?;
                Some((n, n))
            }
        })
        .collect();
    if ranges.is_empty() {
        return text.to_string();
    }

    text.lines()
        .map(|line| {
            let parts: Vec<&str> = match delim {
                Some(d) => line.split(d).collect(),
                None => line.split_whitespace().collect(),
            };
            let n = parts.len();
            let mut selected = Vec::new();
            for &(start, end) in &ranges {
                let end = end.min(n);
                for i in start..=end {
                    if let Some(&field) = parts.get(i.checked_sub(1).unwrap_or(0)) {
                        if i >= 1 { selected.push(field); }
                    }
                }
            }
            selected.join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Sort lines alphabetically.
pub fn proc_sort(text: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort();
    lines.join("\n")
}

/// Deduplicate consecutive identical lines (like `uniq`).
pub fn proc_uniq(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut prev: Option<&str> = None;
    for line in text.lines() {
        if prev != Some(line) {
            if !result.is_empty() {
                result.push('\n');
            }
            result.push_str(line);
            prev = Some(line);
        }
    }
    result
}

/// Collapse consecutive duplicate lines with a count.
/// `proc_collapse("a\na\nb\nc\nc\nc")` → `"a x2\nb\nc x3"`
pub fn proc_collapse(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return String::new();
    }
    let mut i = 0;
    while i < lines.len() {
        let current = lines[i];
        let mut count = 1;
        while i + count < lines.len() && lines[i + count] == current {
            count += 1;
        }
        if !result.is_empty() {
            result.push('\n');
        }
        result.push_str(current);
        if count > 1 {
            result.push_str(&format!(" x{count}"));
        }
        i += count;
    }
    result
}

/// Take every Nth line (e.g., `sample:5` takes every 5th line).
pub fn proc_sample(text: &str, n: usize) -> String {
    let n = n.max(1);
    text.lines()
        .enumerate()
        .filter(|(i, _)| i % n == 0)
        .map(|(_, l)| l)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Shorten paths in output to basename (last component).
pub fn proc_shorten(text: &str) -> String {
    text.lines()
        .map(|line| {
            if line.contains('/') || line.contains('\\') {
                let mut result = String::with_capacity(line.len());
                for word in line.split_whitespace() {
                    if !result.is_empty() {
                        result.push(' ');
                    }
                    if word.contains('/') || word.contains('\\') {
                        let base = word.rsplit(|c: char| c == '/' || c == '\\').next().unwrap_or(word);
                        result.push_str(base);
                    } else {
                        result.push_str(word);
                    }
                }
                result
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Prefix each line with its line number (1-indexed).
pub fn proc_line_number(text: &str) -> String {
    text.lines()
        .enumerate()
        .map(|(i, line)| format!("{:>4}: {}", i + 1, line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Reverse the order of lines.
pub fn proc_reverse(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines.iter().rev().cloned().collect::<Vec<_>>().join("\n")
}

/// Keep only lines whose JSON value at a field path matches a regex.
/// Syntax: `json-grep:.name=^admin` — field path `.name`, regex `^admin`.
/// Field path is dot-separated (e.g., `.metadata.name`).
pub fn proc_json_grep(text: &str, spec: &str) -> String {
    let (field_path, pattern) = match spec.split_once('=') {
        Some((fp, pat)) => (fp.trim(), pat.trim()),
        None => (spec.trim(), ".*"),
    };
    let re = match Regex::new(pattern) {
        Ok(r) => r,
        Err(_) => return text.to_string(),
    };

    text.lines()
        .filter(|line| {
            let val = line.trim();
            if val.is_empty() {
                return false;
            }
            // Parse the JSON value at the field path
            // Simple JSON value extractor without pulling in a JSON parser
            extract_json_field(val, field_path)
                .map(|v| re.is_match(&v))
                .unwrap_or(false)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Extract a field value from a JSON line using a dot-separated path.
/// Handles simple cases like `.name`, `.metadata.name`.
fn extract_json_field(json_line: &str, path: &str) -> Option<String> {
    let path = path.strip_prefix('.').unwrap_or(path);
    let keys: Vec<&str> = path.split('.').collect();
    if keys.is_empty() {
        return None;
    }

    let mut current = json_line.trim().to_string();
    for key in &keys {
        let key = key.trim();
        if key.is_empty() {
            return None;
        }
        let quoted_key = format!("\"{key}\"");
        let pos = current.find(&quoted_key)?;
        let after_key = &current[pos + quoted_key.len()..];
        // Skip whitespace and colon
        let after_colon = after_key.trim_start().strip_prefix(':')?;
        let val = after_colon.trim_start();

        // Extract the value: for strings, find closing quote; for others, find comma/bracket/brace/end
        if val.starts_with('"') {
            let end_quote = val[1..].find('"')?;
            current = val[1..=end_quote].to_string();
        } else {
            let end = val.find(|c: char| c == ',' || c == '}' || c == ']' || c == '\n')
                .unwrap_or(val.len());
            current = val[..end].trim().to_string();
        }
    }
    Some(current)
}

/// Tail (last N lines) — mirrors head behavior.
pub fn proc_tail(text: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.len() <= max_lines {
        return text.to_string();
    }
    lines[lines.len().saturating_sub(max_lines)..].join("\n")
}

/// Trim leading and trailing whitespace from each line.
pub fn proc_trim(text: &str) -> String {
    text.lines()
        .map(|l| l.trim())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Keep only the first word of each line.
pub fn proc_first_word(text: &str) -> String {
    text.lines()
        .map(|l| l.split_whitespace().next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Join all lines into one line, separated by a configurable separator (default: space).
pub fn proc_join_lines(text: &str) -> String {
    text.lines()
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Count lines and prefix with a line count + total summary.
pub fn proc_count(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return "0 lines".to_string();
    }
    let mut result = String::with_capacity(text.len());
    let total = lines.len();
    for (i, line) in lines.iter().enumerate() {
        result.push_str(&format!("{:>4}/{}: {}", i + 1, total, line));
        result.push('\n');
    }
    // Trim trailing newline for consistency with other processors
    result.truncate(result.trim_end().len());
    result
}

/// Apply a built-in processor by name. Returns None if not a built-in.
/// When `param` is Some, it overrides the level-based default.
/// When `pattern` is Some, it provides a string param (regex for grep, field spec for cut).
pub fn apply_builtin(name: &str, text: &str, level: Level, param: Option<usize>, pattern: Option<&str>) -> Option<String> {
    match name {
        "strip-ansi" => Some(proc_strip_ansi(text)),
        "truncate" => {
            let limit = param.unwrap_or_else(|| level.head_limit(200));
            Some(proc_truncate(text, limit))
        }
        "head" => {
            let limit = param.unwrap_or_else(|| level.head_limit(40));
            Some(proc_truncate(text, limit))
        }
        "token-budget" => {
            let budget = param.unwrap_or_else(|| match level {
                Level::Lite => 2000,
                Level::Full => 1000,
                Level::Ultra => 500,
            });
            Some(proc_token_budget(text, budget))
        }
        "dedup-blank" => Some(proc_dedup_blank(text)),
        "normalize" => Some(proc_normalize(text)),
        "redact-secrets" => Some(proc_redact_secrets(text)),
        "grep" => {
            let pat = pattern.unwrap_or(".");
            Some(proc_grep(text, pat, false))
        }
        "grep-v" => {
            // No pattern → no-op (keep all lines)
            let pat = pattern.unwrap_or("(?!.*)");
            Some(proc_grep(text, pat, true))
        }
        "cut" => {
            let spec = pattern.unwrap_or("1-");
            Some(proc_cut(text, spec))
        }
        "sort" => Some(proc_sort(text)),
        "uniq" => Some(proc_uniq(text)),
        "collapse" => Some(proc_collapse(text)),
        "sample" => {
            let n = param.unwrap_or(10).max(1);
            Some(proc_sample(text, n))
        }
        "shorten" => Some(proc_shorten(text)),
        "line-number" => Some(proc_line_number(text)),
        "reverse" => Some(proc_reverse(text)),
        "json-grep" => {
            let spec = pattern.unwrap_or(".");
            Some(proc_json_grep(text, spec))
        }
        "trim" => Some(proc_trim(text)),
        "first-word" => Some(proc_first_word(text)),
        "join-lines" => Some(proc_join_lines(text)),
        "count" => Some(proc_count(text)),
        "tail" => {
            let limit = param.unwrap_or_else(|| level.head_limit(40));
            Some(proc_tail(text, limit))
        }
        "passthrough" => Some(text.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_single() {
        let p = Pipeline::single("git-compact");
        assert_eq!(p.len(), 1);
        assert_eq!(p.stages[0].name, "git-compact");
        assert_eq!(p.display(), "git-compact");
    }

    #[test]
    fn pipeline_from_parts() {
        let p = Pipeline::from_parts(
            &["strip-ansi".to_string()],
            "git-compact",
            &["truncate".to_string()],
        );
        assert_eq!(p.len(), 3);
        assert_eq!(p.stages[0].stage_type, StageType::Builtin);
        assert_eq!(p.stages[1].stage_type, StageType::Plugin);
        assert_eq!(p.stages[2].stage_type, StageType::Builtin);
        assert_eq!(p.display(), "strip-ansi → git-compact → truncate");
    }

    #[test]
    fn pipeline_parse() {
        let p = Pipeline::parse("strip-ansi | git-compact | truncate");
        assert_eq!(p.len(), 3);
        assert_eq!(p.stages[0].name, "strip-ansi");
        assert_eq!(p.stages[1].name, "git-compact");
        assert_eq!(p.stages[2].name, "truncate");
    }

    #[test]
    fn conditional_select_default() {
        let cp = ConditionalPipelines {
            default: Some(Pipeline::single("git-compact")),
            ..Default::default()
        };
        let p = cp.select(0, "some output").unwrap();
        assert_eq!(p.stages[0].name, "git-compact");
    }

    #[test]
    fn conditional_select_error() {
        let cp = ConditionalPipelines {
            default: Some(Pipeline::single("git-compact")),
            on_error: Some(Pipeline::parse("strip-ansi | head")),
            ..Default::default()
        };
        // exit_code != 0 → on_error
        let p = cp.select(1, "error output").unwrap();
        assert_eq!(p.display(), "strip-ansi → head");
        // exit_code == 0 → default
        let p = cp.select(0, "ok output").unwrap();
        assert_eq!(p.display(), "git-compact");
    }

    #[test]
    fn conditional_select_large() {
        let cp = ConditionalPipelines {
            default: Some(Pipeline::single("git-compact")),
            on_large: Some(Pipeline::parse("git-compact | token-budget")),
            ..Default::default()
        };
        let large_output = "x".repeat(5000); // > 1000 tokens
        let p = cp.select(0, &large_output).unwrap();
        assert_eq!(p.display(), "git-compact → token-budget");
    }

    #[test]
    fn conditional_select_empty() {
        let cp = ConditionalPipelines {
            default: Some(Pipeline::single("git-compact")),
            on_empty: Some(Pipeline::parse("passthrough")),
            ..Default::default()
        };
        let p = cp.select(0, "").unwrap();
        assert_eq!(p.display(), "passthrough");
    }

    #[test]
    fn conditional_parse() {
        let lines = vec![
            ("".to_string(), "strip-ansi | git-compact".to_string()),
            ("error".to_string(), "head".to_string()),
            ("large".to_string(), "git-compact | token-budget".to_string()),
        ];
        let cp = parse_conditional_pipeline(&lines);
        assert!(cp.default.is_some());
        assert!(cp.on_error.is_some());
        assert!(cp.on_large.is_some());
        assert!(cp.on_empty.is_none());
    }

    #[test]
    fn strip_ansi_basic() {
        let input = "\x1b[31mERROR\x1b[0m: something failed";
        assert_eq!(proc_strip_ansi(input), "ERROR: something failed");
    }

    #[test]
    fn strip_ansi_clean() {
        assert_eq!(proc_strip_ansi("no escape codes"), "no escape codes");
    }

    #[test]
    fn truncate_within_limit() {
        let input = "line1\nline2\nline3";
        assert_eq!(proc_truncate(input, 5), input);
    }

    #[test]
    fn truncate_over_limit() {
        let input = "line1\nline2\nline3\nline4\nline5";
        let result = proc_truncate(input, 3);
        assert!(result.starts_with("line1\nline2\nline3"));
        assert!(result.contains("2 lines truncated"));
    }

    #[test]
    fn token_budget_within() {
        assert_eq!(proc_token_budget("short", 100), "short");
    }

    #[test]
    fn token_budget_over() {
        let input = "a".repeat(400); // 100 tokens
        let result = proc_token_budget(&input, 50);
        assert!(result.len() < input.len());
        assert!(result.contains("truncated to"));
    }

    #[test]
    fn dedup_blank() {
        let input = "line1\n\n\n\nline2\n\nline3";
        assert_eq!(proc_dedup_blank(input), "line1\n\nline2\n\nline3\n");
    }

    #[test]
    fn normalize_trailing_spaces() {
        let input = "line1   \nline2\t\t\n  line3  ";
        assert_eq!(proc_normalize(input), "line1\nline2\n  line3\n");
    }

    #[test]
    fn normalize_blank_lines() {
        let input = "line1\n\n\n\nline2\n\nline3\n\n\n";
        assert_eq!(proc_normalize(input), "line1\n\nline2\n\nline3\n");
    }

    #[test]
    fn normalize_leading_blanks() {
        let input = "\n\n\nline1\nline2";
        assert_eq!(proc_normalize(input), "line1\nline2\n");
    }

    #[test]
    fn normalize_empty() {
        assert_eq!(proc_normalize(""), "");
        assert_eq!(proc_normalize("\n\n\n"), "");
    }

    #[test]
    fn apply_builtin_known() {
        assert!(apply_builtin("strip-ansi", "t", Level::Full, None, None).is_some());
        assert!(apply_builtin("truncate", "t", Level::Full, None, None).is_some());
        assert!(apply_builtin("token-budget", "t", Level::Full, None, None).is_some());
        assert!(apply_builtin("dedup-blank", "t", Level::Full, None, None).is_some());
        assert!(apply_builtin("normalize", "t", Level::Full, None, None).is_some());
        assert!(apply_builtin("head", "t", Level::Full, None, None).is_some());
        assert!(apply_builtin("passthrough", "t", Level::Full, None, None).is_some());
    }

    #[test]
    fn apply_builtin_unknown() {
        assert!(apply_builtin("git-compact", "t", Level::Full, None, None).is_none());
    }

    #[test]
    fn parse_parameterized_stages() {
        let p = Pipeline::parse("strip-ansi | truncate:100 | token-budget:1500");
        assert_eq!(p.len(), 3);
        assert_eq!(p.stages[0].name, "strip-ansi");
        assert_eq!(p.stages[0].param, None);
        assert_eq!(p.stages[1].name, "truncate");
        assert_eq!(p.stages[1].param, Some(100));
        assert_eq!(p.stages[2].name, "token-budget");
        assert_eq!(p.stages[2].param, Some(1500));
    }

    #[test]
    fn display_with_params() {
        let p = Pipeline::parse("strip-ansi | git-compact | truncate:100");
        assert_eq!(p.display(), "strip-ansi → git-compact → truncate:100");
    }

    #[test]
    fn param_overrides_level_default() {
        let lines = (0..500).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n");
        // Without param: Full level truncate = 200 lines
        let default_result = apply_builtin("truncate", &lines, Level::Full, None, None).unwrap();
        assert!(default_result.contains("truncated"));
        // With param: override to 50 lines
        let custom_result = apply_builtin("truncate", &lines, Level::Full, Some(50), None).unwrap();
        assert!(custom_result.contains("truncated"));
        assert!(custom_result.lines().count() < default_result.lines().count());
    }

    #[test]
    fn redact_aws_key() {
        let input = "key=AKIAIOSFODNN7EXAMPLE";
        let out = proc_redact_secrets(input);
        assert!(out.contains("[REDACTED:aws-key]"));
        assert!(!out.contains("AKIAIOSFODNN7EXAMPLE"));
    }

    #[test]
    fn redact_github_token() {
        let input = "token: ghp_ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghij";
        let out = proc_redact_secrets(input);
        assert!(out.contains("[REDACTED:github-token]"));
        assert!(!out.contains("ghp_"));
    }

    #[test]
    fn redact_jwt() {
        let input = "auth: eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abc123signature";
        let out = proc_redact_secrets(input);
        assert!(out.contains("[REDACTED:jwt]"));
        assert!(!out.contains("eyJhbGci"));
    }

    #[test]
    fn redact_bearer_token() {
        let input = "Authorization: Bearer eytoken123456.abcdef.xyz";
        let out = proc_redact_secrets(input);
        assert!(out.contains("[REDACTED:bearer]"));
    }

    #[test]
    fn redact_password_in_url() {
        let input = "postgres://admin:s3cretP4ss@db.example.com:5432/mydb";
        let out = proc_redact_secrets(input);
        assert!(out.contains("[REDACTED]@"));
        assert!(!out.contains("s3cretP4ss"));
    }

    #[test]
    fn redact_private_key() {
        let input = "-----BEGIN RSA PRIVATE KEY-----\nMIIBogIB...\n-----END RSA PRIVATE KEY-----";
        let out = proc_redact_secrets(input);
        assert!(out.contains("[REDACTED:private-key]"));
        assert!(!out.contains("MIIBogIB"));
    }

    #[test]
    fn redact_generic_api_key() {
        let input = "API_KEY=abcdef1234567890abcdef1234567890";
        let out = proc_redact_secrets(input);
        assert!(out.contains("[REDACTED]"));
        assert!(!out.contains("abcdef1234567890abcdef1234567890"));
    }

    #[test]
    fn redact_slack_token() {
        // Build the token at runtime to avoid GitHub push protection flagging it
        let token = format!("xoxb-{}-{}-{}", "0".repeat(12), "0".repeat(13), "a".repeat(24));
        let input = format!("SLACK_TOKEN={token}");
        let out = proc_redact_secrets(&input);
        assert!(out.contains("[REDACTED:slack-token]"));
    }

    #[test]
    fn redact_preserves_normal_text() {
        let input = "commit abc123\nAuthor: zdk\n\n    fix login bug\n";
        let out = proc_redact_secrets(input);
        assert_eq!(out, input);
    }

    #[test]
    fn redact_secrets_is_builtin() {
        assert!(apply_builtin("redact-secrets", "test", Level::Full, None, None).is_some());
    }

    #[test]
    fn grep_keeps_matching_lines() {
        let input = "error: bad\ninfo: ok\nerror: worse\nwarn: meh";
        let result = proc_grep(input, "^error", false);
        assert_eq!(result, "error: bad\nerror: worse");
    }

    #[test]
    fn grep_v_removes_matching_lines() {
        let input = "error: bad\ninfo: ok\nerror: worse\nwarn: meh";
        let result = proc_grep(input, "^error", true);
        assert_eq!(result, "info: ok\nwarn: meh");
    }

    #[test]
    fn grep_invalid_regex_passthrough() {
        let input = "hello\nworld";
        let result = proc_grep(input, "[invalid", false);
        assert_eq!(result, input);
    }

    #[test]
    fn grep_via_apply_builtin() {
        let input = "  M src/main.rs\n?? temp.txt\n  D old.rs";
        let result = apply_builtin("grep", input, Level::Full, None, Some("^\\s*[MADRCU?!]")).unwrap();
        assert_eq!(result, "  M src/main.rs\n?? temp.txt\n  D old.rs");
    }

    #[test]
    fn grep_v_via_apply_builtin() {
        let input = "index abc123..def456\nmode 100644\n+++ b/file.rs\n--- a/file.rs";
        let result = apply_builtin("grep-v", input, Level::Full, None, Some("^(index |mode )")).unwrap();
        assert_eq!(result, "+++ b/file.rs\n--- a/file.rs");
    }

    #[test]
    fn grep_pipeline_parse() {
        let p = Pipeline::parse("grep:^error | head:10");
        assert_eq!(p.stages[0].name, "grep");
        assert_eq!(p.stages[0].pattern.as_deref(), Some("^error"));
        assert_eq!(p.stages[0].stage_type, StageType::Builtin);
        assert_eq!(p.stages[1].name, "head");
        assert_eq!(p.stages[1].param, Some(10));
    }

    #[test]
    fn cut_single_field() {
        let input = "alice 100 x\nbob 200 y\ncharlie 300 z";
        assert_eq!(proc_cut(input, "2"), "100\n200\n300");
    }

    #[test]
    fn cut_multiple_fields() {
        let input = "alice 100 x\nbob 200 y";
        assert_eq!(proc_cut(input, "1,3"), "alice x\nbob y");
    }

    #[test]
    fn cut_range() {
        let input = "a b c d e";
        assert_eq!(proc_cut(input, "2-4"), "b c d");
    }

    #[test]
    fn cut_open_ended_range() {
        let input = "a b c d e";
        assert_eq!(proc_cut(input, "3-"), "c d e");
    }

    #[test]
    fn cut_custom_delimiter() {
        let input = "alice:100:x\nbob:200:y";
        assert_eq!(proc_cut(input, ":;1,3"), "alice x\nbob y");
    }

    #[test]
    fn cut_via_apply_builtin() {
        let input = "alice 100 x\nbob 200 y";
        let result = apply_builtin("cut", input, Level::Full, None, Some("1,2")).unwrap();
        assert_eq!(result, "alice 100\nbob 200");
    }

    #[test]
    fn cut_pipeline_parse() {
        let p = Pipeline::parse("cut:1,3 | head:10");
        assert_eq!(p.stages.len(), 2);
        assert_eq!(p.stages[0].name, "cut");
        assert_eq!(p.stages[0].pattern.as_deref(), Some("1,3"));
        assert_eq!(p.stages[1].name, "head");
        assert_eq!(p.stages[1].param, Some(10));
    }

    // ── sort ────────────────────────────────────────────────────────

    #[test]
    fn sort_basic() {
        let input = "banana\napple\ncherry\ndate";
        assert_eq!(proc_sort(input), "apple\nbanana\ncherry\ndate");
    }

    #[test]
    fn sort_empty() {
        assert_eq!(proc_sort(""), "");
    }

    #[test]
    fn sort_single() {
        assert_eq!(proc_sort("only"), "only");
    }

    #[test]
    fn sort_via_apply_builtin() {
        let result = apply_builtin("sort", "c\na\nb", Level::Full, None, None).unwrap();
        assert_eq!(result, "a\nb\nc");
    }

    // ── uniq ────────────────────────────────────────────────────────

    #[test]
    fn uniq_basic() {
        let input = "a\na\nb\nb\nb\nc\na";
        assert_eq!(proc_uniq(input), "a\nb\nc\na");
    }

    #[test]
    fn uniq_no_dupes() {
        let input = "a\nb\nc";
        assert_eq!(proc_uniq(input), "a\nb\nc");
    }

    #[test]
    fn uniq_all_same() {
        let input = "x\nx\nx\n";
        assert_eq!(proc_uniq(input.trim()), "x");
    }

    #[test]
    fn uniq_via_apply_builtin() {
        let result = apply_builtin("uniq", "a\na\nb\nb\nb", Level::Full, None, None).unwrap();
        assert_eq!(result, "a\nb");
    }

    // ── collapse ────────────────────────────────────────────────────

    #[test]
    fn collapse_basic() {
        let input = "a\na\nb\nc\nc\nc";
        assert_eq!(proc_collapse(input), "a x2\nb\nc x3");
    }

    #[test]
    fn collapse_no_dupes() {
        let input = "a\nb\nc";
        assert_eq!(proc_collapse(input), "a\nb\nc");
    }

    #[test]
    fn collapse_empty() {
        assert_eq!(proc_collapse(""), "");
    }

    #[test]
    fn collapse_via_apply_builtin() {
        let result = apply_builtin("collapse", "a\na\nb", Level::Full, None, None).unwrap();
        assert_eq!(result, "a x2\nb");
    }

    // ── sample ──────────────────────────────────────────────────────

    #[test]
    fn sample_every_2nd() {
        let input = "1\n2\n3\n4\n5\n6";
        assert_eq!(proc_sample(input, 2), "1\n3\n5");
    }

    #[test]
    fn sample_every_3rd() {
        let input = "1\n2\n3\n4\n5\n6";
        assert_eq!(proc_sample(input, 3), "1\n4");
    }

    #[test]
    fn sample_n_1() {
        let input = "1\n2\n3";
        assert_eq!(proc_sample(input, 1), "1\n2\n3");
    }

    #[test]
    fn sample_empty() {
        assert_eq!(proc_sample("", 5), "");
    }

    #[test]
    fn sample_via_apply_builtin() {
        let input = "1\n2\n3\n4\n5\n6";
        let result = apply_builtin("sample", input, Level::Full, Some(2), None).unwrap();
        assert_eq!(result, "1\n3\n5");
    }

    // ── shorten ─────────────────────────────────────────────────────

    #[test]
    fn shorten_paths() {
        let input = "M src/main.rs\nM crates/foo/src/lib.rs";
        let result = proc_shorten(input);
        assert_eq!(result, "M main.rs\nM lib.rs");
    }

    #[test]
    fn shorten_no_paths() {
        let input = "hello world";
        assert_eq!(proc_shorten(input), "hello world");
    }

    #[test]
    fn shorten_empty() {
        assert_eq!(proc_shorten(""), "");
    }

    #[test]
    fn shorten_via_apply_builtin() {
        let input = "modified: src/app.ts";
        let result = apply_builtin("shorten", input, Level::Full, None, None).unwrap();
        assert_eq!(result, "modified: app.ts");
    }

    // ── line-number ─────────────────────────────────────────────────

    #[test]
    fn line_number_basic() {
        let input = "hello\nworld";
        assert_eq!(proc_line_number(input), "   1: hello\n   2: world");
    }

    #[test]
    fn line_number_empty() {
        assert_eq!(proc_line_number(""), "");
    }

    #[test]
    fn line_number_single() {
        assert_eq!(proc_line_number("only"), "   1: only");
    }

    #[test]
    fn line_number_via_apply_builtin() {
        let result = apply_builtin("line-number", "a\nb", Level::Full, None, None).unwrap();
        assert_eq!(result, "   1: a\n   2: b");
    }

    // ── reverse ─────────────────────────────────────────────────────

    #[test]
    fn reverse_basic() {
        let input = "a\nb\nc";
        assert_eq!(proc_reverse(input), "c\nb\na");
    }

    #[test]
    fn reverse_empty() {
        assert_eq!(proc_reverse(""), "");
    }

    #[test]
    fn reverse_single() {
        assert_eq!(proc_reverse("only"), "only");
    }

    #[test]
    fn reverse_via_apply_builtin() {
        let result = apply_builtin("reverse", "1\n2\n3", Level::Full, None, None).unwrap();
        assert_eq!(result, "3\n2\n1");
    }

    // ── json-grep ───────────────────────────────────────────────────

    #[test]
    fn json_grep_basic() {
        let input = r#"{"name": "admin"}
{"name": "guest"}
{"name": "root"}"#;
        let result = proc_json_grep(input, ".name=^admin");
        assert_eq!(result, r#"{"name": "admin"}"#);
    }

    #[test]
    fn json_grep_no_match() {
        let input = r#"{"name": "user1"}
{"name": "user2"}"#;
        let result = proc_json_grep(input, ".name=^admin");
        assert_eq!(result, "");
    }

    #[test]
    fn json_grep_empty() {
        assert_eq!(proc_json_grep("", ".name=.*"), "");
    }

    #[test]
    fn json_grep_via_apply_builtin() {
        let input = r#"{"role": "admin"}
{"role": "viewer"}"#;
        let result = apply_builtin("json-grep", input, Level::Full, None, Some(".role=^admin")).unwrap();
        assert_eq!(result, r#"{"role": "admin"}"#);
    }

    // ── new builtins resolve as StageType::Builtin ──────────────────

    #[test]
    fn resolve_all_new_builtins() {
        for name in &["sort", "uniq", "collapse", "sample", "shorten", "line-number", "reverse", "json-grep", "tail", "trim", "first-word", "join-lines", "count"] {
            assert_eq!(resolve_stage_type(name), StageType::Builtin, "{name} should be Builtin");
        }
    }

    #[test]
    fn all_new_builtins_via_apply_builtin() {
        for name in &["sort", "uniq", "collapse", "reverse", "trim", "first-word", "join-lines", "count"] {
            assert!(apply_builtin(name, "test", Level::Full, None, None).is_some(), "{name}: expected Some");
        }
        assert!(apply_builtin("sample", "test", Level::Full, Some(1), None).is_some());
        assert!(apply_builtin("shorten", "test", Level::Full, None, None).is_some());
        assert!(apply_builtin("line-number", "test", Level::Full, None, None).is_some());
        assert!(apply_builtin("json-grep", "test", Level::Full, None, Some(".foo=bar")).is_some());
        assert!(apply_builtin("tail", "test", Level::Full, Some(1), None).is_some());
    }

    // ── tail ────────────────────────────────────────────────────────
    #[test]
    fn tail_basic() {
        let input = "a\nb\nc\nd\ne";
        assert_eq!(proc_tail(input, 3), "c\nd\ne");
    }

    #[test]
    fn tail_within_limit() {
        let input = "a\nb";
        assert_eq!(proc_tail(input, 5), "a\nb");
    }

    #[test]
    fn tail_empty() {
        assert_eq!(proc_tail("", 10), "");
    }

    #[test]
    fn tail_via_apply_builtin() {
        let input = "1\n2\n3\n4\n5";
        let result = apply_builtin("tail", input, Level::Full, Some(2), None).unwrap();
        assert_eq!(result, "4\n5");
    }

    // ── trim ────────────────────────────────────────────────────────
    #[test]
    fn trim_basic() {
        let input = "  hello  \nworld  \n  !!";
        assert_eq!(proc_trim(input), "hello\nworld\n!!");
    }

    #[test]
    fn trim_empty() {
        assert_eq!(proc_trim(""), "");
    }

    #[test]
    fn trim_via_apply_builtin() {
        let result = apply_builtin("trim", "  foo\nbar  ", Level::Full, None, None).unwrap();
        assert_eq!(result, "foo\nbar");
    }

    // ── first-word ──────────────────────────────────────────────────
    #[test]
    fn first_word_basic() {
        let input = "hello world\nfoo bar baz\nsingle";
        assert_eq!(proc_first_word(input), "hello\nfoo\nsingle");
    }

    #[test]
    fn first_word_empty() {
        assert_eq!(proc_first_word(""), "");
    }

    #[test]
    fn first_word_blank_lines() {
        let input = "hello\n\nworld";
        assert_eq!(proc_first_word(input), "hello\n\nworld");
    }

    #[test]
    fn first_word_via_apply_builtin() {
        let result = apply_builtin("first-word", "M file.rs\nD old.txt\n?? new", Level::Full, None, None).unwrap();
        assert_eq!(result, "M\nD\n??");
    }

    // ── join-lines ──────────────────────────────────────────────────
    #[test]
    fn join_lines_basic() {
        let input = "a\nb\nc";
        assert_eq!(proc_join_lines(input), "a b c");
    }

    #[test]
    fn join_lines_with_blanks() {
        let input = "a\n\n\nb\n\nc";
        assert_eq!(proc_join_lines(input), "a b c");
    }

    #[test]
    fn join_lines_empty() {
        assert_eq!(proc_join_lines(""), "");
    }

    #[test]
    fn join_lines_single() {
        assert_eq!(proc_join_lines("only"), "only");
    }

    #[test]
    fn join_lines_via_apply_builtin() {
        let result = apply_builtin("join-lines", "x\ny\nz", Level::Full, None, None).unwrap();
        assert_eq!(result, "x y z");
    }

    // ── count ───────────────────────────────────────────────────────
    #[test]
    fn count_basic() {
        let input = "a\nb\nc";
        let result = proc_count(input);
        assert!(result.contains("   1/3: a"), "got: {result:?}");
        assert!(result.contains("   3/3: c"), "got: {result:?}");
    }

    #[test]
    fn count_empty() {
        assert_eq!(proc_count(""), "0 lines");
    }

    #[test]
    fn count_single() {
        let result = proc_count("only");
        assert_eq!(result, "   1/1: only");
    }

    #[test]
    fn count_via_apply_builtin() {
        let result = apply_builtin("count", "a\nb", Level::Full, None, None).unwrap();
        assert!(result.contains("   1/2: a"));
        assert!(result.contains("   2/2: b"));
    }
}
