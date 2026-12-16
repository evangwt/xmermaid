use crate::{
    ast::{DirectoryTreeAst, DirectoryTreeIcon, DirectoryTreeRow},
    Label, ParseError,
};

const MAX_ROWS: usize = 500;
const MAX_DEPTH: usize = 32;

fn invalid(message: impl Into<String>) -> ParseError {
    ParseError::UnexpectedToken(message.into())
}

pub(super) fn parse(source: &str) -> Result<DirectoryTreeAst, ParseError> {
    let mut chart = DirectoryTreeAst {
        title: None,
        rows: vec![DirectoryTreeRow {
            label: Label::sanitize("/"),
            parent: None,
            directory: true,
            description: None,
            highlight: false,
            icon: None,
        }],
    };
    let lines: Vec<_> = source
        .lines()
        .enumerate()
        .skip(1)
        .filter(|(_, line)| {
            let text = line.trim();
            !text.is_empty() && !text.starts_with("%%")
        })
        .collect();
    let uses_branches = lines.iter().any(|(_, line)| branch(line).is_some());
    let mut ancestors = Vec::<(usize, usize)>::new();
    for (index, line) in lines {
        let err = |message: &str| invalid(format!("TreeView line {}: {message}", index + 1));
        let statement = line.trim();
        if let Some(title) = statement.strip_prefix("title ") {
            if chart.rows.len() != 1 || chart.title.is_some() {
                return Err(err("title must appear once before any node."));
            }
            chart.title = Some(scalar(title).map_err(|_| err("invalid title."))?);
            continue;
        }
        let (level, text) = if uses_branches {
            if let Some((index, after)) = branch(line) {
                let body = after
                    .trim_start_matches(['─', '━'])
                    .trim_start_matches([' ', '\t']);
                if body.is_empty() {
                    return Err(err("empty branch."));
                }
                (column(&line[..index]) + 1, body)
            } else if statement
                .chars()
                .all(|c| matches!(c, ' ' | '\t' | '│' | '┃' | '─' | '━'))
            {
                continue;
            } else if !line.starts_with([' ', '\t']) {
                (0, statement)
            } else {
                return Err(err(
                    "use a branch prefix on indented rows in box-drawing mode.",
                ));
            }
        } else {
            (
                column(&line[..line.len() - line.trim_start_matches([' ', '\t']).len()]),
                statement,
            )
        };
        while ancestors.last().is_some_and(|(indent, _)| *indent >= level) {
            ancestors.pop();
        }
        if chart.rows.len() > MAX_ROWS || ancestors.len() >= MAX_DEPTH {
            return Err(err("too many rows or levels."));
        }
        let parent = ancestors.last().map(|(_, i)| *i).unwrap_or(0);
        let (label, directory, description, highlight, icon) =
            parse_row(text).map_err(|e| err(e))?;
        ancestors.push((level, chart.rows.len()));
        chart.rows.push(DirectoryTreeRow {
            label,
            parent: Some(parent),
            directory,
            description,
            highlight,
            icon,
        });
    }
    if chart.rows.len() == 1 {
        return Err(ParseError::EmptyInput);
    }
    Ok(chart)
}

fn column(s: &str) -> usize {
    s.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

fn branch(s: &str) -> Option<(usize, &str)> {
    let start = s.trim_start_matches([' ', '\t', '│', '┃']);
    let pos = s.len() - start.len();
    let c = start.chars().next()?;
    if !matches!(c, '├' | '└' | '┣' | '┗') {
        return None;
    }
    Some((pos, &start[c.len_utf8()..]))
}

fn scalar(s: &str) -> Result<Label, ()> {
    let s = s.trim();
    let content = match s.chars().next() {
        Some(c @ ('"' | '\'')) => s[1..]
            .strip_suffix(c)
            .filter(|text| !text.contains(c))
            .ok_or(())?,
        _ => s,
    };
    let label = Label::sanitize(content);
    if label.trim().is_empty() || content.chars().count() > 600 {
        return Err(());
    }
    Ok(label)
}

fn split_annotations(text: &str) -> Result<(&str, &str), &'static str> {
    if let Some(quote @ ('"' | '\'')) = text.chars().next() {
        let end = 2 + text[1..].find(quote).ok_or("unclosed quoted name.")?;
        let after = &text[end..];
        if !after.is_empty() && !after.starts_with([' ', '\t']) {
            return Err("expected whitespace before annotations.");
        }
        return Ok((&text[1..end - 1], after.trim_start()));
    }
    let end = text
        .char_indices()
        .find(|(i, c)| {
            c.is_whitespace() && {
                let rest = text[*i..].trim_start();
                [":::", "icon(", "##"]
                    .iter()
                    .any(|prefix| rest.starts_with(prefix))
            }
        })
        .map_or(text.len(), |(index, _)| index);
    Ok((text[..end].trim_end(), text[end..].trim_start()))
}

type RowFields = (Label, bool, Option<Label>, bool, Option<DirectoryTreeIcon>);

fn parse_row(text: &str) -> Result<RowFields, &'static str> {
    let (name, mut rest) = split_annotations(text)?;
    let directory = name.ends_with('/');
    let label = Label::sanitize(name.strip_suffix('/').unwrap_or(name));
    if label.trim().is_empty()
        || name.chars().count() > 600
        || (!text.starts_with(['"', '\''])
            && ["##", ":::", "icon("]
                .iter()
                .any(|prefix| name.starts_with(prefix)))
    {
        return Err("invalid filename or directory name.");
    }
    let (mut description, mut highlight, mut icon) = (None, false, None);
    while !rest.is_empty() {
        if let Some(value) = rest.strip_prefix("##") {
            description = Some(scalar(value).map_err(|_| "empty or oversized description.")?);
            break;
        }
        if let Some(value) = rest.strip_prefix(":::") {
            let value = value.trim_start();
            let stop = value.find(char::is_whitespace).unwrap_or(value.len());
            if highlight || &value[..stop] != "highlight" {
                return Err("only one built-in :::highlight is supported.");
            }
            highlight = true;
            rest = value[stop..].trim_start();
            continue;
        }
        if let Some(value) = rest.strip_prefix("icon(") {
            let (name, after) = value.split_once(')').ok_or("unclosed icon annotation.")?;
            if icon.is_some() || !after.is_empty() && !after.starts_with([' ', '\t']) {
                return Err("icons need a single whitespace-delimited annotation.");
            }
            icon =
                Some(match name {
                    "" | "none" => DirectoryTreeIcon::None,
                    "file" | "mermaid-treeview:file" => DirectoryTreeIcon::File,
                    "folder" | "mermaid-treeview:folder" => DirectoryTreeIcon::Folder,
                    _ => return Err(
                        "only built-in icons are supported; external icon packs are not loaded.",
                    ),
                });
            rest = after.trim_start();
            continue;
        }
        return Err("unsupported annotation after filename.");
    }
    Ok((label, directory, description, highlight, icon))
}

/// Re-read only this diagram's bounded YAML subset before common metadata is stripped.
pub(super) fn configure(chart: &mut DirectoryTreeAst, source: &str) -> Result<(), ParseError> {
    let mut lines = source
        .lines()
        .skip_while(|line| line.trim().is_empty() || line.trim().starts_with("%%"));
    let mut show_icons = None;
    if lines.next().is_some_and(|line| line.trim() == "---") {
        let (mut config_seen, mut config_active, mut section, mut closed) =
            (false, false, None, false);
        for line in lines {
            let text = line.trim();
            if text == "---" {
                closed = true;
                break;
            }
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            let indent = line.len() - line.trim_start_matches(' ').len();
            if indent == 0 {
                section = None;
                config_active = false;
                if text == "config:" && !config_seen {
                    config_seen = true;
                    config_active = true;
                } else if let Some(title) = text.strip_prefix("title:") {
                    if chart.title.is_some() {
                        return Err(invalid("TreeView title must be declared once."));
                    }
                    chart.title =
                        Some(scalar(title).map_err(|_| invalid("Invalid TreeView title."))?);
                } else {
                    return Err(invalid("Unsupported TreeView frontmatter option."));
                }
            } else if config_active && text == "treeView:" && section.is_none() {
                section = Some(indent);
            } else if section.is_some_and(|i| i < indent) && show_icons.is_none() {
                show_icons = match text.strip_prefix("showIcons:").map(str::trim) {
                    Some("true") => Some(true),
                    Some("false") => Some(false),
                    _ => {
                        return Err(invalid(
                            "TreeView config only supports boolean treeView.showIcons.",
                        ))
                    }
                };
            } else {
                return Err(invalid(
                    "Unsupported, duplicate, or misplaced TreeView configuration.",
                ));
            }
        }
        if !closed {
            return Err(invalid("Incomplete TreeView frontmatter."));
        }
    }

    for row in &mut chart.rows {
        row.icon = match row.icon {
            Some(DirectoryTreeIcon::None) => None,
            Some(icon) => Some(icon),
            None if show_icons == Some(true) => Some(if row.directory {
                DirectoryTreeIcon::Folder
            } else {
                DirectoryTreeIcon::File
            }),
            None => None,
        };
    }
    Ok(())
}
