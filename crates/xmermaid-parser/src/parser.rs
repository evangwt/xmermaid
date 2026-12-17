mod requirement_style;
mod usecase;

use crate::gantt_dates::{GanttDateFormat, GanttInputScale};
use crate::ast::*;
use crate::error::ParseError;
use crate::label::gitgraph_display_label;
use crate::lexer::Lexer;
use crate::token::{Token, TokenType};

type FlowchartNodeIndices = std::collections::HashMap<String, usize>;

pub struct Parser<'a> {
    input: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    _input: std::marker::PhantomData<&'a str>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        let lexer = Lexer::new(input);
        let mut tokens: Vec<Token> = lexer.collect();
        if tokens.is_empty()
            || tokens
                .last()
                .map(|t| t.ty != TokenType::Eof)
                .unwrap_or(true)
        {
            tokens.push(Token {
                ty: TokenType::Eof,
                value: String::new(),
                line: 0,
            });
        }
        Self {
            input,
            tokens,
            pos: 0,
            _input: std::marker::PhantomData,
        }
    }

    fn current(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
    }

    fn expect(&mut self, ty: TokenType) -> Result<String, ParseError> {
        let token = self.current();
        if token.ty != ty {
            return Err(ParseError::UnexpectedToken(format!(
                "Expected {:?}, got {:?} ('{}') at line {}",
                ty, token.ty, token.value, token.line
            )));
        }
        let value = token.value.clone();
        self.advance();
        Ok(value)
    }

    fn expect_flowchart_class_identifier(&mut self) -> Result<String, ParseError> {
        if !matches!(self.current().ty, TokenType::NodeId | TokenType::Direction) {
            return Err(ParseError::UnexpectedToken(format!(
                "Expected flowchart class identifier, got {:?} ('{}') at line {}",
                self.current().ty,
                self.current().value,
                self.current().line,
            )));
        }
        let value = self.current().value.clone();
        self.advance();
        Ok(value)
    }

    pub fn parse(&mut self) -> Result<DiagramAst, ParseError> {
        if self.input.trim_start().starts_with("sequenceDiagram") {
            return self.parse_sequence();
        }
        if self.input.trim_start().starts_with("classDiagram") {
            return self.parse_class();
        }
        if self.input.trim_start().starts_with("stateDiagram") { return self.parse_state(); }
        if self.input.trim_start().starts_with("erDiagram") { return self.parse_er(); }
        if self.input.trim_start().starts_with("gantt") { return self.parse_gantt(); }
        if self.input.trim_start().starts_with("pie") { return self.parse_pie(); }
        if self.input.trim_start().starts_with("journey") { return self.parse_user_journey(); }
        if self.input.trim_start().starts_with("timeline") { return self.parse_timeline(); }
        if self.input.trim_start().starts_with("mindmap") { return self.parse_mindmap(); }
        if self.input.lines().next().is_some_and(|line| line.trim() == "treeView-beta") {
            return Ok(DiagramAst::DirectoryTree(crate::treeview::parse(self.input)?));
        }
        if self.input.trim_start().split_once('\n').map(|(line, _)| line.trim()).unwrap_or_else(|| self.input.trim()) == "tree" { return self.parse_treeview(); }
        if self.input.trim_start().starts_with("requirementDiagram") { return self.parse_requirement(); }
        if self.input.trim_start().lines().next().is_some_and(|line| matches!(line.trim(), "usecase" | "usecase-beta")) { return usecase::parse(self.input); }
        if self.input.trim_start().starts_with("gitGraph") { return self.parse_gitgraph("main"); }
        if self.input.trim_start().starts_with("C4") { return self.parse_c4(); }
        if self.input.trim_start().starts_with("zenuml") { return self.parse_zenuml(); }
        if self.input.trim_start().starts_with("xychart") { return self.parse_xychart(); }
        if self.input.trim_start().starts_with("sankey") { return self.parse_sankey(); }
        if self.input.trim_start().starts_with("quadrantChart") { return self.parse_quadrant(); }
        if self.input.trim_start().starts_with("architecture") { return self.parse_architecture(); }
        if self.input.trim_start().starts_with("block") { return self.parse_block(); }
        if self.input.trim_start().starts_with("kanban") { return self.parse_kanban(); }
        if self.input.trim_start().starts_with("treemap") { return self.parse_treemap(); }
        if self.input.trim_start().starts_with("radar") { return self.parse_radar(); }
        if self.input.trim_start().starts_with("packet") { return self.parse_packet(); }
        if self.input.trim_start().starts_with("venn") { return self.parse_venn(); }
        if self.input.trim_start().starts_with("swimlane") { return self.parse_swimlanes(); }
        if self.input.trim_start().starts_with("ishikawa") { return self.parse_ishikawa(); }
        if self.input.trim_start().lines().next().map(str::trim).is_some_and(|line| line.eq_ignore_ascii_case("eventmodeling")) { return self.parse_event_modeling(); }
        if self.input.trim_start().starts_with("wardley") { return self.parse_wardley(); }
        if self.input.trim_start().starts_with("cynefin") { return self.parse_cynefin(); }
        let keyword = loop {
            let ty = self.current().ty.clone();
            let value = self.current().value.clone();
            let line = self.current().line;
            if ty == TokenType::Keyword {
                self.advance();
                break value;
            }
            // Leading newlines (blank or front-matter-blanked lines) precede
            // the flowchart header here; skip them before expecting Keyword.
            if ty == TokenType::Newline {
                self.advance();
                continue;
            }
            return Err(ParseError::UnexpectedToken(format!(
                "Expected {:?}, got {:?} ('{}') at line {}",
                TokenType::Keyword,
                ty,
                value,
                line
            )));
        };

        match keyword.as_str() {
            "graph" | "flowchart" => self.parse_flowchart(),
            _ => Err(ParseError::UnsupportedDiagramType(keyword)),
        }
    }

    fn parse_sequence(&self) -> Result<DiagramAst, ParseError> {
        let mut participants = Vec::new();
        let mut messages = Vec::new();
        let mut events = Vec::new();
        let mut blocks = Vec::new();
        let mut boxes = Vec::<SequenceBox>::new();
        let mut in_box = false;
        let mut open_activations = std::collections::HashMap::<String, usize>::new();
        for line in body_lines(self.input) {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") {
                continue;
            }

            // `box [color] [label]` opens a participant group; `end` closes it
            // when no control block is open.
            if let Some(box_group) = parse_sequence_box_start(statement)? {
                if in_box {
                    return Err(ParseError::UnexpectedToken("Nested sequence boxes are not supported".to_string()));
                }
                in_box = true;
                boxes.push(box_group);
                continue;
            }
            if statement.eq_ignore_ascii_case("end") && blocks.is_empty() && in_box {
                in_box = false;
                continue; // box group closed; membership was recorded on the fly
            }

            // `create participant X` / `create actor X` / `destroy X`
            if let Some(created) = parse_sequence_create(statement)? {
                let created_id = created.participant.id.clone();
                if in_box { register_box_member(&mut boxes, &created_id); }
                upsert_sequence_participant(&mut participants, created.participant);
                events.push(SequenceEvent::Create { participant: created_id });
                continue;
            }
            if let Some(destroyed) = parse_sequence_destroy(statement)? {
                add_inferred_sequence_participant(&mut participants, &destroyed);
                events.push(SequenceEvent::Destroy { participant: destroyed });
                continue;
            }

            if let Some(participant) = parse_sequence_participant(statement)? {
                if in_box { register_box_member(&mut boxes, &participant.id); }
                upsert_sequence_participant(&mut participants, participant);
                continue;
            }
            if let Some(note) = parse_sequence_note(statement)? {
                for participant in &note.participants {
                    add_inferred_sequence_participant(&mut participants, participant);
                }
                events.push(note.into_event());
                continue;
            }
            if let Some(activation) = parse_sequence_activation(statement)? {
                add_inferred_sequence_participant(&mut participants, &activation.participant);
                if activation.active {
                    open_sequence_activation(&mut open_activations, &activation.participant);
                } else {
                    close_sequence_activation(&mut open_activations, &activation.participant, statement)?;
                }
                events.push(SequenceEvent::Activation {
                    participant: activation.participant,
                    active: activation.active,
                });
                continue;
            }
            if statement.to_ascii_lowercase().starts_with("autonumber") {
                let remainder = statement[10..].trim();
                let (start, increment) = if remainder.is_empty() {
                    (1, 1)
                } else {
                    let mut values = remainder.split_whitespace().map(|value| {
                        value.parse::<u32>().ok().filter(|value| *value > 0).ok_or_else(|| {
                            ParseError::UnexpectedToken(format!(
                                "Sequence autonumber offsets must be positive integers: {}",
                                statement
                            ))
                        })
                    });
                    let start = values.next().transpose()?.unwrap_or(1);
                    let increment = values.next().transpose()?.unwrap_or(1);
                    if values.next().is_some() {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Sequence autonumber accepts at most two integers: {}", statement
                        )));
                    }
                    (start, increment)
                };
                events.push(SequenceEvent::Autonumber { start, increment });
                continue;
            }
            if let Some(event) = parse_sequence_control(statement, &mut blocks)? {
                events.push(event);
                continue;
            }
            if let Some(message) = parse_sequence_message(statement)? {
                add_inferred_sequence_participant(&mut participants, &message.from);
                add_inferred_sequence_participant(&mut participants, &message.to);
                if message.activate_target {
                    open_sequence_activation(&mut open_activations, &message.to);
                }
                if message.deactivate_source {
                    close_sequence_activation(&mut open_activations, &message.from, statement)?;
                }
                let message_index = messages.len();
                messages.push(message);
                events.push(SequenceEvent::Message { message_index });
                continue;
            }
            return Err(ParseError::UnexpectedToken(format!(
                "Invalid sequence statement: {}",
                statement
            )));
        }
        if participants.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        if let Some(block) = blocks.last() {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence control block {:?} is missing end",
                block
            )));
        }
        Ok(DiagramAst::Sequence(SequenceAst {
            participants,
            messages,
            events,
            boxes,
        }))
    }

    fn parse_class(&self) -> Result<DiagramAst, ParseError> {
        let mut classes: Vec<ClassDefinition> = Vec::new();
        let mut relations = Vec::new();
        let mut namespaces = Vec::new();
        let mut styles = Vec::new();
        let mut member_target: Option<String> = None;
        let mut class_definitions: std::collections::HashMap<String, NodeStyle> = std::collections::HashMap::new();
        let mut class_assignments: Vec<(Vec<String>, String)> = Vec::new();
        let mut direction = FlowDirection::LR;
        let mut notes: Vec<ClassNote> = Vec::new();

        let mut lines = body_lines(self.input).peekable();
        while let Some(line) = lines.next() {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") || statement == "{" || statement == "}" {
                continue;
            }

            // Members on an open class block continue until the closing brace.
            if let Some(id) = &member_target {
                if let Some(annotation) = statement.strip_prefix("<<").and_then(|rest| rest.strip_suffix(">>")) {
                    if let Some(class) = classes.iter_mut().find(|class| &class.id == id) {
                        class.annotation = Some(Label::join(&[Label::sanitize("<<"), Label::sanitize(annotation.trim()), Label::sanitize(">>")], ""));
                    }
                    continue;
                }
                if let Some(class) = classes.iter_mut().find(|class| &class.id == id) {
                    class.members.push(Label::sanitize(statement));
                }
                continue;
            }

            // `class Foo {` opens a member block; `class Foo` declares an empty class;
            // `class A,B className` assigns a classDef to classes.
            if let Some(rest) = statement.strip_prefix("class ") {
                let rest = rest.trim();
                if rest.ends_with('{') {
                    let id = rest[..rest.len() - 1].trim();
                    if id.is_empty() {
                        return Err(ParseError::UnexpectedToken("Class declarations require a name.".to_string()));
                    }
                    Self::upsert_class(&mut classes, id);
                    member_target = Some(id.to_string());
                    continue;
                }
                let mut words = rest.split_whitespace();
                let first = words.next().unwrap_or("");
                if first.is_empty() {
                    return Err(ParseError::UnexpectedToken("Class declarations require a name.".to_string()));
                }
                if let Some(class_name) = words.next() {
                    let ids: Vec<String> = first
                        .split(',')
                        .map(str::trim)
                        .filter(|id| !id.is_empty())
                        .map(ToOwned::to_owned)
                        .collect();
                    if ids.is_empty() || words.next().is_some() {
                        return Err(ParseError::UnexpectedToken(format!("Invalid class statement: {}", statement)));
                    }
                    class_assignments.push((ids, class_name.to_string()));
                    continue;
                }
                Self::upsert_class(&mut classes, first);
                continue;
            }

            // classDef definitions: `classDef green fill:#9f6,stroke:#333`
            if let Some(rest) = statement.strip_prefix("classDef ") {
                let (name, properties) = rest.trim().split_once(char::is_whitespace).ok_or_else(|| {
                    ParseError::UnexpectedToken(format!("classDef requires properties: {}", statement))
                })?;
                let name = name.trim();
                if name.is_empty()
                    || !name.chars().all(|character| character.is_alphanumeric() || character == '_' || character == '-')
                {
                    return Err(ParseError::UnexpectedToken(format!("Invalid classDef name: {}", statement)));
                }
                let style = parse_class_style_properties(properties.trim())?;
                class_definitions.insert(name.to_string(), style);
                continue;
            }

            // `cssClass` and `click` have no effect on static SVG output;
            // accepted as no-ops so they stop failing the whole diagram.
            if statement.starts_with("cssClass ") || statement.starts_with("click ") {
                continue;
            }

            // `direction TB | BT | LR | RL` sets the class diagram layout.
            if let Some(rest) = statement.strip_prefix("direction ") {
                let value = rest.trim();
                direction = match value {
                    "TD" | "TB" => FlowDirection::TD,
                    "BT" => FlowDirection::BT,
                    "LR" => FlowDirection::LR,
                    "RL" => FlowDirection::RL,
                    _ => {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Class diagram direction must be TD, TB, BT, LR, or RL: {}",
                            statement
                        )))
                    }
                };
                continue;
            }

            // `note for ClassName "text"` / `note left of X "t"` / `note
            // right of X "t"` / floating `note "t"`. Text is sanitized
            // (explicit `<br>` becomes a line break); targets are validated
            // after the loop so a note may precede its class declaration.
            // The left/right placement hint is parsed but not honored — the
            // static layout auto-places the note box.
            if statement.starts_with("note ") {
                notes.push(parse_class_note(statement)?);
                continue;
            }

            if let Some(relation) = parse_class_relation(statement)? {
                Self::upsert_class(&mut classes, &relation.from);
                Self::upsert_class(&mut classes, &relation.to);
                relations.push(relation);
                continue;
            }

            // Member shorthand: `Foo : +int size` (repeats append to the same class).
            if let Some((id, member)) = statement.split_once(" : ") {
                let id = id.trim();
                if member.trim().is_empty() || id.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Invalid class member: {}", statement)));
                }
                Self::upsert_class(&mut classes, id);
                if let Some(class) = classes.iter_mut().find(|class| class.id == id) {
                    class.members.push(Label::sanitize(member.trim()));
                }
                continue;
            }

            // Namespace container: `namespace Foo {` … `}`.
            if let Some(rest) = statement.strip_prefix("namespace ") {
                let (id, inline) = rest.trim().split_once('{').ok_or_else(|| {
                    ParseError::UnexpectedToken(format!(
                        "Class namespaces require braces: {}", statement
                    ))
                })?;
                let id = id.trim();
                if id.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class namespaces require an identifier: {}", statement
                    )));
                }
                let mut namespace = ClassNamespace { id: id.to_string(), classes: Vec::new() };
                let mut body = inline.trim().to_string();
                if !body.ends_with('}') {
                    let mut closed = false;
                    for inner in lines.by_ref() {
                        let inner_statement = inner.trim();
                        if inner_statement == "}" {
                            closed = true;
                            break;
                        }
                        if !body.is_empty() {
                            body.push('\n');
                        }
                        body.push_str(inner_statement);
                    }
                    if !closed {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Class namespace is missing a closing brace: {}", id
                        )));
                    }
                }
                for inner_statement in body.lines() {
                    let inner_statement = inner_statement.trim();
                    if inner_statement.is_empty() || inner_statement.starts_with("%%") {
                        continue;
                    }
                    if let Some(class_source) = inner_statement.strip_prefix("class ") {
                        let class_id = class_source.trim().split_whitespace().next().unwrap_or_default();
                        if class_id.is_empty() {
                            return Err(ParseError::UnexpectedToken(format!(
                                "Class declarations require a name: {}", inner_statement
                            )));
                        }
                        Self::upsert_class_in_namespace(&mut classes, class_id, &namespace.id);
                        namespace.classes.push(class_id.to_string());
                        continue;
                    }
                    if let Some(relation) = parse_class_relation(inner_statement)? {
                        Self::upsert_class_in_namespace(&mut classes, &relation.from, &namespace.id);
                        Self::upsert_class_in_namespace(&mut classes, &relation.to, &namespace.id);
                        relations.push(relation);
                        continue;
                    }
                    return Err(ParseError::UnexpectedToken(format!(
                        "Invalid class namespace statement: {}", inner_statement
                    )));
                }
                namespaces.push(namespace);
                continue;
            }

            // Style directive: `style Foo fill:#f00, color: white`
            if let Some(rest) = statement.strip_prefix("style ") {
                let (class_id, properties) = rest.trim().split_once(char::is_whitespace).ok_or_else(|| {
                    ParseError::UnexpectedToken(format!("Class style requires properties: {}", statement))
                })?;
                let class_id = class_id.trim();
                if class_id.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Class style requires a class name: {}", statement)));
                }
                let style = parse_class_style_properties(properties.trim())?;
                styles.push(ClassStyleAssignment { class: class_id.to_string(), style });
                continue;
            }

            // Classifier annotation prefix: `<<interface>> Shape`. This is
            // Mermaid's documented form (the stereotype on its own line before
            // the class name). It reuses the existing `annotation` field, so no
            // new AST concept is introduced.
            if let Some(rest) = statement.strip_prefix("<<") {
                if let Some((annotation, id)) = rest.split_once(">>") {
                    let id = id.trim();
                    if id.is_empty() {
                        return Err(ParseError::UnexpectedToken(format!("Invalid class annotation: {}", statement)));
                    }
                    Self::upsert_class(&mut classes, id);
                    if let Some(class) = classes.iter_mut().find(|class| class.id == id) {
                        class.annotation = Some(Label::join(&[Label::sanitize("<<"), Label::sanitize(annotation.trim()), Label::sanitize(">>")], ""));
                    }
                    continue;
                }
            }

            // Classifier annotation: `<<interface>> Shape`
            if let Some((_, rest)) = statement.split_once("<<").and_then(|(head, tail)| tail.strip_suffix(">>").map(|inner| (head, inner))) {
                let id = statement.split_once("<<").map(|(head, _)| head.trim()).unwrap_or_default();
                if id.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Invalid class annotation: {}", statement)));
                }
                Self::upsert_class(&mut classes, id);
                if let Some(class) = classes.iter_mut().find(|class| class.id == id) {
                    class.annotation = Some(Label::join(&[Label::sanitize("<<"), Label::sanitize(rest.trim()), Label::sanitize(">>")], ""));
                }
                continue;
            }

            return Err(ParseError::UnexpectedToken(format!("Invalid class statement: {}", statement)));
        }
        for (ids, name) in class_assignments {
            let Some(style) = class_definitions.get(&name) else { continue };
            for id in ids {
                styles.push(ClassStyleAssignment { class: id, style: style.clone() });
            }
        }
        if classes.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        for note in &notes {
            let Some(target) = &note.target else { continue };
            if !classes.iter().any(|class| &class.id == target) {
                return Err(ParseError::UnexpectedToken(format!(
                    "Class notes must reference a declared class: {}",
                    target
                )));
            }
        }
        Ok(DiagramAst::Class(ClassAst { classes, relations, namespaces, styles, direction, notes }))
    }

    fn parse_state(&self) -> Result<DiagramAst, ParseError> {
        let mut states: Vec<StateNode> = Vec::new();
        let mut transitions = Vec::new();
        let mut notes = Vec::new();
        let mut direction = FlowDirection::LR;
        let mut active_composite: Option<String> = None;

        let mut ensure_state = |states: &mut Vec<StateNode>, id: &str, composite: bool, parent: Option<&str>| {
            if let Some(existing) = states.iter_mut().find(|state| state.id == id) {
                if composite {
                    existing.composite = true;
                }
                if existing.parent.is_none() {
                    existing.parent = parent.map(str::to_string);
                }
            } else {
                states.push(StateNode {
                    id: id.to_string(),
                    label: None,
                    pseudostate: None,
                    composite,
                    parent: parent.map(str::to_string),
                });
            }
        };

        let mut lines = body_lines(self.input).peekable();
        while let Some(line) = lines.next() {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") {
                continue;
            }

            if let Some(rest) = statement.strip_prefix("direction ") {
                let value = rest.split("%%").next().unwrap_or("").trim();
                direction = match value {
                    "TD" | "TB" => FlowDirection::TD,
                    "BT" => FlowDirection::BT,
                    "LR" => FlowDirection::LR,
                    "RL" => FlowDirection::RL,
                    _ => {
                        return Err(ParseError::UnexpectedToken(format!(
                            "State diagram direction must be TD, TB, BT, LR, or RL: {}",
                            statement
                        )))
                    }
                };
                continue;
            }

            // Notes: `note right of X : text`, or a block `note left of X` … `end note`.
            if let Some(note) = parse_state_note_prefix(statement)? {
                if let Some(text) = note.inline_text {
                    notes.push(StateNote {
                        target: note.target,
                        placement: note.placement,
                        text,
                    });
                } else {
                    let mut body = String::new();
                    let mut closed = false;
                    for inner in lines.by_ref() {
                        let inner_statement = inner.trim();
                        if inner_statement.eq_ignore_ascii_case("end note") {
                            closed = true;
                            break;
                        }
                        if !body.is_empty() {
                            body.push(' ');
                        }
                        body.push_str(inner_statement);
                    }
                    if !closed {
                        return Err(ParseError::UnexpectedToken(format!(
                            "State note block is missing `end note`: {}", statement
                        )));
                    }
                    if body.is_empty() {
                        return Err(ParseError::UnexpectedToken(format!(
                            "State notes require text: {}", statement
                        )));
                    }
                    notes.push(StateNote { target: note.target, placement: note.placement, text: Label::sanitize(&body) });
                }
                continue;
            }

            // Composite state: `state s2 { ... }` on a single line, or a block
            // of `state s2 {` … `}` lines whose transitions are flattened.
            let composite_body = if let Some(rest) = statement.strip_prefix("state ") {
                if let Some(open) = rest.strip_suffix('{') {
                    let id = open.trim();
                    if id.is_empty() {
                        return Err(ParseError::UnexpectedToken(format!("Invalid state declaration: {}", statement)));
                    }
                    ensure_state(&mut states, id, true, active_composite.as_deref());
                    let enclosing = active_composite.take();
                    active_composite = Some(id.to_string());
                    let mut body = String::new();
                    let mut closed = false;
                    for inner in lines.by_ref() {
                        if inner.trim() == "}" {
                            closed = true;
                            break;
                        }
                        body.push_str(inner);
                        body.push('\n');
                    }
                    active_composite = enclosing;
                    if !closed {
                        return Err(ParseError::UnexpectedToken(format!("State composite is missing a closing brace: {}", id)));
                    }
                    Some((id.to_string(), body))
                } else if rest.contains('{') {
                    // Single-line composite: `state s2 { [*] --> s2a }`
                    let (id, body) = rest.split_once('{').ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid state declaration: {}", statement)))?;
                    let body = body.strip_suffix('}').ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid state declaration: {}", statement)))?;
                    ensure_state(&mut states, id.trim(), true, active_composite.as_deref());
                    Some((id.trim().to_string(), body.to_string()))
                } else {
                    None
                }
            } else {
                None
            };

            if let Some((_id, body)) = composite_body {
                let parent_id = _id;
                for inner_line in body.lines() {
                    let inner_statement = inner_line.trim();
                    if inner_statement.is_empty() || inner_statement.starts_with("%%") {
                        continue;
                    }
                    if let Some(rest) = inner_statement.strip_prefix("state ") {
                        if rest.contains("<<") {
                            if let Some((alias_id, classifier)) = parse_state_classifier(rest)? {
                                ensure_state(&mut states, &alias_id, false, Some(&parent_id));
                                if let Some(existing) = states.iter_mut().find(|state| state.id == alias_id) {
                                    existing.pseudostate = classifier;
                                    existing.label = None;
                                }
                                continue;
                            }
                        } else {
                            let (alias_id, alias_label) = parse_state_alias(rest)?;
                            ensure_state(&mut states, &alias_id, false, Some(&parent_id));
                            if let Some(label) = alias_label {
                                if let Some(existing) = states.iter_mut().find(|state| state.id == alias_id) {
                                    existing.label = Some(label);
                                }
                            }
                            continue;
                        }
                    }
                    if let Some(note) = parse_state_note_prefix(inner_statement)? {
                        if let Some(text) = note.inline_text {
                            notes.push(StateNote { target: note.target, placement: note.placement, text });
                        }
                        continue;
                    }
                    // Concurrent region separators (`--`) are accepted; regions
                    // are flattened into one graph (surfaced as a diagnostic).
                    if inner_statement == "--" {
                        continue;
                    }
                    if let Some(rest) = inner_statement.strip_prefix("direction ") {
                        let value = rest.split("%%").next().unwrap_or("").trim();
                        match value {
                            "TD" | "TB" | "BT" | "LR" | "RL" => continue,
                            _ => {
                                return Err(ParseError::UnexpectedToken(format!(
                                    "State diagram direction must be TD, TB, BT, LR, or RL: {}",
                                    inner_statement
                                )))
                            }
                        }
                    }
                    let (from, to, label) = parse_state_transition(inner_statement)?;
                    let from = resolve_state_id(&from, TransitionSide::From);
                    let to = resolve_state_id(&to, TransitionSide::To);
                    let from = if from == "__start__" || from == "__end__" {
                        format!("{parent_id}::{from}")
                    } else {
                        from
                    };
                    let to = if to == "__start__" || to == "__end__" {
                        format!("{parent_id}::{to}")
                    } else {
                        to
                    };
                    ensure_state(&mut states, &from, false, Some(&parent_id));
                    ensure_state(&mut states, &to, false, Some(&parent_id));
                    transitions.push(StateTransition { from, to, label });
                }
                continue;
            }

            // Named state declaration with optional display name:
            // `state "Long name" as s2`, `state s2`, or `state s2 <<choice>>`
            if let Some(rest) = statement.strip_prefix("state ") {
                if let Some((id, classifier)) = parse_state_classifier(rest)? {
                    ensure_state(&mut states, &id, false, active_composite.as_deref());
                    if let Some(existing) = states.iter_mut().find(|state| state.id == id) {
                        existing.pseudostate = classifier;
                        existing.label = None;
                    }
                    continue;
                }
                let (id, label) = parse_state_alias(rest)?;
                ensure_state(&mut states, &id, false, active_composite.as_deref());
                if let Some(label) = label {
                    if let Some(existing) = states.iter_mut().find(|state| state.id == id) {
                        existing.label = Some(label);
                    }
                }
                continue;
            }

            // Concurrent region separator at the top level (`--`). Regions are
            // flattened into one combined graph; the support analyzer surfaces a
            // warning diagnostic so the flattening is not silent.
            if statement == "--" {
                continue;
            }

            let (from, to, label) = parse_state_transition(statement)?;
            let from = resolve_state_id(&from, TransitionSide::From);
            let to = resolve_state_id(&to, TransitionSide::To);
            ensure_state(&mut states, &from, false, active_composite.as_deref());
            ensure_state(&mut states, &to, false, active_composite.as_deref());
            transitions.push(StateTransition { from, to, label });
        }

        if states.is_empty() {
            return Err(ParseError::EmptyInput);
        }

        // Classify pseudostate nodes so layout can draw start/end markers.
        for state in states.iter_mut() {
            if state.id == "__start__" || state.id.ends_with("::__start__") {
                state.pseudostate = Some(StatePseudostate::Start);
                state.label = None;
            } else if state.id == "__end__" || state.id.ends_with("::__end__") {
                state.pseudostate = Some(StatePseudostate::End);
                state.label = None;
            }
        }

        Ok(DiagramAst::State(StateAst { states, transitions, direction, notes }))
    }
    fn parse_er(&self) -> Result<DiagramAst, ParseError> {
        let mut entities: Vec<ErEntity> = Vec::new();
        let mut relationships = Vec::new();
        let mut direction = None;

        let upsert_entity = |entities: &mut Vec<ErEntity>, name: Label, display_label: Option<Label>,
                             attributes: Vec<ErAttribute>| -> Result<(), ParseError> {
            if let Some(existing) = entities.iter_mut().find(|entity| entity.name == name) {
                if let Some(label) = display_label {
                    if existing.display_label.as_ref().is_some_and(|old| old != &label) {
                        return Err(ParseError::UnexpectedToken(format!("Conflicting ER aliases for {name}")));
                    }
                    existing.display_label = Some(label);
                }
                if !attributes.is_empty() {
                    existing.attributes = attributes;
                }
            } else {
                entities.push(ErEntity { name, display_label, attributes });
            }
            Ok(())
        };

        let mut lines = body_lines(self.input).peekable();
        while let Some(line) = lines.next() {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") {
                continue;
            }

            let (directive, _) = statement.split_once("%%").unwrap_or((statement, ""));
            if directive.split_whitespace().next() == Some("direction")
                && !directive.contains("--") && !directive.contains("..") && !directive.contains('{')
                && !directive.split_whitespace().any(|word| word.eq_ignore_ascii_case("to"))
            {
                let mut tokens = directive.split_whitespace().skip(1);
                let parsed = match (tokens.next(), tokens.next()) {
                    (Some("TB"), None) => FlowDirection::TD,
                    (Some("BT"), None) => FlowDirection::BT,
                    (Some("LR"), None) => FlowDirection::LR,
                    (Some("RL"), None) => FlowDirection::RL,
                    _ => return Err(ParseError::UnexpectedToken("Invalid ER direction: use TB, BT, LR or RL".into())),
                };
                if direction.as_ref().is_some_and(|earlier| earlier != &parsed) {
                    return Err(ParseError::UnexpectedToken("Conflicting ER direction directives".into()));
                }
                direction = Some(parsed);
                continue;
            }

            if let Some(relationship) = parse_er_relationship(statement) {
                upsert_entity(&mut entities, relationship.from.clone(), None, Vec::new())?;
                upsert_entity(&mut entities, relationship.to.clone(), None, Vec::new())?;
                relationships.push(relationship);
                continue;
            }

            // Attribute block: `ENTITY {` … `}` (multi-line) or a single-line
            // `ENTITY { int id PK "comment" }` declaration.
            let block = er_unquoted(statement).find(|&(_, ch)| ch == '{')
                .filter(|&(i, _)| er_connector(&statement[..i]).is_none());
            if let Some((brace, _)) = block {
                let (raw_name, inline_body) = (&statement[..brace], &statement[brace + 1..]);
                let raw_name = raw_name.trim();
                // An invalid cardinality expression must not become a box.
                let (name, display_label) = er_declared_entity(raw_name)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid ER entity: {}", statement)))?;
                let mut body = inline_body.to_string();
                if !body.trim_end().ends_with('}') {
                    let mut closed = false;
                    for inner in lines.by_ref() {
                        if inner.trim() == "}" {
                            closed = true;
                            break;
                        }
                        body.push_str(inner);
                        body.push('\n');
                    }
                    if !closed {
                        return Err(ParseError::UnexpectedToken(format!("ER entity block is missing a closing brace: {}", name)));
                    }
                }
                let trimmed = body.trim();
                let body = trimmed.strip_suffix('}').unwrap_or(trimmed);
                let attributes = parse_er_attributes(body)?;
                upsert_entity(&mut entities, name, display_label, attributes)?;
                continue;
            }

            let declaration = directive.trim();
            if declaration.starts_with('"') || er_standalone_id(declaration)
                || er_unquoted(declaration).any(|(_, ch)| ch == '[')
            {
                if let Some((name, display_label)) = er_declared_entity(declaration) {
                    upsert_entity(&mut entities, name, display_label, Vec::new())?;
                    continue;
                }
            }
            return Err(ParseError::UnexpectedToken(format!("Invalid ER statement: {}", statement)));
        }

        if entities.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        Ok(DiagramAst::Er(ErAst {
            direction,
            entities,
            relationships,
        }))
    }

    fn parse_gantt(&self) -> Result<DiagramAst, ParseError> {
        let mut section = Label::default();
        let mut title = Label::default();
        let mut date_format = GanttDateFormat::ISO;
        let mut axis_format = None;
        let mut schedule_scale = None;
        let mut weekend_start = None;
        let mut excludes = Vec::new();
        let mut tasks = Vec::new();

        for line in body_lines(self.input) {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") {
                continue;
            }
            if let Some(value) = statement.strip_prefix("section ") {
                section = Label::sanitize(value.trim());
                continue;
            }
            if let Some(value) = statement.strip_prefix("title ") {
                title = Label::sanitize(value.trim().trim_matches('"'));
                continue;
            }
            if let Some(value) = statement.strip_prefix("dateFormat ") {
                date_format = GanttDateFormat::parse(value.trim()).ok_or_else(|| ParseError::UnexpectedToken(format!(
                    "Gantt dateFormat requires YYYY, MM, and DD exactly once, with consistent -, /, . or no separator, or X/x/unix/HH:mm: {}", value.trim()
                )))?;
                continue;
            }
            if let Some(value) = statement.strip_prefix("excludes ") {
                for token in value.split(',') {
                    let token = token.trim();
                    let exclusion = parse_gantt_exclusion(token, date_format)?;
                    excludes.push(exclusion);
                }
                continue;
            }
            if !statement.contains(':') && takes_ascii_keyword(statement, b"weekend") {
                weekend_start = Some(match statement[7..].trim().to_ascii_lowercase().as_str() {
                    "friday" => GanttWeekendStart::Friday,
                    "saturday" => GanttWeekendStart::Saturday,
                    _ => return Err(ParseError::UnexpectedToken("Gantt weekend must be friday or saturday".to_owned())),
                });
                continue;
            }
            if let Some(value) = statement.strip_prefix("axisFormat ") {
                axis_format = Some(value.trim().to_owned());
                continue;
            }
            if statement.starts_with("todayMarker ")
                || statement.starts_with("inclusive ")
            {
                continue;
            }

            let scale = date_format.scale();
            if schedule_scale.is_some_and(|previous| previous != scale) {
                return Err(ParseError::UnexpectedToken("Gantt cannot mix calendar dates with Unix timestamps or clock times".to_owned()));
            }
            schedule_scale = Some(scale);
            tasks.push(parse_gantt_task(statement, &section, date_format, tasks.len())?);
        }

        if tasks.is_empty() { return Err(ParseError::EmptyInput); }
        let (civil_axis_format, unix_axis_format, clock_axis_format) = match schedule_scale {
            Some(GanttInputScale::Unix) => (None, Some(axis_format.unwrap_or_default()), None),
            Some(GanttInputScale::Clock) => (None, None, Some(axis_format.unwrap_or_default())),
            _ => (Some(axis_format.unwrap_or_else(|| "%Y-%m-%d".to_owned())), None, None),
        };
        let chart = GanttAst { title, tasks, excludes, civil_axis_format, unix_axis_format, clock_axis_format, weekend_start };
        crate::gantt_validation::validate_gantt_source(&chart)?;
        Ok(DiagramAst::Gantt(chart))
    }

    fn parse_pie(&self) -> Result<DiagramAst, ParseError> {
        let mut title = Label::default();
        let mut show_data = false;
        let mut slices = Vec::new();
        for line in self.input.lines() {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") { continue; }
            if statement.eq_ignore_ascii_case("pie") { continue; }
            if statement.eq_ignore_ascii_case("showdata") { show_data = true; continue; }
            // Mermaid header forms: `pie showData [title <text>]` or a standalone
            // `title <text>` line, all case-insensitive. Keyword matching is
            // byte-based so non-ASCII suffixes can never slice mid-character.
            if let Some(rest) = statement.strip_prefix("pie ") {
                let mut rest = rest.trim();
                if takes_ascii_keyword(rest, b"showdata") {
                    show_data = true;
                    rest = rest[8..].trim_start();
                }
                if takes_ascii_keyword(rest, b"title") {
                    let value = rest[5..].trim().trim_matches('"').trim();
                    if value.is_empty() { return Err(ParseError::UnexpectedToken("Pie titles cannot be empty.".to_string())); }
                    title = Label::sanitize(value);
                    continue;
                }
                if !rest.is_empty() { return Err(ParseError::UnexpectedToken(format!("Unsupported Pie header: {}", statement))); }
                continue;
            }
            if let Some(value) = statement.strip_prefix("title ") {
                let value = value.trim().trim_matches('"').trim();
                if value.is_empty() { return Err(ParseError::UnexpectedToken("Pie titles cannot be empty.".to_string())); }
                title = Label::sanitize(value);
                continue;
            }
            let (label, value) = statement.split_once(':').ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid Pie slice: {}", statement)))?;
            let label = label.trim().trim_matches('"');
            let value = value.trim().parse::<f64>().map_err(|_| ParseError::UnexpectedToken(format!("Pie values must be numeric: {}", statement)))?;
            if label.is_empty() || value <= 0.0 { return Err(ParseError::UnexpectedToken(format!("Invalid Pie slice: {}", statement))); }
            slices.push(PieSlice { label: Label::sanitize(label), value });
        }
        if slices.is_empty() { return Err(ParseError::EmptyInput); }
        Ok(DiagramAst::Pie(PieAst { title, slices, show_data }))
    }
    fn parse_user_journey(&self) -> Result<DiagramAst, ParseError> {
        let mut title = Label::default(); let mut section = Label::default(); let mut tasks = Vec::new();
        for line in body_lines(self.input) {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") { continue; }
            if let Some(value) = statement.strip_prefix("title ") { title = Label::sanitize(value); continue; }
            if let Some(value) = statement.strip_prefix("section ") { section = Label::sanitize(value); continue; }
            let mut parts = statement.split(':').map(str::trim);
            let label = parts.next().unwrap_or_default();
            let score = parts.next().and_then(|value| value.parse::<u8>().ok());
            let actors = parts.next().map(|value| value.split(',').map(str::trim).filter(|actor| !actor.is_empty()).map(|actor| Label::sanitize(actor).into_string()).collect()).unwrap_or_default();
            if label.is_empty() || section.is_empty() || parts.next().is_some() || !matches!(score, Some(1..=5)) { return Err(ParseError::UnexpectedToken(format!("Journey tasks require a section, label, and score 1-5: {}", statement))); }
            tasks.push(UserJourneyTask { section: section.clone(), label: Label::sanitize(label), score: score.unwrap(), actors });
        }
        if tasks.is_empty() { return Err(ParseError::EmptyInput); }
        Ok(DiagramAst::UserJourney(UserJourneyAst { title, tasks }))
    }
    fn parse_timeline(&self) -> Result<DiagramAst, ParseError> {
        let mut title = Label::default(); let mut section = Label::default(); let mut entries: Vec<TimelineEntry> = Vec::new();
        for line in body_lines(self.input) {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") { continue; }
            if let Some(value) = statement.strip_prefix("title ") { title = Label::sanitize(value); continue; }
            if let Some(value) = statement.strip_prefix("section ") { section = Label::sanitize(value); continue; }
            let (period, event) = statement.split_once(':').ok_or_else(|| ParseError::UnexpectedToken(format!("Timeline entries require period : event syntax: {}", statement)))?;
            let period = period.trim(); let event = event.trim();
            if event.is_empty() { return Err(ParseError::UnexpectedToken(format!("Timeline events cannot be empty: {}", statement))); }
            if period.is_empty() { if let Some(entry) = entries.last_mut() { entry.events.push(Label::sanitize(event)); } else { return Err(ParseError::UnexpectedToken(format!("Timeline event has no preceding period: {}", statement))); } } else { entries.push(TimelineEntry { period: Label::sanitize(period), events: vec![Label::sanitize(event)], section: section.clone() }); }
        }
        if entries.is_empty() { return Err(ParseError::EmptyInput); }
        Ok(DiagramAst::Timeline(TimelineAst { title, entries }))
    }
    fn parse_mindmap(&self) -> Result<DiagramAst, ParseError> {
        let mut nodes: Vec<MindmapNode> = Vec::new(); let mut parents: Vec<String> = Vec::new(); let mut base_indent = None;
        for line in body_lines(self.input) { let raw = line.trim_end(); if raw.trim().is_empty() { continue; }
            let mut trimmed = raw.trim();
            // Icon handling: a bare `::icon(name)` attaches to the previous
            // node, while `::icon(name) Label` prefixes a node declared on the
            // same line.
            let mut leading_icon: Option<String> = None;
            if let Some(rest) = trimmed.strip_prefix("::icon(") {
                let close = rest.find(')').ok_or_else(|| ParseError::UnexpectedToken(format!("Mindmap icons require a closing ')': {}", trimmed)))?;
                let icon = rest[..close].trim();
                let mut name = icon.strip_prefix("fa ").unwrap_or(icon);
                name = name.strip_prefix("fa:").unwrap_or(name);
                name = name.strip_prefix("fa-").unwrap_or(name);
                if name.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Mindmap icons require a name: {}", trimmed)));
                }
                let after = rest[close + 1..].trim();
                if after.is_empty() {
                    let Some(previous) = nodes.last_mut() else {
                        return Err(ParseError::UnexpectedToken(format!("Mindmap icons require a preceding node: {}", trimmed)));
                    };
                    previous.icon = Some(name.to_string());
                    continue;
                }
                leading_icon = Some(name.to_string());
                trimmed = after;
            }
            let depth = raw.len() - raw.trim_start().len(); let base = *base_indent.get_or_insert(depth); let level = (depth.saturating_sub(base)) / 2;
            if level > parents.len() || trimmed.is_empty() { return Err(ParseError::UnexpectedToken(format!("Invalid Mindmap indentation: {}", raw))); }
            let (label, shape) = parse_mindmap_node_text(trimmed)?;
            let id = format!("mindmap-{}", nodes.len()); let parent = if level == 0 { None } else { Some(parents[level - 1].clone()) };
            parents.truncate(level); parents.push(id.clone()); nodes.push(MindmapNode { id, label, parent, shape, icon: leading_icon }); }
        if nodes.is_empty() { return Err(ParseError::EmptyInput); } Ok(DiagramAst::Mindmap(MindmapAst { nodes }))
    }
    fn parse_treeview(&self) -> Result<DiagramAst, ParseError> {
        let mut nodes = Vec::new(); let mut parents: Vec<String> = Vec::new(); let mut base_indent = None;
        for line in body_lines(self.input) { let raw = line.trim_end(); if raw.trim().is_empty() { continue; }
            let depth = raw.len() - raw.trim_start().len(); let base = *base_indent.get_or_insert(depth); let level = (depth.saturating_sub(base)) / 2; let label = raw.trim();
            if level > parents.len() || label.is_empty() { return Err(ParseError::UnexpectedToken(format!("Invalid Treeview indentation: {}", raw))); }
            if label.contains(['(', ')', '[', ']', '{', '}']) { return Err(ParseError::UnexpectedToken(format!("Treeview node shapes are not supported: {}", label))); }
            let id = format!("tree-{}", nodes.len()); let parent = if level == 0 { None } else { Some(parents[level - 1].clone()) };
            parents.truncate(level); parents.push(id.clone()); nodes.push(MindmapNode { id, label: Label::sanitize(label), parent, shape: NodeShape::Rounded, icon: None }); }
        if nodes.is_empty() { return Err(ParseError::EmptyInput); } Ok(DiagramAst::Treeview(MindmapAst { nodes }))
    }
    fn parse_requirement(&self) -> Result<DiagramAst, ParseError> {
        let mut requirements = Vec::new();
        let mut elements = Vec::new();
        let mut relationships = Vec::new();
        let mut names = std::collections::HashSet::new();
        let mut direction = None;
        let mut styling = requirement_style::RequirementStyles::default();
        let mut lines = body_lines(self.input);
        while let Some(line) = lines.next() {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") {
                continue;
            }
            if let Some(value) = statement.strip_prefix("direction ") {
                let flow = match value.trim() {
                    "TB" => FlowDirection::TD,
                    "BT" => FlowDirection::BT,
                    "LR" => FlowDirection::LR,
                    "RL" => FlowDirection::RL,
                    _ => return Err(ParseError::UnexpectedToken(format!("Invalid requirement direction: {value}"))),
                };
                if direction.replace(flow).is_some() {
                    return Err(ParseError::UnexpectedToken("Duplicate requirement direction".to_string()));
                }
                continue;
            }

            if let Some(header) = statement.strip_suffix('{') {
                let (kind, raw_name) = header.trim().split_once(char::is_whitespace)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid requirement declaration: {statement}")))?;
                let element = kind == "element";
                if !element && !matches!(kind, "requirement" | "functionalRequirement" | "interfaceRequirement" | "performanceRequirement" | "physicalRequirement" | "designConstraint") {
                    return Err(ParseError::UnexpectedToken(format!("Invalid requirement type: {kind}")));
                }
                let name = styling.node_name(raw_name)?;
                if !names.insert(name.as_str().to_string()) {
                    return Err(ParseError::UnexpectedToken(format!("Duplicate requirement node: {name}")));
                }
                let mut fields = std::collections::HashMap::new();
                let mut closed = false;
                for line in lines.by_ref() {
                    let property = line.trim();
                    if property.is_empty() || property.starts_with("%%") { continue; }
                    if property == "}" { closed = true; break; }
                    let (key, value) = property.split_once(':').ok_or_else(|| {
                        ParseError::UnexpectedToken(format!("Requirement properties require key: value syntax: {property}"))
                    })?;
                    let key = key.trim().to_ascii_lowercase();
                    let value = requirement_text(value.trim())?;
                    let allowed = if element {
                        matches!(key.as_str(), "type" | "docref")
                    } else {
                        matches!(key.as_str(), "id" | "text" | "risk" | "verifymethod")
                    };
                    if !allowed {
                        return Err(ParseError::UnexpectedToken(format!("Unsupported requirement property: {key}")));
                    }
                    if fields.insert(key.clone(), value).is_some() {
                        return Err(ParseError::UnexpectedToken(format!("Duplicate requirement property: {key}")));
                    }
                }
                if !closed {
                    return Err(ParseError::UnexpectedToken(format!("Requirement block is missing a closing brace: {name}")));
                }
                if element {
                    elements.push(RequirementElement { name, element_type: fields.remove("type"), doc_ref: fields.remove("docref") });
                } else {
                    requirements.push(Requirement {
                        kind: kind.to_string(),
                        name,
                        id: fields.remove("id"),
                        text: fields.remove("text"),
                        risk: fields.remove("risk"),
                        verify_method: fields.remove("verifymethod"),
                    });
                }
                continue;
            }

            if styling.read(statement)? { continue; }

            let (left, rest) = requirement_first_token(statement)
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid requirement relationship: {statement}")))?;
            let (left_op, rest) = requirement_first_token(rest).unwrap_or_default();
            let (relation, rest) = requirement_first_token(rest).unwrap_or_default();
            let (right_op, right) = requirement_first_token(rest).unwrap_or_default();
            let (from, to) = match (left_op, right_op) {
                ("-", "->") => (left, right),
                ("<-", "-") => (right, left),
                _ => return Err(ParseError::UnexpectedToken(format!("Invalid requirement relationship: {statement}"))),
            };
            if !matches!(relation, "contains" | "copies" | "derives" | "satisfies" | "verifies" | "refines" | "traces") {
                return Err(ParseError::UnexpectedToken(format!("Unsupported requirement relationship: {relation}")));
            }
            relationships.push(RequirementRelationship {
                from: requirement_name(from)?.into_string(),
                to: requirement_name(to)?.into_string(),
                label: Label::sanitize(relation),
            });
        }

        if names.is_empty() { return Err(ParseError::EmptyInput); }
        for relation in &relationships {
            for endpoint in [&relation.from, &relation.to] {
                if !names.contains(endpoint) {
                    return Err(ParseError::UnexpectedToken(format!("Unknown requirement endpoint: {endpoint}")));
                }
            }
        }
        let styles = styling.resolve(&names)?;
        Ok(DiagramAst::Requirement(RequirementAst { direction, requirements, elements, relationships, styles }))
    }

    fn parse_gitgraph(&self, main_branch: &str) -> Result<DiagramAst, ParseError> {
        let header = self.input.lines().next().unwrap_or_default().trim();
        let orientation = match header {
            "gitGraph" | "gitGraph:" => GitGraphOrientation::LR,
            _ => {
                let value = header.strip_prefix("gitGraph").unwrap_or_default().trim();
                match value {
                    "LR:" => GitGraphOrientation::LR,
                    "TB:" => GitGraphOrientation::TB,
                    "BT:" => GitGraphOrientation::BT,
                    _ => return Err(ParseError::UnexpectedToken(format!("Unsupported GitGraph header: {header}"))),
                }
            }
        };
        let mut branches = vec![main_branch.to_string()];
        let mut commits = Vec::new();
        let mut heads = std::collections::HashMap::<String, Option<String>>::new();
        heads.insert(main_branch.to_string(), None);
        let mut current_branch = main_branch.to_string();
        let mut histories = GitHistoryIds::new(self.input);

        for line in body_lines(self.input) {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") { continue; }
            if let Some(name) = statement.strip_prefix("branch ") {
                let name = name.split_whitespace().next().unwrap_or_default();
                if name.is_empty() || heads.contains_key(name) { return Err(ParseError::UnexpectedToken(format!("Invalid GitGraph branch: {}", statement))); }
                heads.insert(name.to_string(), heads.get(&current_branch).cloned().flatten());
                branches.push(name.to_string());
                current_branch = name.to_string();
                continue;
            }
            if let Some(name) = statement.strip_prefix("checkout ") {
                let name = name.trim();
                if !heads.contains_key(name) { return Err(ParseError::UnexpectedToken(format!("GitGraph branch does not exist: {}", name))); }
                current_branch = name.to_string();
                continue;
            }
            if let Some(attributes) = statement.strip_prefix("commit") {
                let attributes = parse_gitgraph_attributes(attributes, false)?;
                let authored = attributes.get("id").cloned().unwrap_or_else(|| format!("commit-{}", commits.len() + 1));
                let id = histories.assign(&authored, attributes.contains_key("id"), &current_branch, &commits)?;
                let display_id = (authored != id).then(|| authored.clone());
                let parents = heads.get(&current_branch).and_then(Clone::clone).into_iter().collect();
                let tag = attributes.get("tag").cloned();
                let display_label = Some(gitgraph_display_label(&authored, &current_branch, tag.as_deref()));
                heads.insert(current_branch.clone(), Some(id.clone()));
                commits.push(GitCommit { id, display_id, branch: current_branch.clone(), tag, commit_type: attributes.get("type").cloned(), parents, display_label, is_merge: false, cherry_pick: None });
                continue;
            }
            if let Some(merge) = statement.strip_prefix("merge ") {
                let mut parts = merge.splitn(2, char::is_whitespace);
                let source_branch = parts.next().unwrap_or_default();
                let attributes = parse_gitgraph_attributes(parts.next().unwrap_or_default(), false)?;
                if source_branch == current_branch {
                    return Err(ParseError::UnexpectedToken("GitGraph cannot merge a branch into itself.".to_string()));
                }
                let source_head = heads.get(source_branch).ok_or_else(|| ParseError::UnexpectedToken(format!("GitGraph branch does not exist: {}", source_branch)))?.clone();
                let target_head = heads.get(&current_branch).and_then(Clone::clone);
                let mut parents = target_head.into_iter().collect::<Vec<_>>();
                if let Some(source_head) = source_head { parents.push(source_head); }
                if parents.is_empty() { return Err(ParseError::UnexpectedToken(format!("GitGraph merge requires a commit on either branch: {}", statement))); }
                let authored = attributes.get("id").cloned().unwrap_or_else(|| format!("merge-{}", commits.len() + 1));
                let id = histories.assign(&authored, attributes.contains_key("id"), &current_branch, &commits)?;
                let display_id = (authored != id).then(|| authored.clone());
                let tag = attributes.get("tag").cloned();
                let display_label = Some(gitgraph_display_label(&authored, &current_branch, tag.as_deref()));
                heads.insert(current_branch.clone(), Some(id.clone()));
                commits.push(GitCommit { id, display_id, branch: current_branch.clone(), tag, commit_type: attributes.get("type").cloned(), parents, display_label, is_merge: true, cherry_pick: None });
                continue;
            }
            if let Some(attributes) = statement.strip_prefix("cherry-pick") {
                let attributes = parse_gitgraph_attributes(attributes, true)?;
                let target_id = attributes.get("id").cloned().ok_or_else(|| {
                    ParseError::UnexpectedToken(format!("GitGraph cherry-pick requires a target id: {}", statement))
                })?;
                let mut targets = commits.iter().filter(|commit| commit.authored_id() == target_id);
                let target = targets.next().ok_or_else(|| {
                    ParseError::UnexpectedToken(format!("GitGraph cherry-pick target does not exist: {}", target_id))
                })?;
                if targets.next().is_some() {
                    return Err(ParseError::UnexpectedToken(format!("Ambiguous GitGraph cherry-pick id {target_id}: more than one branch has that commit name.")));
                }
                let source = target.id.clone();
                if target.branch == current_branch {
                    return Err(ParseError::UnexpectedToken("GitGraph cherry-pick requires a commit from another branch.".to_string()));
                }
                let mainline = attributes.get("parent").cloned();
                if target.parents.len() > 1 && mainline.is_none() {
                    return Err(ParseError::UnexpectedToken("GitGraph merge cherry-pick requires an immediate parent.".to_string()));
                }
                if let Some(parent) = &mainline {
                    let matching = commits.iter().filter(|c| c.authored_id() == parent && target.parents.contains(&c.id)).count();
                    if matching != 1 {
                        let issue = if matching == 0 { "is not an immediate parent of" } else { "is ambiguous for" };
                        return Err(ParseError::UnexpectedToken(format!(
                            "GitGraph cherry-pick parent {issue} {target_id}: {parent}"
                        )));
                    }
                }
                let head = heads.get(&current_branch).and_then(Clone::clone)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!(
                        "GitGraph cherry-pick requires a commit on destination branch: {current_branch}"
                    )))?;
                let id = format!("cherry-{}-{}", target_id, commits.len() + 1);
                if commits.iter().any(|commit: &GitCommit| commit.id == id) {
                    return Err(ParseError::UnexpectedToken(format!("Duplicate GitGraph commit id: {id}")));
                }
                let tag = attributes.get("tag").cloned();
                let display_label = Some(gitgraph_display_label(&id, &current_branch, tag.as_deref()));
                heads.insert(current_branch.clone(), Some(id.clone()));
                commits.push(GitCommit {
                    id,
                    display_id: None,
                    branch: current_branch.clone(),
                    tag,
                    commit_type: None,
                    parents: vec![head],
                    is_merge: false,
                    display_label,
                    cherry_pick: Some(GitCherryPick { source, mainline }),
                });
                continue;
            }
            return Err(ParseError::UnexpectedToken(format!("Unsupported GitGraph statement: {}", statement)));
        }

        if commits.is_empty() { return Err(ParseError::EmptyInput); }
        Ok(DiagramAst::GitGraph(GitGraphAst { orientation, branches, commits }))
    }

    fn parse_c4(&self) -> Result<DiagramAst, ParseError> {
        let mut header = self.input.lines();
        let first_line = header.next().unwrap_or_default().trim();
        let diagram_kind = first_line.strip_prefix("C4").filter(|kind| matches!(*kind, "Context" | "Container" | "Component" | "Dynamic" | "Deployment")).ok_or_else(|| ParseError::UnexpectedToken(format!("Unsupported C4 diagram declaration: {}", first_line)))?;
        let mut title = Label::default();
        let mut elements = Vec::new();
        let mut relationships = Vec::new();
        let mut relationship_styles = Vec::new();
        let mut element_styles = Vec::new();
        let mut layout_rows = None;
        let mut boundaries = Vec::new();
        // Track the exact branch, not just its id: looking a nested id up
        // among roots loses all children of a Deployment_Node.
        let mut open_boundaries: Vec<usize> = Vec::new();
        let mut open_braces = Vec::new();
        let mut boundary_ids = std::collections::HashSet::new();
        fn current<'b>(roots: &'b mut [C4Boundary], path: &[usize]) -> Option<&'b mut C4Boundary> {
            let (&first, rest) = path.split_first()?;
            let mut node = &mut roots[first];
            for &index in rest { node = &mut node.boundaries[index]; }
            Some(node)
        }

        for line in header {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") { continue; }
            if let Some(value) = statement.strip_prefix("title ") { title = Label::sanitize(value); continue; }

            // Close the innermost boundary block.
            if statement == "}" {
                if open_boundaries.pop().is_none() {
                    return Err(ParseError::UnexpectedToken("C4 closing brace has no open boundary".to_string()));
                }
                open_braces.pop();
                continue;
            }

            // A boundary/deployment container may open its block on the same
            // line as the call: `Enterprise_Boundary(b, "B") {`. Drop the
            // trailing brace so the argument list parses; the matching `}` is
            // consumed above.
            let opens = statement.ends_with('{');
            let statement = statement.strip_suffix('{').map(str::trim_end).unwrap_or(statement);
            let (kind, arguments) = split_c4_call(statement)?;
            let tokens = parse_c4_arguments(arguments)?;
            if kind == "UpdateLayoutConfig" {
                if opens || layout_rows.is_some() {
                    return Err(ParseError::UnexpectedToken("Invalid or repeated C4 layout configuration".to_string()));
                }
                let mut rows = C4LayoutRows { shapes: 4, boundaries: 2 };
                for (key, value) in c4_options(&tokens, &["c4ShapeInRow", "c4BoundaryInRow"])? {
                    let count = value.parse::<usize>().ok().filter(|n| (1..=64).contains(n))
                        .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid C4 row limit: {key}")))?;
                    if key == "c4ShapeInRow" { rows.shapes = count; } else { rows.boundaries = count; }
                }
                layout_rows = Some(rows);
                continue;
            }
            if kind == "UpdateElementStyle" {
                let (target, opts) = tokens.split_first().ok_or_else(|| ParseError::UnexpectedToken("C4 element style needs an element id".to_string()))?;
                if opens || target.named || target.text.is_empty() {
                    return Err(ParseError::UnexpectedToken("Invalid C4 element style target".to_string()));
                }
                let mut style = NodeStyle::default();
                for (key, value) in c4_options(opts, &["bgColor", "fontColor", "borderColor"])? {
                    if !is_safe_color(value) {
                        return Err(ParseError::UnexpectedToken(format!("Invalid C4 element color: {key}")));
                    }
                    match key {
                        "bgColor" => style.fill = Some(value.to_owned()),
                        "fontColor" => style.color = Some(value.to_owned()),
                        _ => style.stroke = Some(value.to_owned()),
                    }
                }
                element_styles.push((target.text.clone(), style));
                continue;
            }
            let tag_owner = matches!(kind, "Person" | "Person_Ext" | "System" | "System_Ext" |
                "SystemDb" | "SystemDb_Ext" | "Container" | "Container_Ext" | "ContainerDb" |
                "ContainerDb_Ext" | "Component" | "Component_Ext" | "ComponentDb" | "ComponentDb_Ext" |
                "SystemQueue" | "SystemQueue_Ext" | "ContainerQueue" | "ContainerQueue_Ext" | "ComponentQueue" | "ComponentQueue_Ext");
            let mut tags = None;
            let mut values = Vec::with_capacity(tokens.len());
            for (index, arg) in tokens.into_iter().enumerate() {
                if kind == "UpdateRelStyle" {
                    if index >= 2 && !arg.named && arg.text.starts_with('$') {
                        return Err(ParseError::UnexpectedToken("Quoted C4 relationship style keys are not named arguments".to_string()));
                    }
                    values.push(arg.text);
                } else if arg.named {
                    match arg.text.strip_prefix('$').and_then(|v| v.split_once('=')) {
                        Some((key, value)) if key.trim() == "tags" && tag_owner && index >= 2 && tags.is_none() && value.len() <= 256 => {
                            const SHAPE_TAGS: [&str; 9] = ["person","box","rounded","cylinder","database","db","queue","pipe","component"];
                            if value.split(',').any(|tag| SHAPE_TAGS.iter().any(|shape|tag.trim().eq_ignore_ascii_case(shape))) {
                                return Err(ParseError::UnexpectedToken("C4 shape-selection tags are not supported yet".to_string()));
                            }
                            tags = Some(Label::sanitize(value.trim()));
                        }
                        _ => return Err(ParseError::UnexpectedToken(format!("Unsupported C4 named arguments: {statement}"))),
                    }
                } else {
                    values.push(arg.text);
                }
            }
            if kind == "UpdateRelStyle" {
                if opens || !(3..=6).contains(&values.len()) || values[0].is_empty() || values[1].is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Invalid C4 relationship style: {statement}")));
                }
                let appearance = c4_relationship_appearance(&values[2..])?;
                relationship_styles.push((values[0].clone(), values[1].clone(), appearance));
                continue;
            }
            let metadata = |index: usize| values.get(index).filter(|value| !value.is_empty()).map(|value| Label::sanitize(value));
            // Boundary and deployment-node containers own a braced block.
            if matches!(kind, "Boundary" | "System_Boundary" | "Container_Boundary" | "Enterprise_Boundary" | "Deployment_Node" | "Deployment_Node_L" | "Deployment_Node_R") {
                let deployment = kind.starts_with("Deployment_Node");
                let typed = deployment || kind == "Boundary";
                let maximum = if deployment { 4 } else if typed { 3 } else { 2 };
                if !(2..=maximum).contains(&values.len()) || values[0].is_empty() || values[1].is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("C4 boundary requires id and label: {}", statement)));
                }
                if elements.iter().any(|element: &C4Element| element.id == values[0])
                    || !boundary_ids.insert(values[0].clone())
                {
                    return Err(ParseError::UnexpectedToken(format!("Duplicate C4 boundary id: {}", values[0])));
                }
                let boundary = C4Boundary {
                    kind: kind.to_string(),
                    id: values[0].clone(),
                    label: Label::sanitize(&values[1]),
                    technology: if typed { metadata(2) } else { None },
                    description: if deployment { metadata(3) } else { None },
                    elements: Vec::new(),
                    boundaries: Vec::new(),
                };
                if open_boundaries.len() >= 96 {
                    return Err(ParseError::UnexpectedToken("C4 boundary nesting is too deep".to_string()));
                }
                let siblings = match current(&mut boundaries, &open_boundaries) {
                    Some(parent) => &mut parent.boundaries,
                    None => &mut boundaries,
                };
                open_boundaries.push(siblings.len());
                open_braces.push(opens);
                siblings.push(boundary);
                continue;
            }

            if opens {
                return Err(ParseError::UnexpectedToken(format!("Unsupported C4 block: {statement}")));
            }
            if matches!(kind, "Rel" | "BiRel" | "Rel_Back" | "Rel_U" | "Rel_Up" |
                "Rel_D" | "Rel_Down" | "Rel_L" | "Rel_Left" | "Rel_R" | "Rel_Right") {
                if !(3..=5).contains(&values.len()) || values[..3].iter().any(|value| value.is_empty()) { return Err(ParseError::UnexpectedToken(format!("C4 {} requires from, to, and label: {}", kind, statement))); }
                relationships.push(C4Relationship {
                    from: values[0].clone(),
                    to: values[1].clone(),
                    label: Label::sanitize(&values[2]),
                    technology: metadata(3),
                    description: metadata(4),
                    appearance: None,
                    bidirectional: kind == "BiRel",
                    backward: kind == "Rel_Back",
                });
                continue;
            }
            let with_technology = kind.starts_with("Container") || kind.starts_with("Component");
            let maximum = if with_technology { 4 } else { 3 };
            if !matches!(kind, "Person" | "Person_Ext" | "System" | "System_Ext" | "Container" | "Container_Ext" | "SystemDb" | "SystemDb_Ext" | "ContainerDb" | "ContainerDb_Ext" | "Component" | "Component_Ext" | "ComponentDb" | "ComponentDb_Ext" | "SystemQueue" | "SystemQueue_Ext" | "ContainerQueue" | "ContainerQueue_Ext" | "ComponentQueue" | "ComponentQueue_Ext" | "Node" | "Node_L" | "Node_R") || !(2..=maximum).contains(&values.len()) || values[0].is_empty() || values[1].is_empty() {
                return Err(ParseError::UnexpectedToken(format!("Unsupported C4 element: {}", statement)));
            }
            if boundary_ids.contains(&values[0]) || elements.iter().any(|element: &C4Element| element.id == values[0]) {
                return Err(ParseError::UnexpectedToken(format!("Duplicate C4 element id: {}", values[0])));
            }
            let container = current(&mut boundaries, &open_boundaries).map(|parent| {
                parent.elements.push(values[0].clone());
                parent.id.clone()
            });
            elements.push(C4Element { kind: kind.to_string(), id: values[0].clone(), label: Label::sanitize(&values[1]), technology: if with_technology { metadata(2) } else { None }, description: metadata(if with_technology { 3 } else { 2 }), tags, style: None, container });
        }
        // Retain the shipped brace-less C4 nesting syntax. Only an explicit
        // opening requires an explicit close at end of input.
        if open_braces.contains(&true) {
            return Err(ParseError::UnexpectedToken("C4 boundary is missing a closing brace".to_string()));
        }
        for (from, to, style) in relationship_styles {
            let mut matches = relationships.iter_mut().filter(|edge| edge.from == from && edge.to == to);
            let Some(edge) = matches.next() else {
                return Err(ParseError::UnexpectedToken(format!("C4 relationship style target does not exist: {from} → {to}")));
            };
            if matches.next().is_some() {
                return Err(ParseError::UnexpectedToken(format!("C4 relationship style target is ambiguous: {from} → {to}")));
            }
            if edge.appearance.is_some() {
                return Err(ParseError::UnexpectedToken(format!("Duplicate C4 relationship style: {from} → {to}")));
            }
            edge.appearance = Some(style);
        }
        for (id, style) in element_styles {
            let el = elements.iter_mut().find(|e| e.id == id)
                .ok_or_else(|| ParseError::UnexpectedToken(format!("C4 element style target does not exist: {id}")))?;
            if el.style.is_some() {
                return Err(ParseError::UnexpectedToken(format!("Duplicate C4 element style: {id}")));
            }
            el.style = Some(style);
        }
        if layout_rows.is_some() {
            let ids: std::collections::HashSet<&str> = elements.iter().map(|e| e.id.as_str()).collect();
            if relationships.iter().any(|rel| !ids.contains(rel.from.as_str()) || !ids.contains(rel.to.as_str())) {
                return Err(ParseError::UnexpectedToken("C4 row configuration requires declared leaf relationship endpoints".to_string()));
            }
        }
        if elements.is_empty() { return Err(ParseError::EmptyInput); }
        Ok(DiagramAst::C4(C4Ast { diagram_kind: diagram_kind.to_string(), title, elements, relationships, layout_rows, boundaries }))
    }

    fn parse_zenuml(&self) -> Result<DiagramAst, ParseError> {
        let mut participants = Vec::new();
        let mut messages = Vec::new();
        // Source-order event stream for the sequence layout: block frames and
        // message order, mirroring how the sequence parser models `alt` /
        // `loop` control flow.
        let mut events: Vec<SequenceEvent> = Vec::new();
        let mut open_blocks = 0_usize;
        for line in body_lines(self.input) {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") {
                continue;
            }
            // One-line closers such as `} else {` and `} else if (c) {`:
            // strip leading `}` tokens (closing frames) and keep parsing the
            // remainder of the line as a fresh statement. A leading `}` in
            // front of `else` does NOT close the frame — `if/else` is one
            // `alt` frame with a divider, exactly like sequence `alt/else/end`.
            let mut statement = statement;
            while let Some(rest) = statement.strip_prefix('}') {
                let remainder = rest.trim_start();
                let lowered = remainder.to_ascii_lowercase();
                if lowered.starts_with("else ") || lowered == "else{" {
                    statement = remainder;
                    break;
                }
                if open_blocks == 0 {
                    return Err(ParseError::UnexpectedToken(
                        "ZenUML closing braces must close a control block.".to_string(),
                    ));
                }
                open_blocks -= 1;
                events.push(SequenceEvent::BlockEnd);
                statement = remainder;
            }
            if statement.is_empty() {
                continue;
            }
            if let Some(control) = parse_zenuml_control(statement)? {
                match control {
                    ZenUmlControl::Open(kind, label) => {
                        open_blocks += 1;
                        events.push(SequenceEvent::BlockStart { block: kind, label, color: None });
                    }
                    ZenUmlControl::Divider(label) => {
                        if open_blocks == 0 {
                            return Err(ParseError::UnexpectedToken(
                                "ZenUML else clauses must appear inside an if block.".to_string(),
                            ));
                        }
                        events.push(SequenceEvent::BlockDivider { divider: SequenceBlockDividerKind::Else, label });
                    }
                }
                continue;
            }
            // Lifecycle: `create X` introduces a column, `destroy X`
            // terminates its lifeline — same events the sequence parser
            // emits, so the layout needs nothing new.
            if statement == "create" || statement == "destroy" {
                return Err(ParseError::UnexpectedToken(format!(
                    "ZenUML {} requires a participant name: {}",
                    statement, statement
                )));
            }
            if let Some(rest) = statement.strip_prefix("create ").or_else(|| statement.strip_prefix("destroy ")) {
                let destroying = statement.starts_with("destroy");
                let declared = rest
                    .strip_prefix("participant ")
                    .or_else(|| rest.strip_prefix("actor "))
                    .unwrap_or(rest)
                    .trim();
                if declared.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!(
                        "ZenUML {} requires a participant name: {}",
                        if destroying { "destroy" } else { "create" },
                        statement
                    )));
                }
                if destroying && !participants.iter().any(|known| known == declared) {
                    return Err(ParseError::UnexpectedToken(format!(
                        "ZenUML destroy must reference a declared participant: {}",
                        statement
                    )));
                }
                if !participants.iter().any(|known| known == declared) {
                    participants.push(declared.to_string());
                }
                events.push(if destroying {
                    SequenceEvent::Destroy { participant: declared.to_string() }
                } else {
                    SequenceEvent::Create { participant: declared.to_string() }
                });
                continue;
            }
            // Participant and actor declarations pre-register columns.
            if let Some(rest) = statement.strip_prefix("participant ").or_else(|| statement.strip_prefix("actor ")) {
                let id = rest.trim().split_whitespace().next().unwrap_or_default();
                if id.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!(
                        "ZenUML declarations require a participant name: {}", statement
                    )));
                }
                if !participants.iter().any(|known| known == id) {
                    participants.push(id.to_string());
                }
                continue;
            }
            let (from, rest, kind) = if let Some((from, rest)) = statement.split_once("-->") {
                // `-->` splits before `-->>`, leaving the extra heads on the
                // remainder; sequence-style `->>` / `-->>` are accepted as
                // aliases of the ZenUML call/return arrows.
                (from, rest.trim_start_matches('>'), "return")
            } else if let Some((from, rest)) = statement.split_once("->") {
                (from, rest.trim_start_matches('>'), "call")
            } else {
                return Err(ParseError::UnexpectedToken(format!(
                    "Invalid ZenUML message: {}",
                    statement
                )));
            };
            let (to, label) = rest.split_once(':').ok_or_else(|| {
                ParseError::UnexpectedToken(format!(
                    "ZenUML messages require a label: {}",
                    statement
                ))
            })?;
            let (from, to, label) = (from.trim(), to.trim(), label.trim());
            if from.is_empty() || to.is_empty() || label.is_empty() {
                return Err(ParseError::UnexpectedToken(format!(
                    "Invalid ZenUML message: {}",
                    statement
                )));
            }
            for participant in [from, to] {
                if !participants.iter().any(|known| known == participant) {
                    participants.push(participant.to_string());
                }
            }
            events.push(SequenceEvent::Message { message_index: messages.len() });
            messages.push(ZenUmlMessage {
                from: from.to_string(),
                to: to.to_string(),
                label: Label::sanitize(label),
                kind: kind.to_string(),
            });
        }
        if messages.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        if open_blocks > 0 {
            return Err(ParseError::UnexpectedToken(
                "ZenUML control blocks must be closed with '}'.".to_string(),
            ));
        }
        Ok(DiagramAst::ZenUml(ZenUmlAst {
            participants,
            messages,
            events,
        }))
    }

    fn parse_xychart(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("%%"));
        let header = lines.next().unwrap_or_default();
        // Mermaid orientation suffix: `xychart horizontal` / `xychart-beta horizontal`.
        let (declaration, horizontal) = match header.strip_suffix(" horizontal") {
            Some(declaration) => (declaration.trim(), true),
            None => (header, false),
        };
        if !matches!(declaration, "xychart" | "xychart-beta") { return Err(ParseError::UnexpectedToken(format!("Unsupported XY chart declaration: {}", header))); }
        let mut title = String::new(); let mut x_labels: Option<Vec<String>> = None; let mut x_range = None; let mut x_title = String::new(); let mut y_range: Option<(f64, f64)> = None; let mut y_title = String::new(); let mut series = Vec::new();
        for statement in lines {
            if let Some(value) = statement.strip_prefix("title ") { if !title.is_empty() { return Err(ParseError::UnexpectedToken("XY chart title may only be declared once.".to_string())); } title = parse_xy_quoted(value, "XY chart titles must be quoted")?; continue; }
            if let Some(value) = statement.strip_prefix("x-axis ") {
                if x_labels.is_some() || x_range.is_some() { return Err(ParseError::UnexpectedToken("XY chart x-axis may only be declared once.".to_string())); }
                match parse_xy_axis_declaration(value)? {
                    XyAxisDeclaration::Labels(labels, axis_title) => { x_labels = Some(labels); x_title = axis_title; }
                    XyAxisDeclaration::Numeric(range, axis_title) => { x_range = Some(range); x_title = axis_title; }
                }
                continue;
            }
            if let Some(value) = statement.strip_prefix("y-axis ") {
                if y_range.is_some() || !y_title.is_empty() { return Err(ParseError::UnexpectedToken("XY chart y-axis may only be declared once.".to_string())); }
                let (axis_title, range) = parse_xy_y_axis(value)?;
                y_title = axis_title;
                y_range = range;
                continue;
            }
            let (kind, data) = if let Some(value) = statement.strip_prefix("bar ") {
                (XySeriesKind::Bar, value)
            } else if let Some(value) = statement.strip_prefix("line ") {
                (XySeriesKind::Line, value)
            } else {
                return Err(ParseError::UnexpectedToken(format!("Unsupported XY chart statement: {statement}")));
            };
            series.push(parse_xy_series(data, kind)?);
        }
        // Both axes are optional in Mermaid; missing axes derive from the data.
        let series_max_length = series.iter().map(|item| item.values.len()).max().unwrap_or(0);
        if series.is_empty() { return Err(ParseError::EmptyInput); }
        let (x_labels, x_range) = match (x_labels, x_range) {
            (Some(labels), None) => {
                if series.iter().any(|item| item.values.len() != labels.len()) {
                    return Err(ParseError::UnexpectedToken("Each XY chart series must contain one value per x-axis label.".to_string()));
                }
                (labels, None)
            }
            (None, Some(range)) => (Vec::new(), Some(range)),
            (None, None) => ((1..=series_max_length).map(|index| index.to_string()).collect::<Vec<_>>(), None),
            _ => return Err(ParseError::UnexpectedToken("XY charts require exactly one x-axis declaration.".to_string())),
        };
        let mut data_min = f64::INFINITY;
        let mut data_max = f64::NEG_INFINITY;
        for item in &series {
            for value in &item.values {
                data_min = data_min.min(*value);
                data_max = data_max.max(*value);
            }
        }
        if !data_min.is_finite() { data_min = 0.0; data_max = 0.0; }
        let (y_min, y_max) = match y_range {
            // Series length against categorical labels is validated in the
            // x-axis match above; here only the range sanity matters.
            Some((minimum, maximum)) => (minimum, maximum),
            // Auto range anchors at zero like Mermaid's generated scale.
            None => {
                let maximum = data_max.max(0.0);
                let minimum = data_min.min(0.0);
                if maximum <= minimum { (minimum, minimum + 1.0) } else { (minimum, maximum) }
            }
        };
        Ok(DiagramAst::XyChart(XyChartAst {
            title: Label::sanitize(&title),
            x_labels: x_labels.iter().map(|label| Label::sanitize(label)).collect(),
            x_range,
            x_title: Label::sanitize(&x_title),
            y_title: Label::sanitize(&y_title),
            horizontal,
            y_min,
            y_max,
            series,
        }))
    }

    fn parse_sankey(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines();
        let header = lines.next().unwrap_or_default().trim();
        if !matches!(header, "sankey" | "sankey-beta") {
            return Err(ParseError::UnexpectedToken(format!("Unsupported Sankey declaration: {}", header)));
        }

        let mut nodes = Vec::new();
        let mut links = Vec::new();
        // `config:` blocks and `---` YAML fences are accepted; the only key
        // with an effect today is `showValues`. Unknown keys are ignored by
        // the parser (the TS analyzer warns about them without blocking).
        let mut show_values = false;
        let mut in_config_block: Option<char> = None;
        for line in lines {
            let statement = line.trim();
            if statement.is_empty() || statement.starts_with("%%") {
                continue;
            }
            if statement == "---" {
                // A fence closes whichever config mode is open and opens one
                // otherwise (YAML front matter wraps `config:` entries).
                in_config_block = if in_config_block.is_some() { None } else { Some('-') };
                continue;
            }
            if in_config_block == Some('-') || statement == "config:" || statement == "sankey:" {
                if statement == "config:" || statement == "sankey:" {
                    in_config_block = Some(':');
                    continue;
                }
                let lowered = statement.to_ascii_lowercase();
                if let Some((key, value)) = lowered.split_once(':') {
                    if key.trim() == "showvalues" {
                        show_values = value.trim() == "true";
                    }
                }
                continue;
            }
            if in_config_block == Some(':') {
                if line.starts_with(' ') || line.starts_with('\t') {
                    let lowered = statement.to_ascii_lowercase();
                    if let Some((key, value)) = lowered.split_once(':') {
                        if key.trim() == "showvalues" {
                            show_values = value.trim() == "true";
                        }
                    }
                    continue;
                }
                in_config_block = None;
            }
            let fields = parse_sankey_csv_record(line)?;
            if fields.len() != 3 {
                return Err(ParseError::UnexpectedToken(format!(
                    "Sankey rows require exactly source,target,value columns: {}",
                    line
                )));
            }
            let source = Label::sanitize(fields[0].trim()).into_string();
            let target = Label::sanitize(fields[1].trim()).into_string();
            let value = fields[2].trim().parse::<f64>().ok().filter(|value| value.is_finite() && *value > 0.0)
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Sankey values must be finite and positive: {}", line)))?;
            if source.is_empty() || target.is_empty() {
                return Err(ParseError::UnexpectedToken(format!("Sankey source and target cannot be empty: {}", line)));
            }
            for node in [&source, &target] {
                if !nodes.iter().any(|known| known == node) {
                    nodes.push(node.clone());
                }
            }
            links.push(SankeyLink { source, target, value });
        }

        if links.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        if sankey_contains_cycle(&nodes, &links) {
            return Err(ParseError::UnexpectedToken("Sankey diagrams cannot contain a cycle.".to_string()));
        }
        Ok(DiagramAst::Sankey(SankeyAst { nodes, links, show_values }))
    }

    fn parse_quadrant(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("%%"));
        if lines.next() != Some("quadrantChart") {
            return Err(ParseError::UnexpectedToken("Quadrant charts must start with quadrantChart.".to_string()));
        }
        let mut title = Label::default();
        let mut x_axis = None;
        let mut y_axis = None;
        let mut quadrants: [String; 4] = std::array::from_fn(|_| String::new());
        let mut points = Vec::new();
        let mut class_defs: std::collections::HashMap<String, QuadrantPointStyle> = std::collections::HashMap::new();
        // First pass: collect every classDef so points may reference classes
        // declared later in the source.
        for statement in lines.clone() {
            if let Some(rest) = statement.strip_prefix("classDef ") {
                let (name, style_text) = rest.split_once(char::is_whitespace)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant classDef requires a name and properties: {}", statement)))?;
                let name = name.trim();
                if name.is_empty() || !class_style_name(name) {
                    return Err(ParseError::UnexpectedToken(format!("Invalid Quadrant classDef name: {}", statement)));
                }
                let style = parse_quadrant_style(style_text, statement)?;
                class_defs.insert(name.to_string(), style);
            }
        }
        for statement in lines.filter(|statement| !statement.starts_with("classDef ")) {
            if let Some(value) = statement.strip_prefix("title ") {
                if !title.is_empty() || value.trim().is_empty() { return Err(ParseError::UnexpectedToken("Quadrant charts allow one non-empty title.".to_string())); }
                title = Label::sanitize(value.trim());
            } else if let Some(value) = statement.strip_prefix("x-axis ") {
                if x_axis.is_some() { return Err(ParseError::UnexpectedToken("Quadrant charts allow one x-axis declaration.".to_string())); }
                x_axis = Some(parse_quadrant_axis(value, "x-axis")?);
            } else if let Some(value) = statement.strip_prefix("y-axis ") {
                if y_axis.is_some() { return Err(ParseError::UnexpectedToken("Quadrant charts allow one y-axis declaration.".to_string())); }
                y_axis = Some(parse_quadrant_axis(value, "y-axis")?);
            } else if let Some(value) = statement.strip_prefix("quadrant-") {
                let (number, label) = value.split_once(char::is_whitespace).ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant labels require text: {}", statement)))?;
                let index = number.parse::<usize>().ok().filter(|number| (1..=4).contains(number)).ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid quadrant label: {}", statement)))? - 1;
                if !quadrants[index].is_empty() || label.trim().is_empty() { return Err(ParseError::UnexpectedToken(format!("Duplicate or empty quadrant label: {}", statement))); }
                quadrants[index] = label.trim().to_string();
            } else if is_quadrant_point_link(statement) {
                // `A --> B` draws a connector between two named points. The
                // quadrant renderer has no link geometry yet, so accept and
                // skip the link instead of failing the whole chart; both
                // endpoints are still rendered from their `[x, y]` points.
                continue;
            } else {
                points.push(parse_quadrant_point(statement, &class_defs)?);
            }
        }
        Ok(DiagramAst::Quadrant(QuadrantAst { title, x_axis, y_axis, quadrants, points, options: None }))
    }

    fn parse_architecture(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("%%"));
        if !matches!(lines.next(), Some("architecture") | Some("architecture-beta")) {
            return Err(ParseError::UnexpectedToken("Architecture diagrams must start with architecture or architecture-beta.".to_string()));
        }
        let mut services = Vec::new();
        let mut relationships = Vec::new();
        let mut groups = Vec::new();
        let mut junctions = Vec::new();
        let mut alignments = Vec::new();
        let mut title = Label::default();
        for statement in lines {
            // `keyword <rest>`; anything else is a relationship. Splitting on
            // the first whitespace (not a fixed `"group "` prefix) also keeps
            // tab-separated keywords working.
            let (keyword, value) = statement
                .split_once(char::is_whitespace)
                .map_or((statement, ""), |(keyword, value)| (keyword, value.trim()));
            let is_node = |id: &str| {
                services.iter().any(|service: &ArchitectureService| service.id == id)
                    || junctions.iter().any(|junction: &ArchitectureJunction| junction.id == id)
            };
            let is_taken = |id: &str| is_node(id) || groups.iter().any(|group: &ArchitectureGroup| group.id == id);
            match keyword {
                "group" => {
                    let declaration = parse_architecture_declaration(value, ArchitectureEntity::Group, &groups, &is_node)?;
                    if is_taken(&declaration.id) {
                        return Err(ParseError::UnexpectedToken(format!("Duplicate architecture group id: {}", declaration.id)));
                    }
                    groups.push(ArchitectureGroup {
                        id: declaration.id,
                        icon: declaration.icon,
                        label: declaration.title,
                        group: declaration.group,
                    });
                }
                "junction" => {
                    let junction = parse_architecture_junction(value, &groups, &is_node)?;
                    if is_taken(&junction.id) {
                        return Err(ParseError::UnexpectedToken(format!("Duplicate architecture junction id: {}", junction.id)));
                    }
                    junctions.push(junction);
                }
                "service" => {
                    let service = parse_architecture_declaration(value, ArchitectureEntity::Service, &groups, &is_node)?;
                    if is_taken(&service.id) {
                        return Err(ParseError::UnexpectedToken(format!("Duplicate architecture service id: {}", service.id)));
                    }
                    services.push(ArchitectureService {
                        id: service.id,
                        icon: service.icon,
                        icon_text: service.icon_text,
                        label: service.title,
                        group: service.group,
                    });
                }
                "align" => {
                    // Members are validated after the loop: Mermaid accepts an
                    // alignment before the services it names.
                    alignments.push(parse_architecture_alignment(value)?);
                }
                // `title <text>` is diagram metadata: Mermaid keeps the last
                // declaration and draws none of them.
                "title" => title = Label::sanitize(value.trim().trim_matches('"')),
                _ => {
                    let relationship = parse_architecture_relationship(statement)?;
                    if !is_taken(&relationship.from) || !is_taken(&relationship.to) {
                        return Err(ParseError::UnexpectedToken(format!("Architecture relationships require previously declared services, junctions, or groups: {}", statement)));
                    }
                    relationships.push(relationship);
                }
            }
        }
        if services.is_empty() { return Err(ParseError::EmptyInput); }
        for alignment in &alignments {
            for member in &alignment.members {
                let resolves = services.iter().any(|service: &ArchitectureService| &service.id == member)
                    || junctions.iter().any(|junction: &ArchitectureJunction| &junction.id == member)
                    || groups.iter().any(|group: &ArchitectureGroup| &group.id == member);
                if !resolves {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Architecture alignment members must name declared services, junctions, or groups: {}",
                        member
                    )));
                }
            }
        }
        Ok(DiagramAst::Architecture(ArchitectureAst { services, relationships, groups, junctions, alignments, title }))
    }

    fn parse_block(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("%%"));
        let header = lines.next();
        if !matches!(header, Some("block") | Some("block-beta")) {
            return Err(ParseError::UnexpectedToken("Block diagrams must start with block or block-beta.".to_string()));
        }
        // A grid is read word by word. A composite consumes the words up to
        // its matching `end` — across lines — so the position is threaded
        // through the recursion instead of a plain line iterator.
        let words = lines
            .map(split_block_cells)
            .collect::<Result<Vec<_>, _>>()?;
        let mut position = BlockPosition { line: 0, word: 0 };
        let mut relationships = Vec::new();
        let grid = parse_block_grid(&words, &mut position, &mut relationships, false, header == Some("block"))?;
        if grid.blocks.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        let mut declared_ids = Vec::new();
        collect_block_ids(&grid.blocks, &mut declared_ids)?;
        for relationship in &relationships {
            if !declared_ids.iter().any(|id| id == &relationship.from)
                || !declared_ids.iter().any(|id| id == &relationship.to)
            {
                return Err(ParseError::UnexpectedToken(format!("Block relationships require declared blocks: {} --> {}", relationship.from, relationship.to)));
            }
        }
        Ok(DiagramAst::Block(BlockAst { columns: grid.columns, blocks: grid.blocks, relationships }))
    }

    fn parse_treemap(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("%%"));
        if !matches!(lines.next().map(str::trim), Some("treemap") | Some("treemap-beta")) {
            return Err(ParseError::UnexpectedToken("Treemap diagrams must start with treemap or treemap-beta.".to_string()));
        }

        let mut nodes: Vec<TreemapNode> = Vec::new();
        let mut style_names = Vec::new();
        let mut classes = std::collections::HashMap::<String, NodeStyle>::new();
        let mut parents: Vec<String> = Vec::new();
        // Hierarchy depth is inferred from relative indentation rather than a
        // fixed four-space step: AI output commonly uses two spaces. A deeper
        // indent opens one level, an equal indent stays on the level, and a
        // shallower indent closes levels until it matches an open one.
        let mut indent_stack: Vec<usize> = Vec::new();
        for line in lines {
            if let Some(rule) = line.trim().strip_prefix("classDef").filter(|r|r.starts_with(char::is_whitespace)) {
                let (id, declarations) = rule.trim().split_once(char::is_whitespace)
                    .ok_or_else(|| ParseError::UnexpectedToken("Treemap classDef requires a name and styles.".to_string()))?;
                if !block_identifier(id) || classes.contains_key(id) {
                    return Err(ParseError::UnexpectedToken(format!("Invalid or duplicate Treemap class: {id}")));
                }
                let property_text = declarations.trim().trim_end_matches(';');
                let mut keys = std::collections::HashSet::new();
                for property in property_text.split(',') {
                    let (key, _) = property.split_once(':')
                        .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid Treemap style: {property}")))?;
                    let key = key.trim();
                    if !matches!(key, "fill" | "color" | "stroke" | "stroke-width") || !keys.insert(key) {
                        return Err(ParseError::UnexpectedToken(format!("Unsupported or repeated Treemap style: {key}")));
                    }
                }
                classes.insert(id.to_owned(), parse_class_style_properties(property_text)?);
                continue;
            }
            if line.contains('\t') {
                return Err(ParseError::UnexpectedToken("Treemap indentation must use spaces.".to_string()));
            }
            let indent = line.len() - line.trim_start().len();
            while let Some(&top) = indent_stack.last() {
                if indent < top {
                    indent_stack.pop();
                } else {
                    break;
                }
            }
            let depth = match indent_stack.last() {
                Some(&top) if indent == top => indent_stack.len() - 1,
                Some(&top) if indent > top => {
                    indent_stack.push(indent);
                    indent_stack.len() - 1
                }
                None => {
                    indent_stack.push(indent);
                    0
                }
                Some(_) => unreachable!("indent stack invariant"),
            };

            let (label, value, style_name) = parse_treemap_entry(line.trim())?;
            if nodes.iter().any(|node| node.label == label) {
                return Err(ParseError::UnexpectedToken(format!("Treemap labels must be unique: {}", label)));
            }
            let parent = if depth == 0 { None } else { Some(parents[depth - 1].clone()) };
            if let Some(parent_label) = &parent {
                if nodes.iter().any(|node| node.label == *parent_label && node.value.is_some()) {
                    return Err(ParseError::UnexpectedToken(format!("Treemap leaves cannot contain children: {}", parent_label)));
                }
            }
            parents.truncate(depth);
            parents.push(label.as_str().to_string());
            nodes.push(TreemapNode { label, value, parent, style: None });
            style_names.push(style_name);
        }

        if nodes.is_empty() || !nodes.iter().any(|node| node.value.is_some()) {
            return Err(ParseError::EmptyInput);
        }
        for (node, style) in nodes.iter_mut().zip(style_names) {
            if let Some(style) = style {
                node.style = Some(classes.get(&style).cloned().ok_or_else(|| {
                    ParseError::UnexpectedToken(format!("Unknown Treemap class: {style}"))
                })?);
            }
        }
        Ok(DiagramAst::Treemap(TreemapAst { nodes, options: None }))
    }

    fn parse_radar(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("%%"));
        if !matches!(lines.next().map(str::trim), Some("radar") | Some("radar-beta")) {
            return Err(ParseError::UnexpectedToken("Radar diagrams must start with radar or radar-beta.".to_string()));
        }

        let mut title = Label::default();
        let mut show_legend = None;
        let mut axes = Vec::new();
        let mut curves = Vec::new();
        let mut min = 0.0;
        let mut max: Option<f64> = None;
        let mut graticule = RadarGraticule::default();
        let mut ticks = default_radar_ticks();

        for line in lines {
            let statement = line.trim();
            if let Some(value) = statement.strip_prefix("title ") {
                if !title.is_empty() || value.trim().is_empty() {
                    return Err(ParseError::UnexpectedToken("Radar titles must be non-empty and declared once.".to_string()));
                }
                title = Label::sanitize(value.trim().trim_matches('"'));
            } else if let Some(value) = statement.strip_prefix("axis ") {
                for item in value.split(',') {
                    let (id, label) = parse_radar_named_item(item.trim(), "axis")?;
                    if axes.iter().any(|axis: &RadarAxis| axis.id == id) {
                        return Err(ParseError::UnexpectedToken(format!("Duplicate Radar axis: {}", id)));
                    }
                    axes.push(RadarAxis { id, label });
                }
            } else if let Some(value) = statement.strip_prefix("curve ") {
                let (head, values) = value.rsplit_once('{')
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Radar curves require values in braces: {}", statement)))?;
                let values = values.strip_suffix('}')
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Radar curves require a closing brace: {}", statement)))?;
                let (id, label) = parse_radar_named_item(head.trim(), "curve")?;
                if curves.iter().any(|curve: &RadarCurve| curve.id == id) {
                    return Err(ParseError::UnexpectedToken(format!("Duplicate Radar curve: {}", id)));
                }
                let values = values.split(',').map(|entry| entry.trim().parse::<f64>().ok().filter(|value| value.is_finite())
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Radar curve values must be finite numbers: {}", statement))))
                    .collect::<Result<Vec<_>, _>>()?;
                if values.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Radar curves require at least one value: {}", statement)));
                }
                curves.push(RadarCurve { id, label, values });
            } else if let Some(value) = statement.strip_prefix("min ") {
                min = parse_radar_bound(value, "min")?;
            } else if let Some(value) = statement.strip_prefix("max ") {
                max = Some(parse_radar_bound(value, "max")?);
            } else if let Some(value) = statement.strip_prefix("graticule ") {
                let shape = value.trim().to_ascii_lowercase();
                graticule = match shape.as_str() {
                    "circle" => RadarGraticule::Circle,
                    "polygon" => RadarGraticule::Polygon,
                    other => return Err(ParseError::UnexpectedToken(format!(
                        "Radar graticule must be circle or polygon: {}", other
                    ))),
                };
            } else if let Some(value) = statement.strip_prefix("showLegend ") {
                if show_legend.is_some() {
                    return Err(ParseError::UnexpectedToken("Radar showLegend must be declared once.".into()));
                }
                show_legend = match value.trim() {
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => return Err(ParseError::UnexpectedToken("Radar showLegend must be true or false.".into())),
                };
            } else if let Some(value) = statement.strip_prefix("ticks ") {
                ticks = value.trim().parse::<u32>().ok().filter(|count| (1..=20).contains(count))
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Radar ticks must be an integer from 1 to 20: {}", statement)))?;
            } else {
                return Err(ParseError::UnexpectedToken(format!("Unsupported Radar statement: {}", statement)));
            }
        }

        if axes.len() < 3 {
            return Err(ParseError::UnexpectedToken("Radar diagrams require at least three axes.".to_string()));
        }
        if curves.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        if curves.iter().any(|curve| curve.values.len() != axes.len()) {
            return Err(ParseError::UnexpectedToken("Every Radar curve must contain one value for each axis.".to_string()));
        }
        let max = max.unwrap_or_else(|| curves.iter().flat_map(|curve| curve.values.iter()).copied().fold(min, f64::max));
        if max <= min {
            return Err(ParseError::UnexpectedToken("Radar max must be greater than min.".to_string()));
        }
        Ok(DiagramAst::Radar(RadarAst { title, axes, curves, min, max, graticule, ticks, show_legend: show_legend.unwrap_or(true) }))
    }

    fn parse_packet(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("%%"));
        if !matches!(lines.next().map(str::trim), Some("packet") | Some("packet-beta")) {
            return Err(ParseError::UnexpectedToken("Packet diagrams must start with packet or packet-beta.".to_string()));
        }

        let mut title = Label::default();
        let mut fields = Vec::new();
        let mut next_bit: u32 = 0;
        for line in lines {
            let statement = line.trim();
            if let Some(value) = statement.strip_prefix("title ") {
                if value.trim().is_empty() || !title.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Packet titles must be non-empty and declared once: {}", statement)));
                }
                title = Label::sanitize(value.trim().trim_matches('"'));
                continue;
            }

            let (range, label) = statement.split_once(':')
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Packet fields require a bit range and quoted label: {}", statement)))?;
            let label = parse_packet_label(label.trim(), statement)?;
            let (start, end) = if let Some(width) = range.trim().strip_prefix('+') {
                let width = width.parse::<u32>().ok().filter(|value| *value > 0)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Packet sequential field widths must be positive integers: {}", statement)))?;
                let end = next_bit.checked_add(width - 1)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Packet field range exceeds supported bit positions: {}", statement)))?;
                (next_bit, end)
            } else {
                let range = range.trim();
                // A bare number denotes one specific bit, independent of display order.
                let (start, end) = range.split_once('-').unwrap_or((range, range));
                let start = start.trim().parse::<u32>().map_err(|_| ParseError::UnexpectedToken(format!("Packet range starts must be non-negative integers: {}", statement)))?;
                let end = end.trim().parse::<u32>().map_err(|_| ParseError::UnexpectedToken(format!("Packet range ends must be non-negative integers: {}", statement)))?;
                if end < start {
                    return Err(ParseError::UnexpectedToken(format!("Packet range end must not precede its start: {}", statement)));
                }
                (start, end)
            };

            if start < next_bit {
                return Err(ParseError::UnexpectedToken(format!("Packet fields must be ordered and non-overlapping: {}", statement)));
            }
            next_bit = end.checked_add(1)
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Packet field range exceeds supported bit positions: {}", statement)))?;
            fields.push(PacketField { start, end, label });
        }

        if fields.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        Ok(DiagramAst::Packet(PacketAst { title, fields, options: None }))
    }

    fn parse_venn(&self) -> Result<DiagramAst, ParseError> {
        enum Region { Set(usize), Union(usize) }
        let error = |message: &str| ParseError::UnexpectedToken(message.to_owned());
        let mut lines = self.input.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("%%"));
        if !matches!(lines.next().map(str::trim), Some("venn") | Some("venn-beta")) {
            return Err(error("Venn diagrams must start with venn or venn-beta."));
        }
        let mut title = Label::default();
        let mut sets: Vec<VennSet> = Vec::new();
        let mut unions: Vec<VennUnion> = Vec::new();
        let mut parent = None;
        let mut ids = std::collections::HashSet::new();
        let mut note_count = 0;
        for line in lines {
            let statement = line.trim();
            let indent = line.len() - line.trim_start().len();
            if let Some(value) = statement.strip_prefix("title ") {
                if value.trim().is_empty() || !title.is_empty() {
                    return Err(error("Venn titles must be non-empty and declared once."));
                }
                title = Label::sanitize(value.trim().trim_matches('"'));
                parent = None;
            } else if let Some(value) = statement.strip_prefix("set ") {
                let (id, label, size) = parse_venn_named(value, "set")?;
                if !ids.insert(id.clone()) {
                    return Err(error("Venn set and text identifiers must be unique."));
                }
                parent = Some((indent, Region::Set(sets.len())));
                sets.push(VennSet { id, label, size, notes: Vec::new() });
            } else if let Some(value) = statement.strip_prefix("union ") {
                let (names, label, size) = parse_venn_named(value, "union")?;
                let names = names.split(',').map(str::trim).filter(|name| !name.is_empty()).map(ToString::to_string).collect::<Vec<_>>();
                if names.len() < 2 || names.iter().any(|name| !block_identifier(name)) ||
                    names.iter().any(|name| !sets.iter().any(|set| set.id == *name)) {
                    return Err(error("Venn unions require two or more declared set identifiers."));
                }
                parent = Some((indent, Region::Union(unions.len())));
                unions.push(VennUnion { sets: names, label, size, notes: Vec::new() });
            } else if let Some(value) = statement.strip_prefix("text ") {
                let Some((owner_indent, region)) = &parent else {
                    return Err(error("Venn text must follow its set or union."));
                };
                if indent <= *owner_indent {
                    return Err(error("Indent Venn text below its owning set or union."));
                }
                let (id, label, size) = parse_venn_named(value, "text")?;
                if !value.contains('[') || !block_identifier(&id) || size.is_some() ||
                    label.chars().count() > 1024 || note_count >= 64 {
                    return Err(error("Venn text needs id[\"Label\"] without a size (max 64 notes)."));
                }
                if !ids.insert(id.clone()) {
                    return Err(error("Venn set and text identifiers must be unique."));
                }
                let notes = match region {
                    Region::Set(index) => &mut sets[*index].notes,
                    Region::Union(index) => &mut unions[*index].notes,
                };
                if notes.len() >= 16 { return Err(error("At most 16 Venn notes can belong to one region.")); }
                notes.push(VennAnnotation { id, label });
                note_count += 1;
            } else {
                return Err(ParseError::UnexpectedToken(format!("Unsupported Venn statement: {}", statement)));
            }
        }
        if sets.len() < 2 { return Err(ParseError::EmptyInput); }
        validate_venn_sizes(&sets, &unions)?;
        Ok(DiagramAst::Venn(VennAst { title, sets, unions }))
    }

    fn parse_swimlanes(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("%%"));
        let header = lines.next().map(str::trim).ok_or(ParseError::EmptyInput)?;
        let direction = match header
            .strip_prefix("swimlane")
            .map(str::trim)
            .map(|rest| rest.strip_prefix("-beta").map(str::trim).unwrap_or(rest))
        {
            Some("") | Some("TD") | Some("TB") => FlowDirection::TD,
            Some("BT") => FlowDirection::BT,
            Some("LR") => FlowDirection::LR,
            Some("RL") => FlowDirection::RL,
            _ => return Err(ParseError::UnexpectedToken("Swimlane diagrams must start with swimlane or swimlane-beta followed by an optional direction.".to_string())),
        };
        let (mut lanes, mut nodes, mut edges) = (Vec::new(), Vec::new(), Vec::new());
        let mut active_lane = None;
        for line in lines {
            let statement = line.trim();
            if let Some(value) = statement.strip_prefix("subgraph ") {
                if active_lane.is_some() { return Err(ParseError::UnexpectedToken("Swimlane lanes cannot be nested.".to_string())); }
                let (id, label) = parse_swimlane_lane(value)?;
                if lanes.iter().any(|lane: &Swimlane| lane.id == id) { return Err(ParseError::UnexpectedToken(format!("Duplicate swimlane: {}", id))); }
                lanes.push(Swimlane { id, label, nodes: vec![] }); active_lane = Some(lanes.len() - 1); continue;
            }
            if statement == "end" { if active_lane.take().is_none() { return Err(ParseError::UnexpectedToken("Swimlane end must close an open lane.".to_string())); } continue; }
            if let Some(index) = active_lane {
                let (id, label) = parse_swimlane_node(statement)?;
                if nodes.iter().any(|node: &Node| node.id == id) { return Err(ParseError::UnexpectedToken(format!("Duplicate swimlane node: {}", id))); }
                lanes[index].nodes.push(id.clone()); nodes.push(Node { id, label: Some(label), shape: NodeShape::Rounded, classes: vec![], styles: vec![], style: None, icon: None }); continue;
            }
            edges.push(parse_swimlane_edge(statement)?);
        }
        if active_lane.is_some() { return Err(ParseError::UnexpectedToken("Swimlane lanes must end with end.".to_string())); }
        if lanes.is_empty() || nodes.is_empty() { return Err(ParseError::EmptyInput); }
        if edges.iter().any(|edge: &Edge| !nodes.iter().any(|node: &Node| node.id == edge.from) || !nodes.iter().any(|node: &Node| node.id == edge.to)) { return Err(ParseError::UnexpectedToken("Swimlane edges must reference declared lane nodes.".to_string())); }
        Ok(DiagramAst::Swimlanes(SwimlaneAst { direction, lanes, nodes, edges }))
    }

    fn parse_ishikawa(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("%%"));
        if !matches!(lines.next().map(str::trim), Some("ishikawa") | Some("ishikawa-beta")) {
            return Err(ParseError::UnexpectedToken("Ishikawa diagrams must start with ishikawa or ishikawa-beta.".to_string()));
        }
        let effect_line = lines.next().ok_or(ParseError::EmptyInput)?;
        if effect_line.contains('\t') {
            return Err(ParseError::UnexpectedToken("Ishikawa indentation must use spaces.".to_string()));
        }
        let effect_indent = effect_line.len() - effect_line.trim_start().len();
        let effect = effect_line.trim();
        if effect.is_empty() {
            return Err(ParseError::EmptyInput);
        }

        let mut causes = Vec::new();
        let mut parents: Vec<String> = Vec::new();
        let mut indent_unit = None;
        for line in lines {
            if line.contains('\t') {
                return Err(ParseError::UnexpectedToken("Ishikawa indentation must use spaces.".to_string()));
            }
            let indent = line.len() - line.trim_start().len();
            let label = line.trim();
            if indent < effect_indent || label.is_empty() {
                return Err(ParseError::UnexpectedToken(format!("Ishikawa causes must share or extend the effect indentation: {}", label)));
            }
            let relative_indent = indent - effect_indent;
            let depth = if relative_indent == 0 {
                0
            } else {
                let unit = *indent_unit.get_or_insert(relative_indent);
                if relative_indent % unit != 0 {
                    return Err(ParseError::UnexpectedToken(format!("Ishikawa causes must use consistent indentation: {}", label)));
                }
                relative_indent / unit
            };
            if depth > parents.len() {
                return Err(ParseError::UnexpectedToken(format!("Ishikawa causes cannot skip hierarchy levels: {}", label)));
            }
            if causes.iter().any(|cause: &IshikawaCause| cause.label == label) {
                return Err(ParseError::UnexpectedToken(format!("Ishikawa cause labels must be unique: {}", label)));
            }
            let parent = if depth == 0 { None } else { Some(parents[depth - 1].clone()) };
            parents.truncate(depth);
            parents.push(label.to_string());
            causes.push(IshikawaCause { label: Label::sanitize(label), parent, depth });
        }
        if causes.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        Ok(DiagramAst::Ishikawa(IshikawaAst { effect: Label::sanitize(effect), causes }))
    }

    fn parse_event_modeling(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("%%"));
        let header = lines.next().ok_or(ParseError::EmptyInput)?;
        if !header.eq_ignore_ascii_case("eventmodeling") {
            return Err(ParseError::UnexpectedToken("Event Modeling diagrams must start with eventmodeling.".to_string()));
        }

        let mut frames = Vec::new();
        for line in lines {
            // Data blocks are intentionally outside this first native subset. Their frame
            // references have already been consumed, so they do not affect the timeline layout.
            if line.starts_with("data ") {
                break;
            }
            let statement = line.split_once('{').map(|(prefix, _)| prefix).unwrap_or(line);
            let statement = statement.split_once("[[").map(|(prefix, _)| prefix).unwrap_or(statement).trim();
            let mut parts = statement.split_whitespace();
            let keyword = parts.next().unwrap_or_default().to_ascii_lowercase();
            let reset = match keyword.as_str() {
                "tf" | "timeframe" => false,
                "rf" | "resetframe" => true,
                _ => return Err(ParseError::UnexpectedToken(format!("Event Modeling statements must start with tf, timeframe, rf, or resetframe: {}", line))),
            };
            let id = parts.next().ok_or_else(|| ParseError::UnexpectedToken(format!("Event Modeling time frames require an id, entity type, and entity: {}", line)))?;
            let entity_type = match parts.next().unwrap_or_default().to_ascii_lowercase().as_str() {
                "ui" => "ui",
                "pcr" | "processor" => "pcr",
                "cmd" | "command" => "cmd",
                "rmo" | "readmodel" => "rmo",
                "evt" | "event" => "evt",
                _ => return Err(ParseError::UnexpectedToken(format!("Unsupported Event Modeling entity type: {}", line))),
            };
            let entity = parts.collect::<Vec<_>>().join(" ");
            if entity.is_empty() || frames.iter().any(|frame: &EventFrame| frame.id == id) {
                return Err(ParseError::UnexpectedToken(format!("Event Modeling time frames require unique ids and non-empty entities: {}", line)));
            }
            frames.push(EventFrame { id: id.to_string(), entity_type: entity_type.to_string(), entity: Label::sanitize(&entity), reset });
        }

        if frames.is_empty() {
            return Err(ParseError::EmptyInput);
        }
        Ok(DiagramAst::EventModeling(EventModelingAst { frames }))
    }

    fn parse_wardley(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("%%"));
        let visibility_first = match lines.next() {
            Some("wardley-beta") => true,
            Some("wardley") => false,
            _ => return Err(ParseError::UnexpectedToken("Wardley maps must start with wardley or wardley-beta.".to_string())),
        };
        let coordinate_order = if visibility_first { "[visibility, evolution]" } else { "[evolution, visibility]" };

        let mut title = Label::default();
        let mut components = Vec::new();
        let mut dependencies = Vec::new();
        let mut evolutions: Vec<WardleyEvolution> = Vec::new();
        let mut notes = Vec::new();
        for line in lines {
            let line = if visibility_first { wardley_without_comment(line) } else { line };
            if line.is_empty() {
                continue;
            }
            if let Some(value) = line.strip_prefix("title ") {
                title = Label::sanitize(value.trim().trim_matches('"'));
                continue;
            }
            if visibility_first {
                if let Some(value) = line.strip_prefix("note").filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace)) {
                    notes.push(wardley_take_note(value.trim_start())?);
                    continue;
                }
            }
            // `evolve Component 0.85 [Evolved Label]`: target x required,
            // optional quoted label. The component must be declared before
            // or after the directive (validated after the loop).
            if let Some(rest) = line.strip_prefix("evolve ") {
                let rest = rest.trim();
                let (name, remainder) = rest.split_once(char::is_whitespace)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Wardley evolve requires a component and a target evolution: {}", line)))?;
                let name = name.trim();
                let (coordinate_text, label) = match remainder.split_once('[') {
                    Some((coordinates, label)) => (
                        coordinates.trim(),
                        Some(Label::sanitize(label.trim().strip_suffix(']').and_then(|text| text.strip_prefix('"')).and_then(|text| text.strip_suffix('"')).or_else(|| label.trim().strip_suffix(']')).unwrap_or(label.trim()))),
                    ),
                    None => (remainder.trim(), None),
                };
                let x = coordinate_text.trim().parse::<f64>().ok()
                    .filter(|value| value.is_finite() && (0.0..=1.0).contains(value))
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Wardley evolution must be between 0 and 1: {}", line)))?;
                if name.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Wardley evolve requires a component: {}", line)));
                }
                evolutions.push(WardleyEvolution { component: name.to_string(), x, label });
                continue;
            }
            let (kind, value) = if let Some(value) = line.strip_prefix("anchor ") {
                (true, value)
            } else if let Some(value) = line.strip_prefix("component ") {
                (false, value)
            } else {
                let link = if visibility_first {
                    wardley_beta_link(line)?
                } else {
                    line.split_once("->").map(|(from, to)| WardleyDependency {
                        from: wardley_name(from), to: wardley_name(to), kind: None, label: None,
                    })
                };
                let Some(link) = link else {
                    return Err(ParseError::UnexpectedToken(format!("Unsupported Wardley statement: {}", line)));
                };
                dependencies.push(link);
                continue;
            };

            let invalid_pair = || ParseError::UnexpectedToken(format!("Wardley components require {coordinate_order} coordinates: {line}"));
            let (value, label_offset) = if visibility_first { wardley_component_offset(value)? } else { (value, None) };
            let (name, coordinates) = value.rsplit_once('[')
                .and_then(|(name, coordinates)| coordinates.strip_suffix(']').map(|coordinates| (name.trim(), coordinates)))
                .ok_or_else(invalid_pair)?;
            let (first, second) = coordinates.split_once(',').filter(|(_, second)| !second.contains(','))
                .ok_or_else(invalid_pair)?;
            // Mermaid/OWM lists visibility (Y) first; native Wardley historically lists X first.
            let (evolution, visibility) = if visibility_first { (second, first) } else { (first, second) };
            let axis = |field: &str, value: &str| value.trim().parse::<f64>().ok()
                .filter(|value| (0.0..=1.0).contains(value))
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Wardley {field} must be between 0 and 1: {line}")));
            let x = axis("evolution", evolution)?;
            let y = axis("visibility", visibility)?;
            let id = wardley_name(name);
            if id.is_empty() || components.iter().any(|component: &WardleyComponent| component.id == id) {
                return Err(ParseError::UnexpectedToken(format!("Wardley component names must be unique and non-empty: {}", line)));
            }
            components.push(WardleyComponent { id: id.clone(), label: Label::sanitize(&id), x, y, anchor: kind, label_offset });
        }

        if components.is_empty() || dependencies.iter().any(|dependency: &WardleyDependency| !components.iter().any(|component| component.id == dependency.from) || !components.iter().any(|component| component.id == dependency.to)) {
            return Err(ParseError::EmptyInput);
        }
        for evolution in &evolutions {
            if !components.iter().any(|component| component.id == evolution.component) {
                return Err(ParseError::UnexpectedToken(format!(
                    "Wardley evolution must reference a declared component: {}",
                    evolution.component
                )));
            }
        }
        Ok(DiagramAst::Wardley(WardleyAst { title, components, dependencies, evolutions, notes }))
    }

    fn parse_cynefin(&self) -> Result<DiagramAst, ParseError> {
        const DOMAIN_IDS: [&str; 5] = ["complex", "complicated", "clear", "chaotic", "confusion"];
        let mut lines = self.input.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("%%"));
        if !matches!(lines.next(), Some("cynefin") | Some("cynefin-beta")) {
            return Err(ParseError::UnexpectedToken("Cynefin diagrams must start with cynefin or cynefin-beta.".to_string()));
        }

        let mut title = Label::default();
        let mut domains = DOMAIN_IDS
            .iter()
            .map(|id| CynefinDomain { id: (*id).to_string(), items: vec![] })
            .collect::<Vec<_>>();
        let mut transitions = Vec::new();
        let mut active_domain = None;

        for line in lines {
            if let Some(value) = line.strip_prefix("title ") {
                if !title.is_empty() {
                    return Err(ParseError::UnexpectedToken("Cynefin diagrams can only declare one title.".to_string()));
                }
                title = Label::sanitize(value.trim().trim_matches('"'));
                if title.is_empty() {
                    return Err(ParseError::UnexpectedToken("Cynefin titles cannot be empty.".to_string()));
                }
                continue;
            }
            if let Some((from, rest)) = line.split_once("-->") {
                let (to, label) = rest.split_once(':').map(|(to, label)| (to.trim(), label.trim().trim_matches('"'))).unwrap_or((rest.trim(), ""));
                let from = from.trim();
                if !DOMAIN_IDS.contains(&from) || !DOMAIN_IDS.contains(&to) || from == to {
                    return Err(ParseError::UnexpectedToken(format!("Cynefin transitions must connect distinct fixed domains: {}", line)));
                }
                transitions.push(CynefinTransition { from: from.to_string(), to: to.to_string(), label: Label::sanitize(label) });
                active_domain = None;
                continue;
            }
            if let Some(index) = DOMAIN_IDS.iter().position(|id| *id == line) {
                active_domain = Some(index);
                continue;
            }
            let item = line.strip_prefix('"').and_then(|value| value.strip_suffix('"'))
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Cynefin items must be quoted and appear within a fixed domain: {}", line)))?;
            if item.is_empty() {
                return Err(ParseError::UnexpectedToken("Cynefin items cannot be empty.".to_string()));
            }
            let index = active_domain.ok_or_else(|| ParseError::UnexpectedToken(format!("Cynefin items must appear within a fixed domain: {}", line)))?;
            domains[index].items.push(Label::sanitize(item));
        }

        Ok(DiagramAst::Cynefin(CynefinAst { title, domains, transitions }))
    }

    fn parse_kanban(&self) -> Result<DiagramAst, ParseError> {
        let mut lines = self.input.lines().filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with("%%"));
        if lines.next().map(str::trim) != Some("kanban") {
            return Err(ParseError::UnexpectedToken("Kanban diagrams must start with kanban.".to_string()));
        }
        let mut columns: Vec<KanbanColumn> = Vec::new();
        let mut column_indent = None;
        let mut task_indent = None;
        let mut ids = std::collections::HashSet::new();
        for line in lines {
            if line.contains('\t') {
                return Err(ParseError::UnexpectedToken("Kanban indentation must use spaces.".to_string()));
            }
            let indent = line.len() - line.trim_start().len();
            let statement = line.trim();
            if statement.starts_with("---") {
                return Err(ParseError::UnexpectedToken(format!("Kanban configuration blocks are not supported: {}", statement)));
            }
            let base_indent = *column_indent.get_or_insert(indent);
            if indent < base_indent {
                return Err(ParseError::UnexpectedToken(format!("Kanban columns must share one indentation level: {}", statement)));
            }
            if indent == base_indent {
                let (id, label) = parse_kanban_item(statement, "column", ids.len() + 1)?;
                if !ids.insert(id.clone()) {
                    return Err(ParseError::UnexpectedToken(format!("Duplicate Kanban id: {}", id)));
                }
                columns.push(KanbanColumn { id, label, tasks: vec![] });
            } else {
                let expected_task_indent = *task_indent.get_or_insert(indent);
                if indent != expected_task_indent {
                    return Err(ParseError::UnexpectedToken(format!("Kanban tasks must share one indentation level: {}", statement)));
                }
                let column = columns.last_mut().ok_or_else(|| ParseError::UnexpectedToken(format!("Kanban tasks require a preceding column: {}", statement)))?;
                let (base_statement, ticket, subtitle) = split_kanban_metadata(statement)?;
                let (id, label) = parse_kanban_item(base_statement, "task", ids.len() + 1)?;
                if !ids.insert(id.clone()) {
                    return Err(ParseError::UnexpectedToken(format!("Duplicate Kanban id: {}", id)));
                }
                column.tasks.push(KanbanTask { id, label, ticket, subtitle });
            }
        }
        if columns.is_empty() { return Err(ParseError::EmptyInput); }
        Ok(DiagramAst::Kanban(KanbanAst { columns }))
    }

    fn add_class_if_new(classes: &mut Vec<ClassDefinition>, id: &str) {
        if !classes.iter().any(|class| class.id == id) {
            classes.push(ClassDefinition { id: id.to_string(), label: Label::sanitize(id), members: Vec::new(), annotation: None, namespace: None });
        }
    }

    fn upsert_class(classes: &mut Vec<ClassDefinition>, id: &str) {
        if !classes.iter().any(|class| class.id == id) {
            classes.push(ClassDefinition { id: id.to_string(), label: Label::sanitize(id), members: Vec::new(), annotation: None, namespace: None });
        }
    }

    fn upsert_class_in_namespace(classes: &mut Vec<ClassDefinition>, id: &str, namespace: &str) {
        if let Some(existing) = classes.iter_mut().find(|class| class.id == id) {
            if existing.namespace.is_none() {
                existing.namespace = Some(namespace.to_string());
            }
            return;
        }
        classes.push(ClassDefinition {
            id: id.to_string(),
            label: Label::sanitize(id),
            members: Vec::new(),
            annotation: None,
            namespace: Some(namespace.to_string()),
        });
    }

    fn parse_flowchart(&mut self) -> Result<DiagramAst, ParseError> {
        if let Some(token) = self.tokens[self.pos..]
            .iter()
            .find(|token| token.ty == TokenType::UnterminatedLabel)
        {
            return Err(ParseError::UnexpectedToken(format!(
                "Unterminated flowchart label; expected '{}' before end of input at line {}",
                token.value, token.line
            )));
        }

        let dir_value = self.expect(TokenType::Direction)?;
        let direction = match dir_value.as_str() {
            "TD" | "TB" => FlowDirection::TD,
            "BT" => FlowDirection::BT,
            "LR" => FlowDirection::LR,
            "RL" => FlowDirection::RL,
            _ => FlowDirection::TD,
        };

        let mut nodes: Vec<Node> = Vec::new();
        let mut edges: Vec<Edge> = Vec::new();
        let mut subgraphs: Vec<Subgraph> = Vec::new();
        let mut node_indices = FlowchartNodeIndices::new();
        let mut class_definitions = std::collections::HashMap::<String, NodeStyle>::new();
        let mut class_assignments = Vec::<(Vec<String>, String, bool)>::new();
        let mut link_styles = Vec::<LinkStyle>::new();
        let mut previous_was_class_definition = false;

        while self.current().ty != TokenType::Eof {
            let has_statement_boundary = self.skip_newlines_and_semicolons();
            if self.current().ty == TokenType::Eof {
                break;
            }
            if previous_was_class_definition && self.starts_flowchart_class_property() {
                return Err(ParseError::UnexpectedToken(format!(
                    "Flowchart class definitions require comma-separated properties: {}",
                    self.current().value
                )));
            }
            let current_is_class_definition = self.current().ty == TokenType::Keyword
                && self.current().value == "classDef";
            let current_is_class_assignment = self.current().ty == TokenType::Keyword
                && self.current().value == "class";
            if !has_statement_boundary && (current_is_class_definition || current_is_class_assignment) {
                return Err(ParseError::UnexpectedToken(
                    "Flowchart class statements require a newline or semicolon boundary".to_string(),
                ));
            }

            match self.current().ty {
                TokenType::Keyword => {
                    match self.current().value.as_str() {
                        "subgraph" => {
                            let sg =
                                self.parse_subgraph(&mut nodes, &mut edges, &mut node_indices, &mut class_definitions, &mut class_assignments)?;
                            subgraphs.push(sg);
                        }
                        "classDef" => {
                            self.parse_flowchart_class_definition(&mut class_definitions)?;
                        }
                        "class" => {
                            self.parse_flowchart_class_assignment(&mut class_assignments)?;
                        }
                        "style" => {
                            self.parse_flowchart_style_statement(&mut nodes, &node_indices)?;
                        }
                        "linkStyle" => {
                            self.parse_flowchart_link_style(&mut link_styles)?;
                        }
                        "click" => {
                            self.skip_statement();
                        }
                        "end" => {
                            // end outside subgraph — skip
                            self.advance();
                        }
                        _ => {
                            return Err(ParseError::UnexpectedToken(format!(
                                "Unexpected keyword '{}' in flowchart body",
                                self.current().value
                            )));
                        }
                    }
                }
                TokenType::NodeId => {
                    self.parse_flowchart_statement(&mut nodes, &mut edges, &mut node_indices, &mut class_assignments)?;
                }
                _ => {
                    // Skip unknown tokens
                    self.advance();
                }
            }
            previous_was_class_definition = current_is_class_definition;
        }

        // Resolve container IDs from parsed declarations so a compact heading,
        // a nested declaration, or a forward reference cannot become a node.
        let mut subgraph_ids = std::collections::HashSet::new();
        let mut pending: Vec<_> = subgraphs.iter().collect();
        while let Some(group) = pending.pop() {
            subgraph_ids.extend(group.id.as_deref());
            pending.extend(&group.subgraphs);
        }
        nodes.retain(|node| !subgraph_ids.contains(node.id.as_str()));

        let mut flowchart = FlowchartAst {
            direction,
            nodes,
            edges,
            subgraphs,
            link_styles,
        };
        apply_flowchart_class_styles(&mut flowchart.nodes, &class_definitions, &class_assignments)?;
        Ok(DiagramAst::Flowchart(flowchart))
    }

    fn parse_flowchart_class_definition(
        &mut self,
        definitions: &mut std::collections::HashMap<String, NodeStyle>,
    ) -> Result<(), ParseError> {
        self.advance();
        let name = self.expect_flowchart_class_identifier()?;
        let style = self.parse_flowchart_style_properties("classDef")?;

        if definitions.insert(name.clone(), style).is_some() {
            return Err(ParseError::UnexpectedToken(format!(
                "Duplicate flowchart class definition: {}", name
            )));
        }
        Ok(())
    }

    /// Parse `property: value` pairs until the statement boundary, validating
    /// colors (hexadecimal or CSS names) and length properties.
    ///
    /// Cosmetic properties (`font-size`, `text-align`, ...) are validated for
    /// value shape and then dropped: nothing applies them yet, and dropping
    /// keeps AI-written style statements rendering instead of failing the
    /// whole source. A `None` slot marks an accepted-and-ignored property.
    fn parse_flowchart_style_properties(&mut self, context: &str) -> Result<NodeStyle, ParseError> {
        let mut style = NodeStyle::default();
        loop {
            let property = self.expect(TokenType::NodeId)?;
            self.expect(TokenType::Colon)?;
            let mut parts: Vec<String> = Vec::new();
            if self.current().ty == TokenType::Hash {
                self.advance();
                parts.push(format!("#{}", self.expect(TokenType::NodeId)?));
            } else {
                while self.current().ty == TokenType::NodeId {
                    parts.push(self.current().value.clone());
                    self.advance();
                    // `5,5` dash arrays lex the comma as a separator; keep it.
                    if self.current().ty == TokenType::Comma
                        && self.tokens.get(self.pos + 1).is_some_and(|t| t.ty == TokenType::NodeId)
                        && property == "stroke-dasharray"
                    {
                        self.advance();
                        parts.push(",".to_string());
                    }
                }
            }
            let value = parts.join(" ");
            if value.is_empty() {
                return Err(ParseError::UnexpectedToken(format!(
                    "Flowchart {} property {} requires a value", context, property
                )));
            }
            let slot = match property.as_str() {
                "fill" | "stroke" | "color" => {
                    if !is_safe_color(&value) {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Flowchart {} colors must be three- or six-digit hexadecimal or CSS named values: {}",
                            context, value
                        )));
                    }
                    Some(match property.as_str() {
                        "fill" => &mut style.fill,
                        "stroke" => &mut style.stroke,
                        _ => &mut style.color,
                    })
                }
                "stroke-width" => {
                    if !is_safe_length(&value) {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Flowchart {} stroke-width must be a positive number with an optional px unit: {}",
                            context, value
                        )));
                    }
                    Some(&mut style.stroke_width)
                }
                "stroke-dasharray" => {
                    if !is_safe_dasharray(&value) {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Flowchart {} stroke-dasharray must be space- or comma-separated positive numbers: {}",
                            context, value
                        )));
                    }
                    Some(&mut style.stroke_dasharray)
                }
                "font-size" | "letter-spacing" | "opacity" | "rx" | "ry" => {
                    if !is_safe_scalar_property(&value) {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Flowchart {} property {} must be a number with an optional unit: {}",
                            context, property, value
                        )));
                    }
                    None
                }
                "font-weight" => {
                    if !is_safe_font_weight(&value) {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Flowchart {} font-weight must be a number, normal, or bold: {}",
                            context, value
                        )));
                    }
                    None
                }
                "text-align" => {
                    if !matches!(value.as_str(), "left" | "center" | "right" | "justify") {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Flowchart {} text-align must be left, center, right, or justify: {}",
                            context, value
                        )));
                    }
                    None
                }
                "font-family" => {
                    if !is_safe_font_family(&value) {
                        return Err(ParseError::UnexpectedToken(format!(
                            "Flowchart {} font-family supports plain font names only: {}",
                            context, value
                        )));
                    }
                    None
                }
                unsupported => {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Unsupported flowchart {} property: {}", context, unsupported
                    )));
                }
            };
            if let Some(slot) = slot {
                if slot.replace(value).is_some() {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Duplicate flowchart {} property: {}", context, property
                    )));
                }
            }

            if self.current().ty == TokenType::Comma {
                self.advance();
                continue;
            }
            if matches!(self.current().ty, TokenType::Newline | TokenType::Semicolon | TokenType::Eof) {
                break;
            }
            return Err(ParseError::UnexpectedToken(format!(
                "Invalid flowchart {} statement: {}", context, self.current().value
            )));
        }
        Ok(style)
    }

    fn parse_flowchart_class_assignment(
        &mut self,
        assignments: &mut Vec<(Vec<String>, String, bool)>,
    ) -> Result<(), ParseError> {
        self.advance();
        let mut nodes = vec![self.expect_flowchart_class_identifier()?];
        while self.current().ty == TokenType::Comma {
            self.advance();
            nodes.push(self.expect_flowchart_class_identifier()?);
        }
        let class_name = self.expect_flowchart_class_identifier()?;
        if !matches!(self.current().ty, TokenType::Newline | TokenType::Semicolon | TokenType::Eof) {
            return Err(ParseError::UnexpectedToken(format!(
                "Invalid flowchart class assignment: {}", self.current().value
            )));
        }
        assignments.push((nodes, class_name, true));
        Ok(())
    }

    fn parse_flowchart_style_statement(
        &mut self,
        nodes: &mut [Node],
        node_indices: &FlowchartNodeIndices,
    ) -> Result<(), ParseError> {
        self.advance(); // consume "style"
        let node_id = self.expect(TokenType::NodeId)?;
        let style = self.parse_flowchart_style_properties("style")?;

        let Some(&index) = node_indices.get(&node_id) else {
            return Err(ParseError::UnexpectedToken(format!("Unknown flowchart style node: {}", node_id)));
        };
        let node = &mut nodes[index];
        let node_style = node.style.get_or_insert(NodeStyle::default());
        if style.fill.is_some() { node_style.fill = style.fill; }
        if style.stroke.is_some() { node_style.stroke = style.stroke; }
        if style.color.is_some() { node_style.color = style.color; }
        if style.stroke_width.is_some() { node_style.stroke_width = style.stroke_width; }
        if style.stroke_dasharray.is_some() { node_style.stroke_dasharray = style.stroke_dasharray; }
        Ok(())
    }

    /// Parse a `linkStyle` statement: `linkStyle 0,2 stroke:#ff3` or
    /// `linkStyle default stroke-width:2px`.
    fn parse_flowchart_link_style(
        &mut self,
        link_styles: &mut Vec<LinkStyle>,
    ) -> Result<(), ParseError> {
        self.advance(); // consume "linkStyle"
        let mut indices = Vec::new();
        let mut targets_default = false;
        loop {
            if self.current().ty == TokenType::NodeId {
                if self.current().value.eq_ignore_ascii_case("default") {
                    targets_default = true;
                    self.advance();
                    break;
                }
                if let Ok(index) = self.current().value.parse::<usize>() {
                    indices.push(index);
                    self.advance();
                    if self.current().ty == TokenType::Comma {
                        self.advance();
                        continue;
                    }
                    continue;
                }
            }
            break;
        }
        if indices.is_empty() && !targets_default {
            return Err(ParseError::UnexpectedToken(
                "linkStyle requires edge indexes or the default keyword".to_string(),
            ));
        }
        let style = self.parse_flowchart_style_properties("linkStyle")?;
        link_styles.push(LinkStyle { indices, targets_default, style });
        Ok(())
    }

    fn starts_flowchart_class_property(&self) -> bool {
        matches!(self.current().value.as_str(), "fill" | "stroke" | "color")
            && self
                .tokens
                .get(self.pos + 1)
                .is_some_and(|token| token.ty == TokenType::Colon)
    }

    fn skip_statement(&mut self) {
        // Consume tokens until newline, semicolon, or EOF
        while self.current().ty != TokenType::Newline
            && self.current().ty != TokenType::Semicolon
            && self.current().ty != TokenType::Eof
        {
            self.advance();
        }
    }

    fn parse_subgraph_direction(&mut self) -> Result<SubgraphDirection, ParseError> {
        let value = self.expect(TokenType::Direction)?;
        match value.as_str() {
            "TD" => Ok(SubgraphDirection::TD),
            "TB" => Ok(SubgraphDirection::TB),
            "BT" => Ok(SubgraphDirection::BT),
            "LR" => Ok(SubgraphDirection::LR),
            "RL" => Ok(SubgraphDirection::RL),
            _ => Err(ParseError::UnexpectedToken(format!("Invalid subgraph direction: {}", value))),
        }
    }

    fn parse_subgraph(
        &mut self,
        nodes: &mut Vec<Node>,
        edges: &mut Vec<Edge>,
        node_indices: &mut FlowchartNodeIndices,
        class_definitions: &mut std::collections::HashMap<String, NodeStyle>,
        class_assignments: &mut Vec<(Vec<String>, String, bool)>,
    ) -> Result<Subgraph, ParseError> {
        self.expect(TokenType::Keyword)?; // consume "subgraph"

        // Subgraph title: could be a NodeId, or a NodeId followed by bracketed label
        let mut declared_id: Option<String> = None;
        let title = if self.current().ty == TokenType::NodeId {
            let id = self.current().value.clone();
            declared_id = Some(id.clone());
            self.advance();
            // Check for bracketed title: subgraph myId [My Title]
            if self.current().ty == TokenType::BracketOpen {
                self.advance();
                let label = if self.current().ty == TokenType::Label {
                    let v = self.current().value.clone();
                    self.advance();
                    v
                } else {
                    String::new()
                };
                if self.current().ty == TokenType::BracketClose {
                    self.advance();
                }
                // If bracketed label exists, use it as title; otherwise use id
                if label.is_empty() {
                    id
                } else {
                    label
                }
            } else {
                id
            }
        } else if self.current().ty == TokenType::BracketOpen {
            self.advance();
            let t = if self.current().ty == TokenType::Label {
                let v = self.current().value.clone();
                self.advance();
                v
            } else {
                String::new()
            };
            if self.current().ty == TokenType::BracketClose {
                self.advance();
            }
            t
        } else {
            String::new()
        };

        // The compact native form is kept as an explicit local direction.
        let mut direction = if self.current().ty == TokenType::Direction {
            Some(self.parse_subgraph_direction()?)
        } else {
            None
        };

        let mut sg_nodes: Vec<String> = Vec::new();
        let mut sg_subgraphs: Vec<Subgraph> = Vec::new();
        let mut write_scope = SubgraphWriteScope { start: edges.len(), direct: Vec::new() };
        let mut previous_was_class_definition = false;

        while self.current().ty != TokenType::Eof {
            let has_statement_boundary = self.skip_newlines_and_semicolons();
            if self.current().ty == TokenType::Eof {
                break;
            }
            if previous_was_class_definition && self.starts_flowchart_class_property() {
                return Err(ParseError::UnexpectedToken(format!(
                    "Flowchart class definitions require comma-separated properties: {}",
                    self.current().value
                )));
            }
            let current_is_class_definition = self.current().ty == TokenType::Keyword
                && self.current().value == "classDef";
            let current_is_class_assignment = self.current().ty == TokenType::Keyword
                && self.current().value == "class";
            if !has_statement_boundary && (current_is_class_definition || current_is_class_assignment) {
                return Err(ParseError::UnexpectedToken(
                    "Flowchart class statements require a newline or semicolon boundary".to_string(),
                ));
            }
            if self.current().ty == TokenType::Keyword && self.current().value == "end" {
                self.advance();
                break;
            }

            match self.current().ty {
                TokenType::Keyword => {
                    if self.current().value == "subgraph" {
                        let nested = self.parse_subgraph(nodes, edges, node_indices, class_definitions, class_assignments)?;
                        sg_subgraphs.push(nested);
                    } else if self.current().value == "classDef" {
                        self.parse_flowchart_class_definition(class_definitions)?;
                    } else if self.current().value == "class" {
                        self.parse_flowchart_class_assignment(class_assignments)?;
                    } else if self.current().value == "style" {
                        self.parse_flowchart_style_statement(nodes, node_indices)?;
                    } else if self.current().value == "linkStyle" {
                        // linkStyle inside subgraphs applies globally anyway.
                        self.skip_statement();
                    } else if self.current().value == "direction" {
                        self.advance();
                        direction = Some(self.parse_subgraph_direction()?);
                    } else {
                        self.skip_statement();
                    }
                }
                TokenType::NodeId => {
                    let first_edge = edges.len();
                    let referenced =
                        self.parse_flowchart_statement(nodes, edges, node_indices, class_assignments)?;
                    write_scope.direct.extend(first_edge..edges.len());
                    // Track every node id referenced by statements in this
                    // subgraph so container membership is complete.
                    for id in referenced {
                        if !sg_nodes.contains(&id) {
                            sg_nodes.push(id);
                        }
                    }
                }
                _ => {
                    self.advance();
                }
            }
            previous_was_class_definition = current_is_class_definition;
        }

        Ok(Subgraph {
            title: Label::sanitize(&title),
            id: declared_id,
            direction,
            nodes: sg_nodes,
            subgraphs: sg_subgraphs,
            write_scope: Some(write_scope),
            icon: None,
        })
    }

    fn skip_newlines_and_semicolons(&mut self) -> bool {
        let mut skipped = false;
        while self.current().ty == TokenType::Newline || self.current().ty == TokenType::Semicolon {
            skipped = true;
            self.advance();
        }
        skipped
    }

    /// Preserve the first node position while applying only explicitly supplied fields.
    fn upsert_flowchart_node(
        nodes: &mut Vec<Node>,
        node_indices: &mut FlowchartNodeIndices,
        id: &str,
        label: Option<Label>,
        shape: Option<NodeShape>,
    ) {
        if let Some(&index) = node_indices.get(id) {
            let node = &mut nodes[index];
            if let Some(label) = label { node.label = Some(label); }
            if let Some(shape) = shape { node.shape = shape; }
            return;
        }
        node_indices.insert(id.to_owned(), nodes.len());
        nodes.push(Node {
            id: id.to_owned(),
            label,
            shape: shape.unwrap_or(NodeShape::Rect),
            classes: Vec::new(),
            styles: Vec::new(),
            style: None,
            icon: None,
        });
    }

    fn parse_node_shape_and_label(&mut self) -> (Option<NodeShape>, Option<String>) {
        // Asymmetric shape: >text] — in Mermaid, > opens and ] closes
        if self.current().ty == TokenType::AngleClose {
            self.advance(); // consume >
                            // Read label content until ]
            let label = if self.current().ty == TokenType::Label {
                let v = self.current().value.clone();
                self.advance();
                Some(v)
            } else {
                None
            };
            if self.current().ty == TokenType::BracketClose {
                self.advance();
            }
            return (Some(NodeShape::Asymmetric), label);
        }

        // Square brackets: [text], [[subroutine]], [(cylinder)], [/parallelogram/], [\trapezoid\]
        if self.current().ty == TokenType::BracketOpen {
            self.advance(); // consume [
            if self.current().ty == TokenType::Label {
                let label_val = self.current().value.clone();
                // Cylinder/database: [(text)] — lexer folds the ( into the label
                if let Some(inner) = label_val.strip_prefix('(') {
                    self.advance();
                    let mut inner_label = inner.trim().to_string();
                    if self.current().ty == TokenType::ParenClose {
                        self.advance();
                    }
                    if let Some(stripped) = inner_label.strip_suffix(')') {
                        inner_label = stripped.trim().to_string();
                    }
                    if self.current().ty == TokenType::BracketClose {
                        self.advance();
                    }
                    let label = (!inner_label.is_empty()).then_some(inner_label);
                    return (Some(NodeShape::Cylinder), label);
                }
                // Parallelogram: label starts with /
                if label_val.starts_with('/') {
                    self.advance(); // consume the Label token
                    let inner_label = label_val[1..].trim().to_string();
                    // Check for trailing /
                    let inner_label = if inner_label.ends_with('/') {
                        inner_label[..inner_label.len() - 1].trim().to_string()
                    } else {
                        inner_label
                    };
                    if self.current().ty == TokenType::BracketClose {
                        self.advance();
                    }
                    let label = if inner_label.is_empty() {
                        None
                    } else {
                        Some(inner_label)
                    };
                    return (Some(NodeShape::Parallelogram), label);
                }
                // Check for trapezoid: label starts with \
                if label_val.starts_with('\\') {
                    self.advance(); // consume the Label token
                    let inner_label = label_val[1..].trim().to_string();
                    // Check for trailing \
                    let inner_label = if inner_label.ends_with('\\') {
                        inner_label[..inner_label.len() - 1].trim().to_string()
                    } else {
                        inner_label
                    };
                    if self.current().ty == TokenType::BracketClose {
                        self.advance();
                    }
                    let label = if inner_label.is_empty() {
                        None
                    } else {
                        Some(inner_label)
                    };
                    return (Some(NodeShape::Trapezoid), label);
                }
                // Check for subroutine: label starts with [
                if label_val.starts_with('[') {
                    self.advance(); // consume the Label token
                    let inner_label = label_val[1..].trim().to_string();
                    if self.current().ty == TokenType::BracketClose {
                        self.advance(); // first ]
                    }
                    // Subroutine has two closing brackets: [[text]] — the lexer
                    // produces Label("[text") then BracketClose then BracketClose
                    if self.current().ty == TokenType::BracketClose {
                        self.advance(); // second ]
                    }
                    let label = if inner_label.is_empty() {
                        None
                    } else {
                        Some(inner_label)
                    };
                    return (Some(NodeShape::Subroutine), label);
                }
                // Regular rect: [text]
                self.advance(); // consume the Label token
                let label = if label_val.is_empty() {
                    None
                } else {
                    Some(label_val)
                };
                if self.current().ty == TokenType::BracketClose {
                    self.advance();
                }
                return (Some(NodeShape::Rect), label);
            }
            // Empty brackets: []
            if self.current().ty == TokenType::BracketClose {
                self.advance();
            }
            return (Some(NodeShape::Rect), None);
        }

        // Parentheses: (text) rounded, ((text)) circle, (((text))) double circle,
        // ([text]) stadium
        if self.current().ty == TokenType::ParenOpen {
            self.advance(); // consume first (

            // The lexer's InLabel state for ( may produce a Label that starts
            // with [ for stadium shapes like ([stadium]) or ( for nested parens.
            let label_val = if self.current().ty == TokenType::Label {
                let v = self.current().value.clone();
                Some(v)
            } else {
                None
            };

            // Stadium: ([text]) — label starts with [
            if let Some(v) = &label_val {
                if let Some(inner) = v.strip_prefix('[') {
                    self.advance();
                    let mut inner_label = inner.trim().to_string();
                    if self.current().ty == TokenType::BracketClose {
                        self.advance();
                    }
                    if let Some(stripped) = inner_label.strip_suffix(']') {
                        inner_label = stripped.trim().to_string();
                    }
                    if self.current().ty == TokenType::ParenClose {
                        self.advance();
                    }
                    let label = (!inner_label.is_empty()).then_some(inner_label);
                    return (Some(NodeShape::Stadium), label);
                }
            }

            let mut paren_depth: usize = 0;
            let label_val = if let Some(v) = label_val {
                self.advance();
                // Count leading ( chars in label value
                paren_depth = v.chars().take_while(|c| *c == '(').count();
                let trimmed = v[paren_depth..].trim().to_string();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed)
                }
            } else {
                None
            };

            // Count closing parens
            let close_count = self.count_and_consume_paren_closes();

            let shape = if paren_depth >= 2 && close_count >= 3 {
                NodeShape::DoubleCircle
            } else if paren_depth >= 1 && close_count >= 2 {
                NodeShape::Circle
            } else {
                NodeShape::Rounded
            };

            return (Some(shape), label_val);
        }

        // Curly braces: {text} for diamond or {{text}} for hexagon
        if self.current().ty == TokenType::BraceOpen {
            self.advance(); // consume first {

            // Similar to parens: lexer InLabel may produce Label starting with {
            let mut brace_depth: usize = 0;
            let label_val = if self.current().ty == TokenType::Label {
                let v = self.current().value.clone();
                self.advance();
                brace_depth = v.chars().take_while(|c| *c == '{').count();
                let trimmed = v[brace_depth..].trim().to_string();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed)
                }
            } else {
                None
            };

            let close_count = self.count_and_consume_brace_closes();

            let shape = if brace_depth >= 1 && close_count >= 2 {
                NodeShape::Hexagon
            } else {
                NodeShape::Diamond
            };

            return (Some(shape), label_val);
        }

        (None, None)
    }

    fn count_and_consume_paren_closes(&mut self) -> usize {
        let mut count = 0;
        while self.current().ty == TokenType::ParenClose {
            self.advance();
            count += 1;
        }
        count
    }

    fn count_and_consume_brace_closes(&mut self) -> usize {
        let mut count = 0;
        while self.current().ty == TokenType::BraceClose {
            self.advance();
            count += 1;
        }
        count
    }

    fn parse_edge_label(&mut self) -> Option<Label> {
        // Edge label: |text| between arrow parts
        if self.current().ty == TokenType::Pipe {
            self.advance(); // consume opening |
            let mut label_parts: Vec<String> = Vec::new();
            while self.current().ty != TokenType::Pipe
                && self.current().ty != TokenType::Eof
                && self.current().ty != TokenType::Newline
            {
                label_parts.push(self.current().value.clone());
                self.advance();
            }
            if self.current().ty == TokenType::Pipe {
                self.advance(); // consume closing |
            }
            let label = Label::sanitize(&label_parts.join(" "));
            if label.is_empty() {
                None
            } else {
                Some(label)
            }
        } else {
            None
        }
    }

    /// True when the token is a bare `o` / `x` used as an edge endpoint marker.
    fn peek_edge_marker(&self) -> Option<EdgeMarker> {
        if self.current().ty != TokenType::NodeId {
            return None;
        }
        match self.current().value.as_str() {
            "o" => Some(EdgeMarker::Circle),
            "x" => Some(EdgeMarker::Cross),
            _ => None,
        }
    }

    /// True when a bare `o`/`x` token precedes an arrow (start marker position).
    fn marker_starts_edge(&self) -> bool {
        let next = self.tokens.get(self.pos + 1);
        matches!(next.map(|t| &t.ty), Some(TokenType::Arrow) | Some(TokenType::AngleOpen))
    }

    fn marker_ends_edge(&self) -> bool {
        let next = self.tokens.get(self.pos + 1);
        matches!(next.map(|t| &t.ty), Some(TokenType::NodeId))
    }

    /// Parse a node id with its optional shape/label, registering the node.
    /// Also consumes `:::className` inline class assignments.
    fn parse_node_occurrence(
        &mut self,
        nodes: &mut Vec<Node>,
        node_indices: &mut FlowchartNodeIndices,
        class_assignments: &mut Vec<(Vec<String>, String, bool)>,
    ) -> Result<String, ParseError> {
        let node_id = self.expect(TokenType::NodeId)?;

        // Expanded shape syntax: `A@{ shape: stadium, label: "Start" }`
        if self.current().ty == TokenType::Unknown && self.current().value == "@" {
            let (shape, label) = self.parse_expanded_shape()?;
            Self::upsert_flowchart_node(nodes, node_indices, &node_id, label, Some(shape));
            self.parse_inline_class_assignment(&node_id, class_assignments)?;
            return Ok(node_id);
        }

        let (shape, label) = self.parse_node_shape_and_label();
        let label = label.map(|text| Label::sanitize(&text));
        Self::upsert_flowchart_node(nodes, node_indices, &node_id, label, shape);
        self.parse_inline_class_assignment(&node_id, class_assignments)?;
        Ok(node_id)
    }

    /// Consume a trailing `:::className` inline class assignment.
    fn parse_inline_class_assignment(
        &mut self,
        node_id: &str,
        class_assignments: &mut Vec<(Vec<String>, String, bool)>,
    ) -> Result<(), ParseError> {
        if self.current().ty == TokenType::Colon
            && self
                .tokens
                .get(self.pos + 1)
                .is_some_and(|token| token.ty == TokenType::Colon)
        {
            self.advance();
            self.advance();
            self.advance(); // consume the third colon of `:::`
            let class_name = self.expect_flowchart_class_identifier()?;
            class_assignments.push((vec![node_id.to_string()], class_name, false));
        }
        Ok(())
    }

    /// Parse `@{ key: value, ... }` shape declarations. Supports `shape`,
    /// `label`, and safe style properties; unknown keys are rejected.
    fn parse_expanded_shape(&mut self) -> Result<(NodeShape, Option<Label>), ParseError> {
        self.advance(); // consume '@'
        self.expect(TokenType::BraceOpen)?;
        let content = if self.current().ty == TokenType::Label {
            let value = self.current().value.clone();
            self.advance();
            value
        } else {
            String::new()
        };
        if self.current().ty == TokenType::BraceClose {
            self.advance();
        }

        let mut shape = NodeShape::Rect;
        let mut label: Option<Label> = None;
        let mut saw_shape = false;
        for part in content.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let Some((key, value)) = part.split_once(':') else {
                return Err(ParseError::UnexpectedToken(format!(
                    "Expanded shape declarations require key: value pairs: {}", part
                )));
            };
            let value = value.trim().trim_matches('"').trim();
            match key.trim() {
                "shape" => {
                    shape = expanded_shape_name(value)
                        .ok_or_else(|| ParseError::UnexpectedToken(format!(
                            "Unsupported expanded shape name: {}", value
                        )))?;
                    saw_shape = true;
                }
                "label" => {
                    if value.is_empty() {
                        return Err(ParseError::UnexpectedToken(
                            "Expanded shape labels cannot be empty".to_string(),
                        ));
                    }
                    label = Some(Label::sanitize(value));
                }
                other => {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Unsupported expanded shape property: {}", other
                    )));
                }
            }
        }
        if !saw_shape {
            return Err(ParseError::UnexpectedToken(
                "Expanded shape declarations require a shape property".to_string(),
            ));
        }
        Ok((shape, label))
    }

    /// Parse `A & B & C` returning every node in the list.
    fn parse_node_list(
        &mut self,
        nodes: &mut Vec<Node>,
        node_indices: &mut FlowchartNodeIndices,
        class_assignments: &mut Vec<(Vec<String>, String, bool)>,
    ) -> Result<Vec<String>, ParseError> {
        let mut list = vec![self.parse_node_occurrence(nodes, node_indices, class_assignments)?];
        while self.current().ty == TokenType::Ampersand {
            self.advance();
            list.push(self.parse_node_occurrence(nodes, node_indices, class_assignments)?);
        }
        Ok(list)
    }

    /// Classify an arrow token into line style, arrowhead presence, and min
    /// length (extra dash runs request more layout spacing, as in Mermaid).
    fn classify_arrow(arrow: &str) -> (EdgeStyle, bool, usize) {
        if arrow.starts_with('~') {
            return (EdgeStyle::Invisible, false, 1);
        }
        let ends_arrow = arrow.ends_with('>');
        let body = if ends_arrow { &arrow[..arrow.len() - 1] } else { arrow };
        let min_length = body.chars().filter(|c| *c == '-' || *c == '=').count().saturating_sub(1).max(1);
        if body.contains('.') {
            return (EdgeStyle::Dotted, ends_arrow, min_length);
        }
        if body.contains('=') {
            return (EdgeStyle::Thick, ends_arrow, min_length);
        }
        (
            if ends_arrow { EdgeStyle::Arrow } else { EdgeStyle::Line },
            ends_arrow,
            min_length,
        )
    }

    /// Decide whether `arrow1 label-text arrow2` is Mermaid's inline edge label
    /// form (e.g. `A -- text --> B`) rather than a chained edge via a real node.
    fn is_inline_edge_label(arrow1: &str, arrow2: &str) -> bool {
        if arrow1.ends_with('>') {
            return false;
        }
        match arrow1 {
            "--" => matches!(arrow2, "--" | "-->"),
            "==" => matches!(arrow2, "==" | "==>"),
            "-." => {
                let shaft = arrow2.strip_suffix('>').unwrap_or(arrow2);
                shaft.strip_suffix('-').is_some_and(|dots| !dots.is_empty() && dots.bytes().all(|c| c == b'.'))
            }
            _ => {
                // Extended line forms keep the label only when both sides match,
                // e.g. `A --- text --- B`.
                arrow1.len() > 2 && arrow1.chars().all(|c| c == '-') && arrow2 == arrow1
                    || arrow1.len() > 2 && arrow1.chars().all(|c| c == '=') && arrow2 == arrow1
            }
        }
    }

    fn parse_flowchart_statement(
        &mut self,
        nodes: &mut Vec<Node>,
        edges: &mut Vec<Edge>,
        node_indices: &mut FlowchartNodeIndices,
        class_assignments: &mut Vec<(Vec<String>, String, bool)>,
    ) -> Result<Vec<String>, ParseError> {
        let mut referenced = self.parse_node_list(nodes, node_indices, class_assignments)?;
        let mut sources = referenced.clone();

        loop {
            // Edge IDs: `A e1@--> B` — accepted and ignored; the id carries no
            // render semantics in static SVG output, and dropping it keeps
            // Mermaid 11 sources parsing instead of failing the whole edge.
            if self.current().ty == TokenType::NodeId
                && self.tokens.get(self.pos + 1).is_some_and(|token| {
                    token.ty == TokenType::Unknown && token.value == "@"
                })
                && self.tokens.get(self.pos + 2).is_some_and(|token| {
                    matches!(token.ty, TokenType::Arrow | TokenType::AngleOpen)
                })
            {
                self.advance();
                self.advance();
            }

            // Optional start marker between the source list and the arrow: `A o-- B`.
            let start_marker = if self.peek_edge_marker().is_some() && self.marker_starts_edge() {
                let marker = self.peek_edge_marker();
                self.advance();
                marker
            } else {
                None
            };

            // Optional bidirectional head: `<` before the arrow run.
            let bidirectional = self.current().ty == TokenType::AngleOpen;
            if bidirectional {
                self.advance();
            }
            if self.current().ty != TokenType::Arrow {
                if start_marker.is_some() {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Edge marker '{}' must precede an arrow",
                        self.current().value
                    )));
                }
                break;
            }

            let mut arrow = if self.current().ty == TokenType::Arrow {
                let value = self.current().value.clone();
                self.advance();
                value
            } else {
                return Err(ParseError::UnexpectedToken(format!(
                    "Expected edge arrow after '<', got '{}'",
                    self.current().value
                )));
            };

            // End marker: a bare `o` / `x` before the target list (`A --o B`)
            // or one attached to the arrow run by the lexer (`A --oB`).
            let end_marker = if self.peek_edge_marker().is_some() && self.marker_ends_edge() {
                let marker = self.peek_edge_marker();
                self.advance();
                marker
            } else {
                None
            };
            let attached_marker = match arrow_marker(&arrow) {
                Some((marker, stripped)) => {
                    if end_marker.is_none() {
                        arrow = stripped;
                        Some(marker)
                    } else {
                        None
                    }
                }
                None => None,
            };
            let end_marker = end_marker.or(attached_marker);

            let edge_label = self.parse_edge_label();

            // Inline label form: `A -- text --> B` — the words between the two
            // arrow runs are the label, not a node. The closing arrow run
            // decides the line style and arrowhead.
            let label_start = self.pos;
            let mut closing = label_start;
            while self.tokens.get(closing).is_some_and(|token| token.ty == TokenType::NodeId) {
                closing += 1;
                if arrow != "-." { break; }
            }
            if closing > label_start
                && self.tokens.get(closing).is_some_and(|token| {
                    token.ty == TokenType::Arrow && Self::is_inline_edge_label(&arrow, &token.value)
                })
            {
                let text = Label::sanitize(&self.tokens[label_start..closing].iter()
                    .map(|token| token.value.trim()).collect::<Vec<_>>().join(" "));
                let closing_arrow = self.tokens[closing].value.clone();
                self.pos = closing + 1;
                let edge_label = Some(match edge_label {
                    Some(pipe_label) => Label::join(&[pipe_label, text], " "),
                    None => text,
                });
                let (_, _, min_length) = Self::classify_arrow(&arrow);
                let (style, closing_ends_arrow) = {
                    let classified = Self::classify_arrow(&closing_arrow);
                    (classified.0, classified.1)
                };
                let arrow_end = arrow_end_marker(closing_ends_arrow, &style);
                let targets = self.parse_node_list(nodes, node_indices, class_assignments)?;
                referenced.extend(targets.iter().cloned());
                for from in &sources {
                    for to in &targets {
                        edges.push(
                            Edge::new(from.clone(), to.clone(), style.clone())
                                .with_label(edge_label.clone())
                                .with_min_length(min_length)
                                .with_markers(
                                    start_marker.or(if bidirectional { Some(EdgeMarker::Arrow) } else { None }),
                                    end_marker.or(arrow_end).or(if bidirectional { Some(EdgeMarker::Arrow) } else { None }),
                                ),
                        );
                    }
                }
                sources = targets;
                continue;
            }

            let (style, ends_arrow, min_length) = Self::classify_arrow(&arrow);
            let bidirectional_marker = if bidirectional { Some(EdgeMarker::Arrow) } else { None };
            let arrow_end = arrow_end_marker(ends_arrow, &style);
            let targets = self.parse_node_list(nodes, node_indices, class_assignments)?;
            referenced.extend(targets.iter().cloned());
            for from in &sources {
                for to in &targets {
                    edges.push(
                        Edge::new(from.clone(), to.clone(), style.clone())
                            .with_label(edge_label.clone())
                            .with_min_length(min_length)
                            .with_markers(
                                start_marker.or(bidirectional_marker),
                                end_marker.or(arrow_end).or(bidirectional_marker),
                            ),
                    );
                }
            }
            sources = targets;
        }

        Ok(referenced)
    }
}

struct StateNoteDraft {
    target: String,
    placement: StateNotePlacement,
    inline_text: Option<Label>,
}

/// Parse the prefix of a state note statement.
fn parse_state_note_prefix(statement: &str) -> Result<Option<StateNoteDraft>, ParseError> {
    let lowercase = statement.to_ascii_lowercase();
    let placement = if lowercase.starts_with("note right of ") {
        StateNotePlacement::Right
    } else if lowercase.starts_with("note left of ") {
        StateNotePlacement::Left
    } else {
        return Ok(None);
    };
    let rest = if lowercase.starts_with("note right of ") {
        &statement[14..]
    } else {
        &statement[13..]
    };
    let (target, inline_text) = match rest.split_once(':') {
        Some((target, text)) => (target.trim(), Some(Label::sanitize(text))),
        None => (rest.trim(), None),
    };
    if target.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "State notes require a target state: {}", statement
        )));
    }
    if let Some(text) = &inline_text {
        if text.is_empty() {
            return Err(ParseError::UnexpectedToken(format!(
                "State notes require text: {}", statement
            )));
        }
    }
    Ok(Some(StateNoteDraft { target: target.to_string(), placement, inline_text }))
}

/// Parse `state s2 <<choice>>` classifier declarations.
fn parse_state_classifier(rest: &str) -> Result<Option<(String, Option<StatePseudostate>)>, ParseError> {
    let Some((id, classifier)) = rest.split_once("<<") else {
        return Ok(None);
    };
    let Some(classifier) = classifier.strip_suffix(">>") else {
        return Ok(None);
    };
    let id = id.trim();
    if id.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "State classifier declarations require an id: {}", rest
        )));
    }
    let pseudostate = match classifier.trim().to_ascii_lowercase().as_str() {
        "choice" => Some(StatePseudostate::Choice),
        "fork" => Some(StatePseudostate::Fork),
        "join" => Some(StatePseudostate::Join),
        "start" => Some(StatePseudostate::Start),
        "end" => Some(StatePseudostate::End),
        other => {
            return Err(ParseError::UnexpectedToken(format!(
                "Unsupported state classifier: <<{}>>", other
            )));
        }
    };
    Ok(Some((id.to_string(), pseudostate)))
}

/// Split a state transition `A --> B : label`, returning the raw endpoint text.
fn parse_state_transition(statement: &str) -> Result<(String, String, Label), ParseError> {
    let (from, rest) = statement
        .split_once("-->")
        .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid state statement: {}", statement)))?;
    let (to, label) = rest.split_once(':').map_or((rest, ""), |(to, label)| (to, label));
    let from = from.trim();
    let to = to.trim();
    if from.is_empty() || to.is_empty() {
        return Err(ParseError::UnexpectedToken(format!("Invalid state statement: {}", statement)));
    }
    Ok((from.to_string(), to.to_string(), Label::sanitize(label.trim())))
}

/// Map a raw state endpoint to its node id; `[*]` becomes a dedicated
/// pseudostate id depending on which side of the transition it appears.
fn resolve_state_id(raw: &str, side: TransitionSide) -> String {
    if raw == "[*]" {
        match side {
            TransitionSide::From => "__start__".to_string(),
            TransitionSide::To => "__end__".to_string(),
        }
    } else {
        raw.to_string()
    }
}

enum TransitionSide {
    From,
    To,
}

/// Parse `state "Display name" as id` or `state id`, returning the id and optional label.
fn parse_state_alias(rest: &str) -> Result<(String, Option<Label>), ParseError> {
    let rest = rest.trim();
    if let Some(quoted) = rest.strip_prefix('"') {
        let (label, remainder) = quoted
            .split_once('"')
            .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid state declaration: {}", rest)))?;
        let remainder = remainder.trim();
        let id = remainder
            .strip_prefix("as ")
            .map(str::trim)
            .unwrap_or(label);
        if id.is_empty() {
            return Err(ParseError::UnexpectedToken(format!("Invalid state declaration: {}", rest)));
        }
        return Ok((id.to_string(), Some(Label::sanitize(label.trim()))));
    }
    if rest.is_empty() || rest.contains(char::is_whitespace) {
        return Err(ParseError::UnexpectedToken(format!("Invalid state declaration: {}", rest)));
    }
    Ok((rest.to_string(), None))
}

fn apply_flowchart_class_styles(
    nodes: &mut [Node],
    definitions: &std::collections::HashMap<String, NodeStyle>,
    assignments: &[(Vec<String>, String, bool)],
) -> Result<(), ParseError> {
    for (node_ids, class_name, require_defined) in assignments {
        let Some(style) = definitions.get(class_name) else {
            if *require_defined {
                return Err(ParseError::UnexpectedToken(format!(
                    "Unknown flowchart class definition: {}", class_name
                )));
            }
            // `:::name` referencing an undeclared class is tolerated, as in Mermaid.
            continue;
        };
        let style = style.clone();

        for node_id in node_ids {
            let node = nodes.iter_mut().find(|node| node.id == *node_id).ok_or_else(|| {
                ParseError::UnexpectedToken(format!("Unknown flowchart class node: {}", node_id))
            })?;
            node.classes.push(class_name.to_string());
            let node_style = node.style.get_or_insert(NodeStyle::default());
            if style.fill.is_some() { node_style.fill = style.fill.clone(); }
            if style.stroke.is_some() { node_style.stroke = style.stroke.clone(); }
            if style.color.is_some() { node_style.color = style.color.clone(); }
        }
    }

    Ok(())
}

/// Explicit end-arrow marker for arrowheads not implied by `EdgeStyle::Arrow`,
/// e.g. thick `==>` and dotted `-.->` endings.
fn arrow_end_marker(ends_arrow: bool, style: &EdgeStyle) -> Option<EdgeMarker> {
    if ends_arrow && !matches!(style, EdgeStyle::Arrow) {
        Some(EdgeMarker::Arrow)
    } else {
        None
    }
}

/// Split a trailing circle/cross edge marker from an arrow token, e.g.
/// `--o` → `(Circle, "--")`.
fn arrow_marker(arrow: &str) -> Option<(EdgeMarker, String)> {
    let marker = match arrow.chars().last()? {
        'o' => EdgeMarker::Circle,
        'x' => EdgeMarker::Cross,
        _ => return None,
    };
    let stripped = &arrow[..arrow.len() - 1];
    if stripped.is_empty() || !stripped.ends_with(['-', '=']) {
        return None;
    }
    Some((marker, stripped.to_string()))
}

fn is_hex_color(value: &str) -> bool {
    let hex = value.strip_prefix('#').unwrap_or("");
    matches!(hex.len(), 3 | 6) && hex.bytes().all(|character| character.is_ascii_hexdigit())
}

/// CSS named colors accepted alongside hexadecimal values in flowchart styles.
const CSS_NAMED_COLORS: &[&str] = &[
    "aliceblue","antiquewhite","aqua","aquamarine","azure","beige","bisque","black",
    "blanchedalmond","blue","blueviolet","brown","burlywood","cadetblue","chartreuse",
    "chocolate","coral","cornflowerblue","cornsilk","crimson","cyan","darkblue",
    "darkcyan","darkgoldenrod","darkgray","darkgreen","darkgrey","darkkhaki",
    "darkmagenta","darkolivegreen","darkorange","darkorchid","darkred","darksalmon",
    "darkseagreen","darkslateblue","darkslategray","darkslategrey","darkturquoise",
    "darkviolet","deeppink","deepskyblue","dimgray","dimgrey","dodgerblue",
    "firebrick","floralwhite","forestgreen","fuchsia","gainsboro","ghostwhite",
    "gold","goldenrod","gray","green","greenyellow","grey","honeydew","hotpink",
    "indianred","indigo","ivory","khaki","lavender","lavenderblush","lawngreen",
    "lemonchiffon","lightblue","lightcoral","lightcyan","lightgoldenrodyellow",
    "lightgray","lightgreen","lightgrey","lightpink","lightsalmon","lightseagreen",
    "lightskyblue","lightslategray","lightslategrey","lightsteelblue","lightyellow",
    "lime","limegreen","linen","magenta","maroon","mediumaquamarine","mediumblue",
    "mediumorchid","mediumpurple","mediumseagreen","mediumslateblue",
    "mediumspringgreen","mediumturquoise","mediumvioletred","midnightblue",
    "mintcream","mistyrose","moccasin","navajowhite","navy","oldlace","olive",
    "olivedrab","orange","orangered","orchid","palegoldenrod","palegreen",
    "paleturquoise","palevioletred","papayawhip","peachpuff","peru","pink","plum",
    "powderblue","purple","rebeccapurple","red","rosybrown","royalblue",
    "saddlebrown","salmon","sandybrown","seagreen","seashell","sienna","silver",
    "skyblue","slateblue","slategray","slategrey","snow","springgreen","steelblue",
    "tan","teal","thistle","tomato","turquoise","violet","wheat","white",
    "whitesmoke","yellow","yellowgreen",
];

/// Colors allowed in flowchart style values: safe hexadecimal or CSS named
/// colors plus the three keywords that never reference external resources.
fn is_safe_color(value: &str) -> bool {
    if is_hex_color(value) {
        return true;
    }
    let lowered = value.to_ascii_lowercase();
    matches!(lowered.as_str(), "transparent" | "none" | "currentcolor")
        || CSS_NAMED_COLORS.contains(&lowered.as_str())
}

fn is_safe_length(value: &str) -> bool {
    let numeric = value.strip_suffix("px").unwrap_or(value);
    numeric.parse::<f64>().ok().is_some_and(|length| length.is_finite() && length >= 0.0)
}

fn is_safe_dasharray(value: &str) -> bool {
    value
        .split([',', ' '])
        .filter(|part| !part.is_empty())
        .all(|part| part.parse::<f64>().ok().is_some_and(|length| length.is_finite() && length >= 0.0))
}

/// Map Mermaid expanded `@{ shape: ... }` names onto native shapes.
fn expanded_shape_name(name: &str) -> Option<NodeShape> {
    match name.trim().to_ascii_lowercase().as_str() {
        "rect" | "rectangle" => Some(NodeShape::Rect),
        "round" | "rounded" => Some(NodeShape::Rounded),
        "stadium" => Some(NodeShape::Stadium),
        "circle" => Some(NodeShape::Circle),
        "dbl-circ" | "dbl-circle" | "double-circle" => Some(NodeShape::DoubleCircle),
        "diamond" => Some(NodeShape::Diamond),
        "hexagon" | "hex" => Some(NodeShape::Hexagon),
        "parallelogram" | "para" | "para-le" | "lean-r" | "lean-right" | "in-out" => Some(NodeShape::Parallelogram),
        "lean-l" | "lean-left" | "out-in" => Some(NodeShape::ParallelogramLeft),
        "trapezoid" | "trap" | "trap-te" | "trap-b" | "trapezoid-bottom" | "priority" => Some(NodeShape::Trapezoid),
        "trap-t" | "trapezoid-top" | "inv-trapezoid" | "manual" => Some(NodeShape::TrapezoidTop),
        "subroutine" | "subproc" | "subprocess" | "fr-rect" | "framed-rectangle" => Some(NodeShape::Subroutine),
        "asymmetric" | "asym" => Some(NodeShape::Asymmetric),
        "odd" => Some(NodeShape::LeftNotchedRectangle),
        "datastore" | "data-store" => Some(NodeShape::DataStore),
        "text" => Some(NodeShape::TextBlock),
        "notch-rect" | "card" | "notched-rectangle" => Some(NodeShape::Card),
        "lin-rect" | "lined-rectangle" | "lined-process" | "lin-proc" | "shaded-process" => Some(NodeShape::LinedProcess),
        "div-rect" | "div-proc" | "divided-rectangle" | "divided-process" => Some(NodeShape::DividedProcess),
        "win-pane" | "internal-storage" | "window-pane" => Some(NodeShape::WindowPane),
        "tag-rect" | "tagged-rectangle" | "tag-proc" | "tagged-process" => Some(NodeShape::TaggedProcess),
        "doc" | "document" => Some(NodeShape::Document),
        "lin-doc" | "lined-document" => Some(NodeShape::LinedDocument),
        "docs" | "documents" | "st-doc" | "stacked-document" => Some(NodeShape::StackedDocument),
        "tag-doc" | "tagged-document" => Some(NodeShape::TaggedDocument),
        "flip-tri" | "manual-file" | "flipped-triangle" => Some(NodeShape::FlippedTriangle),
        "sl-rect" | "manual-input" | "sloped-rectangle" => Some(NodeShape::SlopedRectangle),
        "st-rect" | "procs" | "processes" | "stacked-rectangle" => Some(NodeShape::StackedProcess),
        "flag" | "paper-tape" => Some(NodeShape::PaperTape),
        "sm-circ" | "small-circle" | "start" => Some(NodeShape::SmallStart),
        "fr-circ" | "framed-circle" | "stop" => Some(NodeShape::FramedStop),
        "f-circ" | "filled-circle" | "junction" => Some(NodeShape::FilledJunction),
        "cross-circ" | "crossed-circle" | "summary" => Some(NodeShape::CrossedSummary),
        "fork" | "join" => Some(NodeShape::FlowForkJoin),
        "delay" | "half-rounded-rectangle" => Some(NodeShape::DelayCap),
        "h-cyl" | "das" | "horizontal-cylinder" => Some(NodeShape::DirectStorage),
        "lin-cyl" | "disk" | "lined-cylinder" => Some(NodeShape::LinedDisk),
        "curv-trap" | "curved-trapezoid" | "display" => Some(NodeShape::CurvedDisplay),
        "hourglass" | "collate" => Some(NodeShape::CollateHourglass),
        "brace" | "brace-l" | "comment" => Some(NodeShape::BraceLeft),
        "brace-r" => Some(NodeShape::BraceRight),
        "braces" => Some(NodeShape::BracePair),
        "bolt" | "lightning-bolt" | "com-link" => Some(NodeShape::LightningBolt),
        "tri" | "extract" | "triangle" => Some(NodeShape::ExtractTriangle),
        "notch-pent" | "loop-limit" | "notched-pentagon" => Some(NodeShape::LoopLimit),
        "bow-rect" | "stored-data" | "bow-tie-rectangle" => Some(NodeShape::StoredData),
        "cyl" | "cylinder" | "db" | "database" => Some(NodeShape::Cylinder),
        _ => None,
    }
}

/// A scalar style value: a finite number with an optional unit
/// (`4`, `4px`, `0.5`), for accepted-and-ignored cosmetic properties.
fn is_safe_scalar_property(value: &str) -> bool {
    let core = value
        .strip_suffix("px")
        .or_else(|| value.strip_suffix("em"))
        .or_else(|| value.strip_suffix("rem"))
        .unwrap_or(value);
    !core.is_empty()
        && core.chars().all(|character| character.is_ascii_digit() || character == '.')
        && core.parse::<f64>().map(|number| number.is_finite()).unwrap_or(false)
}

/// `font-weight` values that keep statements parsing: numeric weights and the
/// named forms AI-written sources emit.
fn is_safe_font_weight(value: &str) -> bool {
    matches!(value, "normal" | "bold") || is_safe_scalar_property(value)
}

/// Plain font names for accepted-and-ignored `font-family` values: letters,
/// digits, and separators. Anything that could smuggle a URL or expression
/// shape (parens, semicolons) is rejected.
fn is_safe_font_family(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, ' ' | ',' | '.' | '\'' | '-' | '_'))
}

/// Parse one Mermaid class relation statement, e.g.
/// `Animal <|-- Dog`, `Company "1" *-- "1..n" Department : has`, `Order ..> Customer`.
///
/// Returns the relation with `from`/`to` normalized so `to` is the decorated
/// head (where the triangle, arrow, or owner diamond points).
/// Parse class-diagram style properties from a plain string:
/// `fill:#f00, stroke: seagreen, stroke-width: 2px`.
fn parse_class_style_properties(value: &str) -> Result<NodeStyle, ParseError> {
    let mut style = NodeStyle::default();
    for property in value.split(',') {
        let property = property.trim();
        if property.is_empty() {
            continue;
        }
        let (key, raw_value) = property.split_once(':').ok_or_else(|| {
            ParseError::UnexpectedToken(format!(
                "Class style properties require key: value pairs: {}", property
            ))
        })?;
        let key = key.trim();
        let raw_value = raw_value.trim();
        let slot = match key {
            "fill" | "stroke" | "color" => {
                if !is_safe_color(raw_value) {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class style colors must be hexadecimal or CSS named values: {}", raw_value
                    )));
                }
                match key {
                    "fill" => &mut style.fill,
                    "stroke" => &mut style.stroke,
                    _ => &mut style.color,
                }
            }
            "stroke-width" => {
                if !is_safe_length(raw_value) {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class style stroke-width must be a number with an optional px unit: {}", raw_value
                    )));
                }
                &mut style.stroke_width
            }
            "stroke-dasharray" => {
                if !is_safe_dasharray(raw_value) {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class style stroke-dasharray must be positive numbers: {}", raw_value
                    )));
                }
                &mut style.stroke_dasharray
            }
            // Common cosmetic properties are accepted-and-ignored: validated
            // for shape, then dropped so AI-written style statements keep the
            // diagram rendering instead of failing the whole source.
            "font-weight" => {
                if !is_safe_font_weight(raw_value) {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class style font-weight must be a number, normal, or bold: {}", raw_value
                    )));
                }
                continue;
            }
            "font-size" | "letter-spacing" | "opacity" | "rx" | "ry" => {
                if !is_safe_scalar_property(raw_value) {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class style property must be a number with an optional unit: {}", property
                    )));
                }
                continue;
            }
            "text-align" => {
                if !matches!(raw_value, "left" | "center" | "right" | "justify") {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class style text-align must be left, center, right, or justify: {}", raw_value
                    )));
                }
                continue;
            }
            "font-family" => {
                if !is_safe_font_family(raw_value) {
                    return Err(ParseError::UnexpectedToken(format!(
                        "Class style font-family supports plain font names only: {}", raw_value
                    )));
                }
                continue;
            }
            other => {
                return Err(ParseError::UnexpectedToken(format!(
                    "Unsupported class style property: {}", other
                )));
            }
        };
        slot.replace(raw_value.to_string());
    }
    Ok(style)
}

/// Parse `note for X "t"`, `note left of X "t"`, `note right of X "t"`, or a
/// floating `note "t"`. Quotes are optional for AI tolerance; the text is
/// sanitized so `<br>` becomes a real line break.
fn parse_class_note(statement: &str) -> Result<ClassNote, ParseError> {
    let rest = statement.strip_prefix("note ").unwrap_or("").trim();
    let (target, text) = if let Some(tail) = rest.strip_prefix("for ") {
        split_class_note_target(tail)?
    } else if let Some(tail) = rest.strip_prefix("left of ") {
        split_class_note_target(tail)?
    } else if let Some(tail) = rest.strip_prefix("right of ") {
        split_class_note_target(tail)?
    } else {
        (None, rest)
    };
    let text = text.trim().trim_start_matches(['"', '\'']).trim_end_matches(['"', '\'']);
    let text = Label::sanitize(text);
    if text.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Class notes require non-empty text: {}",
            statement
        )));
    }
    Ok(ClassNote { target, text })
}

/// Split `ClassName rest-of-line` into the target id and the remaining text.
fn split_class_note_target(tail: &str) -> Result<(Option<String>, &str), ParseError> {
    let tail = tail.trim();
    let (target, text) = tail
        .split_once(char::is_whitespace)
        .unwrap_or((tail, ""));
    // Class names are lenient here (a whitespace-delimited word, mirroring
    // `class` declarations); whether the class exists is validated later
    // against the declared set.
    let target = target.trim();
    if target.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Class notes require a class name: {}",
            tail
        )));
    }
    Ok((Some(target.to_string()), text))
}

fn parse_class_relation(statement: &str) -> Result<Option<ClassRelation>, ParseError> {
    // Relation tokens; earlier entries win ties via leftmost position matching.
    const TOKENS: [(&str, ClassRelationKind, ArrowSide); 11] = [
        ("<|--", ClassRelationKind::Inheritance, ArrowSide::Left),
        ("--|>", ClassRelationKind::Inheritance, ArrowSide::Right),
        ("<|..", ClassRelationKind::Realization, ArrowSide::Left),
        ("..|>", ClassRelationKind::Realization, ArrowSide::Right),
        ("*--", ClassRelationKind::Composition, ArrowSide::Left),
        ("o--", ClassRelationKind::Aggregation, ArrowSide::Left),
        ("..>", ClassRelationKind::Dependency, ArrowSide::Right),
        ("..", ClassRelationKind::Dependency, ArrowSide::Right), // `A .. B` undirected dependency
        ("-->", ClassRelationKind::Association, ArrowSide::Right),
        ("<--", ClassRelationKind::Association, ArrowSide::Left),
        ("--", ClassRelationKind::Link, ArrowSide::None),
    ];

    let (body, label) = match statement.split_once(" : ") {
        Some((body, label)) => (body.trim(), Label::sanitize(label.trim())),
        None => (statement.trim(), Label::default()),
    };

    let mut found: Option<(&str, ClassRelationKind, ArrowSide, usize)> = None;
    for (token, kind, side) in TOKENS.iter() {
        if let Some(position) = body.find(token) {
            let better = match found {
                None => true,
                Some((_, _, _, previous_position)) => position < previous_position,
            };
            if better {
                found = Some((token, *kind, *side, position));
            }
        }
    }
    let Some((token, kind, side, position)) = found else {
        return Ok(None);
    };

    let mut left = body[..position].trim();
    let mut right = body[position + token.len()..].trim();

    // Cardinalities are double-quoted: `Parent "1" *-- "0..n" Child`
    let mut from_cardinality = None;
    let mut to_cardinality = None;
    if let Some((card, head)) = split_leading_quoted_cardinality(right) {
        right = head;
        to_cardinality = card;
    }
    if let Some((tail, card)) = split_trailing_quoted_cardinality(left) {
        left = tail;
        from_cardinality = card;
    }

    if left.is_empty() || right.is_empty() {
        return Err(ParseError::UnexpectedToken(format!("Invalid class relation: {}", statement)));
    }

    // Normalize direction: arrowhead kinds point at the decorated side (`to`),
    // while composition/aggregation decorations sit on the owner (`from`) side.
    let flips = matches!(side, ArrowSide::Left)
        && matches!(
            kind,
            ClassRelationKind::Inheritance | ClassRelationKind::Realization | ClassRelationKind::Association
        );
    let (from, to) = if flips {
        (right.to_string(), left.to_string())
    } else {
        (left.to_string(), right.to_string())
    };

    Ok(Some(ClassRelation {
        from,
        to,
        kind,
        label,
        from_cardinality,
        to_cardinality,
    }))
}

#[derive(Clone, Copy)]
enum ArrowSide {
    Left,
    Right,
    None,
}

/// Split a leading `"1..n"` cardinality from the right-hand entity name.
fn split_leading_quoted_cardinality(value: &str) -> Option<(Option<String>, &str)> {
    if !value.starts_with('"') {
        return None;
    }
    let end = value[1..].find('"')? + 2;
    let card = &value[1..end - 1];
    let tail = value[end..].trim();
    if card.is_empty() || tail.is_empty() {
        return None;
    }
    Some((Some(card.to_string()), tail))
}

/// Split a trailing `"1"` cardinality from the left-hand entity name.
fn split_trailing_quoted_cardinality(value: &str) -> Option<(&str, Option<String>)> {
    if !value.ends_with('"') {
        return None;
    }
    let opening = value[..value.len() - 1].rfind('"')?;
    let card = &value[opening + 1..value.len() - 1];
    let head = value[..opening].trim();
    if card.is_empty() || head.is_empty() {
        return None;
    }
    Some((head, Some(card.to_string())))
}


/// Parse one mindmap node text into a label and shape, accepting the Mermaid
/// shape delimiters `text`, `(text)`, `[text]`, `((text))`, `([text])`,
/// `[(text)]`, `{{text}}`, and `)text(`.
fn parse_mindmap_node_text(text: &str) -> Result<(Label, NodeShape), ParseError> {
    let shapes: [(&str, &str, NodeShape); 7] = [
        ("((", "))", NodeShape::Circle),
        ("([", "])", NodeShape::Stadium),
        ("[(", ")]", NodeShape::Cylinder),
        ("{{", "}}", NodeShape::Hexagon),
        ("(", ")", NodeShape::Rounded),
        ("[", "]", NodeShape::Rect),
        (")", "(", NodeShape::Asymmetric),
    ];
    // A leading bare identifier may precede the shape: `root((mindmap))`.
    let shaped = match text.find(['(', '[', ']', ')', '{', '}']) {
        Some(index) if index > 0 => &text[index..],
        _ => text,
    };
    for (open, close, shape) in shapes {
        if let Some(inner) = shaped.strip_prefix(open) {
            if let Some(label) = inner.strip_suffix(close) {
                let label = label.trim();
                if label.is_empty() {
                    return Err(ParseError::UnexpectedToken(format!("Mindmap node labels cannot be empty: {}", text)));
                }
                return Ok((Label::sanitize(label), shape));
            }
        }
    }
    if text.contains(['(', ')', '[', ']', '{', '}']) {
        return Err(ParseError::UnexpectedToken(format!(
            "Unbalanced or unsupported mindmap shape delimiters: {}", text
        )));
    }
    Ok((Label::sanitize(text), NodeShape::Rounded))
}

struct GitHistoryIds {
    authored: std::collections::HashSet<String>,
    explicit: std::collections::HashSet<String>,
}

impl GitHistoryIds {
    fn new(body: &str) -> Self {
        let authored = body_lines(body).filter_map(|line| {
            let line = line.trim();
            let attrs = line.strip_prefix("commit").or_else(|| {
                line.strip_prefix("merge ").and_then(|rest| rest.split_once(char::is_whitespace)).map(|(_, attrs)| attrs)
            })?;
            parse_gitgraph_attributes(attrs, false).ok()?.remove("id")
        }).collect();
        Self { authored, explicit: std::collections::HashSet::new() }
    }

    fn assign(&mut self, name: &str, explicit: bool, branch: &str, commits: &[GitCommit]) -> Result<String, ParseError> {
        let same_name = |c: &&GitCommit| c.authored_id() == name;
        let earlier = commits.iter().filter(same_name);
        let exists = earlier.clone().next().is_some();
        if exists && (!explicit || !earlier.clone().all(|c| c.branch != branch && self.explicit.contains(&c.id))) {
            return Err(ParseError::UnexpectedToken(format!("Duplicate GitGraph commit id: {name}")));
        }
        let id = if exists {
            // Reserve the user's entire input namespace, even declarations read later.
            let mut ordinal = commits.len() + 1;
            loop {
                let candidate = format!("xmermaid-history-{ordinal}");
                if !self.authored.contains(&candidate) && !commits.iter().any(|c| c.id == candidate) { break candidate; }
                ordinal += 1;
            }
        } else { name.to_string() };
        if explicit { self.explicit.insert(id.clone()); }
        Ok(id)
    }
}

fn parse_gitgraph_attributes(input: &str, cherry_pick: bool) -> Result<std::collections::HashMap<String, String>, ParseError> {
    let mut attributes = std::collections::HashMap::new();
    let mut rest = input.trim();
    while !rest.is_empty() {
        let colon = rest.find(':').ok_or_else(|| ParseError::UnexpectedToken(format!("GitGraph attributes require key: value syntax: {}", rest)))?;
        let key = rest[..colon].trim();
        let allowed = matches!(key, "id" | "tag") || if cherry_pick { key == "parent" } else { key == "type" };
        if !allowed || attributes.contains_key(key) {
            return Err(ParseError::UnexpectedToken(format!("Unsupported or duplicate GitGraph attribute: {}", key)));
        }
        rest = rest[colon + 1..].trim_start();
        let (value, next) = if let Some(quoted) = rest.strip_prefix('"') {
            let end = quoted.find('"').ok_or_else(|| ParseError::UnexpectedToken(format!("Unterminated GitGraph attribute value: {}", rest)))?;
            (&quoted[..end], &quoted[end + 1..])
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            (&rest[..end], &rest[end..])
        };
        if value.is_empty() { return Err(ParseError::UnexpectedToken(format!("GitGraph attribute cannot be empty: {}", key))); }
        attributes.insert(key.to_string(), value.to_string());
        rest = next.trim_start();
    }
    Ok(attributes)
}

fn split_c4_call(statement: &str) -> Result<(&str, &str), ParseError> {
    let open = statement.find('(').ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid C4 statement: {}", statement)))?;
    if !statement.ends_with(')') { return Err(ParseError::UnexpectedToken(format!("C4 statements must close their argument list: {}", statement))); }
    Ok((statement[..open].trim(), &statement[open + 1..statement.len() - 1]))
}

/// A parsed ZenUML control-flow line: an opening frame or an `else` divider.
enum ZenUmlControl {
    Open(SequenceBlockKind, Label),
    Divider(Label),
}

/// Parse `if (c) {`, `else {`, `else if (c) {`, `loop [label] {`, `for (c) {`,
/// `foreach (c) {`, and `while (c) {` openers. `None` means the line is not a
/// control statement; a control keyword without `{` is malformed.
fn parse_zenuml_control(statement: &str) -> Result<Option<ZenUmlControl>, ParseError> {
    let Some(body) = statement.strip_suffix('{').map(str::trim) else {
        return Ok(None);
    };
    let lowered = body.to_ascii_lowercase();
    let paren_label = |text: &str| {
        let trimmed = text.trim();
        let stripped = trimmed
            .strip_prefix('(')
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or(trimmed);
        Label::sanitize(stripped)
    };
    if let Some(condition) = lowered.strip_prefix("else if").map(|_| &body["else if".len()..]) {
        return Ok(Some(ZenUmlControl::Divider(paren_label(condition))));
    }
    match lowered.as_str() {
        "else" => return Ok(Some(ZenUmlControl::Divider(Label::default()))),
        "loop" => return Ok(Some(ZenUmlControl::Open(SequenceBlockKind::Loop, Label::sanitize("loop")))),
        _ => {}
    }
    for keyword in ["if", "loop", "for", "foreach", "while"] {
        if let Some(rest) = lowered.strip_prefix(keyword) {
            let after = &body[keyword.len()..];
            // The character after the keyword must be whitespace or `(`.
            if !rest.starts_with(' ') && !rest.starts_with('(') && !rest.starts_with('\t') {
                continue;
            }
            let (kind, label) = if keyword == "if" {
                (SequenceBlockKind::Alt, paren_label(after))
            } else {
                (SequenceBlockKind::Loop, Label::join(&[Label::sanitize(keyword), paren_label(after)], " "))
            };
            return Ok(Some(ZenUmlControl::Open(kind, label)));
        }
    }
    Ok(None)
}

struct C4Argument {
    text: String,
    named: bool,
}

fn parse_c4_arguments(input: &str) -> Result<Vec<C4Argument>, ParseError> {
    let mut values = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut named = None;
    for character in input.chars() {
        if named.is_none() && !character.is_whitespace() && character != ',' {
            named = Some(character == '$');
        }
        match character {
            '"' => quoted = !quoted,
            ',' if !quoted => {
                values.push(C4Argument { text: current.trim().to_string(), named: named.unwrap_or(false) });
                current.clear(); named = None;
            }
            _ => current.push(character),
        }
    }
    if quoted { return Err(ParseError::UnexpectedToken(format!("Unterminated C4 quoted value: {input}"))); }
    values.push(C4Argument { text: current.trim().to_string(), named: named.unwrap_or(false) });
    Ok(values)
}

fn c4_options<'a>(args: &'a [C4Argument], keys: &'a [&str]) -> Result<Vec<(&'a str, &'a str)>, ParseError> {
    if args.is_empty() || args.len() > keys.len() {
        return Err(ParseError::UnexpectedToken("Incorrect number of C4 options".to_string()));
    }
    let named = args[0].named;
    let mut result = Vec::new();
    for (index, arg) in args.iter().enumerate() {
        let (key, value) = if named && arg.named {
            arg.text.strip_prefix('$').and_then(|s| s.split_once('='))
                .map(|(k, v)| (k.trim(), v.trim()))
                .ok_or_else(|| ParseError::UnexpectedToken("Malformed C4 named option".to_string()))?
        } else if !named && !arg.named {
            if arg.text.is_empty() { continue; }
            (keys[index], arg.text.as_str())
        } else {
            return Err(ParseError::UnexpectedToken("Do not mix named and positional C4 options".to_string()));
        };
        if !keys.contains(&key) || result.iter().any(|(k, _)| *k == key) {
            return Err(ParseError::UnexpectedToken(format!("Unknown or repeated C4 option: {key}")));
        }
        result.push((key, value));
    }
    if result.is_empty() {
        return Err(ParseError::UnexpectedToken("No usable C4 option was provided".to_string()));
    }
    Ok(result)
}

fn c4_relationship_appearance(args: &[String]) -> Result<C4RelationshipAppearance, ParseError> {
    const KEYS: [&str; 4] = ["textColor", "lineColor", "offsetX", "offsetY"];
    let named = args[0].starts_with('$');
    let mut seen = std::collections::HashSet::new();
    let mut style = C4RelationshipAppearance::default();
    for (i, arg) in args.iter().enumerate() {
        let (key, value) = if named {
            arg.strip_prefix('$').and_then(|arg| arg.split_once('='))
                .map(|(key, value)| (key.trim(), value.trim()))
                .ok_or_else(|| ParseError::UnexpectedToken("C4 relationship style must use all named or all positional options".to_string()))?
        } else { (KEYS[i], arg.trim()) };
        if !seen.insert(key) {
            return Err(ParseError::UnexpectedToken(format!("Repeated C4 relationship style option: {key}")));
        }
        match key {
            "textColor" | "lineColor" => {
                let simple = matches!(value.len(), 4 | 5 | 7 | 9)
                    && value.strip_prefix('#').is_some_and(|hex| hex.bytes().all(|c| c.is_ascii_hexdigit()));
                let word = !value.is_empty() && value.len() <= 24 && value.bytes().all(|c| c.is_ascii_alphabetic());
                if !simple && !word {
                    return Err(ParseError::UnexpectedToken(format!("Invalid C4 relationship color: {key}")));
                }
                if key == "textColor" { style.text_color = Some(value.to_string()); }
                else { style.line_color = Some(value.to_string()); }
            }
            "offsetX" | "offsetY" => {
                let offset = value.parse::<f64>().ok().filter(|v| v.is_finite() && v.abs() <= 1024.0)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid C4 relationship offset: {key}")))?;
                if key == "offsetX" { style.offset_x = Some(offset); }
                else { style.offset_y = Some(offset); }
            }
            _ => return Err(ParseError::UnexpectedToken(format!("Unsupported C4 relationship style option: {key}"))),
        }
    }
    Ok(style)
}


/// Structural delimiters inside a double-quoted entity are literal text.
fn er_unquoted(input: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    input.char_indices().scan(false, |quoted, (i, ch)| {
        if ch == '"' {
            *quoted = !*quoted;
            return Some(None);
        }
        Some((!*quoted).then_some((i, ch)))
    }).flatten()
}

fn er_connector(body: &str) -> Option<(usize, bool)> {
    let bytes = body.as_bytes();
    er_unquoted(body).find_map(|(i, ch)| {
        let next = bytes.get(i + 1)?;
        match ch {
            '-' if *next == b'-' => Some((i, false)),
            '.' if *next == b'.' => Some((i, true)),
            _ => None,
        }
    })
}

fn er_standalone_id(raw: &str) -> bool {
    if matches!(raw, "erDiagram" | "direction" | "subgraph" | "end" | "class" | "classDef" | "style") {
        return false;
    }
    let mut letters = raw.chars();
    letters.next().is_some_and(|c| c.is_alphanumeric() || c == '_')
        && letters.all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
}

fn er_declared_entity(raw: &str) -> Option<(Label, Option<Label>)> {
    let Some((i, _)) = er_unquoted(raw).find(|&(_, ch)| ch == '[') else {
        return er_entity_label(raw).map(|name| (name, None));
    };
    let name = raw[..i].trim_end();
    let display = raw[i + 1..].strip_suffix(']')?.trim();
    if !(name.starts_with('"') || er_standalone_id(name))
        || !(display.starts_with('"') || er_standalone_id(display))
    {
        return None;
    }
    Some((er_entity_label(name)?, Some(er_entity_label(display)?)))
}

fn er_entity_label(raw: &str) -> Option<Label> {
    if er_unquoted(raw).any(|(_, ch)| matches!(ch, '[' | ']')) {
        return None;
    }
    if !raw.contains('"') {
        let label = Label::sanitize(raw);
        return (!label.is_empty()).then_some(label);
    }
    let name = raw.strip_prefix('"')?.strip_suffix('"')?;
    if name.is_empty() || name.contains(['"', '\\', '%', '<', '>', '`'])
        || name.chars().any(char::is_control) || name.contains("**") || name.contains("__")
        || name.split_whitespace().any(|word|
            word.len() > 2 && ((word.starts_with('_') && word.ends_with('_'))
                || (word.starts_with('*') && word.ends_with('*'))))
    {
        return None;
    }
    // Entity names are also keys. Do not merge two different authored names
    // through stripping markup or decoding label entities.
    let label = Label::sanitize(name);
    (label.as_str() == name).then_some(label)
}

fn er_relationship_label(raw: &str) -> Label {
    let raw = raw.trim();
    let value = raw
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'))
        .unwrap_or(raw);
    Label::sanitize(value)
}

/// Parse a full Mermaid ER relationship, e.g.
/// `PERSON ||--o{ CAR : owns`, `ALBUM |o..|{ TRACK : contains`.
///
/// Cardinality symbols: left `|o`, `||`, `}o`, `}|`; right `o|`, `||`, `o{`, `|{`.
/// The connector is `--` (identifying) or `..` (non-identifying).
fn parse_er_relationship(statement: &str) -> Option<ErRelationship> {
    let (body, label) = match er_unquoted(statement).find(|&(_, ch)| ch == ':') {
        Some((i, _)) => (&statement[..i], er_relationship_label(&statement[i + 1..])),
        None => (statement, Label::default()),
    };
    let body = body.trim();

    if let Some(relationship) = parse_er_word_relationship(body, &label) {
        return Some(relationship);
    }

    let (position, non_identifying) = er_connector(body)?;
    if position < 2 {
        return None;
    }
    let left = body.get(position.saturating_sub(2)..position)?;
    let right = body.get(position + 2..position + 4)?;
    let from = body[..position.saturating_sub(2)].trim();
    let to = body[position + 4..].trim();
    if from.is_empty() || to.is_empty() {
        return None;
    }
    let from_cardinality = match left {
        "|o" => ErCardinality::ZeroOrOne,
        "||" => ErCardinality::ExactlyOne,
        "}o" => ErCardinality::ZeroOrMore,
        "}|" => ErCardinality::OneOrMore,
        _ => return None,
    };
    let to_cardinality = match right {
        "o|" => ErCardinality::ZeroOrOne,
        "||" => ErCardinality::ExactlyOne,
        "o{" | "o}" => ErCardinality::ZeroOrMore,
        "|{" | "}|" => ErCardinality::OneOrMore,
        _ => return None,
    };
    Some(ErRelationship {
        from: er_entity_label(from)?,
        to: er_entity_label(to)?,
        label,
        from_cardinality,
        to_cardinality,
        non_identifying,
    })
}

fn parse_er_word_relationship(body: &str, label: &Label) -> Option<ErRelationship> {
    if !body.split_whitespace().any(|word| word.eq_ignore_ascii_case("to")) {
        return None;
    }
    let words = body.split_whitespace().collect::<Vec<_>>();
    let [from, relationship @ .., to] = words.as_slice() else { return None; };
    let entity_id = |value: &str| {
        let mut chars = value.chars();
        chars.next().is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
            && chars.all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-')
    };
    if !entity_id(from) || !entity_id(to) { return None; }
    let delimiter = relationship.iter().position(|word| word.eq_ignore_ascii_case("to"))?;
    let left = &relationship[..delimiter];
    let right = &relationship[delimiter+1..];
    let non_identifying = left.last().is_some_and(|word| word.eq_ignore_ascii_case("optionally"));
    let left = if non_identifying { &left[..left.len()-1] } else { left };
    let cardinality = |words: &[&str]| match words.join(" ").to_ascii_lowercase().as_str() {
        "one or zero" | "zero or one" => Some(ErCardinality::ZeroOrOne),
        "only one" | "1" => Some(ErCardinality::ExactlyOne),
        "zero or more" | "zero or many" | "many(0)" | "0+" => Some(ErCardinality::ZeroOrMore),
        "one or more" | "one or many" | "many(1)" | "1+" => Some(ErCardinality::OneOrMore),
        _ => None,
    };
    Some(ErRelationship {
        from: Label::sanitize(from),
        to: Label::sanitize(to),
        label: label.clone(),
        from_cardinality: cardinality(left)?,
        to_cardinality: cardinality(right)?,
        non_identifying,
    })
}

/// Parse the attribute rows of an ER entity block:
/// `int id PK "comment"` → kind `int`, name `id`, keys `[PK]`, comment.
fn parse_er_attributes(body: &str) -> Result<Vec<ErAttribute>, ParseError> {
    let mut attributes = Vec::new();
    for line in body.lines() {
        let statement = line.trim();
        if statement.is_empty() || statement.starts_with("%%") {
            continue;
        }
        let invalid_name = || ParseError::UnexpectedToken(format!(
            "ER attributes require a type and a complete name: {statement}"
        ));
        let (kind, rest) = statement.split_once(char::is_whitespace).ok_or_else(invalid_name)?;
        let rest = rest.trim_start();
        let (name, rest) = match rest.chars().next() {
            Some(quote @ ('"' | '`')) => {
                let (name, after) = rest[quote.len_utf8()..].split_once(quote).ok_or_else(invalid_name)?;
                if name.trim().is_empty() || after.chars().next().is_some_and(|ch| !ch.is_whitespace()) {
                    return Err(invalid_name());
                }
                (name, after)
            }
            Some(_) => rest.split_once(char::is_whitespace).unwrap_or((rest, "")),
            None => return Err(invalid_name()),
        };
        let (fields, comment) = match rest.split_once('"') {
            None => (rest, None),
            Some((before, after)) => {
                let (comment, tail) = after.split_once('"').ok_or_else(|| ParseError::UnexpectedToken(
                    format!("ER attribute comment is missing its closing quote: {statement}")))?;
                let tail = tail.trim();
                if !tail.is_empty() && !tail.starts_with("%%") {
                    return Err(ParseError::UnexpectedToken(format!("Unexpected text after ER attribute comment: {tail}")));
                }
                (before, (!comment.is_empty()).then(|| Label::sanitize(comment)))
            }
        };
        // Keep the existing key text representation after the complete field name.
        let keys = fields.split_whitespace().map(str::to_owned).collect();
        attributes.push(ErAttribute { kind: Label::sanitize(kind), name: Label::sanitize(name), keys, comment });
    }
    Ok(attributes)
}


/// Parse one `excludes` entry: `weekends`, a weekday name, or a date.
/// Case-insensitive ASCII keyword match at the front of `text`. Returns true
/// only when the keyword occupies whole bytes followed by whitespace or the
/// end of input, so any subsequent slicing at `keyword.len()` stays on a char
/// boundary even for non-ASCII input.
fn takes_ascii_keyword(text: &str, keyword: &[u8]) -> bool {
    if text.len() < keyword.len() {
        return false;
    }
    if !text.as_bytes()[..keyword.len()].eq_ignore_ascii_case(keyword) {
        return false;
    }
    match text.as_bytes().get(keyword.len()) {
        None => true,
        Some(byte) => *byte == b' ' || *byte == b'\t',
    }
}

fn parse_gantt_exclusion(token: &str, date_format: GanttDateFormat) -> Result<GanttExclusion, ParseError> {
    let lowered = token.to_ascii_lowercase();
    if lowered == "weekends" {
        return Ok(GanttExclusion::Weekend);
    }
    const WEEKDAYS: [(&str, u32); 7] = [
        ("monday", 0), ("tuesday", 1), ("wednesday", 2), ("thursday", 3),
        ("friday", 4), ("saturday", 5), ("sunday", 6),
    ];
    if let Some((_, index)) = WEEKDAYS.iter().find(|(name, _)| *name == lowered) {
        return Ok(GanttExclusion::Weekday { index: *index });
    }
    // Holiday entries may always use explicit ISO calendar dates, even
    // when the task inputs use a localized pattern or Unix timestamps.
    let date = date_format.date(token).or_else(|| GanttDateFormat::ISO.date(token)).ok_or_else(|| {
        ParseError::UnexpectedToken(format!(
            "Gantt excludes entries must be weekends, a weekday name, or a valid date: {}", token
        ))
    })?;
    Ok(GanttExclusion::Date { date })
}

/// Durations on a calendar chart retain the existing day/week/hour grammar.
fn parse_gantt_duration(value: &str, unix: bool) -> Option<f64> {
    let value = value.trim();
    let units: &[(&str, f64)] = if unix {
        &[("ms", 1.0 / 86_400_000.0), ("s", 1.0 / 86_400.0), ("m", 1.0 / 1440.0),
          ("h", 1.0 / 24.0), ("d", 1.0), ("w", 7.0)]
    } else {
        &[("h", 1.0 / 24.0), ("d", 1.0), ("w", 7.0)]
    };
    let (number, multiplier) = units.iter().find_map(|(suffix, factor)| value.strip_suffix(suffix).map(|n| (n, factor)))?;
    let days = number.trim().parse::<f64>().ok()? * multiplier;
    (days > 0.0 && days.is_finite()).then_some(days)
}

fn parse_gantt_until(token: &str) -> Result<Option<Vec<String>>, ParseError> {
    if !takes_ascii_keyword(token, b"until") { return Ok(None); }
    let ids: Vec<_> = token[5..].split_whitespace().map(str::to_owned).collect();
    if ids.is_empty() {
        return Err(ParseError::UnexpectedToken("Gantt until requires a task ID".to_owned()));
    }
    Ok(Some(ids))
}

fn parse_gantt_task(
    statement: &str,
    section: &Label,
    date_format: GanttDateFormat,
    index: usize,
) -> Result<GanttTask, ParseError> {
    let (label, schedule) = statement.split_once(':').ok_or_else(|| {
        ParseError::UnexpectedToken(format!("Invalid Gantt task: {}", statement))
    })?;
    let label = label.trim();
    if label.is_empty() {
        return Err(ParseError::UnexpectedToken(format!("Invalid Gantt task: {}", statement)));
    }

    let tokens: Vec<String> = schedule
        .split(',')
        .map(|token| token.trim().to_string())
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.is_empty() {
        return Err(ParseError::UnexpectedToken(format!("Invalid Gantt task: {}", statement)));
    }

    // Leading metadata tags: state, milestone or vertical marker.
    let mut position = 0;
    let mut state = GanttTaskState::Todo;
    let mut milestone = false;
    let mut vertical_marker = false;
    while position < tokens.len() {
        match tokens[position].to_ascii_lowercase().as_str() {
            "done" => {
                state = GanttTaskState::Done;
                position += 1;
            }
            "active" => {
                state = GanttTaskState::Active;
                position += 1;
            }
            "crit" => {
                state = GanttTaskState::Crit;
                position += 1;
            }
            "vert" => {
                vertical_marker = true;
                position += 1;
            }
            "milestone" => {
                milestone = true;
                position += 1;
            }
            "cancelled" | "canceled" => {
                state = GanttTaskState::Done;
                position += 1;
            }
            _ => break,
        }
    }
    if vertical_marker && milestone {
        return Err(ParseError::UnexpectedToken("Gantt entry cannot be both a vertical marker and a milestone".to_owned()));
    }
    let metadata = &tokens[position..];
    if metadata.is_empty() {
        return Err(ParseError::UnexpectedToken(format!("Invalid Gantt task: {}", statement)));
    }

    let scale = date_format.scale();
    let precise = scale != GanttInputScale::Civil;
    let clock = scale == GanttInputScale::Clock;
    let is_zero = |token: &str| matches!(token, "0" | "0d" | "0h" | "0w")
        || ((clock || (vertical_marker && precise)) && matches!(token, "0ms" | "0s" | "0m"));
    let is_zero_marker_duration = |token: &str| vertical_marker && is_zero(token) && (!precise || token != "0");
    if let [duration] = metadata {
        let until_task_ids = parse_gantt_until(duration)?;
        let clock_end_ms = date_format.clock_ms(duration);
        let implicit = parse_gantt_duration(duration, precise)
            .or_else(|| (milestone && is_zero(duration) || is_zero_marker_duration(duration)).then_some(0.0));
        if implicit.is_some() || until_task_ids.is_some() || clock_end_ms.is_some() {
            if index == 0 {
                return Err(ParseError::UnexpectedToken(format!(
                    "The first Gantt task needs an explicit start date or dependency: {}", statement
                )));
            }
            return Ok(GanttTask {
                section: section.clone(),
                label: Label::sanitize(label),
                id: format!("gantt-task-{}", index + 1),
                state, milestone, vertical_marker, start: GanttStart::Previous, duration_days: implicit.unwrap_or(0.0),
                end_date: None, until_task_ids, unix_start_ms: None, unix_end_ms: None, clock_end_ms,
            });
        }
    }

    // Optional explicit id before the schedule: `task : id, start, duration`.
    let mut id: Option<String> = None;
    let mut schedule_tokens = &metadata[..];
    if metadata.len() >= 3
        && !metadata[0].starts_with("after ")
        && date_format.date(&metadata[0]).is_none()
        && date_format.clock_ms(&metadata[0]).is_none()
        && parse_gantt_duration(&metadata[0], precise).is_none()
    {
        id = Some(metadata[0].clone());
        schedule_tokens = &metadata[1..];
    }
    if schedule_tokens.is_empty() {
        return Err(ParseError::UnexpectedToken(format!("Invalid Gantt task: {}", statement)));
    }

    // Start anchor: `after <id...>` or a date.
    let mut schedule_position = 0;
    let mut unix_start_ms = None;
    let start = if let Some(after_ids) = schedule_tokens[schedule_position].strip_prefix("after ") {
        schedule_position += 1;
        let ids = after_ids
            .split_whitespace()
            .map(str::to_string)
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return Err(ParseError::UnexpectedToken(format!("Gantt after requires a task id: {}", statement)));
        }
        GanttStart::After { task_ids: ids }
    } else if clock {
        let millis = date_format.clock_ms(&schedule_tokens[schedule_position]).ok_or_else(|| {
            ParseError::UnexpectedToken(format!("Invalid Gantt task start time (expected HH:mm): {}", statement))
        })?;
        schedule_position += 1;
        GanttStart::Clock { millis }
    } else {
        let date = date_format.date(&schedule_tokens[schedule_position]).ok_or_else(|| {
            ParseError::UnexpectedToken(format!("Invalid Gantt task start date: {}", statement))
        })?;
        unix_start_ms = date_format.unix_ms(&schedule_tokens[schedule_position]);
        schedule_position += 1;
        GanttStart::Date { date }
    };

    // End anchor: a duration or an explicit end date.
    let rest = &schedule_tokens[schedule_position..];
    if rest.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Gantt tasks require a duration or end date: {}", statement
        )));
    }
    if let Some(ids) = parse_gantt_until(&rest[0])? {
        if rest.len() != 1 {
            return Err(ParseError::UnexpectedToken(format!("Invalid Gantt until end: {}", statement)));
        }
        return Ok(GanttTask {
            section: section.clone(), label: Label::sanitize(label),
            id: id.unwrap_or_else(|| format!("gantt-task-{}", index + 1)),
            state, milestone, vertical_marker, start, duration_days: 0.0, end_date: None,
            until_task_ids: Some(ids), unix_start_ms, unix_end_ms: None, clock_end_ms: None,
        });
    }
    let milestone = milestone || (!vertical_marker && !precise && rest[0].trim().parse::<f64>().ok() == Some(0.0));
    if (clock || vertical_marker) && rest.len() != 1 {
        return Err(ParseError::UnexpectedToken(format!("Invalid Gantt marker or clock task: {}", statement)));
    }
    if let Some(duration) = parse_gantt_duration(&rest[0], precise) {
        return Ok(GanttTask {
            section: section.clone(),
            label: Label::sanitize(label),
            id: id.unwrap_or_else(|| format!("gantt-task-{}", index + 1)),
            state,
            milestone: milestone || duration == 0.0,
            vertical_marker,
            start,
            duration_days: duration,
            end_date: None, until_task_ids: None,
            unix_start_ms, unix_end_ms: None, clock_end_ms: None,
        });
    }
    if milestone && (!clock || is_zero(&rest[0])) || is_zero_marker_duration(&rest[0]) {
        // Milestones may declare `0d` implicitly through the milestone tag.
        return Ok(GanttTask {
            section: section.clone(),
            label: Label::sanitize(label),
            id: id.unwrap_or_else(|| format!("gantt-task-{}", index + 1)),
            state,
            milestone,
            vertical_marker,
            start,
            duration_days: 0.0,
            end_date: None, until_task_ids: None,
            unix_start_ms, unix_end_ms: None, clock_end_ms: None,
        });
    }
    if clock {
        let clock_end_ms = date_format.clock_ms(&rest[0]).ok_or_else(|| {
            ParseError::UnexpectedToken(format!("Invalid Gantt task end time or duration: {}", statement))
        })?;
        return Ok(GanttTask {
            section: section.clone(), label: Label::sanitize(label),
            id: id.unwrap_or_else(|| format!("gantt-task-{}", index + 1)),
            state, milestone, vertical_marker, start, duration_days: 0.0, end_date: None,
            until_task_ids: None, unix_start_ms: None, unix_end_ms: None, clock_end_ms: Some(clock_end_ms),
        });
    }
    let end_date = date_format.date(&rest[0]).ok_or_else(|| {
        ParseError::UnexpectedToken(format!(
            "Gantt end must be a valid date or duration ({}): {}",
            if precise { "ms/s/m/h/d/w" } else { "h/d/w" }, statement
        ))
    })?;
    if rest.len() > 1 {
        return Err(ParseError::UnexpectedToken(format!("Invalid Gantt task: {}", statement)));
    }
    Ok(GanttTask {
        section: section.clone(),
        label: Label::sanitize(label),
        id: id.unwrap_or_else(|| format!("gantt-task-{}", index + 1)),
        state,
        milestone,
        vertical_marker,
        start,
        duration_days: 0.0,
        end_date: Some(end_date), until_task_ids: None,
        unix_start_ms,
        unix_end_ms: date_format.unix_ms(&rest[0]),
        clock_end_ms: None,
    })
}

fn parse_xy_quoted(value: &str, message: &str) -> Result<String, ParseError> { value.trim().strip_prefix('"').and_then(|text| text.strip_suffix('"')).map(str::trim).filter(|text| !text.is_empty()).map(ToString::to_string).ok_or_else(|| ParseError::UnexpectedToken(message.to_string())) }
enum XyAxisDeclaration {
    Labels(Vec<String>, String),
    Numeric((f64, f64), String),
}

/// Split an optional axis title off the front of an axis declaration. Titles
/// may be quoted (`"Title" rest`) or unquoted single/multi words that precede
/// a recognizable remainder (`Months 0 --> 10`, `Months [a, b]`).
fn split_xy_axis_title(value: &str) -> (String, String) {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('"') {
        if let Some(end) = value[1..].find('"').map(|index| index + 2) {
            let title = value[1..end - 1].trim().to_string();
            return (title, value[end..].trim().to_string());
        }
    }
    (String::new(), value.to_string())
}

/// For unquoted declarations, separate trailing title words from the numeric
/// minimum: `Revenue 0 --> 100` keeps `Revenue` and `0 --> 100`.
fn split_unquoted_numeric_title(value: &str) -> (String, String) {
    let value = value.trim();
    let Some((left, _right)) = value.split_once("-->") else { return (String::new(), value.to_string()); };
    let left = left.trim();
    match left.rsplit_once(char::is_whitespace) {
        Some((title, minimum)) if !title.is_empty() && minimum.parse::<f64>().is_ok() => {
            (title.trim().trim_matches('"').trim().to_string(), value[title.len()..].trim().to_string())
        }
        _ => (String::new(), value.to_string()),
    }
}

/// Parse an `x-axis` declaration: categorical `[a, b]`, numeric `min --> max`,
/// or either form with a quoted or unquoted axis title.
fn parse_xy_axis_declaration(value: &str) -> Result<XyAxisDeclaration, ParseError> {
    let value = value.trim();
    if value.starts_with('[') {
        return Ok(XyAxisDeclaration::Labels(parse_xy_labels(value)?, String::new()));
    }
    let (mut title, rest) = split_xy_axis_title(value);
    if title.is_empty() && !rest.starts_with('[') {
        if let Some(bracket_index) = rest.find('[') {
            // Categorical labels with an unquoted title: `x-axis Months [a, b]`.
            let labels = parse_xy_labels(rest[bracket_index..].trim())?;
            let title = rest[..bracket_index].trim().trim_matches('"').trim().to_string();
            return Ok(XyAxisDeclaration::Labels(labels, title));
        }
        let (unquoted_title, numeric_rest) = split_unquoted_numeric_title(&rest);
        if !unquoted_title.is_empty() {
            return Ok(XyAxisDeclaration::Numeric(parse_xy_range(&numeric_rest)?, unquoted_title));
        }
    }
    if rest.starts_with('[') {
        return Ok(XyAxisDeclaration::Labels(parse_xy_labels(&rest)?, title));
    }
    Ok(XyAxisDeclaration::Numeric(parse_xy_range(&rest)?, title))
}

/// Parse a `y-axis` declaration into an optional title and numeric range.
/// `y-axis "Money" 0 --> 10`, `y-axis 0 --> 10`, and `y-axis "Money"` (auto
/// range) are all valid; the range is omitted for auto scales.
fn parse_xy_y_axis(value: &str) -> Result<(String, Option<(f64, f64)>), ParseError> {
    let value = value.trim();
    let (mut title, rest) = split_xy_axis_title(value);
    if title.is_empty() {
        let (unquoted_title, numeric_rest) = split_unquoted_numeric_title(&rest);
        if !unquoted_title.is_empty() {
            return Ok((unquoted_title, Some(parse_xy_range(&numeric_rest)?)));
        }
    if !rest.contains("-->") {
        // A bare number is a malformed range, not an axis title.
        if rest.parse::<f64>().is_ok() {
            return Err(ParseError::UnexpectedToken(
                "XY chart y-axis must use min --> max, a quoted title, or an axis title.".to_string(),
            ));
        }
        // Bare unquoted title with an auto range: `y-axis Money`.
        let title = rest.trim().trim_matches('"').trim().to_string();
        if title.is_empty() {
            return Err(ParseError::UnexpectedToken("XY chart y-axis declaration cannot be empty.".to_string()));
        }
        return Ok((title, None));
    }
    }
    if rest.is_empty() {
        return Ok((title, None));
    }
    Ok((title, Some(parse_xy_range(&rest)?)))
}

fn parse_xy_labels(value: &str) -> Result<Vec<String>, ParseError> { let content = value.trim().strip_prefix('[').and_then(|text| text.strip_suffix(']')).ok_or_else(|| ParseError::UnexpectedToken("XY chart x-axis must use [label, ...] syntax.".to_string()))?; let labels = content.split(',').map(str::trim).map(|label| label.trim_matches('"').trim().to_string()).collect::<Vec<_>>(); if labels.is_empty() || labels.iter().any(|label| label.is_empty()) { return Err(ParseError::UnexpectedToken("XY chart x-axis labels cannot be empty.".to_string())); } Ok(labels) }
fn parse_xy_range(value: &str) -> Result<(f64, f64), ParseError> { let value = value.trim(); let value = if value.starts_with('"') { let end = value[1..].find('"').ok_or_else(|| ParseError::UnexpectedToken("XY chart y-axis label must close its quote.".to_string()))? + 1; value[end + 1..].trim() } else { value }; let (minimum, maximum) = value.split_once("-->").ok_or_else(|| ParseError::UnexpectedToken("XY chart y-axis must use min --> max syntax.".to_string()))?; let minimum = parse_xy_number(minimum, "XY chart y-axis minimum must be finite.")?; let maximum = parse_xy_number(maximum, "XY chart y-axis maximum must be finite.")?; if minimum >= maximum { return Err(ParseError::UnexpectedToken("XY chart y-axis maximum must exceed its minimum.".to_string())); } Ok((minimum, maximum)) }
fn parse_xy_series(value: &str, kind: XySeriesKind) -> Result<XySeries, ParseError> {
    let value = value.trim();
    let mut quoted = false;
    let invalid_list = || ParseError::UnexpectedToken("XY chart series must use [value, ...] syntax.".to_string());
    let opening = value.char_indices().find_map(|(index, ch)| {
        if ch == '"' { quoted = !quoted; }
        (!quoted && ch == '[').then_some(index)
    }).ok_or_else(invalid_list)?;
    let label = value[..opening].trim();
    let name = if label.is_empty() {
        None
    } else if label.starts_with('"') {
        parse_xy_series_label(label)?
    } else if label.chars().all(|c| c.is_ascii_alphanumeric() || " &+=*.#-_".contains(c)) {
        Some(Label::sanitize(label))
    } else {
        return Err(ParseError::UnexpectedToken("Invalid XY chart series name.".to_string()));
    };
    let contents = value[opening + 1..].strip_suffix(']').ok_or_else(invalid_list)?;
    let mut values = Vec::new();
    let mut point_labels = Vec::new();
    let mut start = 0;
    quoted = false;
    for (end, ch) in contents.char_indices().chain(std::iter::once((contents.len(), ','))) {
        if ch == '"' { quoted = !quoted; }
        if ch != ',' || quoted { continue; }
        let item = contents[start..end].trim();
        let (raw, note) = match item.find('"') {
            Some(offset) => (&item[..offset], parse_xy_series_label(&item[offset..])?),
            None => (item, None),
        };
        values.push(parse_xy_number(raw, "XY chart series values must be finite.")?);
        point_labels.push(note);
        start = end.saturating_add(1);
    }
    if quoted {
        return Err(ParseError::UnexpectedToken("XY chart point label must close its quote.".to_string()));
    }
    if point_labels.iter().all(Option::is_none) { point_labels.clear(); }
    Ok(XySeries { kind, values, name, point_labels })
}

fn parse_xy_series_label(raw: &str) -> Result<Option<Label>, ParseError> {
    let text = raw.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
        .filter(|s| !s.contains('"'))
        .ok_or_else(|| ParseError::UnexpectedToken("Invalid quoted XY chart series or point label.".to_string()))?;
    let label = Label::sanitize(text.trim());
    Ok((!label.is_empty()).then_some(label))
}
fn parse_xy_number(value: &str, message: &str) -> Result<f64, ParseError> { value.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| ParseError::UnexpectedToken(message.to_string())) }

fn parse_sankey_csv_record(line: &str) -> Result<Vec<String>, ParseError> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.trim().chars().peekable();

    while let Some(character) = chars.next() {
        match character {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                fields.push(field.trim().to_string());
                field.clear();
            }
            _ => field.push(character),
        }
    }
    if quoted {
        return Err(ParseError::UnexpectedToken(format!("Unterminated Sankey CSV quoted field: {}", line)));
    }
    fields.push(field.trim().to_string());
    Ok(fields)
}

fn sankey_contains_cycle(nodes: &[String], links: &[SankeyLink]) -> bool {
    let mut neighbors = std::collections::HashMap::<&str, Vec<&str>>::new();
    for link in links {
        neighbors.entry(link.source.as_str()).or_default().push(link.target.as_str());
    }
    let mut state = std::collections::HashMap::<&str, u8>::new();
    fn visit<'a>(node: &'a str, neighbors: &std::collections::HashMap<&'a str, Vec<&'a str>>, state: &mut std::collections::HashMap<&'a str, u8>) -> bool {
        match state.get(node).copied().unwrap_or_default() {
            1 => return true,
            2 => return false,
            _ => {}
        }
        state.insert(node, 1);
        if neighbors.get(node).into_iter().flatten().any(|target| visit(target, neighbors, state)) {
            return true;
        }
        state.insert(node, 2);
        false
    }
    nodes.iter().any(|node| visit(node, &neighbors, &mut state))
}

fn parse_quadrant_axis(value: &str, axis: &str) -> Result<(String, String), ParseError> {
    let (first, second) = value.split_once("-->").unwrap_or((value, ""));
    let first = first.trim();
    let second = second.trim();
    if first.is_empty() { return Err(ParseError::UnexpectedToken(format!("Quadrant {} labels cannot be empty.", axis))); }
    fn axis_label(s: &str) -> String {
        s.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
            .or_else(|| s.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
            .unwrap_or(s).to_string()
    }
    Ok((axis_label(first), axis_label(second)))
}

/// A resolved set of quadrant point style overrides (direct or class-based).
#[derive(Debug, Clone, Default)]
struct QuadrantPointStyle {
    radius: Option<f64>,
    fill_color: Option<String>,
    stroke_color: Option<String>,
    stroke_width: Option<f64>,
}

fn class_style_name(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
}

/// Validate a safe hexadecimal paint value (`#rgb` or `#rrggbb`).
fn quadrant_safe_color(value: &str) -> Option<String> {
    let hex = value.strip_prefix('#')?;
    if matches!(hex.len(), 3 | 6) && hex.bytes().all(|character| character.is_ascii_hexdigit()) {
        Some(format!("#{}", hex.to_ascii_lowercase()))
    } else {
        None
    }
}

/// Parse `radius: 12, color: #ff3300, stroke-color: #10f0f0, stroke-width: 5px`.
fn parse_quadrant_style(text: &str, statement: &str) -> Result<QuadrantPointStyle, ParseError> {
    let mut style = QuadrantPointStyle::default();
    for part in text.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (key, value) = part.split_once(':').ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant point styles require key: value pairs: {}", statement)))?;
        let key = key.trim().to_ascii_lowercase().replace('_', "-");
        let value = value.trim();
        match key.as_str() {
            "radius" => {
                let radius = value.parse::<f64>().ok().filter(|value| value.is_finite() && *value > 0.0)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant radius must be a positive number: {}", statement)))?;
                style.radius = Some(radius);
            }
            // Mermaid's quadrant `classDef` uses `fill`; treat it as an alias
            // for the point fill color so the advertised quadrant.classes
            // contract holds.
            "color" | "fill" => {
                style.fill_color = Some(quadrant_safe_color(value).ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant colors must be #rgb or #rrggbb hexadecimal values: {}", statement)))?);
            }
            "stroke-color" | "strokecolor" => {
                style.stroke_color = Some(quadrant_safe_color(value).ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant colors must be #rgb or #rrggbb hexadecimal values: {}", statement)))?);
            }
            "stroke-width" | "strokewidth" => {
                let width = value.trim().trim_end_matches("px").trim();
                let width = width.parse::<f64>().ok().filter(|value| value.is_finite() && *value >= 0.0)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant stroke-width must be a non-negative pixel value: {}", statement)))?;
                style.stroke_width = Some(width);
            }
            other => {
                return Err(ParseError::UnexpectedToken(format!("Unsupported Quadrant style property '{}': {}", other, statement)));
            }
        }
    }
    Ok(style)
}

/// `true` for a quadrant point-to-point connector such as `A --> B` or
/// `A --- B`, which links two already-placed points instead of declaring one.
fn is_quadrant_point_link(statement: &str) -> bool {
    ["-->", "---", "--x", "--o"]
        .iter()
        .filter_map(|arrow| statement.split_once(arrow))
        .any(|(from, to)| !from.trim().is_empty() && !to.trim().is_empty())
}

fn parse_quadrant_point(statement: &str, class_defs: &std::collections::HashMap<String, QuadrantPointStyle>) -> Result<QuadrantPoint, ParseError> {
    let (label, value) = statement.split_once(':').ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid quadrant point: {}", statement)))?;
    // Sanitize before the emptiness check so a label that is nothing but
    // markup (`<br/>: [0.3, 0.6]`) is rejected here instead of slipping
    // through as an invisible, empty-labelled point.
    let label = Label::sanitize(label);
    let mut value = value.trim();
    // `Point A:::class1: [0.9, 0.0]` — the first split consumed the first
    // colon, so the class reference appears as a leading `::name:` here.
    let mut class_name: Option<String> = None;
    if let Some(rest) = value.strip_prefix("::") {
        let (name, remainder) = rest.split_once(':').ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid quadrant point class reference: {}", statement)))?;
        let name = name.trim();
        if !class_style_name(name) {
            return Err(ParseError::UnexpectedToken(format!("Invalid quadrant point class reference: {}", statement)));
        }
        class_name = Some(name.to_string());
        value = remainder.trim();
    }
    let (coordinates_text, after_text) = match value.split_once(']') {
        Some((inside, after)) => (
            format!("{}]", inside),
            after.trim(),
        ),
        None => (value.to_string(), ""),
    };
    // Mermaid also allows the class reference *after* the coordinates, as in
    // `A: [0.3, 0.6]:::cls` (optionally followed by `, key: value` styles).
    let mut trailing_class: Option<String> = None;
    let style_text = if let Some(rest) = after_text.strip_prefix(":::") {
        let (name, remainder) = rest.split_once(',').unwrap_or((rest, ""));
        let name = name.trim();
        if !class_style_name(name) {
            return Err(ParseError::UnexpectedToken(format!("Invalid quadrant point class reference: {}", statement)));
        }
        trailing_class = Some(name.to_string());
        remainder.trim()
    } else {
        after_text.trim_start_matches(',').trim()
    };
    let values = coordinates_text.trim().strip_prefix('[').and_then(|value| value.strip_suffix(']')).ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant points require [x, y] coordinates: {}", statement)))?;
    let coordinates = values.split(',').map(str::trim).collect::<Vec<_>>();
    if label.is_empty() || coordinates.len() != 2 { return Err(ParseError::UnexpectedToken(format!("Invalid quadrant point: {}", statement))); }
    let x = coordinates[0].parse::<f64>().ok().filter(|value| value.is_finite() && (0.0..=1.0).contains(value)).ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant point x must be between 0 and 1: {}", statement)))?;
    let y = coordinates[1].parse::<f64>().ok().filter(|value| value.is_finite() && (0.0..=1.0).contains(value)).ok_or_else(|| ParseError::UnexpectedToken(format!("Quadrant point y must be between 0 and 1: {}", statement)))?;
    // Precedence: direct styles first, then class styles, then theme defaults.
    let mut style = match class_name.or(trailing_class).map(|name| class_defs.get(&name).cloned().ok_or(name)) {
        Some(Ok(style)) => style,
        Some(Err(name)) => return Err(ParseError::UnexpectedToken(format!("Quadrant point references an undefined class: {}", name))),
        None => QuadrantPointStyle::default(),
    };
    if !style_text.is_empty() {
        let direct = parse_quadrant_style(style_text, statement)?;
        if direct.radius.is_some() { style.radius = direct.radius; }
        if direct.fill_color.is_some() { style.fill_color = direct.fill_color; }
        if direct.stroke_color.is_some() { style.stroke_color = direct.stroke_color; }
        if direct.stroke_width.is_some() { style.stroke_width = direct.stroke_width; }
    }
    Ok(QuadrantPoint {
        label,
        x,
        y,
        radius: style.radius,
        fill_color: style.fill_color,
        stroke_color: style.stroke_color,
        stroke_width: style.stroke_width,
    })
}

/// Parse the tail of an `align` statement: `row a b c` / `column a b c`.
///
/// Mermaid's grammar accepts an empty member list (`align row`); it is kept as
/// an empty hint rather than rejected so a truncated AI line still renders.
fn parse_architecture_alignment(value: &str) -> Result<ArchitectureAlignment, ParseError> {
    let mut parts = value.split_whitespace();
    let direction = match parts.next() {
        Some("row") => ArchitectureAlignmentDirection::Row,
        Some("column") => ArchitectureAlignmentDirection::Column,
        _ => {
            return Err(ParseError::UnexpectedToken(format!(
                "Architecture align statements require row or column: align {}",
                value.trim()
            )))
        }
    };
    let members = parts.map(|member| {
        if architecture_identifier(member) {
            Ok(member.to_string())
        } else {
            Err(ParseError::UnexpectedToken(format!(
                "Architecture alignment members must be identifiers: {}",
                member
            )))
        }
    }).collect::<Result<Vec<_>, ParseError>>()?;
    Ok(ArchitectureAlignment { direction, members })
}

/// Which container declaration a statement's tail belongs to.
#[derive(Clone, Copy, PartialEq)]
enum ArchitectureEntity {
    Service,
    Group,
}

impl ArchitectureEntity {
    fn name(self) -> &'static str {
        match self {
            Self::Service => "service",
            Self::Group => "group",
        }
    }
}

/// One parsed `service`/`group` declaration, before it is recorded in the AST.
struct ArchitectureDeclaration {
    id: String,
    icon: Option<String>,
    icon_text: Option<Label>,
    title: Label,
    group: Option<String>,
}

/// Parse the tail of a `service` or `group` statement.
///
/// Mermaid's grammar is `id (icon | "icon text")? [title]? (in <parent>)` for
/// a service and `id (icon)? [title]? (in <parent>)` for a group, in that
/// fixed order; every part after the id is optional, and a group does not
/// take icon text. The parts are taken one at a time instead of splitting on
/// `" in "`, because a title such as `[Built in Rust]` contains that word.
fn parse_architecture_declaration(
    value: &str,
    entity: ArchitectureEntity,
    groups: &[ArchitectureGroup],
    is_node: &impl Fn(&str) -> bool,
) -> Result<ArchitectureDeclaration, ParseError> {
    let value = value.trim();
    let (id, rest) = architecture_take_identifier(value)
        .ok_or_else(|| ParseError::UnexpectedToken(format!("Architecture {}s require an identifier: {}", entity.name(), value)))?;
    let mut rest = rest.trim_start();
    let mut icon = None;
    let mut icon_text = None;
    if let Some(after) = rest.strip_prefix('(') {
        let (name, after) = after
            .split_once(')')
            .ok_or_else(|| ParseError::UnexpectedToken(format!("Architecture icons require a closing parenthesis: {}", value)))?;
        if !architecture_icon_identifier(name) {
            return Err(ParseError::UnexpectedToken(format!(
                "Architecture icons accept word characters, '-', and ':' only: {}",
                value
            )));
        }
        icon = Some(name.to_string());
        rest = after;
    } else if rest.starts_with('"') || rest.starts_with('\'') {
        let (text, after) = take_quoted_text(rest)
            .ok_or_else(|| ParseError::UnexpectedToken(format!("Architecture icon text requires a closing quote: {}", value)))?;
        if entity == ArchitectureEntity::Group {
            return Err(ParseError::UnexpectedToken(format!(
                "Architecture groups take id(icon)[title], not icon text: {}",
                value
            )));
        }
        // Mermaid treats empty icon text as "no icon", so an empty string is
        // recorded as absent rather than as a blank tile.
        icon_text = (!text.is_empty()).then(|| Label::sanitize(&text));
        rest = after;
    }
    rest = rest.trim_start();
    let title = if let Some(after) = rest.strip_prefix('[') {
        let (title, after) = architecture_take_title(after)
            .ok_or_else(|| ParseError::UnexpectedToken(format!("Architecture titles require a closing bracket: {}", value)))?;
        rest = after;
        Label::sanitize(&title)
    } else {
        Label::default()
    };
    let (parent, rest) = architecture_take_parent(rest)?;
    if !rest.trim().is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Unexpected text after the architecture {} declaration: {}",
            entity.name(),
            value
        )));
    }
    let group = resolve_architecture_parent(parent.as_deref(), groups, is_node, value)?;
    Ok(ArchitectureDeclaration { id: id.to_string(), icon, icon_text, title, group })
}

/// Parse the tail of a `junction` statement: `id` and an optional `in <group>`.
fn parse_architecture_junction(
    value: &str,
    groups: &[ArchitectureGroup],
    is_node: &impl Fn(&str) -> bool,
) -> Result<ArchitectureJunction, ParseError> {
    let value = value.trim();
    let (id, rest) = architecture_take_identifier(value)
        .ok_or_else(|| ParseError::UnexpectedToken(format!("Architecture junctions require an identifier: {}", value)))?;
    let (parent, rest) = architecture_take_parent(rest)?;
    if !rest.trim().is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Unexpected text after the architecture junction declaration: {}",
            value
        )));
    }
    Ok(ArchitectureJunction { id: id.to_string(), group: resolve_architecture_parent(parent.as_deref(), groups, is_node, value)? })
}

/// Take the optional `in <group>` that ends a declaration, returning the
/// parent id and whatever follows it.
fn architecture_take_parent(rest: &str) -> Result<(Option<String>, &str), ParseError> {
    let rest = rest.trim_start();
    let Some(after) = rest.strip_prefix("in") else {
        return Ok((None, rest));
    };
    // `in` is the keyword only when whitespace follows it; otherwise it is the
    // start of some other word and the statement has trailing text.
    if !after.starts_with(char::is_whitespace) {
        return Ok((None, rest));
    }
    let after = after.trim_start();
    let (parent, tail) = after.split_once(char::is_whitespace).unwrap_or((after, ""));
    if !architecture_identifier(parent) {
        return Err(ParseError::UnexpectedToken(format!(
            "Architecture 'in <group>' requires a group identifier: in {}",
            after
        )));
    }
    Ok((Some(parent.to_string()), tail))
}

/// Resolve a declared `in <group>`: the parent must be a group declared
/// earlier, so nesting can never form a cycle and can never place a node
/// inside a service or junction.
fn resolve_architecture_parent(
    parent: Option<&str>,
    groups: &[ArchitectureGroup],
    is_node: &impl Fn(&str) -> bool,
    statement: &str,
) -> Result<Option<String>, ParseError> {
    let Some(parent) = parent else {
        return Ok(None);
    };
    if !groups.iter().any(|group: &ArchitectureGroup| group.id == parent) {
        let reason = if is_node(parent) { "is not a group" } else { "is not declared before use" };
        return Err(ParseError::UnexpectedToken(format!(
            "Architecture 'in {parent}' must name a group declared earlier, but '{parent}' {reason}: {statement}"
        )));
    }
    Ok(Some(parent.to_string()))
}

/// Take an identifier from the start of `value`, returning it and the rest.
fn architecture_take_identifier(value: &str) -> Option<(&str, &str)> {
    let end = value
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_' || character == '-'))
        .unwrap_or(value.len());
    let (id, rest) = value.split_at(end);
    architecture_identifier(id).then_some((id, rest))
}

/// Take a quoted string from the start of `value`, returning its unescaped
/// text and the rest. Mermaid unescapes `\"` and `\'` to the quote they name;
/// every other backslash sequence is kept as written.
fn take_quoted_text(value: &str) -> Option<(String, &str)> {
    let quote = value.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let mut text = String::new();
    let mut characters = value[quote.len_utf8()..].chars();
    while let Some(character) = characters.next() {
        match character {
            '\\' => match characters.next() {
                Some(escaped @ ('"' | '\'')) => text.push(escaped),
                Some(escaped) => {
                    text.push('\\');
                    text.push(escaped);
                }
                None => return None,
            },
            character if character == quote => return Some((text, characters.as_str())),
            character => text.push(character),
        }
    }
    None
}

/// Take the text of a bracketed title, returning it and the rest after `]`.
///
/// A quoted title may contain `]`; Mermaid's converter strips the outer
/// quotes and unescapes `\"`/`\'`. An unquoted title runs to the first `]`.
fn architecture_take_title(value: &str) -> Option<(String, &str)> {
    if value.starts_with('"') || value.starts_with('\'') {
        if let Some((title, rest)) = take_quoted_text(value) {
            return rest.trim_start().strip_prefix(']').map(|after| (title.trim().to_string(), after));
        }
    }
    let end = value.find(']')?;
    let (title, rest) = value.split_at(end);
    Some((title.trim().to_string(), &rest[1..]))
}

/// Parse one relationship by reading its tokens from both ends of the arrow.
///
/// Mermaid's grammar is `ID {group}? :dir (into)? (-- | - title -) (into)?
/// dir: ID {group}?`. Splitting on `--` would not do: an identifier may itself
/// contain `--` (`api--gateway`), so the left end is read up to its port first.
fn parse_architecture_relationship(statement: &str) -> Result<ArchitectureRelationship, ParseError> {
    let syntax = || {
        ParseError::UnexpectedToken(format!(
            "Architecture relationships use id{{group}}?:T|B|L|R (--|-->|<--|<-->|-[title]->) T|B|L|R:id{{group}}? syntax: {statement}"
        ))
    };
    let mut cursor = ArchitectureCursor::new(statement);
    let from = architecture_take_cursor_identifier(&mut cursor).ok_or_else(syntax)?;
    let from_group = cursor.take("{group}");
    if !cursor.take(":") || !cursor.take_port() {
        return Err(syntax());
    }
    // `<--` puts an arrowhead on the left-hand service.
    let arrow_at_source = cursor.take("<");
    cursor.skip_whitespace();
    // `--` is one token; a title sits between two lone dashes.
    let titled = cursor.rest.starts_with('-') && cursor.rest[1..].trim_start().starts_with('[');
    let title = if titled {
        // The title opens right after its bracket: nothing may trim the
        // spaces that can be part of it.
        if !cursor.take_tight("-") {
            return Err(syntax());
        }
        match cursor.rest.strip_prefix('[') {
            Some(rest) => cursor.rest = rest,
            None => return Err(syntax()),
        }
        let title = architecture_take_edge_title(&mut cursor).ok_or_else(syntax)?;
        if !cursor.take("]") || !cursor.take("-") {
            return Err(syntax());
        }
        title
    } else if cursor.rest.starts_with("--") {
        // `--` is one token: its dashes touch.
        cursor.rest = &cursor.rest[2..];
        cursor.skip_whitespace();
        Label::default()
    } else {
        return Err(syntax());
    };
    let arrow_at_target = cursor.take(">");
    if !cursor.take_port() || !cursor.take(":") {
        return Err(syntax());
    }
    let to = architecture_take_cursor_identifier(&mut cursor).ok_or_else(syntax)?;
    let to_group = cursor.take("{group}");
    cursor.skip_whitespace();
    if !cursor.is_empty() {
        return Err(syntax());
    }
    Ok(ArchitectureRelationship { from, to, arrow_at_target, arrow_at_source, title, from_group, to_group })
}

/// A cursor over the tokens of one relationship. Mermaid's lexer hides the
/// whitespace between tokens, so `take` skips it; the two dashes of `--` are
/// one token and must touch.
struct ArchitectureCursor<'a> {
    rest: &'a str,
}

impl<'a> ArchitectureCursor<'a> {
    fn new(statement: &'a str) -> Self {
        Self { rest: statement.trim_start() }
    }

    fn skip_whitespace(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }

    fn take(&mut self, literal: &str) -> bool {
        self.skip_whitespace();
        self.take_tight(literal)
    }

    fn take_tight(&mut self, literal: &str) -> bool {
        match self.rest.strip_prefix(literal) {
            Some(rest) => {
                self.rest = rest.trim_start();
                true
            }
            None => false,
        }
    }

    /// A port letter `T|B|L|R`.
    fn take_port(&mut self) -> bool {
        self.skip_whitespace();
        match self.rest.chars().next() {
            Some(port @ ('T' | 'B' | 'L' | 'R')) => {
                self.rest = &self.rest[port.len_utf8()..];
                self.skip_whitespace();
                true
            }
            _ => false,
        }
    }
}

/// Take an `ID` at the cursor: the word/`-` run that ends on a word character.
/// Trailing dashes are the start of the arrow and stay in the cursor.
fn architecture_take_cursor_identifier(cursor: &mut ArchitectureCursor) -> Option<String> {
    cursor.skip_whitespace();
    let end = cursor
        .rest
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_' || character == '-'))
        .unwrap_or(cursor.rest.len());
    let id = cursor.rest[..end].trim_end_matches('-');
    if !architecture_identifier(id) {
        return None;
    }
    cursor.rest = &cursor.rest[id.len()..];
    Some(id.to_string())
}

/// Take the text of an edge title that follows `-[`, leaving its closing `]`.
///
/// An unquoted title is `[\w ]+`, spaces included. A quoted one may hold any
/// text and must open right after the bracket; Mermaid strips its quotes and
/// unescapes `\"` and `\'`.
fn architecture_take_edge_title(cursor: &mut ArchitectureCursor) -> Option<Label> {
    if cursor.rest.starts_with('"') || cursor.rest.starts_with('\'') {
        let (text, rest) = take_quoted_text(cursor.rest)?;
        cursor.rest = rest.trim_start();
        return cursor.rest.starts_with(']').then(|| Label::sanitize(text.trim()));
    }
    let end = cursor.rest.find(']')?;
    let text = &cursor.rest[..end];
    let plain = !text.is_empty()
        && text.chars().all(|character: char| character.is_ascii_alphanumeric() || character == '_' || character == ' ');
    if !plain {
        return None;
    }
    // The closing `]` is the caller's to take.
    cursor.rest = &cursor.rest[end..];
    Some(Label::sanitize(text.trim()))
}

/// Mermaid's architecture `ID` terminal `[\w]([-\w]*\w)?`: a word character,
/// then word characters or `-`, ending on a word character. `--` inside an
/// identifier is legal; one that ends on a dash is not.
fn architecture_identifier(value: &str) -> bool {
    let is_word = |character: char| character.is_ascii_alphanumeric() || character == '_';
    let mut characters = value.chars();
    matches!(characters.next(), Some(character) if is_word(character))
        && characters.all(|character| is_word(character) || character == '-')
        && value.ends_with(is_word)
}

/// Mermaid's architecture `ARCH_ICON` terminal: `[\w-:]+`, e.g. `cloud`,
/// `disk`, or a prefixed icon set name such as `logos:aws-lambda`.
fn architecture_icon_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character: char| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-' || character == ':'
        })
}

fn split_block_cells(statement: &str) -> Result<Vec<String>, ParseError> {
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut bracket_depth = 0_usize;
    let mut quoted = false;
    for character in statement.chars() {
        match character {
            '"' => {
                quoted = !quoted;
                cell.push(character);
            }
            '[' if !quoted => {
                bracket_depth += 1;
                cell.push(character);
            }
            ']' if !quoted => {
                if bracket_depth == 0 {
                    return Err(ParseError::UnexpectedToken(format!("Unexpected block label delimiter: {}", statement)));
                }
                bracket_depth -= 1;
                cell.push(character);
            }
            character if character.is_whitespace() && bracket_depth == 0 && !quoted => {
                if !cell.is_empty() {
                    cells.push(std::mem::take(&mut cell));
                }
            }
            _ => cell.push(character),
        }
    }
    if bracket_depth != 0 || quoted {
        return Err(ParseError::UnexpectedToken(format!("Unclosed block label: {}", statement)));
    }
    if !cell.is_empty() {
        cells.push(cell);
    }
    Ok(cells)
}

fn parse_treemap_entry(statement: &str) -> Result<(Label, Option<f64>, Option<String>), ParseError> {
    let missing_label = || ParseError::UnexpectedToken(format!("Treemap labels must use double quotes: {statement}"));
    let body = statement.strip_prefix('"').ok_or_else(missing_label)?;
    let mut escape = false;
    let end = body.char_indices().find_map(|(i, c)| {
        if escape { escape = false; return None; }
        if c == '\\' { escape = true; return None; }
        (c == '"').then_some(i)
    }).ok_or_else(missing_label)?;
    if body[..end].trim().is_empty() { return Err(missing_label()); }
    let suffix = body[end + 1..].trim();
    let (value, class) = if let Some((value, class)) = suffix.split_once(":::") {
        let class = class.trim();
        if !block_identifier(class) {
            return Err(ParseError::UnexpectedToken(format!("Invalid Treemap class: {class}")));
        }
        (value.trim(), Some(class.to_owned()))
    } else { (suffix, None) };
    let value = if value.is_empty() { None } else {
        Some(value.strip_prefix(':').and_then(|raw| raw.trim().parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0)
            .ok_or_else(|| ParseError::UnexpectedToken(format!("Treemap leaf values must be positive numbers: {statement}")))?)
    };
    Ok((Label::sanitize(&body[..end].replace("\\\"", "\"")), value, class))
}

// Only the documented leading scalar heading is supported. The general
// accessibility preprocessor strips the header, so verify the original bytes.
fn radar_header_title(input: &str) -> Result<Option<Label>, ParseError> {
    let invalid = || ParseError::UnexpectedToken("Radar frontmatter only supports one non-empty scalar title.".into());
    let mut lines = input.lines().skip_while(|line| {
        let line = line.trim();
        line.is_empty() || line.starts_with("%%")
    });
    if lines.next().map(str::trim) != Some("---") {
        return Ok(None);
    }
    let mut title = None;
    for line in lines {
        let trimmed = line.trim();
        if trimmed == "---" {
            return Ok(title);
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let value = line.strip_prefix("title:").filter(|_| title.is_none()).ok_or_else(invalid)?.trim();
        let value = match value.chars().next() {
            Some(quote @ ('"' | '\'')) => {
                let quoted = value[quote.len_utf8()..].strip_suffix(quote).ok_or_else(invalid)?;
                if quoted.contains(quote) { return Err(invalid()); }
                quoted.trim()
            }
            Some('[' | '{' | '|' | '>' | '&' | '*' | '!' | '#') | None => return Err(invalid()),
            Some(_) => value,
        };
        let label = Label::sanitize(value);
        if label.is_empty() || value.chars().count() > 120 {
            return Err(invalid());
        }
        title = Some(label);
    }
    Err(ParseError::UnexpectedToken("Radar frontmatter is missing its closing delimiter.".into()))
}

fn parse_radar_named_item(statement: &str, kind: &str) -> Result<(String, Label), ParseError> {
    let (id, label) = match statement.split_once("[") {
        Some((id, label)) => {
            let label = label.strip_suffix(']').and_then(|value| value.strip_prefix('"')).and_then(|value| value.strip_suffix('"'))
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Radar {} labels must use id[\"Label\"] syntax: {}", kind, statement)))?;
            (id.trim(), label.to_string())
        }
        None => (statement.trim(), statement.trim().to_string()),
    };
    if !block_identifier(id) {
        return Err(ParseError::UnexpectedToken(format!("Radar {} ids must be identifiers: {}", kind, statement)));
    }
    Ok((id.to_string(), Label::sanitize(&label)))
}

fn parse_radar_bound(value: &str, name: &str) -> Result<f64, ParseError> {
    value.trim().parse::<f64>().ok().filter(|value| value.is_finite())
        .ok_or_else(|| ParseError::UnexpectedToken(format!("Radar {} must be a finite number: {}", name, value)))
}

fn wardley_outside_quotes(line: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut quote = None;
    let mut escaped = false;
    line.char_indices().filter(move |&(index, ch)| {
        if let Some(delimiter) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == delimiter {
                quote = None;
            }
            return false;
        }
        if ch == '"' || (ch == '\'' && line[..index].ends_with('+')) {
            quote = Some(ch);
            return false;
        }
        true
    })
}

fn wardley_without_comment(line: &str) -> &str {
    wardley_outside_quotes(line).find(|&(i, ch)| ch == '%' && line[i..].starts_with("%%"))
        .map_or(line, |(i, _)| line[..i].trim_end())
}

fn wardley_take_note(value: &str) -> Result<WardleyNote, ParseError> {
    let invalid = || ParseError::UnexpectedToken(format!(
        "Wardley notes require text in double quotes and normalized [visibility, evolution] coordinates: {value}"
    ));
    let (text, rest) = value.starts_with('"').then(|| take_quoted_text(value)).flatten().ok_or_else(invalid)?;
    let coordinates = rest.trim().strip_prefix('[').and_then(|r| r.strip_suffix(']')).ok_or_else(invalid)?;
    let (visibility, evolution) = coordinates.split_once(',').filter(|(_, e)| !e.contains(',')).ok_or_else(invalid)?;
    let coordinate = |part: &str| part.trim().parse::<f64>().ok()
        .filter(|value| (0.0..=1.0).contains(value)).ok_or_else(invalid);
    let text = Label::sanitize(&text);
    if text.is_empty() { return Err(invalid()); }
    Ok(WardleyNote { text, x: coordinate(evolution)?, y: coordinate(visibility)? })
}

fn wardley_component_offset(value: &str) -> Result<(&str, Option<WardleyLabelOffset>), ParseError> {
    let split = |text: &str| -> Option<usize> {
        wardley_outside_quotes(text).filter(|&(_, ch)| ch == '[').map(|(i, _)| i)
            .last().filter(|&i| text[..i].trim_end().strip_suffix("label").is_some_and(|prefix| prefix.trim_end().ends_with(']')))
    };
    let Some(bracket) = split(value) else { return Ok((value, None)); };
    let invalid = || ParseError::UnexpectedToken(format!("Wardley label offsets require a finite signed [x, y] pair within ±2048 drawing units: {value}"));
    let prefix = value[..bracket].trim_end().strip_suffix("label").ok_or_else(invalid)?.trim_end();
    if split(prefix).is_some() { return Err(invalid()); }
    let body = value[bracket + 1..].trim().strip_suffix(']').ok_or_else(invalid)?;
    let (x, y) = body.split_once(',').filter(|(_, y)| !y.contains(',')).ok_or_else(invalid)?;
    let number = |raw: &str| raw.trim().parse::<f64>().ok()
        .filter(|n| (-2048.0..=2048.0).contains(n)).ok_or_else(invalid);
    Ok((prefix, Some(WardleyLabelOffset { x: number(x)?, y: number(y)? })))
}

fn wardley_beta_link(line: &str) -> Result<Option<WardleyDependency>, ParseError> {
    use WardleyLinkKind::*;
    const ARROWS: [(&str, WardleyLinkKind); 6] = [
        ("-.->", Dashed), ("-->", Dependency), ("->", Dependency),
        ("+<>", BidirectionalFlow), ("+>", Flow), ("+<", ReverseFlow),
    ];
    let invalid = || ParseError::UnexpectedToken(format!("Invalid Wardley link: {line}"));
    for (i, ch) in wardley_outside_quotes(line) {
        if ch == ';' { break; }
        let tail = &line[i..];
        let mut inline_label = None;
        let (kind, rest) = if let Some(quoted) = tail.strip_prefix("+'") {
            let mut label = String::new();
            let mut chars = quoted.char_indices();
            let mut close = None;
            while let Some((j, ch)) = chars.next() {
                match ch {
                    '\'' => { close = Some(j); break; }
                    '\\' => match chars.next() {
                        Some((_, escaped @ ('\'' | '\\'))) => label.push(escaped),
                        _ => return Err(invalid()),
                    },
                    other => label.push(other),
                }
            }
            let j = close.ok_or_else(invalid)?;
            let arrow = quoted[j + 1..].trim_start();
            let (token, kind) = [("<>", BidirectionalFlow), (">", Flow), ("<", ReverseFlow)]
                .into_iter().find(|(token, _)| arrow.starts_with(token)).ok_or_else(invalid)?;
            inline_label = Some(Label::sanitize(label.trim()));
            (kind, &arrow[token.len()..])
        } else if let Some((token, kind)) = ARROWS.iter().find(|(token, _)| tail.starts_with(token)) {
            (*kind, &tail[token.len()..])
        } else {
            continue;
        };
        let (end, note) = match wardley_outside_quotes(rest).find(|&(_, c)| c == ';') {
            Some((j, _)) => (&rest[..j], Some(rest[j + 1..].trim())),
            None => (rest, None),
        };
        let end = end.trim();
        if end.is_empty() || end.starts_with(['<', '>']) || note.is_some_and(str::is_empty)
            || wardley_outside_quotes(end).any(|(j, _)| end[j..].starts_with("+'")
                || ARROWS.iter().any(|(token, _)| end[j..].starts_with(token))) {
            return Err(invalid());
        }
        let from = wardley_name(&line[..i]); let to = wardley_name(end);
        if from.is_empty() || to.is_empty() { return Err(invalid()); }
        let label = inline_label.or_else(|| note.map(|text| Label::sanitize(text.trim_matches('"'))));
        return Ok(Some(WardleyDependency { from, to, kind: Some(kind), label }));
    }
    Ok(None)
}

fn wardley_name(value: &str) -> String {
    value.trim().trim_matches('"').to_string()
}

fn parse_packet_label(label: &str, statement: &str) -> Result<Label, ParseError> {
    let invalid = || ParseError::UnexpectedToken(format!("Packet labels must use non-empty double quotes: {}", statement));
    let body = label.strip_prefix('"').ok_or_else(invalid)?;
    let mut escaped = false;
    for (i, c) in body.char_indices() {
        if c == '"' && !escaped {
            let rest = body[i + 1..].trim();
            if body[..i].trim().is_empty() || (!rest.is_empty() && !rest.starts_with("%%")) {
                return Err(invalid());
            }
            return Ok(Label::sanitize(&body[..i]));
        }
        escaped = c == '\\' && !escaped;
    }
    Err(invalid())
}

fn parse_venn_named(value: &str, kind: &str) -> Result<(String, Label, Option<f64>), ParseError> {
    let mut quoted = false;
    let mut escaped = false;
    let mut suffix = None;
    for (index, c) in value.char_indices() {
        if c == '"' && !escaped {
            quoted = !quoted;
        } else if c == ':' && !quoted {
            suffix = Some(index);
            break;
        }
        escaped = c == '\\' && !escaped;
    }
    let (value, size) = match suffix {
        Some(i) => {
            let size = value[i + 1..].trim().parse::<f64>().ok()
                .filter(|n| n.is_finite() && *n >= 0.0 && *n <= 1e12)
                .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid Venn {kind} size: {value}")))?;
            (value[..i].trim_end(), Some(size))
        }
        None => (value, None),
    };
    let (id, label) = match value.trim().split_once('[') {
        Some((id, label)) => (id.trim().to_string(), Label::sanitize(label.strip_suffix(']').and_then(|label| label.strip_prefix('"')).and_then(|label| label.strip_suffix('"')).ok_or_else(|| ParseError::UnexpectedToken(format!("Venn {} labels must use id[\"Label\"] syntax: {}", kind, value)))?)),
        // A bare name such as `set A<br/>B` has no explicit id: derive it from
        // the first line of the sanitized label so the name shown on the chart
        // and the name `union` references agree.
        None => {
            let label = Label::sanitize(value);
            let id = label.split('\n').next().unwrap_or_default().trim().to_string();
            (id, label)
        }
    };
    if id.is_empty() || label.trim().is_empty() { return Err(ParseError::UnexpectedToken(format!("Venn {} values cannot be empty: {}", kind, value))); }
    Ok((id, label, size))
}

fn validate_venn_sizes(sets: &[VennSet], unions: &[VennUnion]) -> Result<(), ParseError> {
    if !sets.iter().any(|s| s.size.is_some()) && !unions.iter().any(|u| u.size.is_some()) {
        return Ok(());
    }
    let fail = |message: &str| ParseError::UnexpectedToken(message.to_owned());
    if sets.len() != 2 || unions.len() > 1 {
        return Err(fail("Weighted Venn requires two sets and at most one declared overlap."));
    }
    let (Some(a), Some(b)) = (sets[0].size, sets[1].size) else {
        return Err(fail("Declare both set sizes before using a weighted overlap."));
    };
    let smaller = a.min(b);
    if smaller < 1e-9 || a.max(b) / smaller > 10_000.0 {
        return Err(fail("Weighted Venn requires positive, visibly scaled set sizes (maximum ratio 10,000:1)."));
    }
    if let Some(union) = unions.first() {
        if union.sets.len() != 2 || union.sets[0] == union.sets[1] {
            return Err(fail("A weighted overlap must reference each of the two declared sets once."));
        }
        if !union.size.is_some_and(|n| n <= smaller) {
            return Err(fail("A weighted overlap needs an explicit size between zero and the smaller set size."));
        }
    }
    Ok(())
}

fn parse_swimlane_lane(value: &str) -> Result<(String, Label), ParseError> {
    let value = value.trim();
    let (id, label) = match value.split_once('[') { Some((id, label)) => (id.trim(), label.strip_suffix(']').map(str::trim).filter(|label| !label.is_empty()).ok_or_else(|| ParseError::UnexpectedToken(format!("Swimlane labels require id[Label] syntax: {}", value)))?), None => (value, value) };
    if !block_identifier(id) { return Err(ParseError::UnexpectedToken(format!("Swimlane identifiers must be valid: {}", value))); }
    Ok((id.to_string(), Label::sanitize(label.trim_matches('"'))))
}
fn parse_swimlane_node(value: &str) -> Result<(String, Label), ParseError> {
    let (id, label) = value.split_once('[').ok_or_else(|| ParseError::UnexpectedToken(format!("Swimlane nodes require id[Label] syntax: {}", value)))?;
    let label = label.strip_suffix(']').map(str::trim).filter(|label| !label.is_empty()).ok_or_else(|| ParseError::UnexpectedToken(format!("Swimlane nodes require a non-empty label: {}", value)))?;
    if !block_identifier(id.trim()) { return Err(ParseError::UnexpectedToken(format!("Swimlane node identifiers must be valid: {}", value))); }
    Ok((id.trim().to_string(), Label::sanitize(label.trim_matches('"'))))
}
fn parse_swimlane_edge(value: &str) -> Result<Edge, ParseError> {
    let (from, rest) = value.split_once("-->").ok_or_else(|| ParseError::UnexpectedToken(format!("Swimlane edges require -->: {}", value)))?;
    let (label, to) = match rest.trim().strip_prefix('|') { Some(rest) => { let (label, to) = rest.split_once('|').ok_or_else(|| ParseError::UnexpectedToken(format!("Swimlane edge labels require |label| syntax: {}", value)))?; (Some(Label::sanitize(label.trim())).filter(|label| !label.is_empty()), to.trim()) }, None => (None, rest.trim()) };
    if !block_identifier(from.trim()) || !block_identifier(to) { return Err(ParseError::UnexpectedToken(format!("Swimlane edge nodes must be identifiers: {}", value))); }
    Ok(Edge { from: from.trim().to_string(), to: to.to_string(), style: EdgeStyle::Arrow, label, min_length: 1, start_marker: None, end_marker: None })
}

struct BlockCell {
    id: String,
    label: Label,
    span: usize,
    shape: Option<NodeShape>,
}

fn parse_block_cell(value: &str, canonical: bool) -> Result<BlockCell, ParseError> {
    // Ignore colons inside a quoted label. Only the suffix after its close
    // may be a span, regardless of which delimiters surround the label.
    let (token, span) = if let Some((token, span)) = value.rsplit_once(':').filter(|(_, suffix)| !suffix.contains('"')) {
        let span = span.parse::<usize>().ok().filter(|span| *span > 0)
            .ok_or_else(|| ParseError::UnexpectedToken(format!("Block spans must be positive integers: {}", value)))?;
        (token, span)
    } else {
        (value, 1)
    };
    if token == "space" {
        return Ok(BlockCell { id: String::new(), label: Label::default(), span, shape: None });
    }
    let (id, label, shape) = if let Some((prefix, rest)) = token.split_once('"') {
        let invalid = || ParseError::UnexpectedToken(format!("Invalid block caption or shape: {}", value));
        let (label, suffix) = rest.split_once('"').ok_or_else(invalid)?;
        let (id, open) = prefix.split_at(prefix.find(['[', '(', '{']).ok_or_else(invalid)?);
        let shape = match (open, suffix) {
            ("[", "]") => None,
            _ if !canonical => return Err(invalid()),
            ("(", ")") => Some(NodeShape::Rounded),
            ("([", "])") => Some(NodeShape::Stadium),
            ("[[", "]]") => Some(NodeShape::Subroutine),
            ("[(", ")]") => Some(NodeShape::Cylinder),
            ("((", "))") => Some(NodeShape::Circle),
            ("(((", ")))") => Some(NodeShape::DoubleCircle),
            ("{", "}") => Some(NodeShape::Diamond),
            ("{{", "}}") => Some(NodeShape::Hexagon),
            _ => return Err(invalid()),
        };
        (id, label, shape)
    } else {
        (token, token, None)
    };
    if !block_identifier(id) || label.is_empty() {
        return Err(ParseError::UnexpectedToken(format!("Block ids must be identifiers and labels non-empty: {}", value)));
    }
    Ok(BlockCell { id: id.to_string(), label: Label::sanitize(label), span, shape })
}

fn block_arrow_caption(statement: &str) -> Option<(&str, &str, &str)> {
    let (before, after) = statement.split_once('"')?;
    let (caption, end) = after.split_once('"')?;
    let from = before.trim_end().strip_suffix("--")?.trim();
    let to = end.trim_start().strip_prefix("-->")?.trim();
    (block_identifier(from) && block_identifier(to) && !caption.trim().is_empty())
        .then_some((from, caption, to))
}

fn block_caption_at(line: &[String], word: usize) -> Option<(usize, BlockRelationship)> {
    if !line[word].contains("--") && !line.get(word + 1).is_some_and(|s| s.starts_with("--")) {
        return None;
    }
    // Longest possible tokenization: A | -- | "caption" | --> | B.
    for end in word + 1..=line.len().min(word + 5) {
        let statement = line[word..end].join(" ");
        if let Some((from, caption, to)) = block_arrow_caption(&statement) {
            return Some((end, BlockRelationship {
                from: from.to_owned(),
                to: to.to_owned(),
                arrow_at_target: true,
                label: Some(Label::sanitize(caption)),
            }));
        }
    }
    None
}

fn parse_block_relationship(statement: &str) -> Result<BlockRelationship, ParseError> {
    let (from, to, arrow_at_target) = if let Some((from, to)) = statement.split_once("-->") {
        (from, to, true)
    } else if let Some((from, to)) = statement.split_once("--") {
        (from, to, false)
    } else {
        return Err(ParseError::UnexpectedToken(format!("Block relationships require -- or --> syntax: {}", statement)));
    };
    let from = from.trim();
    let to = to.trim();
    if !block_identifier(from) || !block_identifier(to) {
        return Err(ParseError::UnexpectedToken(format!("Block relationships require declared block identifiers: {}", statement)));
    }
    Ok(BlockRelationship { from: from.to_string(), to: to.to_string(), arrow_at_target, label: None })
}

struct ParsedBlockGrid {
    columns: usize,
    blocks: Vec<Block>,
}

struct ParsedBlockComposite {
    id: String,
    label: Label,
    span: usize,
}

/// Where the parser is in a block document: the line, and the word within it.
struct BlockPosition {
    line: usize,
    word: usize,
}

/// Place a leaf, spacer or composite without splitting a span or overflowing.
fn place_block_span(
    columns: Option<usize>,
    flow: bool,
    span: usize,
    row: &mut usize,
    column: &mut usize,
) -> Result<(), ParseError> {
    if let Some(width) = columns {
        if span > width {
            return Err(ParseError::UnexpectedToken(format!("Block row exceeds {} columns.", width)));
        }
        if flow && *column > width - span {
            *row += 1;
            *column = 0;
        }
    }
    if column.checked_add(span).is_none() {
        return Err(ParseError::UnexpectedToken("Block row is too wide.".to_string()));
    }
    Ok(())
}

/// Parse one block grid: the root document, or a composite's nested document.
///
/// A canonical grid flows across lines and wraps at its declared width.
/// Keep the older line-based contract for existing block-beta documents. A
/// composite may open and close anywhere on a line: it takes the words up to
/// its matching `end` as its own document, occupies one slot in the row where
/// it opened, and whatever follows its `end` on the closing line continues
/// that row. `columns N` (or `columns auto`) may appear once before any block;
/// without it the widest row defines the grid width.
fn parse_block_grid(
    words: &[Vec<String>],
    position: &mut BlockPosition,
    relationships: &mut Vec<BlockRelationship>,
    nested: bool,
    flow: bool,
) -> Result<ParsedBlockGrid, ParseError> {
    let mut declared_columns: Option<usize> = None;
    let mut blocks: Vec<Block> = Vec::new();
    let mut row = 0_usize;
    let mut column = 0_usize;
    let mut widest_row = 0_usize;
    'grid: loop {
        let line = words.get(position.line);
        // The line, and the word in it, are read again on every step: a
        // composite returns on the line that closed it, which is not the
        // line it was opened on.
        let Some(word) = line.and_then(|line| line.get(position.word)) else {
            if line.is_none() {
                if nested {
                    return Err(ParseError::UnexpectedToken(
                        "Nested blocks must be closed with 'end'.".to_string(),
                    ));
                }
                break 'grid;
            }
            // The line is exhausted; a line that placed nothing (a relationship,
            // or a lone `end`) leaves the row open for the next one.
            position.line += 1;
            position.word = 0;
            if !flow && column > 0 {
                row += 1;
                column = 0;
            }
            continue;
        };
        // `columns N` / `columns auto` names the grid width; a word
        // `columns` that is not followed by a width is an ordinary cell.
        if word == "columns" {
            if let Some(width) = line.and_then(|line| line.get(position.word + 1))
                .filter(|width| *width == "auto" || width.parse::<usize>().is_ok())
            {
                if declared_columns.is_some() || !blocks.is_empty() {
                    return Err(ParseError::UnexpectedToken(
                        "Block diagrams allow one columns declaration before blocks.".to_string(),
                    ));
                }
                let parsed = if width == "auto" {
                    None
                } else {
                    Some(width.parse::<usize>().ok().filter(|value| *value > 0).ok_or_else(|| {
                        ParseError::UnexpectedToken(format!(
                            "Block columns must be a positive integer: columns {}",
                            width
                        ))
                    })?)
                };
                declared_columns = parsed;
                position.word += 2;
                continue;
            }
        }
        if word == "block" || word.starts_with("block:") {
            let header = parse_block_composite(word)?;
            position.word += 1;
            let inner = parse_block_grid(words, position, relationships, true, flow)?;
            if inner.blocks.is_empty() {
                return Err(ParseError::UnexpectedToken(format!(
                    "Nested blocks must contain at least one block: {}",
                    word
                )));
            }
            place_block_span(declared_columns, flow, header.span, &mut row, &mut column)?;
            blocks.push(Block {
                id: header.id,
                label: header.label,
                shape: None,
                span: header.span,
                row,
                column,
                children: inner.blocks,
                columns: inner.columns,
            });
            column += header.span;
            widest_row = widest_row.max(column);
            // `position` now sits just past the `end`, on the line that
            // closed the composite; that line still belongs to this row.
            continue;
        }
        if word == "end" {
            if nested {
                position.word += 1;
                break 'grid;
            }
            return Err(ParseError::UnexpectedToken(
                "Block diagrams cannot contain 'end' without an open nested block.".to_string(),
            ));
        }
        if flow {
            if let Some((end, edge)) = line.and_then(|line| block_caption_at(line, position.word)) {
                relationships.push(edge);
                position.word = end;
                continue;
            }
        }
        if let Some(end) = line.and_then(|line| block_relationship_end(line, position.word)) {
            let statement = line.unwrap()[position.word..end].join(" ");
            relationships.push(parse_block_relationship(&statement)?);
            position.word = end;
            continue;
        }
        let BlockCell { id, label, span, shape } = parse_block_cell(word, flow)?;
        place_block_span(declared_columns, flow, span, &mut row, &mut column)?;
        if !id.is_empty() {
            blocks.push(Block {
                id,
                shape,
                label,
                span,
                row,
                column,
                children: Vec::new(),
                columns: 0,
            });
        }
        column += span;
        widest_row = widest_row.max(column);
        position.word += 1;
    }
    if let Some(declared) = declared_columns {
        if widest_row > declared {
            return Err(ParseError::UnexpectedToken(format!(
                "Block row exceeds {} columns.",
                declared
            )));
        }
    }
    Ok(ParsedBlockGrid {
        columns: declared_columns.unwrap_or(widest_row.max(1)),
        blocks,
    })
}

/// Where the relationship that starts at `word` ends, as an exclusive word
/// index; `None` when no relationship starts there.
///
/// A relationship is three words — `a --> b`, with the arrow as its own word
/// and a label keeping its spaces — or one, `a-->b`. The word before an arrow
/// is its left end. What follows is separate: a cell, or `end`.
fn block_relationship_end(line: &[String], word: usize) -> Option<usize> {
    let has_link = |token: &String| token.split('"').next().unwrap_or_default().contains("--");
    let arrow_follows = line.get(word + 1).is_some_and(has_link);
    if !has_link(&line[word]) && !arrow_follows {
        return None;
    }
    Some(if arrow_follows { (word + 3).min(line.len()) } else { word + 1 })
}

/// Parse a composite header: the anonymous `block` opener, or
/// `block:id` / `block:id["Label"]` / `block:id:span` /
/// `block:id["Label"]:span`.
fn parse_block_composite(statement: &str) -> Result<ParsedBlockComposite, ParseError> {
    if statement == "block" {
        return Ok(ParsedBlockComposite {
            id: String::new(),
            label: Label::default(),
            span: 1,
        });
    }
    let rest = statement.strip_prefix("block:").ok_or_else(|| {
        ParseError::UnexpectedToken(format!("Nested blocks require block:id syntax: {}", statement))
    })?;
    let (id, label, span_text) = if let Some(open) = rest.find('[') {
        let id = &rest[..open];
        let tail = rest[open..].strip_prefix("[\"").ok_or_else(|| {
            ParseError::UnexpectedToken(format!("Nested block labels require block:id[\"Label\"] syntax: {}", statement))
        })?;
        let (label, after) = tail.split_once("\"]").ok_or_else(|| {
            ParseError::UnexpectedToken(format!("Nested block labels require block:id[\"Label\"] syntax: {}", statement))
        })?;
        let span_text = if after.is_empty() {
            None
        } else {
            Some(after.strip_prefix(':').ok_or_else(|| {
                ParseError::UnexpectedToken(format!(
                    "Nested block headers support block:id[:span] and block:id[\"Label\"][:span]: {}",
                    statement
                ))
            })?)
        };
        (id, Label::sanitize(label), span_text)
    } else if let Some((id, span_text)) = rest.split_once(':') {
        (id, Label::default(), Some(span_text))
    } else {
        (rest, Label::default(), None)
    };
    if !block_identifier(id) {
        return Err(ParseError::UnexpectedToken(format!(
            "Nested block ids must be identifiers: {}",
            statement
        )));
    }
    if label.is_empty() && statement.contains('[') {
        return Err(ParseError::UnexpectedToken(format!(
            "Nested block labels must be non-empty: {}",
            statement
        )));
    }
    let span = match span_text {
        None => 1,
        Some(value) => value
            .parse::<usize>()
            .ok()
            .filter(|span| *span > 0)
            .ok_or_else(|| {
                ParseError::UnexpectedToken(format!(
                    "Nested block spans must be positive integers: {}",
                    statement
                ))
            })?,
    };
    Ok(ParsedBlockComposite {
        id: id.to_string(),
        label,
        span,
    })
}

/// Flatten every declared block id so relationships can reference cells at any
/// nesting depth, and reject duplicates across the whole tree.
fn collect_block_ids(blocks: &[Block], ids: &mut Vec<String>) -> Result<(), ParseError> {
    for block in blocks {
        if !block.id.is_empty() {
            if ids.iter().any(|known| known == &block.id) {
                return Err(ParseError::UnexpectedToken(format!(
                    "Duplicate block id: {}",
                    block.id
                )));
            }
            ids.push(block.id.clone());
        }
        collect_block_ids(&block.children, ids)?;
    }
    Ok(())
}

fn block_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    matches!(characters.next(), Some(character) if character.is_ascii_alphabetic() || character == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// Kanban ids are more permissive than block ids: AI-authored boards use
/// non-ASCII (e.g. CJK) identifiers. Any alphanumeric (Unicode) run is accepted,
/// with `_`/`-` as separators.
fn kanban_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    matches!(characters.next(), Some(character) if character.is_alphanumeric() || character == '_')
        && characters.all(|character| character.is_alphanumeric() || character == '_' || character == '-')
}

/// Split a trailing `@{ key: value, ... }` metadata block, returning the
/// ticket id when one is declared. Unknown keys are rejected.
/// Split a `task[X]@{ ... }` statement into the base statement, the ticket
/// id, and a combined subtitle from the appearance keys (`assigned` /
/// `priority`). Unknown keys are ignored here and warned about by the TS
/// analyzer, keeping degradation over hard failure.
fn split_kanban_metadata(statement: &str) -> Result<(&str, Option<String>, Option<Label>), ParseError> {
    let Some(at) = statement.find("@{") else {
        return Ok((statement, None, None));
    };
    let base = statement[..at].trim_end();
    let body = &statement[at + 2..];
    let body = body.strip_suffix('}').ok_or_else(|| {
        ParseError::UnexpectedToken(format!("Kanban metadata must close its braces: {}", statement))
    })?;
    let mut ticket = None;
    let mut subtitle_parts: Vec<Label> = Vec::new();
    for field in body.split(',') {
        let field = field.trim();
        if field.is_empty() {
            continue;
        }
        let (key, value) = field.split_once(':').ok_or_else(|| {
            ParseError::UnexpectedToken(format!(
                "Kanban metadata requires key: value pairs: {}", field
            ))
        })?;
        let value = value.trim().trim_matches('"');
        match key.trim() {
            "ticket" => ticket = Some(value.to_string()),
            "assigned" => subtitle_parts.push(Label::sanitize(&format!("@{}", value))),
            "priority" => subtitle_parts.push(Label::sanitize(&format!("!{}", value))),
            _ => {}
        }
    }
    let subtitle = (!subtitle_parts.is_empty()).then(|| Label::join(&subtitle_parts, " \u{b7} "));
    Ok((base, ticket, subtitle))
}

fn parse_kanban_item(statement: &str, prefix: &str, index: usize) -> Result<(String, Label), ParseError> {
    if let Some(label) = statement.strip_prefix('[').and_then(|value| value.strip_suffix(']')) {
        if label.trim().is_empty() {
            return Err(ParseError::UnexpectedToken(format!("Kanban labels cannot be empty: {}", statement)));
        }
        return Ok((format!("{}-{}", prefix, index), Label::sanitize(label.trim())));
    }
    if let Some((id, label)) = statement.split_once('[') {
        let label = label.strip_suffix(']').ok_or_else(|| ParseError::UnexpectedToken(format!("Kanban labels require id[Label] syntax: {}", statement)))?;
        if !kanban_identifier(id) || label.trim().is_empty() {
            return Err(ParseError::UnexpectedToken(format!("Kanban ids must be identifiers and labels non-empty: {}", statement)));
        }
        return Ok((id.to_string(), Label::sanitize(label.trim())));
    }
    if statement.trim().is_empty() {
        return Err(ParseError::UnexpectedToken("Kanban labels cannot be empty.".to_string()));
    }
    Ok((format!("{}-{}", prefix, index), Label::sanitize(statement.trim())))
}

fn requirement_first_token(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    let end = if let Some(quoted) = text.strip_prefix('"') {
        quoted.find('"')? + 2
    } else {
        text.find(char::is_whitespace).unwrap_or(text.len())
    };
    let (token, rest) = text.split_at(end);
    (!token.is_empty()).then(|| (token, rest.trim_start()))
}

fn requirement_text(text: &str) -> Result<Label, ParseError> {
    let raw = if let Some(quoted) = text.strip_prefix('"') {
        quoted.strip_suffix('"')
            .ok_or_else(|| ParseError::UnexpectedToken(format!("Unclosed requirement text: {text}")))?
    } else {
        text
    };
    let label = Label::sanitize(raw);
    if label.is_empty() {
        return Err(ParseError::UnexpectedToken("Requirement property cannot be empty".to_string()));
    }
    Ok(label)
}

fn requirement_name(text: &str) -> Result<Label, ParseError> {
    let (token, rest) = requirement_first_token(text)
        .ok_or_else(|| ParseError::UnexpectedToken(format!("Invalid requirement name: {text}")))?;
    if !rest.is_empty() ||
        (!token.starts_with('"') && !token.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))) {
        return Err(ParseError::UnexpectedToken(format!("Invalid requirement name: {text}")));
    }
    requirement_text(token)
}

/// Iterate the body lines after the diagram header: skips leading blank and
/// `%%` lines, then the header line itself. Family parsers use this instead
/// of a blind `lines().skip(1)` so front-matter-blanked, directive-prefixed,
/// or blank-prefixed sources land on the real body. On sources whose first
/// meaningful line is not the header the behavior is unchanged from before
/// only when the header is that first meaningful line — which the dispatch
/// in [`Parser::parse`] guarantees.
fn body_lines(input: &str) -> impl Iterator<Item = &str> {
    let mut lines = input.lines().peekable();
    while let Some(line) = lines.peek() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            lines.next();
            continue;
        }
        break;
    }
    lines.next();
    lines
}

pub fn parse_input(input: &str) -> Result<DiagramAst, ParseError> {
    let stripped = crate::accessibility::strip_accessibility(input);
    let source = strip_leading_comment_lines(&stripped);
    let header = source.lines().next().map(str::trim);
    if matches!(header, Some("railroad-ebnf-beta" | "railroad-peg-beta" | "railroad-abnf-beta" | "railroad-beta")) {
        return Ok(DiagramAst::Railroad(crate::railroad::parse(&source)?));
    }
    let mut parser = Parser::new(&source);
    let mut diagram = if header.is_some_and(|h| h.starts_with("gitGraph")) {
        let name = crate::gitgraph_config::primary(input)?;
        parser.parse_gitgraph(name.as_deref().unwrap_or("main"))?
    } else { parser.parse()? };
    if let DiagramAst::DirectoryTree(chart) = &mut diagram {
        crate::treeview::configure(chart, input)?;
    }
    if let DiagramAst::Treemap(chart) = &mut diagram {
        chart.options = crate::treemap_config::read(input)?;
    }
    if let DiagramAst::Quadrant(chart) = &mut diagram {
        chart.options = crate::quadrant_config::read(input)?;
    }
    if let DiagramAst::Radar(chart) = &mut diagram {
        if let Some(title) = radar_header_title(input)? {
            if !chart.title.is_empty() {
                return Err(ParseError::UnexpectedToken("Radar title must be declared once.".into()));
            }
            chart.title = title;
        }
    }
    if let DiagramAst::Packet(chart) = &mut diagram {
        let (title, options) = crate::packet_config::read(input)?;
        if let Some(title) = title {
            if !chart.title.is_empty() {
                return Err(ParseError::UnexpectedToken("Packet title must be declared once.".to_string()));
            }
            chart.title = title;
        }
        crate::packet_config::check_size(&chart.fields, options.as_ref())?;
        chart.options = options;
    }
    Ok(diagram)
}

/// Remove leading blank and `%%` comment/directive lines so the diagram
/// header is the first line. Mermaid allows front matter and `%%{init}%%`
/// before the header, but the header dispatch and family parsers require the
/// header up front. Sources with leading directives report parse-error line
/// numbers relative to the stripped header.
fn strip_leading_comment_lines(input: &str) -> String {
    let mut consumed = 0_usize;
    for chunk in input.split_inclusive('\n') {
        let trimmed = chunk.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            consumed += chunk.len();
        } else {
            break;
        }
    }
    if consumed == 0 {
        return input.to_string();
    }
    input[consumed..].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn test_parse_simple_flowchart() {
        let ast = parse("graph TD\n  A-->B").unwrap();
        match ast {
            DiagramAst::Flowchart(fc) => {
                assert_eq!(fc.nodes.len(), 2);
                assert_eq!(fc.edges.len(), 1);
            }
            _ => panic!("Expected Flowchart"),
        }
    }

    #[test]
    fn test_parse_node_shapes() {
        let ast = parse("graph TD\n  A[Rect]-->B(Rounded)").unwrap();
        match ast {
            DiagramAst::Flowchart(fc) => {
                assert_eq!(fc.nodes[0].shape, NodeShape::Rect);
                assert_eq!(fc.nodes[1].shape, NodeShape::Rounded);
            }
            _ => panic!("Expected Flowchart"),
        }
    }

    #[test]
    fn test_parse_edge_with_label() {
        let ast = parse("graph TD\n  A-->|yes|B").unwrap();
        match ast {
            DiagramAst::Flowchart(fc) => {
                assert_eq!(fc.edges[0].label.as_deref(), Some("yes"));
            }
            _ => panic!("Expected Flowchart"),
        }
    }

    #[test]
    fn test_parse_invalid_syntax() {
        assert!(parse("not a diagram").is_err());
    }

    #[test]
    fn test_parse_empty_flowchart() {
        let ast = parse("graph TD").unwrap();
        match ast {
            DiagramAst::Flowchart(fc) => {
                assert!(fc.nodes.is_empty());
                assert!(fc.edges.is_empty());
            }
            _ => panic!("Expected Flowchart"),
        }
    }

    #[test]
    fn test_parse_directions() {
        let td = parse("graph TD\n  A-->B").unwrap();
        let lr = parse("graph LR\n  A-->B").unwrap();
        match (td, lr) {
            (DiagramAst::Flowchart(fc_td), DiagramAst::Flowchart(fc_lr)) => {
                assert_eq!(fc_td.direction, FlowDirection::TD);
                assert_eq!(fc_lr.direction, FlowDirection::LR);
            }
            _ => panic!("Expected Flowchart"),
        }
    }

    #[test]
    fn test_parse_directives_and_front_matter_in_both_orders() {
        // Directive first, front matter second.
        let a = parse("%%{init: {}}%%\n---\ntitle: T\n---\npie\n  \"a\": 1\n  \"b\": 2").unwrap();
        assert!(matches!(a, DiagramAst::Pie(_)));
        // Front matter first, directive second.
        let b = parse("---\ntitle: T\n---\n%%{init: {}}%%\npie\n  \"a\": 1\n  \"b\": 2").unwrap();
        assert!(matches!(b, DiagramAst::Pie(_)));
    }

    #[test]
    fn test_mid_document_front_matter_delimiter_is_not_swallowed() {
        // A `---` line after real content must reach the diagram parser
        // instead of being consumed as front matter by accessibility.
        let result = parse("pie\n---\n  \"a\": 1");
        assert!(result.is_err());
        let message = format!("{}", result.err().unwrap());
        assert!(message.contains("Invalid Pie slice"), "unexpected error: {message}");
    }

    #[test]
    fn test_parse_leading_blank_lines_and_front_matter() {
        // Leading blank lines must not break the flowchart keyword fallback.
        let flowchart = parse("\n\ngraph TD\n  A-->B").unwrap();
        assert!(matches!(flowchart, DiagramAst::Flowchart(_)));
        // Front matter + line-based families: body parsers land on the header.
        let journey = parse("---\ntitle: T\n---\njourney\n  section S\n  Task: 5: A").unwrap();
        assert!(matches!(journey, DiagramAst::UserJourney(_)));
        let timeline = parse("---\ntitle: T\n---\ntimeline\n  2020: A").unwrap();
        assert!(matches!(timeline, DiagramAst::Timeline(_)));
    }

    #[test]
    fn test_parse_sequence_rect_rejects_signed_channels() {
        assert!(parse("sequenceDiagram\n  A->>B: hi\n  rect rgb(+10, 20, 30)\n    A->>B: x\n  end").is_err());
        assert!(parse("sequenceDiagram\n  A->>B: hi\n  rect rgba(+0, 0, 255, .5)\n    A->>B: x\n  end").is_err());
        assert!(parse("sequenceDiagram\n  A->>B: hi\n  rect rgba(0, 0, 255, 1e0)\n    A->>B: x\n  end").is_err());
        // Plain decimal alpha stays supported.
        let ok = parse("sequenceDiagram\n  A->>B: hi\n  rect rgba(0, 0, 255, .5)\n    A->>B: x\n  end").unwrap();
        assert!(matches!(ok, DiagramAst::Sequence(_)));
    }

    #[test]
    fn test_parse_leading_init_directives() {
        // %%{init}%% directives and comments before the header must not break
        // dispatch or the `lines().skip(1)` family parsers.
        let pie = parse("%%{init: {'theme': 'dark'}}%%\npie\n  \"A\" : 1\n  \"B\" : 2").unwrap();
        assert!(matches!(pie, DiagramAst::Pie(_)));
        let gantt = parse("%% note\n%%{init: {}}%%\ngantt\n  dateFormat X\n  section S\n  T : 0, 1d").unwrap();
        assert!(matches!(gantt, DiagramAst::Gantt(_)));
        let flowchart = parse("%%{init}%%\ngraph TD\n  A-->B").unwrap();
        assert!(matches!(flowchart, DiagramAst::Flowchart(_)));
    }

    #[test]
    fn test_parse_pie_header_forms() {
        let show_data = parse("pie showData\n  \"A\" : 2\n  \"B\" : 3").unwrap();
        match show_data {
            DiagramAst::Pie(pie) => {
                assert!(pie.show_data);
                assert_eq!(pie.slices.len(), 2);
            }
            _ => panic!("Expected Pie"),
        }
        let combined = parse("pie showData title Migration\n  \"Done\" : 6\n  \"Todo\" : 4").unwrap();
        match combined {
            DiagramAst::Pie(pie) => {
                assert!(pie.show_data);
                assert_eq!(pie.title, "Migration");
            }
            _ => panic!("Expected Pie"),
        }
        let standalone = parse("pie\n  title Migration\n  \"Done\" : 6\n  \"Todo\" : 4").unwrap();
        match standalone {
            DiagramAst::Pie(pie) => assert_eq!(pie.title, "Migration"),
            _ => panic!("Expected Pie"),
        }
    }

    #[test]
    fn test_parse_gantt_unix_date_formats() {
        let seconds = parse("gantt\n  dateFormat X\n  section S\n  Task : 1700000000, 2d").unwrap();
        match seconds {
            DiagramAst::Gantt(gantt) => {
                assert!(matches!(gantt.tasks[0].start, GanttStart::Date { ref date } if date == "2023-11-14"));
            }
            _ => panic!("Expected Gantt"),
        }
        let millis = parse("gantt\n  dateFormat x\n  section S\n  Task : 1700000000000, 1d").unwrap();
        match millis {
            DiagramAst::Gantt(gantt) => {
                assert!(matches!(gantt.tasks[0].start, GanttStart::Date { ref date } if date == "2023-11-14"));
            }
            _ => panic!("Expected Gantt"),
        }
        let alias = parse("gantt\n  dateFormat unix\n  section S\n  Task : 0, 1d").unwrap();
        match alias {
            DiagramAst::Gantt(gantt) => {
                assert!(matches!(gantt.tasks[0].start, GanttStart::Date { ref date } if date == "1970-01-01"));
            }
            _ => panic!("Expected Gantt"),
        }
        assert!(parse("gantt\n  dateFormat X\n  section S\n  Task : not-a-number, 1d").is_err());
    }

    #[test]
    fn test_parse_sequence_rect_rgba() {
        let ast = parse("sequenceDiagram\n  A->>B: hi\n  rect rgba(0, 0, 255, 0.2)\n    A->>B: inside\n  end").unwrap();
        match ast {
            DiagramAst::Sequence(seq) => {
                assert!(seq.events.iter().any(|event| matches!(event, SequenceEvent::BlockStart { color: Some(color), .. } if color == "rgba(0, 0, 255, 0.2)")));
            }
            _ => panic!("Expected Sequence"),
        }
        assert!(parse("sequenceDiagram\n  A->>B: hi\n  rect rgba(0, 0, 300, 0.2)\n    A->>B: x\n  end").is_err());
        assert!(parse("sequenceDiagram\n  A->>B: hi\n  rect rgba(0, 0, 255, 2)\n    A->>B: x\n  end").is_err());
    }

    #[test]
    fn test_parse_quadrant_point_styles() {
        let direct = parse("quadrantChart\n  x-axis L --> H\n  y-axis L --> H\n  Point D: [0.6, 0.3] radius: 15, color: #00ff0f, stroke-color: #10f0f0, stroke-width: 5px").unwrap();
        match direct {
            DiagramAst::Quadrant(chart) => {
                assert_eq!(chart.points[0].radius, Some(15.0));
                assert_eq!(chart.points[0].fill_color.as_deref(), Some("#00ff0f"));
                assert_eq!(chart.points[0].stroke_color.as_deref(), Some("#10f0f0"));
                assert_eq!(chart.points[0].stroke_width, Some(5.0));
            }
            _ => panic!("Expected Quadrant"),
        }
        let classes = parse("quadrantChart\n  x-axis L --> H\n  y-axis L --> H\n  Point A:::c1: [0.9, 0.0]\n  Point B:::c1: [0.8, 0.1] radius: 7\n  classDef c1 color: #109060, radius: 10").unwrap();
        match classes {
            DiagramAst::Quadrant(chart) => {
                assert_eq!(chart.points[0].fill_color.as_deref(), Some("#109060"));
                assert_eq!(chart.points[0].radius, Some(10.0));
                // Direct radius overrides the class radius.
                assert_eq!(chart.points[1].radius, Some(7.0));
                assert_eq!(chart.points[1].fill_color.as_deref(), Some("#109060"));
            }
            _ => panic!("Expected Quadrant"),
        }
        assert!(parse("quadrantChart\n  x-axis L --> H\n  y-axis L --> H\n  Point A:::missing: [0.9, 0.0]").is_err());
    }

    #[test]
    fn test_parse_radar_graticule_and_ticks() {
        let shaped = parse("radar-beta\n  graticule polygon\n  ticks 3\n  axis a, b, c\n  curve k { 1, 2, 3 }").unwrap();
        match shaped {
            DiagramAst::Radar(radar) => {
                assert_eq!(radar.graticule, RadarGraticule::Polygon);
                assert_eq!(radar.ticks, 3);
            }
            _ => panic!("Expected Radar"),
        }
        let defaults = parse("radar-beta\n  axis a, b, c\n  curve k { 1, 2, 3 }").unwrap();
        match defaults {
            DiagramAst::Radar(radar) => {
                assert_eq!(radar.graticule, RadarGraticule::Circle);
                assert_eq!(radar.ticks, 5);
            }
            _ => panic!("Expected Radar"),
        }
        assert!(parse("radar-beta\n  graticule spiral\n  axis a, b, c\n  curve k { 1, 2, 3 }").is_err());
    }

    #[test]
    fn test_parse_xychart_horizontal_titles_and_auto_ranges() {
        let horizontal = parse("xychart-beta horizontal\n  x-axis [a, b]\n  y-axis 0 --> 10\n  bar [4, 8]").unwrap();
        match horizontal {
            DiagramAst::XyChart(chart) => assert!(chart.horizontal),
            _ => panic!("Expected XyChart"),
        }
        let titled = parse("xychart-beta\n  x-axis \"Months\" [a, b]\n  y-axis \"Money\" 0 --> 10\n  bar [1, 2]").unwrap();
        match titled {
            DiagramAst::XyChart(chart) => {
                assert_eq!(chart.x_title, "Months");
                assert_eq!(chart.y_title, "Money");
            }
            _ => panic!("Expected XyChart"),
        }
        let unquoted = parse("xychart-beta\n  x-axis Months 0 --> 10\n  y-axis Money 0 --> 10\n  bar [1, 2]").unwrap();
        match unquoted {
            DiagramAst::XyChart(chart) => {
                assert_eq!(chart.x_title, "Months");
                assert_eq!(chart.y_title, "Money");
            }
            _ => panic!("Expected XyChart"),
        }
        let auto = parse("xychart-beta\n  line [2.3, 45, .98]").unwrap();
        match auto {
            DiagramAst::XyChart(chart) => {
                assert_eq!(chart.x_labels, vec!["1".to_string(), "2".to_string(), "3".to_string()]);
                assert_eq!(chart.y_min, 0.0);
                assert_eq!(chart.y_max, 45.0);
            }
            _ => panic!("Expected XyChart"),
        }
    }
}
fn parse_sequence_participant(statement: &str) -> Result<Option<SequenceParticipant>, ParseError> {
    let Some((kind, declaration)) = statement.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    let kind = match kind.to_ascii_lowercase().as_str() {
        "participant" => SequenceParticipantKind::Participant,
        "actor" => SequenceParticipantKind::Actor,
        _ => return Ok(None),
    };
    let declaration = declaration.trim();
    let (id, label) = split_sequence_participant_alias(declaration);
    if id.is_empty() || label.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Invalid sequence participant declaration: {}",
            statement
        )));
    }
    Ok(Some(SequenceParticipant {
        id: id.to_string(),
        label: Label::sanitize(label),
        kind,
    }))
}

fn split_sequence_participant_alias(declaration: &str) -> (&str, &str) {
    let lowercase = declaration.to_ascii_lowercase();
    if let Some(alias_start) = lowercase.find(" as ") {
        let id = declaration[..alias_start].trim();
        let label = declaration[alias_start + 4..].trim();
        let label = label
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
            .unwrap_or(label);
        return (id, label);
    }
    let declaration = declaration.trim();
    (declaration, declaration)
}

fn upsert_sequence_participant(participants: &mut Vec<SequenceParticipant>, participant: SequenceParticipant) {
    if let Some(existing) = participants.iter_mut().find(|existing| existing.id == participant.id) {
        *existing = participant;
    } else {
        participants.push(participant);
    }
}

fn add_inferred_sequence_participant(participants: &mut Vec<SequenceParticipant>, id: &str) {
    if participants.iter().all(|participant| participant.id != id) {
        participants.push(SequenceParticipant {
            id: id.to_string(),
            label: Label::sanitize(id),
            kind: SequenceParticipantKind::Participant,
        });
    }
}

fn open_sequence_activation(activations: &mut std::collections::HashMap<String, usize>, participant: &str) {
    *activations.entry(participant.to_string()).or_default() += 1;
}

fn close_sequence_activation(
    activations: &mut std::collections::HashMap<String, usize>,
    participant: &str,
    statement: &str,
) -> Result<(), ParseError> {
    let Some(depth) = activations.get_mut(participant) else {
        return Err(ParseError::UnexpectedToken(format!(
            "Sequence deactivation has no open activation: {}",
            statement
        )));
    };
    *depth -= 1;
    if *depth == 0 {
        activations.remove(participant);
    }
    Ok(())
}

struct SequenceNote {
    placement: SequenceNotePlacement,
    participants: Vec<String>,
    text: Label,
}

impl SequenceNote {
    fn into_event(self) -> SequenceEvent {
        SequenceEvent::Note {
            placement: self.placement,
            participants: self.participants,
            text: self.text,
        }
    }
}

struct SequenceActivation {
    participant: String,
    active: bool,
}

fn parse_sequence_note(statement: &str) -> Result<Option<SequenceNote>, ParseError> {
    let Some((prefix, text)) = statement.split_once(':') else {
        return if statement.to_ascii_lowercase().starts_with("note ") {
            Err(ParseError::UnexpectedToken(format!(
                "Sequence notes require text: {}",
                statement
            )))
        } else {
            Ok(None)
        };
    };
    let Some(rest) = prefix.trim().strip_prefix("Note ").or_else(|| prefix.trim().strip_prefix("note ")) else {
        return Ok(None);
    };
    let text = text.trim();
    if text.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Sequence notes require text: {}",
            statement
        )));
    }
    let lower = rest.to_ascii_lowercase();
    let (placement, participant_text) = if lower.starts_with("left of ") {
        (SequenceNotePlacement::LeftOf, &rest[8..])
    } else if lower.starts_with("right of ") {
        (SequenceNotePlacement::RightOf, &rest[9..])
    } else if lower.starts_with("over ") {
        (SequenceNotePlacement::Over, &rest[5..])
    } else {
        return Err(ParseError::UnexpectedToken(format!(
            "Invalid sequence note: {}",
            statement
        )));
    };
    let participants = participant_text
        .split(',')
        .map(str::trim)
        .filter(|participant| !participant.is_empty())
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    let expected_count = match placement {
        SequenceNotePlacement::Over => 1..=2,
        SequenceNotePlacement::LeftOf | SequenceNotePlacement::RightOf => 1..=1,
    };
    if !expected_count.contains(&participants.len()) {
        return Err(ParseError::UnexpectedToken(format!(
            "Invalid sequence note target: {}",
            statement
        )));
    }
    Ok(Some(SequenceNote { placement, participants, text: Label::sanitize(text) }))
}

fn parse_sequence_activation(statement: &str) -> Result<Option<SequenceActivation>, ParseError> {
    let Some((keyword, participant)) = statement.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    let active = match keyword.to_ascii_lowercase().as_str() {
        "activate" => true,
        "deactivate" => false,
        _ => return Ok(None),
    };
    let participant = participant.trim();
    if participant.is_empty() || participant.contains(char::is_whitespace) {
        return Err(ParseError::UnexpectedToken(format!(
            "Invalid sequence activation statement: {}",
            statement
        )));
    }
    Ok(Some(SequenceActivation { participant: participant.to_string(), active }))
}

fn parse_sequence_control(
    statement: &str,
    blocks: &mut Vec<SequenceBlockKind>,
) -> Result<Option<SequenceEvent>, ParseError> {
    if statement.eq_ignore_ascii_case("end") {
        if blocks.pop().is_none() {
            return Err(ParseError::UnexpectedToken("Sequence end has no open control block".to_string()));
        }
        return Ok(Some(SequenceEvent::BlockEnd));
    }
    if let Some(color) = parse_sequence_rect_color(statement)? {
        blocks.push(SequenceBlockKind::Rect);
        return Ok(Some(SequenceEvent::BlockStart {
            block: SequenceBlockKind::Rect,
            label: Label::default(),
            color: Some(color),
        }));
    }
    let Some((keyword, label)) = statement.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    let keyword = keyword.to_ascii_lowercase();
    let label = Label::sanitize(label.trim());
    let block = match keyword.as_str() {
        "loop" => Some(SequenceBlockKind::Loop),
        "alt" => Some(SequenceBlockKind::Alt),
        "opt" => Some(SequenceBlockKind::Opt),
        "par" => Some(SequenceBlockKind::Par),
        "critical" => Some(SequenceBlockKind::Critical),
        "break" => Some(SequenceBlockKind::Break),
        _ => None,
    };
    if let Some(block) = block {
        blocks.push(block);
        return Ok(Some(SequenceEvent::BlockStart {
            block,
            label,
            color: None,
        }));
    }
    let divider = match keyword.as_str() {
        "else" if matches!(blocks.last(), Some(SequenceBlockKind::Alt)) => Some(SequenceBlockDividerKind::Else),
        "and" if matches!(blocks.last(), Some(SequenceBlockKind::Par)) => Some(SequenceBlockDividerKind::And),
        "option" if matches!(blocks.last(), Some(SequenceBlockKind::Critical)) => Some(SequenceBlockDividerKind::Option),
        "else" | "and" | "option" => {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence {} is not valid in the current control block",
                keyword
            )));
        }
        _ => None,
    };
    Ok(divider.map(|divider| SequenceEvent::BlockDivider { divider, label }))
}

fn parse_sequence_rect_color(statement: &str) -> Result<Option<String>, ParseError> {
    let lowercase = statement.to_ascii_lowercase();
    if !lowercase.starts_with("rect") {
        return Ok(None);
    }
    let remainder = statement[4..].trim();
    // `rect #rgb` / `rect #rrggbb` hex fills.
    if let Some(hex) = remainder.strip_prefix('#') {
        if matches!(hex.len(), 3 | 6) && hex.bytes().all(|character| character.is_ascii_hexdigit()) {
            return Ok(Some(format!("#{}", hex.to_ascii_lowercase())));
        }
        return Err(ParseError::UnexpectedToken(format!(
            "Sequence rect hex colors must be three- or six-digit values: {}",
            statement
        )));
    }
    let lowered_remainder = remainder.to_ascii_lowercase();
    // `rect rgba(r, g, b, a)` with an alpha channel between 0 and 1.
    if lowered_remainder.starts_with("rgba(") {
        if !remainder.ends_with(')') {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence rect requires a closing parenthesis: {}",
                statement
            )));
        }
        let raw_channels: Vec<&str> = remainder[5..remainder.len() - 1]
            .split(',')
            .map(str::trim)
            .collect();
        let plain_decimal = |value: &str| {
            let mut parts = value.split('.');
            let integer = parts.next().unwrap_or_default();
            let valid = !value.is_empty()
                && parts.next().map_or_else(|| integer.bytes().all(|b| b.is_ascii_digit()), |fraction| {
                    !fraction.is_empty()
                        && integer.bytes().all(|b| b.is_ascii_digit())
                        && fraction.bytes().all(|b| b.is_ascii_digit())
                });
            valid
        };
        let valid_shape = raw_channels.len() == 4
            && raw_channels[..3].iter().all(|channel| plain_decimal(channel))
            && plain_decimal(raw_channels[3]);
        if !valid_shape {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence rect requires plain decimal RGBA channels: {}",
                statement
            )));
        }
        let channels: Vec<f64> = raw_channels
            .iter()
            .map(|channel| channel.parse::<f64>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| ParseError::UnexpectedToken(format!(
                "Sequence rect requires numeric RGBA channels: {}",
                statement
            )))?;
        let [red, green, blue, alpha] = channels.as_slice() else {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence rect requires exactly four RGBA values: {}",
                statement
            )));
        };
        let valid = [*red, *green, *blue].iter().all(|channel| (0.0..=255.0).contains(channel) && channel.fract() == 0.0)
            && (0.0..=1.0).contains(alpha);
        if !valid {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence rect requires RGB channels from 0 to 255 and alpha from 0 to 1: {}",
                statement
            )));
        }
        return Ok(Some(format!("rgba({}, {}, {}, {})", red, green, blue, alpha)));
    }
    if remainder.is_empty() || !lowered_remainder.starts_with("rgb(") || !remainder.ends_with(')') {
        return Err(ParseError::UnexpectedToken(format!(
            "Sequence rect requires an rgb(red, green, blue), rgba(r, g, b, a), or hex color: {}",
            statement
        )));
    }
    let raw_channels = remainder[4..remainder.len() - 1]
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>();
    // Digits only: signed and exponent forms are rejected to keep the
    // accepted surface aligned with the support analyzer.
    if raw_channels.iter().any(|channel| channel.is_empty() || !channel.bytes().all(|b| b.is_ascii_digit())) {
        return Err(ParseError::UnexpectedToken(format!(
            "Sequence rect requires plain decimal RGB values from 0 to 255: {}",
            statement
        )));
    }
    let channels = raw_channels
        .iter()
        .map(|channel| channel.parse::<u8>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ParseError::UnexpectedToken(format!(
            "Sequence rect requires RGB values from 0 to 255: {}",
            statement
        )))?;
    let [red, green, blue] = channels.as_slice() else {
        return Err(ParseError::UnexpectedToken(format!(
            "Sequence rect requires exactly three RGB values: {}",
            statement
        )));
    };
    Ok(Some(format!("rgb({}, {}, {})", red, green, blue)))
}

struct SequenceCreate {
    participant: SequenceParticipant,
}

/// Parse `create participant X`, `create actor X as "Label"`, `destroy X`.
fn parse_sequence_create(statement: &str) -> Result<Option<SequenceCreate>, ParseError> {
    let lowercase = statement.to_ascii_lowercase();
    if !lowercase.starts_with("create ") {
        return Ok(None);
    }
    let rest = statement[6..].trim();
    let participant = parse_sequence_participant(rest)?.ok_or_else(|| {
        ParseError::UnexpectedToken(format!(
            "Sequence create requires participant or actor: {}", statement
        ))
    })?;
    Ok(Some(SequenceCreate { participant }))
}

fn parse_sequence_destroy(statement: &str) -> Result<Option<String>, ParseError> {
    let lowercase = statement.to_ascii_lowercase();
    if !lowercase.starts_with("destroy ") {
        return Ok(None);
    }
    let participant = statement[7..].trim();
    if participant.is_empty() || participant.contains(char::is_whitespace) {
        return Err(ParseError::UnexpectedToken(format!(
            "Sequence destroy requires exactly one participant: {}", statement
        )));
    }
    Ok(Some(participant.to_string()))
}

/// Parse `box [color] [label]` opening a participant group.
fn parse_sequence_box_start(statement: &str) -> Result<Option<SequenceBox>, ParseError> {
    let lowercase = statement.to_ascii_lowercase();
    if !(lowercase == "box" || lowercase.starts_with("box ")) {
        return Ok(None);
    }
    let mut rest = statement[3..].trim();
    let mut color = None;
    if let Some(hex) = rest.strip_prefix('#') {
        let hex_end = hex
            .find(char::is_whitespace)
            .unwrap_or(hex.len());
        let hex_value = &hex[..hex_end];
        if !matches!(hex_value.len(), 3 | 6)
            || !hex_value.bytes().all(|character| character.is_ascii_hexdigit())
        {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence box colors must be three- or six-digit hexadecimal values: {}", statement
            )));
        }
        color = Some(format!("#{}", hex_value.to_ascii_lowercase()));
        rest = rest[hex_end + 1..].trim();
    } else if lowercase[3..].trim_start().starts_with("rgb(") {
        let close = rest.find(')').ok_or_else(|| {
            ParseError::UnexpectedToken(format!("Sequence box rgb colors must close: {}", statement))
        })?;
        let inner = &rest[4..close];
        let channels = inner
            .split(',')
            .map(str::trim)
            .map(|channel| channel.parse::<u8>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| {
                ParseError::UnexpectedToken(format!(
                    "Sequence box rgb channels must be 0-255: {}", statement
                ))
            })?;
        let [red, green, blue] = channels.as_slice() else {
            return Err(ParseError::UnexpectedToken(format!(
                "Sequence box rgb requires three channels: {}", statement
            )));
        };
        color = Some(format!("rgb({}, {}, {})", red, green, blue));
        rest = rest[close + 1..].trim();
    }
    let label = Label::sanitize(rest.trim().trim_matches('"'));
    Ok(Some(SequenceBox { label, color, participants: Vec::new() }))
}

/// Only explicit declarations inside this box belong to it. Messages
/// outside the box must not expand it to all actors seen so far.
fn register_box_member(boxes: &mut [SequenceBox], id: &str) {
    if let Some(group) = boxes.last_mut() {
        if !group.participants.iter().any(|member| member == id) {
            group.participants.push(id.to_string());
        }
    }
}

fn parse_sequence_message(statement: &str) -> Result<Option<SequenceMessage>, ParseError> {
    use SequenceMessageEnd::{Arrow, Cross, None as NoHead, Open};
    use SequenceMessageLineStyle::{Dashed, Solid};

    // Every Mermaid sequence arrow, longest-first so a two-character arrow
    // never shadows a longer one that starts the same way (`->>` before `->`).
    // Mermaid's full set is `->` `-->` `->>` `-->>` `<<->>` `<<-->>` `-x` `--x`
    // `-)` `--)`: the `>`-terminated forms carry an arrowhead, the plain forms
    // are bare lines, `x` is a cross, and `)` is the async open head.
    const ARROWS: &[(&str, SequenceMessageLineStyle, SequenceMessageEnd)] = &[
        ("<<-->>", Dashed, Arrow),
        ("<<->>", Solid, Arrow),
        ("<-->", Dashed, NoHead),
        ("<->", Solid, NoHead),
        ("-->>", Dashed, Arrow),
        ("->>", Solid, Arrow),
        ("--)", Dashed, Open),
        ("--x", Dashed, Cross),
        ("-->", Dashed, NoHead),
        ("-)", Solid, Open),
        ("-x", Solid, Cross),
        ("->", Solid, NoHead),
    ];

    // Find the earliest arrow in the statement; among arrows starting at the
    // same offset the longest wins (so `A->>B` is never read as `A->` + `>B`).
    let chosen = ARROWS
        .iter()
        .filter_map(|(arrow, line_style, end_marker)| {
            statement
                .find(arrow)
                .map(|offset| (offset, std::cmp::Reverse(arrow.len()), *line_style, *end_marker))
        })
        .min_by_key(|(offset, len, _, _)| (*offset, *len));
    let Some((offset, len, line_style, end_marker)) = chosen else {
        return Ok(None);
    };
    let len = len.0;
    // Every bidirectional form starts with `<` (`<<->>`, `<->`, …); with
    // earliest-offset-wins a canonical `<<->>` is chosen over any inner `<->`.
    let bidirectional = statement[offset..].starts_with('<');
    let (from, rest) = statement.split_at(offset);
    let rest = &rest[len..];
    let (target, label) = rest.split_once(':').ok_or_else(|| {
        ParseError::UnexpectedToken(format!(
            "Sequence messages require a label: {}",
            statement
        ))
    })?;
    let from = from.trim();
    let target = target.trim();
    let label = label.trim();
    let (to, activate_target, deactivate_source) = if let Some(to) = target.strip_prefix('+') {
        (to.trim(), true, false)
    } else if let Some(to) = target.strip_prefix('-') {
        (to.trim(), false, true)
    } else {
        (target, false, false)
    };
    if from.is_empty() || to.is_empty() || label.is_empty() {
        return Err(ParseError::UnexpectedToken(format!(
            "Invalid sequence statement: {}",
            statement
        )));
    }
    Ok(Some(SequenceMessage {
        from: from.to_string(),
        to: to.to_string(),
        label: Label::sanitize(label),
        line_style,
        end_marker,
        activate_target,
        deactivate_source,
        bidirectional,
    }))
}
