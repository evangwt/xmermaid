use super::body_lines;
use crate::ast::{
    DiagramAst, EdgeMarker, FlowDirection, Label, UsecaseAst, UsecaseBoundary,
    UsecaseAdornment, UsecaseNode, UsecaseNodeKind, UsecaseRelation, UsecaseRelationKind,
};
use crate::error::ParseError;
use std::collections::{HashMap, HashSet};

fn problem(text: impl Into<String>) -> ParseError {
    ParseError::UnexpectedToken(text.into())
}

pub(super) fn parse(input: &str) -> Result<DiagramAst, ParseError> {
    let mut nodes = Vec::new();
    let mut boundaries = Vec::new();
    let mut relationships = Vec::new();
    let mut active: Option<String> = None;
    let mut names = HashSet::new();
    let mut direction = None;

    for line in body_lines(input) {
        let text = line.trim();
        if text.is_empty() || text.starts_with("%%") { continue; }
        if text == "end" {
            if active.take().is_none() { return Err(problem("Unmatched use case boundary end")); }
            continue;
        }
        if let Some(word) = text.strip_prefix("direction ") {
            require_outside(&active, "direction")?;
            let value = match word.trim() {
                "TB" | "TD" => FlowDirection::TD,
                "BT" => FlowDirection::BT,
                "LR" => FlowDirection::LR,
                "RL" => FlowDirection::RL,
                _ => return Err(problem("Use case direction must be TB, BT, LR or RL")),
            };
            if direction.replace(value).is_some() { return Err(problem("Repeated use case direction")); }
            continue;
        }
        if let Some(body) = text.strip_prefix("systemBoundary ") {
            require_outside(&active, "nested system boundary")?;
            let decl = declaration(body)?;
            if !decl.suffix.is_empty() {
                return Err(problem(format!("Unsupported use case boundary suffix: {}", decl.suffix)));
            }
            if !names.insert(decl.id.clone()) { return Err(problem(format!("Duplicate use case ID: {}", decl.id))); }
            active = Some(decl.id.clone());
            boundaries.push(UsecaseBoundary { id: decl.id, label: decl.label });
            continue;
        }
        if let Some(relation) = relationship(text)? {
            require_outside(&active, "relationship")?;
            relationships.push(relation);
            continue;
        }
        let word = text.split_whitespace().next().unwrap_or_default();
        if matches!(word, "note" | "json" | "classDef" | "class" | "style" | "click" | "linkStyle") {
            return Err(problem(format!("Unsupported use case statement: {word}")));
        }
        let actor = text.starts_with("actor ");
        let body = text.strip_prefix("actor ").or_else(|| text.strip_prefix("usecase ")).unwrap_or(text);
        let decl = declaration(body)?;
        if !names.insert(decl.id.clone()) { return Err(problem(format!("Duplicate use case ID: {}", decl.id))); }
        let kind = if actor { UsecaseNodeKind::Actor }
            else if decl.rectangular { UsecaseNodeKind::Rectangle }
            else { UsecaseNodeKind::Ellipse };
        let adornment = adornment(decl.suffix, kind)?;
        nodes.push(UsecaseNode {
            id: decl.id, label: decl.label, boundary: active.clone(), kind, adornment,
        });
    }
    if let Some(active) = active { return Err(problem(format!("Unclosed use case boundary: {active}"))); }
    if nodes.is_empty() { return Err(ParseError::EmptyInput); }
    let represented = nodes.iter().filter_map(|x| x.boundary.as_deref()).collect::<HashSet<_>>();
    for b in &boundaries {
        if !represented.contains(b.id.as_str()) { return Err(problem(format!("Empty use case boundary: {}", b.id))); }
    }
    let kinds = nodes.iter().map(|n| (n.id.as_str(), n.kind)).collect::<HashMap<_,_>>();
    for relation in &relationships {
        let actor = |name: &str| {
            kinds.get(name).map(|x| *x == UsecaseNodeKind::Actor)
                .ok_or_else(|| problem(format!("Undeclared use case endpoint: {name}")))
        };
        let from_actor = actor(&relation.from)?;
        let to_actor = actor(&relation.to)?;
        match relation.kind {
            UsecaseRelationKind::Include | UsecaseRelationKind::Extend if from_actor || to_actor => {
                return Err(problem("Include and extend need use case endpoints"));
            }
            UsecaseRelationKind::Generalization if from_actor != to_actor => {
                return Err(problem("Generalization cannot connect an actor to a use case"));
            }
            _ => {}
        }
    }
    Ok(DiagramAst::Usecase(UsecaseAst {
        direction: direction.unwrap_or(FlowDirection::TD), nodes, boundaries, relationships,
    }))
}

fn require_outside(active: &Option<String>, word: &str) -> Result<(), ParseError> {
    if active.is_some() { Err(problem(format!("Unexpected {word} inside use case boundary"))) }
    else { Ok(()) }
}

struct Name<'a> {
    id: String,
    text: &'a str,
    tail: &'a str,
}

fn read_name(text: &str) -> Result<Name<'_>, ParseError> {
    let text = text.trim_start();
    if let Some(rest) = text.strip_prefix('"') {
        let j = rest.find('"').ok_or_else(|| problem("Unclosed use case name"))?;
        let name = &rest[..j];
        let id = normalize_id(name)?;
        return Ok(Name { id, text: name, tail: rest[j+1..].trim_start() });
    }
    let j = text.char_indices().find_map(|(i,c)| {
        let tail = &text[i..];
        (c.is_whitespace() || matches!(c,'('| '[' | '@' | ':' | '\'' | '"' | ';' | '<' | '{' | '}' | ']' | ')')
         || tail.starts_with("--") || tail.starts_with("..>")).then_some(i)
    }).unwrap_or(text.len());
    let word = &text[..j];
    if word.is_empty() || !word.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.')) {
        return Err(problem(format!("Invalid use case name: {word}")));
    }
    Ok(Name { id: word.to_string(), text: word, tail: text[j..].trim_start() })
}

fn normalize_id(label: &str) -> Result<String, ParseError> {
    let id = label.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect::<String>();
    let id = id.trim_matches('_');
    if id.is_empty() { Err(problem("Use case labels without an identifier must contain letters or numbers")) }
    else { Ok(id.to_string()) }
}

struct Declaration<'a> {
    id: String,
    label: Label,
    rectangular: bool,
    suffix: &'a str,
}

fn declaration(text: &str) -> Result<Declaration<'_>, ParseError> {
    let name = read_name(text)?;
    let (raw, rectangular, suffix) = match name.tail.chars().next() {
        Some(begin @ ('(' | '[')) => {
            let end = if begin == '(' { ')' } else { ']' };
            let body = &name.tail[1..];
            let mut quoted = false;
            let i = body.char_indices().find_map(|(i, c)| {
                if c == '"' { quoted = !quoted; }
                (c == end && !quoted).then_some(i)
            }).ok_or_else(|| problem("Unclosed use case display label"))?;
            (&body[..i], begin == '[', body[i+1..].trim_start())
        }
        _ => (name.text, false, name.tail),
    };
    let label = plain_label(raw)?;
    Ok(Declaration { id: name.id, label, rectangular, suffix })
}

fn adornment(mut suffix: &str, kind: UsecaseNodeKind) -> Result<Option<UsecaseAdornment>, ParseError> {
    let mut data = UsecaseAdornment::default();
    if let Some(body) = suffix.strip_prefix("@{") {
        let (fields, tail) = body.split_once('}').ok_or_else(|| problem("Unclosed use case metadata"))?;
        suffix = tail.trim_start();
        let mut seen = HashSet::new();
        for field in fields.split(',') {
            let (key, value) = field.split_once(':').ok_or_else(|| problem("Invalid use case metadata field"))?;
            let key = key.trim();
            let value = value.trim();
            if !seen.insert(key) { return Err(problem(format!("Repeated use case metadata: {key}"))); }
            match key {
                "type" if kind == UsecaseNodeKind::Actor => {
                    data.hollow = match value {
                        "normal" | r#""normal""# => false,
                        "hollow" | r#""hollow""# => true,
                        _ => return Err(problem("Unsupported use case actor type")),
                    };
                }
                "business" if kind != UsecaseNodeKind::Rectangle => {
                    data.business = match value {
                        "true" => true,
                        "false" => false,
                        _ => return Err(problem("Use case business metadata must be true or false")),
                    };
                }
                _ => return Err(problem(format!("Unsupported use case metadata: {key}"))),
            }
        }
    }
    if let Some(raw) = suffix.strip_prefix("<<") {
        let (raw, tail) = raw.split_once(">>").ok_or_else(|| problem("Unclosed use case stereotype"))?;
        if raw.contains(['<', '>']) || raw.chars().count() > 96 {
            return Err(problem("Invalid use case stereotype"));
        }
        data.stereotype = Some(plain_label(raw)?);
        suffix = tail.trim_start();
    }
    if !suffix.is_empty() {
        return Err(problem(format!("Unsupported use case declaration suffix: {suffix}")));
    }
    Ok((data.hollow || data.business || data.stereotype.is_some()).then_some(data))
}

fn plain_label(text: &str) -> Result<Label, ParseError> {
    let text = text.trim();
    let raw = if let Some(quoted) = text.strip_prefix('"') {
        let label = quoted.strip_suffix('"').ok_or_else(|| problem("Unclosed use case label"))?;
        if label.contains('"') { return Err(problem("Trailing data after quoted use case label")); }
        label
    } else {
        if text.contains(['"', '\'', '(', ')', '[', ']', '{', '}']) || text.contains(":::") {
            return Err(problem("Reserved character in unquoted use case label"));
        }
        text
    };
    if raw.starts_with('`') { return Err(problem("Rich Markdown use case labels are not supported")); }
    let safe = Label::sanitize(raw);
    if safe.is_empty() { Err(problem("Empty use case label")) } else { Ok(safe) }
}

#[derive(Clone, Copy)]
enum Operator { Arrow, BackArrow, Plain, Circle, BackCircle, Cross, BackCross, General, Dependency }

fn operator(text: &str) -> Option<(Operator,u8,&str)> {
    for (token, kind) in [
        ("--|>",Operator::General), ("..>",Operator::Dependency), ("--o",Operator::Circle),
        ("o--",Operator::BackCircle), ("--x",Operator::Cross), ("x--",Operator::BackCross),
    ] {
        if let Some(tail) = text.strip_prefix(token) { return Some((kind,1,tail.trim_start())); }
    }
    let back = text.starts_with('<');
    let raw = if back { &text[1..] } else { text };
    let dashes = raw.bytes().take_while(|c| *c == b'-').count();
    if !(2..=17).contains(&dashes) { return None; }
    let length = (dashes-1) as u8;
    let tail = &raw[dashes..];
    if back { return Some((Operator::BackArrow,length,tail.trim_start())); }
    if let Some(tail) = tail.strip_prefix('>') { return Some((Operator::Arrow,length,tail.trim_start())); }
    Some((Operator::Plain,length,tail.trim_start()))
}

fn relationship(text: &str) -> Result<Option<UsecaseRelation>, ParseError> {
    let left = read_name(text)?;
    let Some((mut op,mut length,mut right)) = operator(left.tail) else { return Ok(None); };
    let mut label = None;
    let mut kind = UsecaseRelationKind::Association;
    let mut start_marker = None;
    let mut end_marker = None;
    if matches!(op,Operator::Dependency) {
        let body = right.strip_prefix(':').ok_or_else(|| problem("Use case dependency needs ': include' or ': extend'"))?.trim_start();
        let (key,tail) = body.split_once(char::is_whitespace).ok_or_else(|| problem("Use case dependency has no target"))?;
        let (rel,text) = match key {
            "include" => (UsecaseRelationKind::Include,"«include»"),
            "extend" => (UsecaseRelationKind::Extend,"«extend»"),
            _ => return Err(problem("Unknown use case dependency kind")),
        };
        kind = rel;
        label = Some(Label::sanitize(text));
        right = tail;
    } else if matches!(op,Operator::Plain) && !read_name(right).is_ok_and(|x| x.tail.is_empty()) {
        let mut in_quotes = false;
        let marker = right.char_indices().find_map(|(i,c)| {
            if c=='"' { in_quotes=!in_quotes; }
            if i>0 && !in_quotes && (c=='-' || c=='<') {
                let previous = right[..i].chars().next_back().unwrap_or_default();
                if !previous.is_whitespace() { return None; }
                if let Some((kind,dash,remaining))=operator(&right[i..]) {
                    if matches!(kind, Operator::Arrow | Operator::BackArrow | Operator::Plain)
                        && read_name(remaining).is_ok_and(|x| x.tail.is_empty()) {
                        return Some((i,kind,dash,remaining));
                    }
                }
            }
            None
        }).ok_or_else(|| problem("Invalid labelled use case association"))?;
        label = Some(plain_label(&right[..marker.0])?);
        op=marker.1; length=marker.2; right=marker.3;
    }
    let right = read_name(right)?;
    if !right.tail.is_empty() { return Err(problem("Trailing data after use case relationship target")); }
    let (from,to) = if matches!(op,Operator::BackArrow) { (right.id,left.id) } else { (left.id,right.id) };
    match op {
        Operator::Arrow | Operator::BackArrow => end_marker=Some(EdgeMarker::Arrow),
        Operator::Circle => end_marker=Some(EdgeMarker::Circle),
        Operator::BackCircle => start_marker=Some(EdgeMarker::Circle),
        Operator::Cross => end_marker=Some(EdgeMarker::Cross),
        Operator::BackCross => start_marker=Some(EdgeMarker::Cross),
        Operator::General => { end_marker=Some(EdgeMarker::Triangle); kind=UsecaseRelationKind::Generalization; },
        Operator::Plain | Operator::Dependency => {}
    }
    Ok(Some(UsecaseRelation { from,to,kind,label,start_marker,end_marker,min_length:length }))
}
