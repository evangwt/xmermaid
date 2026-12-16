use crate::{ast::QuadrantOptions, config_color::opaque_color, error::ParseError};

fn invalid(value: &str) -> ParseError {
    ParseError::UnexpectedToken(format!("Unsupported Quadrant frontmatter: {value}"))
}

pub(crate) fn read(source: &str) -> Result<Option<QuadrantOptions>, ParseError> {
    let mut lines = source.lines().skip_while(|line| {
        let line = line.trim();
        line.is_empty() || line.starts_with("%%")
    });
    if lines.next().map(str::trim) != Some("---") {
        return Ok(None);
    }
    let mut config = false;
    let mut sections = [false; 2];
    let mut section = None;
    let mut section_indent = None;
    let mut option_indent = [None; 2];
    let mut options = QuadrantOptions::default();
    for line in lines {
        let trimmed = line.trim();
        if trimmed == "---" {
            let has_size = options.chart_width.is_some() || options.chart_height.is_some();
            let has_color = options.quadrant_text_fills.iter().any(Option::is_some);
            return if sections != [has_size, has_color] || (config && !has_size && !has_color) {
                Err(invalid("each section requires at least one supported option"))
            } else {
                Ok((has_size || has_color).then_some(options))
            };
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if !line[..indent].bytes().all(|byte| byte == b' ') {
            return Err(invalid(trimmed));
        }
        let (key, raw) = trimmed.split_once(':').ok_or_else(|| invalid(trimmed))?;
        let value = raw.trim();
        if indent == 0 {
            if key != "config" || config || !value.is_empty() {
                return Err(invalid(trimmed));
            }
            config = true;
            continue;
        }
        if !config {
            return Err(invalid(trimmed));
        }
        let base = *section_indent.get_or_insert(indent);
        if indent == base {
            let index = match key {
                "quadrantChart" => 0,
                "themeVariables" => 1,
                _ => return Err(invalid(trimmed)),
            };
            if !value.is_empty() || sections[index] {
                return Err(invalid(trimmed));
            }
            sections[index] = true;
            section = Some(index);
            continue;
        }
        let index = section.ok_or_else(|| invalid(trimmed))?;
        if indent < base || indent != *option_indent[index].get_or_insert(indent) {
            return Err(invalid(trimmed));
        }
        if index == 0 {
            let dest = match key {
                "chartWidth" => &mut options.chart_width,
                "chartHeight" => &mut options.chart_height,
                _ => return Err(invalid(trimmed)),
            };
            if dest.is_some() {
                return Err(invalid(trimmed));
            }
            *dest = Some(value.parse::<u32>().ok()
                .filter(|n| (256..=2048).contains(n) && value.bytes().all(|b| b.is_ascii_digit()))
                .ok_or_else(|| invalid("chartWidth and chartHeight must be integers in 256..2048"))?);
        } else {
            let slot = match key {
                "quadrant1TextFill" => 0,
                "quadrant2TextFill" => 1,
                "quadrant3TextFill" => 2,
                "quadrant4TextFill" => 3,
                _ => return Err(invalid(trimmed)),
            };
            if options.quadrant_text_fills[slot].is_some() {
                return Err(invalid(trimmed));
            }
            // The documented example writes "ff0000" without a hash.
            let bare = value.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
                .or_else(|| value.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                .unwrap_or(value);
            let color = if bare.len() == 6 && bare.bytes().all(|b| b.is_ascii_hexdigit()) {
                opaque_color(&format!("#{bare}"))
            } else {
                opaque_color(value)
            };
            options.quadrant_text_fills[slot] = Some(color.ok_or_else(||
                invalid("quadrant text fills require opaque hex or a basic color name"))?);
        }
    }
    Err(invalid("missing closing ---"))
}

