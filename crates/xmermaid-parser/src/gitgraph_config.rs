//! The only drawing option honored here is the root branch name, not arbitrary YAML.
use crate::error::ParseError;

fn invalid(text: &str) -> ParseError {
    ParseError::UnexpectedToken(format!("Invalid GitGraph mainBranchName: {text}"))
}

pub(crate) fn primary(input: &str) -> Result<Option<String>, ParseError> {
    let mut lines = input.lines().skip_while(|line| {
        let text = line.trim();
        text.is_empty() || text.starts_with("%%")
    });
    if lines.next().map(str::trim) != Some("---") { return Ok(None); }
    let mut config = false;
    let mut config_child = None;
    let mut git = None;
    let mut git_child = None;
    let mut name = None;
    for raw in lines {
        let text = raw.trim();
        if text == "---" { return Ok(name); }
        if text.is_empty() || text.starts_with('#') { continue; }
        let indent = raw.len() - raw.trim_start().len();
        if indent == 0 {
            config = text == "config:";
            config_child = None;
            git = None;
            git_child = None;
            continue;
        }
        if !config { continue; }
        let level = *config_child.get_or_insert(indent);
        if indent == level {
            git = (text == "gitGraph:").then_some(indent);
            git_child = None;
            continue;
        }
        if git.is_none_or(|g| indent <= g) || indent != *git_child.get_or_insert(indent) { continue; }
        let Some(value) = text.strip_prefix("mainBranchName:") else { continue; };
        if name.is_some() { return Err(invalid("one leading config.gitGraph.mainBranchName is allowed")); }
        let rest = value.trim();
        let value = if let Some(quote @ ('\'' | '"')) = rest.chars().next() {
            let offset = rest[1..].find(quote).ok_or_else(|| invalid(rest))? + 1;
            let tail = rest[offset + 1..].trim();
            if !tail.is_empty() && !tail.starts_with('#') { return Err(invalid(rest)); }
            &rest[1..offset]
        } else { rest.split_once(" #").map_or(rest, |(before, _)| before.trim_end()) };
        if value.is_empty() || value.len() > 128 || value.starts_with(['.','-','/']) || value.ends_with(['.','/']) ||
            value.contains("..") || value.contains("//") || value.ends_with(".lock") ||
            !value.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_' | '/' | '.')) {
            return Err(invalid(rest));
        }
        name = Some(value.to_string());
    }
    Err(invalid("unclosed front matter"))
}
