//! Sanitized label text and the markup-to-plain-text pipeline.
//!
//! `Label` is the only way display text enters the AST: the parser wraps raw
//! user text in `Label::sanitize`, which converts `<br>` tags to real line
//! breaks, strips other markup, unwraps Mermaid markdown string labels, and
//! decodes entity codes. The inner string is private and serde-transparent, so
//! the serialized (real-WASM) contract stays a plain JSON string.

use std::fmt;
use std::ops::Deref;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Label(String);

impl Label {
    /// The single entry point for display text: run the full sanitizer
    /// pipeline. A raw, unsanitized `String` cannot become a `Label`.
    pub fn sanitize(text: &str) -> Self {
        Self(sanitize_label_text(text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn into_string(self) -> String {
        self.0
    }

    /// Concatenate already-sanitized label parts with a separator.
    ///
    /// This is the only way to compose display text from existing labels: it
    /// accepts Label values only, so sanitized text can never be re-sanitized
    /// (a second pass would strip entity-decoded literal markup such as
    /// &lt;b&gt;). For a program-generated fragment, sanitize that fragment
    /// alone first and pass it as a part.
    pub fn join(parts: &[Label], separator: &str) -> Self {
        let mut text = String::new();
        for (index, part) in parts.iter().enumerate() {
            if index > 0 {
                text.push_str(separator);
            }
            text.push_str(part.as_str());
        }
        Self(text)
    }

    /// The longest prefix of this label followed by an ellipsis that `fits`
    /// accepts, or the whole label when `fits` accepts it as it is.
    ///
    /// Shortening derives display text from text that was already sanitized,
    /// like `join` does, so it never runs the sanitizer a second time. The
    /// ellipsis keeps the cut visible instead of silently dropping the tail.
    pub fn shortened(&self, fits: impl Fn(&str) -> bool) -> Self {
        if fits(&self.0) {
            return self.clone();
        }
        let mut kept = String::new();
        for character in self.0.chars() {
            let mut candidate = kept.clone();
            candidate.push(character);
            if !fits(&format!("{candidate}…")) {
                break;
            }
            kept = candidate;
        }
        Self(format!("{kept}…"))
    }
}

impl fmt::Display for Label {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Deref for Label {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AsRef<str> for Label {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl PartialEq<&str> for Label {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<Label> for &str {
    fn eq(&self, other: &Label) -> bool {
        *self == other.0
    }
}

impl PartialEq<String> for Label {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl PartialEq<str> for Label {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<Label> for str {
    fn eq(&self, other: &Label) -> bool {
        self == &other.0
    }
}

/// Normalize Mermaid label text into the plain-text form this renderer draws:
/// explicit line breaks plus literal characters.
///
/// Order matters. `<br>` variants become line breaks while they are still raw
/// tag text; remaining markup tags are stripped because labels are never
/// rendered as trusted HTML; markdown string fences lose their emphasis
/// markers; Mermaid entity codes decode last so escaped forms such as
/// `&lt;b&gt;` stay literal text instead of turning back into markup.
fn sanitize_label_text(text: &str) -> String {
    let plain = strip_markdown_string_wrapper(strip_markup_tags(&convert_br_line_breaks(text)).trim());
    let decoded = decode_label_entities(&decode_standard_entities(&plain));
    decoded.trim().to_string()
}

/// Build a gitgraph node's display label from its commit id, branch, and tag,
/// normalizing every component through `sanitize_label_text`. The commit `id`
/// used for identity lookups is kept raw separately (see
/// `GitCommit::display_label`), so sanitizing the display can never break
/// duplicate detection, cherry-pick, or parent edges.
pub(crate) fn gitgraph_display_label(id: &str, branch: &str, tag: Option<&str>) -> Label {
    let mut parts = vec![Label::sanitize(id), Label::sanitize(branch)];
    if let Some(tag) = tag {
        parts.push(Label::sanitize(tag));
    }
    Label::join(&parts, "\n")
}

/// Decode the standard HTML entities labels use (`&lt;`, `&gt;`, `&amp;`,
/// `&quot;`, `&#39;`, numeric forms). Safe here because markup stripping
/// already ran, so decoding cannot resurrect a tag into rendered markup —
/// the result is always drawn as literal text.
fn decode_standard_entities(text: &str) -> String {
    // Longest reference scanned as an entity; real ones are far shorter.
    const MAX_ENTITY_LENGTH: usize = 16;
    if !text.contains('&') {
        return text.to_string();
    }
    let bytes = text.as_bytes();
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    while let Some(offset) = text[cursor..].find('&') {
        let start = cursor + offset;
        let mut close = None;
        for (index, byte) in bytes[start + 1..].iter().enumerate() {
            if *byte == b';' {
                close = Some(start + 1 + index);
                break;
            }
            if *byte == b'&' || *byte == b'\n' || index >= MAX_ENTITY_LENGTH {
                break;
            }
        }
        let Some(close) = close else {
            output.push_str(&text[cursor..start + 1]);
            cursor = start + 1;
            continue;
        };
        let code = &text[start + 1..close];
        let decoded = if let Some(hex) = code.strip_prefix("#x").or_else(|| code.strip_prefix("#X")) {
            u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
        } else if let Some(decimal) = code.strip_prefix('#') {
            decimal.parse::<u32>().ok().and_then(char::from_u32)
        } else {
            match code {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{00a0}'),
                _ => None,
            }
        };
        match decoded {
            Some(character) => {
                output.push_str(&text[cursor..start]);
                output.push(character);
                cursor = close + 1;
            }
            None => {
                output.push_str(&text[cursor..start + 1]);
                cursor = start + 1;
            }
        }
    }
    output.push_str(&text[cursor..]);
    output
}

/// Convert `<br>`, `<br/>`, and `<br />` (any casing) into line breaks.
fn convert_br_line_breaks(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    while let Some(offset) = lower[cursor..].find("<br") {
        let start = cursor + offset;
        let mut index = start + 3;
        while bytes.get(index).is_some_and(|byte| byte.is_ascii_whitespace()) {
            index += 1;
        }
        if bytes.get(index) == Some(&b'/') {
            index += 1;
        }
        if bytes.get(index) == Some(&b'>') {
            output.push_str(&text[cursor..start]);
            output.push('\n');
            cursor = index + 1;
        } else {
            output.push_str(&text[cursor..start + 3]);
            cursor = start + 3;
        }
    }
    output.push_str(&text[cursor..]);
    output
}

/// Remove markup tags (`<b>`, `</b>`, `<span style="...">`) from label text.
/// A tag must close within a bounded span and on the same line, so a stray
/// `<` stays visible instead of swallowing the rest of the label.
fn strip_markup_tags(text: &str) -> String {
    const MAX_TAG_SPAN: usize = 128;
    let bytes = text.as_bytes();
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0;
    while let Some(offset) = text[cursor..].find('<') {
        let start = cursor + offset;
        let Some(&next) = bytes.get(start + 1) else { break };
        let mut close = None;
        if next.is_ascii_alphabetic() || next == b'/' {
            let limit = (start + 1 + MAX_TAG_SPAN).min(bytes.len());
            for (index, byte) in bytes[start + 1..limit].iter().enumerate() {
                if *byte == b'>' {
                    close = Some(start + 1 + index);
                    break;
                }
                if *byte == b'\n' || *byte == b'<' {
                    break;
                }
            }
        }
        match close {
            Some(close) => {
                output.push_str(&text[cursor..start]);
                cursor = close + 1;
            }
            None => {
                output.push_str(&text[cursor..start + 1]);
                cursor = start + 1;
            }
        }
    }
    output.push_str(&text[cursor..]);
    output
}

/// Unwrap a Mermaid markdown string label (`` `text` ``) and drop emphasis
/// markers, keeping the words themselves. Underscores stay literal so
/// snake_case names survive; only labels fenced in backticks are treated as
/// markdown, matching Mermaid's markdown-string behavior.
fn strip_markdown_string_wrapper(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('`') && trimmed.ends_with('`') {
        let inner = &trimmed[1..trimmed.len() - 1];
        return inner
            .replace("**", "")
            .replace("~~", "")
            .replace('`', "")
            .replace('*', "");
    }
    trimmed.to_string()
}

/// Decode Mermaid entity codes in labels: `#9829;`, `#x2665;`, and the named
/// forms `#quot;`, `#amp;`, `#lt;`, `#gt;`, `#apos;`.
fn decode_label_entities(text: &str) -> String {
    if !text.contains('#') {
        return text.to_string();
    }
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(hash) = rest.find('#') {
        output.push_str(&rest[..hash]);
        rest = &rest[hash + 1..];
        let Some(semicolon) = rest.find(';') else {
            output.push('#');
            break;
        };
        let (code, remainder) = rest.split_at(semicolon);
        let decoded = if let Some(hex) = code.strip_prefix('x').or_else(|| code.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
        } else if let Ok(number) = code.parse::<u32>() {
            char::from_u32(number)
        } else {
            match code {
                "quot" => Some('"'),
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "apos" => Some('\''),
                _ => None,
            }
        };
        match decoded {
            Some(character) => output.push(character),
            None => {
                output.push('#');
                output.push_str(code);
                output.push(';');
            }
        }
        rest = &remainder[1..];
    }
    output.push_str(rest);
    output
}
