use crate::{ast::TreemapOptions, error::ParseError};

/// Read only the supported scalar options in a leading Treemap header.
/// This is not a general YAML or arbitrary theme loader.
pub(crate) fn read(source: &str) -> Result<Option<TreemapOptions>, ParseError> {
    let mut lines = source.lines().skip_while(|s| {
        let s = s.trim();
        s.is_empty() || s.starts_with("%%")
    });
    if lines.next().map(str::trim) != Some("---") {
        return Ok(None);
    }
    let invalid = |line: &str| {
        ParseError::UnexpectedToken(format!("Unsupported Treemap frontmatter: {line}"))
    };
    let mut options = TreemapOptions::default();
    let mut in_config = false;
    let mut config_indent = None;
    let mut in_treemap = false;
    let mut treemap_indent = None;
    let mut seen_treemap = false;
    let mut seen_config = false;
    let mut seen_title = false;
    for line in lines {
        let line = line.trim_end();
        let key_line = line.trim_start();
        if key_line == "---" {
            return Ok((!options.is_empty()).then_some(options));
        }
        if key_line.is_empty() || key_line.starts_with('#') {
            continue;
        }
        let spaces = &line[..line.len() - key_line.len()];
        if !spaces.bytes().all(|c| c == b' ') {
            return Err(invalid(key_line));
        }
        let indent = spaces.len();
        let (key, raw) = key_line.split_once(':').ok_or_else(|| invalid(key_line))?;
        let raw = raw.trim();
        if indent == 0 {
            in_treemap = false;
            in_config = key == "config";
            match key {
                "title" if !seen_title && !raw.is_empty() => seen_title = true,
                "config" if !seen_config && raw.is_empty() => seen_config = true,
                _ => return Err(invalid(key_line)),
            }
            continue;
        }
        if !in_config {
            return Err(invalid(key_line));
        }
        let indent_top = *config_indent.get_or_insert(indent);
        if indent == indent_top {
            in_treemap = key == "treemap";
            match key {
                "treemap" if !seen_treemap && raw.is_empty() => seen_treemap = true,
                "theme" if !options.forest && scalar(raw) == "forest" => options.forest = true,
                _ => return Err(invalid(key_line)),
            }
        } else if indent > indent_top && in_treemap && *treemap_indent.get_or_insert(indent) == indent {
            match key {
                "diagramPadding" if options.diagram_padding.is_none() => {
                    let value = raw.parse::<u16>().ok().filter(|n| *n <= 1024)
                        .ok_or_else(|| invalid(key_line))?;
                    options.diagram_padding = Some(value);
                }
                "valueFormat" if options.value_format.is_none() => {
                    let value = scalar(raw);
                    if !supported_format(value) {
                        return Err(invalid(key_line));
                    }
                    options.value_format = Some(value.to_string());
                }
                _ => return Err(invalid(key_line)),
            }
        } else {
            return Err(invalid(key_line));
        }
    }
    Err(invalid("missing closing ---"))
}

fn scalar(value: &str) -> &str {
    for quote in ['\'', '"'] {
        if let Some(body) = value.strip_prefix(quote).and_then(|s| s.strip_suffix(quote)) {
            return body;
        }
    }
    value
}

fn supported_format(format: &str) -> bool {
    if matches!(format, "$" | "," | "$," | "$0,0") {
        return true;
    }
    let format = format.strip_prefix('$').unwrap_or(format);
    let format = format.strip_prefix(',').unwrap_or(format);
    matches!(format.as_bytes(), [b'.', b'0'..=b'6', b'f' | b'%'])
}
