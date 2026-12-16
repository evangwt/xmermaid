use super::{is_safe_color, is_safe_dasharray, is_safe_length, requirement_name};
use crate::ast::{Label, NodeStyle};
use crate::error::ParseError;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Default)]
pub(super) struct RequirementStyles {
    definitions: HashMap<String, NodeStyle>,
    assignments: Vec<(Vec<String>, Vec<String>)>,
    direct: Vec<(Vec<String>, NodeStyle)>,
}

impl RequirementStyles {
    pub(super) fn node_name(&mut self, input: &str) -> Result<Label, ParseError> {
        if let Some((name, classes)) = attachment(input.trim()) {
            let name = requirement_name(name)?;
            self.assignments.push((vec![name.as_str().to_string()], class_list(classes)?));
            return Ok(name);
        }
        requirement_name(input)
    }

    pub(super) fn read(&mut self, statement: &str) -> Result<bool, ParseError> {
        let clean = statement.strip_suffix(';').unwrap_or(statement).trim_end();
        if let Some((keyword, input)) = clean.split_once(char::is_whitespace) {
            match keyword {
                "style" => {
                    let (nodes, tail) = targets(input)?;
                    self.direct.push((nodes, properties(tail)?));
                    return Ok(true);
                }
                "classDef" => {
                    let (classes, tail) = targets(input)?;
                    let style = properties(tail)?;
                    for name in classes {
                        let name = class_name(&name)?;
                        overlay(self.definitions.entry(name).or_default(), &style);
                    }
                    return Ok(true);
                }
                "class" => {
                    let (nodes, tail) = targets(input)?;
                    self.assignments.push((nodes, class_list(tail)?));
                    return Ok(true);
                }
                _ => {}
            }
        }
        if let Some((node, classes)) = attachment(clean) {
            let node = requirement_name(node)?.into_string();
            self.assignments.push((vec![node], class_list(classes)?));
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn resolve(self, names: &HashSet<String>) -> Result<BTreeMap<String, NodeStyle>, ParseError> {
        let mut out = BTreeMap::new();
        if let Some(default) = self.definitions.get("default") {
            out.extend(names.iter().map(|name| (name.clone(), default.clone())));
        }
        let validate = |name: &str| {
            if names.contains(name) { Ok(()) }
            else { Err(problem(format!("Unknown requirement style target: {name}"))) }
        };
        for (nodes, classes) in self.assignments {
            for name in nodes {
                validate(&name)?;
                let item = out.entry(name).or_default();
                for class in &classes {
                    let style = self.definitions.get(class)
                        .ok_or_else(|| problem(format!("Unknown requirement class: {class}")))?;
                    overlay(item, style);
                }
            }
        }
        for (nodes, style) in self.direct {
            for name in nodes {
                validate(&name)?;
                overlay(out.entry(name).or_default(), &style);
            }
        }
        Ok(out)
    }
}

fn problem(text: impl Into<String>) -> ParseError {
    ParseError::UnexpectedToken(text.into())
}

fn overlay(base: &mut NodeStyle, style: &NodeStyle) {
    for (to, from) in [
        (&mut base.fill, &style.fill),
        (&mut base.stroke, &style.stroke),
        (&mut base.color, &style.color),
        (&mut base.stroke_width, &style.stroke_width),
        (&mut base.stroke_dasharray, &style.stroke_dasharray),
        (&mut base.font_weight, &style.font_weight),
    ] {
        if let Some(value) = from { *to = Some(value.clone()); }
    }
}

fn attachment(input: &str) -> Option<(&str, &str)> {
    if let Some(quoted) = input.strip_prefix('"') {
        let end = quoted.find('"')? + 2;
        return Some((&input[..end], input[end..].trim_start().strip_prefix(":::")?));
    }
    let (name, class) = input.split_once(":::")?;
    let name = name.trim();
    (!name.contains(char::is_whitespace)).then_some((name, class))
}

fn targets(mut input: &str) -> Result<(Vec<String>, &str), ParseError> {
    let mut names = Vec::new();
    loop {
        input = input.trim_start();
        let end = if let Some(quoted) = input.strip_prefix('"') {
            quoted.find('"').ok_or_else(|| problem("Unclosed requirement style target"))? + 2
        } else {
            input.find(|c: char| c == ',' || c.is_whitespace()).unwrap_or(input.len())
        };
        let (name, tail) = input.split_at(end);
        names.push(requirement_name(name)?.into_string());
        let tail = tail.trim_start();
        match tail.strip_prefix(',') {
            Some(next) => input = next,
            None => return Ok((names, tail)),
        }
    }
}

fn class_name(name: &str) -> Result<String, ParseError> {
    if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-')) {
        Ok(name.to_string())
    } else {
        Err(problem(format!("Invalid requirement class: {name}")))
    }
}

fn class_list(input: &str) -> Result<Vec<String>, ParseError> {
    input.split(',').map(|name| class_name(name.trim())).collect()
}

fn properties(input: &str) -> Result<NodeStyle, ParseError> {
    let mut result = NodeStyle::default();
    for clause in input.split(',') {
        let (key, raw) = clause.split_once(':').ok_or_else(|| problem("Invalid requirement style property"))?;
        let key = key.trim();
        let value = raw.trim();
        let slot = match key {
            "fill" | "stroke" | "color" if is_safe_color(value) => match key {
                "fill" => &mut result.fill,
                "stroke" => &mut result.stroke,
                _ => &mut result.color,
            },
            "stroke-width" if is_safe_length(value) && value.trim_end_matches("px").parse::<f64>().is_ok_and(|n| n <= 16.0) => &mut result.stroke_width,
            "stroke-dasharray" if !value.is_empty() && value.len() <= 96 && is_safe_dasharray(value) => &mut result.stroke_dasharray,
            "font-weight" if matches!(value, "bold" | "normal") => &mut result.font_weight,
            "fill" | "stroke" | "color" | "stroke-width" | "stroke-dasharray" | "font-weight" => {
                return Err(problem(format!("Invalid requirement style value for {key}")));
            }
            _ => return Err(problem(format!("Unsupported requirement style property: {key}"))),
        };
        slot.replace(value.to_string());
    }
    Ok(result)
}
