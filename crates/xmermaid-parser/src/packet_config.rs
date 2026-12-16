use crate::{Label, ast::PacketOptions, config_color::opaque_color, error::ParseError};

fn invalid(line: &str) -> ParseError {
    ParseError::UnexpectedToken(format!("Unsupported Packet frontmatter: {line}"))
}

/// Read a small scalar-only subset. The only allowed style option is an
/// opaque color for each row segment's leading bit number.
pub(crate) fn read(source: &str) -> Result<(Option<Label>, Option<PacketOptions>), ParseError> {
    let mut lines = source.lines().skip_while(|line| {
        let line = line.trim();
        line.is_empty() || line.starts_with("%%")
    });
    if lines.next().map(str::trim) != Some("---") {
        return Ok((None, None));
    }
    let mut heading = None;
    let mut seen_config = false;
    let mut config = false;
    let mut config_at = None;
    let mut packet_values_at = None;
    let mut theme_packet_at = None;
    let mut section = "";
    let mut saw_packet = false;
    let mut saw_theme = false;
    let mut options = PacketOptions::default();
    let mut present = [false; 3];

    for line in lines {
        let trimmed = line.trim();
        if trimmed == "---" {
            let has_values = present.iter().any(|x| *x);
            let has_color = options.start_byte_color.is_some();
            if (saw_packet && !has_values)
                || (saw_theme && !has_color)
                || (seen_config && !has_values && !has_color)
            {
                return Err(invalid(
                    "Packet configuration must contain a supported option",
                ));
            }
            return Ok((heading, (has_values || has_color).then_some(options)));
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if !line[..indent].bytes().all(|byte| byte == b' ') {
            return Err(invalid(trimmed));
        }
        let (key, value) = trimmed.split_once(':').ok_or_else(|| invalid(trimmed))?;
        let value = value.trim();
        if indent == 0 {
            config = key == "config";
            match key {
                "title" if heading.is_none() => {
                    let caption = value
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .or_else(|| value.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                        .unwrap_or(value)
                        .trim();
                    if caption.is_empty()
                        || caption.starts_with(['"', '\'', '[', '{', '|', '>', '&', '*', '!'])
                        || caption.chars().count() > 120
                    {
                        return Err(invalid(
                            "title must be a non-empty scalar of at most 120 characters",
                        ));
                    }
                    heading = Some(Label::sanitize(caption));
                }
                "config" if !seen_config && value.is_empty() => seen_config = true,
                _ => return Err(invalid(trimmed)),
            }
        } else if !config {
            return Err(invalid(trimmed));
        } else if indent == *config_at.get_or_insert(indent) {
            match key {
                "packet" if !saw_packet && value.is_empty() => saw_packet = true,
                "themeVariables" if !saw_theme && value.is_empty() => saw_theme = true,
                _ => return Err(invalid(trimmed)),
            }
            section = key;
        } else if config_at.is_some_and(|n| indent > n)
            && section == "packet"
            && *packet_values_at.get_or_insert(indent) == indent
        {
            match key {
                "bitsPerRow" if !present[0] => {
                    options.bits_per_row = value
                        .parse::<u32>()
                        .ok()
                        .filter(|n| (1..=128).contains(n))
                        .ok_or_else(|| invalid("bitsPerRow must be an integer in 1..128"))?;
                    present[0] = true;
                }
                "bitOrder" if !present[1] => {
                    options.descending = match value {
                        "ascending" | "\"ascending\"" | "'ascending'" => false,
                        "descending" | "\"descending\"" | "'descending'" => true,
                        _ => return Err(invalid("bitOrder must be ascending or descending")),
                    };
                    present[1] = true;
                }
                "showBits" if !present[2] => {
                    options.show_bits = match value {
                        "true" => true,
                        "false" => false,
                        _ => return Err(invalid("showBits must be a boolean")),
                    };
                    present[2] = true;
                }
                _ => return Err(invalid(trimmed)),
            }
        } else if config_at.is_some_and(|n| indent > n) && section == "themeVariables" {
            match key {
                "packet" if theme_packet_at.is_none() && value.is_empty() => {
                    theme_packet_at = Some(indent)
                }
                "startByteColor"
                    if theme_packet_at.is_some_and(|n| indent > n)
                        && options.start_byte_color.is_none() =>
                {
                    options.start_byte_color = Some(opaque_color(value).ok_or_else(|| {
                        invalid(
                            "startByteColor requires #rgb, #rrggbb, or a basic opaque color name",
                        )
                    })?);
                }
                _ => return Err(invalid(trimmed)),
            }
        } else {
            return Err(invalid(trimmed));
        }
    }
    Err(invalid("missing closing ---"))
}

pub(crate) fn check_size(
    fields: &[crate::ast::PacketField],
    opts: Option<&PacketOptions>,
) -> Result<(), ParseError> {
    let default = PacketOptions::default();
    let opt = opts.unwrap_or(&default);
    let max = fields.last().map_or(0, |field| field.end);
    let visible_bits = if opts.is_some() && opt.show_bits {
        fields.iter().map(|f| u64::from(f.end - f.start) + 1).sum()
    } else {
        0
    };
    if max / opt.bits_per_row >= 256 || visible_bits > 4096 || fields.len() > 4096 {
        return Err(ParseError::UnexpectedToken(
            "Packet preview is limited to 256 rows, 4096 fields, and 4096 visible bit numbers."
                .into(),
        ));
    }
    Ok(())
}
