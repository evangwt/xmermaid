use crate::{Label, ParseError, RailroadAst, RailroadAtom, RailroadAtomKind, RailroadQuantifier, RailroadRule};
use std::collections::HashSet;

const MAX_BYTES: usize = 64 * 1024;
const MAX_RULES: usize = 24;
const MAX_TRACKS: usize = 48;
const MAX_TRACK_WIDTH: usize = 1600;
const MAX_GROUP_DEPTH: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
enum GroupForm {
    Parentheses,
    Optional,
    Repeated,
}

impl GroupForm {
    fn closer(self) -> char {
        match self { Self::Parentheses => ')', Self::Optional => ']', Self::Repeated => '}' }
    }

    fn quantifier(self) -> Option<RailroadQuantifier> {
        match self {
            Self::Parentheses => None,
            Self::Optional => Some(RailroadQuantifier::Optional),
            Self::Repeated => Some(RailroadQuantifier::ZeroOrMore),
        }
    }
}

#[derive(PartialEq, Eq)]
enum Token {
    Name(String),
    Literal(String),
    Assign,
    Choice,
    Comma,
    Open(GroupForm),
    Close(GroupForm),
    Quantifier(RailroadQuantifier),
    End,
    Eof,
}

struct Reader<'a> {
    rest: &'a str,
    line: usize,
}

impl<'a> Reader<'a> {
    fn error(&self, message: &str) -> ParseError {
        ParseError::UnexpectedToken(format!("Railroad EBNF: {message} at line {}", self.line))
    }

    fn eat(&mut self, prefix: &str) -> bool {
        if let Some(rest) = self.rest.strip_prefix(prefix) {
            self.rest = rest;
            true
        } else {
            false
        }
    }

    fn pop(&mut self) -> Option<char> {
        let ch = self.rest.chars().next()?;
        self.rest = &self.rest[ch.len_utf8()..];
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    fn next(&mut self) -> Result<(Token, usize), ParseError> {
        loop {
            while self.rest.chars().next().is_some_and(char::is_whitespace) {
                self.pop();
            }
            let marker = if self.eat("/*") {
                "*/"
            } else if self.eat("(*") {
                "*)"
            } else {
                break;
            };
            let Some(end) = self.rest.find(marker) else {
                return Err(self.error("unterminated comment"));
            };
            self.line += self.rest[..end].bytes().filter(|ch| *ch == b'\n').count();
            self.rest = &self.rest[end + marker.len()..];
        }
        let line = self.line;
        if self.eat("::=") {
            return Ok((Token::Assign, line));
        }
        let token = match self.pop() {
            None => Token::Eof,
            Some('=') => Token::Assign,
            Some('|') => Token::Choice,
            Some(',') => Token::Comma,
            Some(';') => Token::End,
            Some(quote @ ('"' | '\'')) => {
                let mut value = String::new();
                loop {
                    match self.pop() {
                        Some(ch) if ch == quote => break,
                        Some('\\') => {
                            let ch = match self.pop() {
                                Some(ch) if ch == quote || ch == '\\' => ch,
                                Some('n') => '\n',
                                Some('r') => '\r',
                                Some('t') => '\t',
                                _ => return Err(self.error("unsupported quoted escape")),
                            };
                            value.push(ch);
                        }
                        Some(ch) if !ch.is_control() => value.push(ch),
                        _ => return Err(self.error("unterminated or multiline terminal")),
                    }
                    if value.len() > 480 {
                        return Err(self.error("terminal exceeds the size limit"));
                    }
                }
                Token::Literal(value)
            }
            Some(ch) if ch.is_alphabetic() || ch == '_' => {
                let mut value = String::from(ch);
                while self.rest.chars().next().is_some_and(|n| n.is_alphanumeric() || n == '_') {
                    let ch = self.pop().unwrap_or_default();
                    value.push(ch);
                }
                if value.chars().count() > 80 {
                    return Err(self.error("rule name exceeds the size limit"));
                }
                Token::Name(value)
            }
            Some('?') => Token::Quantifier(RailroadQuantifier::Optional),
            Some('+') => Token::Quantifier(RailroadQuantifier::OneOrMore),
            Some('*') => Token::Quantifier(RailroadQuantifier::ZeroOrMore),
            Some('(') => Token::Open(GroupForm::Parentheses),
            Some(')') => Token::Close(GroupForm::Parentheses),
            Some('[') => Token::Open(GroupForm::Optional),
            Some(']') => Token::Close(GroupForm::Optional),
            Some('{') => Token::Open(GroupForm::Repeated),
            Some('}') => Token::Close(GroupForm::Repeated),
            Some('-' | '/') => return Err(self.error("exceptions and other advanced operators are not supported yet")),
            Some(_) => return Err(self.error("unsupported token")),
        };
        Ok((token, line))
    }
}

pub fn parse(input: &str) -> Result<RailroadAst, ParseError> {
    let mut reader = Reader { rest: "", line: 1 };
    if input.len() > MAX_BYTES {
        return Err(reader.error("diagram exceeds the size limit"));
    }
    let (header, body) = input.split_once('\n').unwrap_or((input, ""));
    if header.trim() != "railroad-ebnf-beta" {
        return Err(reader.error("only railroad-ebnf-beta is supported; ABNF, PEG and constructor notation are not supported yet"));
    }
    reader.rest = body;
    reader.line = 2;
    let mut title = Label::default();
    let mut rules = Vec::new();
    let mut names = HashSet::new();
    let mut tracks = 0;
    let (mut current, mut line) = reader.next()?;
    while current != Token::Eof {
        let Token::Name(name) = current else {
            return Err(reader.error("expected a rule identifier"));
        };
        let (assignment, next_line) = reader.next()?;
        if name == "title" && rules.is_empty() && title.is_empty() && line == next_line {
            if let Token::Literal(value) = assignment {
                title = Label::sanitize(&value);
                (current, line) = reader.next()?;
                if line == next_line && current != Token::Eof {
                    return Err(reader.error("title must have its own line"));
                }
                continue;
            }
        }
        if assignment != Token::Assign {
            return Err(reader.error("expected '=' or '::=' after a rule name"));
        }
        if !names.insert(name.clone()) {
            return Err(reader.error("duplicate rule name"));
        }
        if rules.len() >= MAX_RULES {
            return Err(reader.error("too many rules"));
        }
        let alternatives = read_alternatives(&mut reader, &mut tracks, 0, None)?;
        rules.push(RailroadRule { name, alternatives });
        (current, line) = reader.next()?;
    }
    if rules.is_empty() {
        return Err(reader.error("declare at least one rule"));
    }
    Ok(RailroadAst { title, rules })
}

fn read_alternatives(reader: &mut Reader<'_>, tracks: &mut usize, depth: usize, opener: Option<GroupForm>) -> Result<Vec<Vec<RailroadAtom>>, ParseError> {
    let mut alternatives = Vec::new();
    let mut atoms: Vec<RailroadAtom> = Vec::new();
    let mut width = 0;
    let mut needs_atom = true;
    let end = opener.map_or(Token::End, Token::Close);
    loop {
        let (token, _) = reader.next()?;
        match token {
            Token::Literal(_) | Token::Name(_) | Token::Open(_) => {
                let (kind, value, quantifier, alternatives) = match token {
                    Token::Literal(value) => (RailroadAtomKind::Terminal, value, None, Vec::new()),
                    Token::Name(value) => (RailroadAtomKind::Reference, value, None, Vec::new()),
                    Token::Open(form) => {
                        if depth >= MAX_GROUP_DEPTH {
                            return Err(reader.error("nested groups exceed the depth limit"));
                        }
                        let alternatives = read_alternatives(reader, tracks, depth + 1, Some(form))?;
                        (RailroadAtomKind::Group, String::new(), form.quantifier(), alternatives)
                    }
                    _ => unreachable!(),
                };
                let atom = RailroadAtom { kind, value, quantifier, alternatives };
                width += atom.track_width() + 2 * atom.side_padding() + RailroadAtom::GAP;
                atoms.push(atom);
                needs_atom = false;
            }
            Token::Quantifier(quantifier) => {
                let Some(atom) = atoms.last_mut().filter(|atom| !needs_atom && atom.quantifier.is_none()) else {
                    return Err(reader.error("a postfix modifier requires one unmodified terminal, rule reference or group"));
                };
                width += 2 * RailroadQuantifier::SIDE_PADDING;
                atom.quantifier = Some(quantifier);
            }
            Token::Comma if !needs_atom => needs_atom = true,
            _ if (token == Token::Choice || token == end) && !needs_atom => {
                *tracks += 1;
                if *tracks > MAX_TRACKS {
                    return Err(reader.error("too many railroad tracks"));
                }
                alternatives.push(std::mem::take(&mut atoms));
                if token == end {
                    return Ok(alternatives);
                }
                width = 0;
                needs_atom = true;
            }
            Token::Eof if opener.is_none() => return Err(reader.error("rule must end with a semicolon")),
            Token::End | Token::Eof if opener.is_some() => {
                return Err(reader.error(&format!("group must end with '{}'", opener.unwrap().closer())));
            }
            Token::Close(found) => {
                let message = match opener {
                    Some(want) if want == found => "group requires at least one operand in each choice".to_owned(),
                    Some(want) => format!("found '{}' while expecting '{}'", found.closer(), want.closer()),
                    None => format!("unmatched '{}'", found.closer()),
                };
                return Err(reader.error(&message));
            }
            _ => return Err(reader.error("expected a terminal, rule reference or group")),
        }
        if width > MAX_TRACK_WIDTH {
            return Err(reader.error("a railroad track is too wide; split it into shorter rules"));
        }
    }
}
