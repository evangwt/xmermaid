pub(crate) fn opaque_color(raw: &str) -> Option<String> {
    let value = raw
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(raw)
        .to_ascii_lowercase();
    if let Some(hex) = value.strip_prefix('#') {
        if !hex.bytes().all(|ch| ch.is_ascii_hexdigit()) {
            return None;
        }
        return match hex.len() {
            3 => Some(format!(
                "#{}",
                hex.chars().flat_map(|ch| [ch, ch]).collect::<String>()
            )),
            6 => Some(value),
            _ => None,
        };
    }
    Some(
        match value.as_str() {
            "black" => "#000000",
            "white" => "#ffffff",
            "gray" | "grey" => "#808080",
            "silver" => "#c0c0c0",
            "red" => "#ff0000",
            "maroon" => "#800000",
            "fuchsia" => "#ff00ff",
            "purple" => "#800080",
            "lime" => "#00ff00",
            "green" => "#008000",
            "olive" => "#808000",
            "yellow" => "#ffff00",
            "navy" => "#000080",
            "blue" => "#0000ff",
            "teal" => "#008080",
            "aqua" => "#00ffff",
            _ => return None,
        }
        .to_string(),
    )
}
