use crate::token::{Token, TokenType};
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
enum LexerState {
    Normal,
    InLabel(char), // close char: ']', ')', '}'
    InEdgeLabel,
}

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
    line: usize,
    state: LexerState,
    done: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().peekable(),
            line: 1,
            state: LexerState::Normal,
            done: false,
        }
    }

    fn peek(&mut self) -> Option<&char> {
        self.input.peek()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.input.next();
        if let Some('\n') = c {
            self.line += 1;
        }
        c
    }

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.peek() {
            if c == ' ' || c == '\t' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn read_word(&mut self) -> String {
        let mut word = String::new();
        loop {
            match self.peek() {
                Some(&c) if c.is_alphanumeric() || c == '_' => {
                    word.push(self.advance().unwrap());
                }
                // Hyphenated node ids such as `user-login`: a dash joins the
                // word only when the next character continues the word.
                Some(&'-') => {
                    let continues = match self.input.clone().nth(1) {
                        Some(next) => next.is_alphanumeric() || next == '_',
                        None => false,
                    };
                    if !continues || word.is_empty() {
                        break;
                    }
                    word.push(self.advance().unwrap());
                }
                _ => break,
            }
        }
        word
    }

    fn read_arrow(&mut self) -> String {
        let mut arrow = String::new();
        while let Some(&c) = self.peek() {
            if c == '-' || c == '.' || c == '=' || c == '>' || c == '~' {
                arrow.push(self.advance().unwrap());
            } else {
                break;
            }
        }
        // Circle (`o`) and cross (`x`) edge endings attach to the dash run
        // directly, as in `A--oB`; Mermaid reserves them in this position.
        if !arrow.contains('.') && !arrow.contains('~') && !arrow.ends_with('>')
            && arrow.ends_with(['-', '='])
        {
            if let Some(&'o' | &'x') = self.peek() {
                arrow.push(self.advance().unwrap());
            }
        }
        arrow
    }

    fn read_label_content(&mut self, close_char: char) -> String {
        let mut label = String::new();
        while let Some(&c) = self.peek() {
            if c == close_char {
                break;
            }
            label.push(self.advance().unwrap());
        }
        let label = label.trim().to_string();
        if label.len() >= 2 && label.starts_with('"') && label.ends_with('"') {
            return label[1..label.len() - 1].trim().to_string();
        }
        label
    }

    /// Read an edge label (`|...|`) honoring backslash escapes. `\|` yields a
    /// literal `|` and does not close the label, so `A -->|a \| b| B` renders
    /// the label `a | b` instead of failing as an unterminated label. `\\`
    /// yields a literal backslash; any other `\x` keeps the backslash.
    fn read_edge_label_content(&mut self) -> String {
        let mut label = String::new();
        while let Some(&c) = self.peek() {
            if c == '|' {
                break;
            }
            if c == '\\' {
                self.advance();
                match self.peek() {
                    Some(&next) if next == '|' || next == '\\' => {
                        label.push(self.advance().unwrap());
                    }
                    _ => label.push('\\'),
                }
                continue;
            }
            label.push(self.advance().unwrap());
        }
        let label = label.trim().to_string();
        if label.len() >= 2 && label.starts_with('"') && label.ends_with('"') {
            return label[1..label.len() - 1].trim().to_string();
        }
        label
    }

    fn skip_comment(&mut self) {
        // Already consumed first %, skip until newline or EOF
        while let Some(&c) = self.peek() {
            self.advance();
            if c == '\n' {
                break;
            }
            if c == '\r' {
                if self.peek() == Some(&'\n') {
                    self.input.next();
                }
                self.line += 1;
                break;
            }
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let line = self.line;

        match self.state {
            LexerState::InLabel(close_char) => match self.peek() {
                None => {
                    self.state = LexerState::Normal;
                    return Some(Token {
                        ty: TokenType::UnterminatedLabel,
                        value: close_char.to_string(),
                        line,
                    });
                }
                Some(&c) if c == close_char => {
                    self.advance();
                    self.state = LexerState::Normal;
                    let ty = match close_char {
                        ']' => TokenType::BracketClose,
                        ')' => TokenType::ParenClose,
                        '}' => TokenType::BraceClose,
                        _ => TokenType::BracketClose,
                    };
                    return Some(Token {
                        ty,
                        value: c.to_string(),
                        line,
                    });
                }
                Some(_) => {
                    let label = self.read_label_content(close_char);
                    return Some(Token {
                        ty: TokenType::Label,
                        value: label,
                        line,
                    });
                }
            },
            LexerState::InEdgeLabel => match self.peek() {
                None => {
                    self.state = LexerState::Normal;
                    Some(Token {
                        ty: TokenType::UnterminatedLabel,
                        value: "|".to_string(),
                        line,
                    })
                }
                Some(&'|') => {
                    self.advance();
                    self.state = LexerState::Normal;
                    Some(Token {
                        ty: TokenType::Pipe,
                        value: "|".to_string(),
                        line,
                    })
                }
                Some(_) => Some(Token {
                    ty: TokenType::Label,
                    value: self.read_edge_label_content(),
                    line,
                }),
            },
            LexerState::Normal => {
                self.skip_whitespace();

                let line = self.line;

                match self.peek() {
                    None => {
                        self.done = true;
                        Some(Token {
                            ty: TokenType::Eof,
                            value: String::new(),
                            line,
                        })
                    }
                    Some(&'\n') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Newline,
                            value: "\n".to_string(),
                            line,
                        })
                    }
                    Some(&'\r') => {
                        self.advance();
                        if self.peek() == Some(&'\n') {
                            self.input.next();
                        }
                        self.line += 1;
                        Some(Token {
                            ty: TokenType::Newline,
                            value: "\n".to_string(),
                            line,
                        })
                    }
                    // Comments: %%
                    Some(&'%') => {
                        self.advance();
                        if let Some(&'%') = self.peek() {
                            self.advance();
                            self.skip_comment();
                            // Return newline so parser sees statement boundary
                            Some(Token {
                                ty: TokenType::Newline,
                                value: "\n".to_string(),
                                line,
                            })
                        } else {
                            Some(Token {
                                ty: TokenType::Unknown,
                                value: "%".to_string(),
                                line,
                            })
                        }
                    }
                    // Semicolons
                    Some(&';') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Semicolon,
                            value: ";".to_string(),
                            line,
                        })
                    }
                    Some(&':') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Colon,
                            value: ":".to_string(),
                            line,
                        })
                    }
                    Some(&',') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Comma,
                            value: ",".to_string(),
                            line,
                        })
                    }
                    Some(&'#') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Hash,
                            value: "#".to_string(),
                            line,
                        })
                    }
                    // Pipe for edge labels
                    Some(&'|') => {
                        self.advance();
                        self.state = LexerState::InEdgeLabel;
                        Some(Token {
                            ty: TokenType::Pipe,
                            value: "|".to_string(),
                            line,
                        })
                    }
                    // Ampersand for node chaining
                    Some(&'&') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Ampersand,
                            value: "&".to_string(),
                            line,
                        })
                    }
                    // Slash for parallelogram [/.../]
                    Some(&'/') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Slash,
                            value: "/".to_string(),
                            line,
                        })
                    }
                    // Backslash for trapezoid [\...\]
                    Some(&'\\') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Backslash,
                            value: "\\".to_string(),
                            line,
                        })
                    }
                    // Square brackets [ — enters InLabel state
                    Some(&'[') => {
                        self.advance();
                        self.state = LexerState::InLabel(']');
                        Some(Token {
                            ty: TokenType::BracketOpen,
                            value: "[".to_string(),
                            line,
                        })
                    }
                    Some(&']') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::BracketClose,
                            value: "]".to_string(),
                            line,
                        })
                    }
                    // Parentheses ( — enters InLabel state
                    Some(&'(') => {
                        self.advance();
                        self.state = LexerState::InLabel(')');
                        Some(Token {
                            ty: TokenType::ParenOpen,
                            value: "(".to_string(),
                            line,
                        })
                    }
                    Some(&')') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::ParenClose,
                            value: ")".to_string(),
                            line,
                        })
                    }
                    // Curly braces { — enters InLabel state for diamond shapes
                    Some(&'{') => {
                        self.advance();
                        self.state = LexerState::InLabel('}');
                        Some(Token {
                            ty: TokenType::BraceOpen,
                            value: "{".to_string(),
                            line,
                        })
                    }
                    Some(&'}') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::BraceClose,
                            value: "}".to_string(),
                            line,
                        })
                    }
                    // Angle brackets for asymmetric shape >...]
                    Some(&'<') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::AngleOpen,
                            value: "<".to_string(),
                            line,
                        })
                    }
                    Some(&'>') => {
                        // Could be part of arrow; if not, it's AngleClose
                        // But > is always consumed by read_arrow when preceded by -
                        // Standalone > for asymmetric shape: enters InLabel(']')
                        // similar to how [ enters InLabel(']')
                        self.advance();
                        self.state = LexerState::InLabel(']');
                        Some(Token {
                            ty: TokenType::AngleClose,
                            value: ">".to_string(),
                            line,
                        })
                    }
                    // Arrows: starts with -, =, ~, or .
                    Some(&'-') | Some(&'=') | Some(&'~') => {
                        let arrow = self.read_arrow();
                        let ty = if arrow.len() >= 2 {
                            TokenType::Arrow
                        } else {
                            TokenType::Unknown
                        };
                        Some(Token {
                            ty,
                            value: arrow,
                            line,
                        })
                    }
                    Some(&'.') => {
                        // After an inline dotted caption, the closing run starts with a dot.
                        if self.input.clone().find(|c| *c != '.') == Some('-') {
                            let arrow = self.read_arrow();
                            let ty = if arrow.len() >= 2 {
                                TokenType::Arrow
                            } else {
                                TokenType::Unknown
                            };
                            Some(Token {
                                ty,
                                value: arrow,
                                line,
                            })
                        } else {
                            self.advance();
                            Some(Token {
                                ty: TokenType::Unknown,
                                value: ".".to_string(),
                                line,
                            })
                        }
                    }
                    // Words: keywords, directions, node IDs
                    Some(&c) if c.is_alphanumeric() || c == '_' => {
                        let word = self.read_word();
                        let ty = match word.as_str() {
                            "graph" | "flowchart" | "subgraph" | "end"
                            | "classDef" | "class" | "style" | "click"
                            | "linkStyle" | "direction" => TokenType::Keyword,
                            "TD" | "TB" | "BT" | "LR" | "RL" => TokenType::Direction,
                            _ => TokenType::NodeId,
                        };
                        Some(Token {
                            ty,
                            value: word,
                            line,
                        })
                    }
                    Some(&'@') => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Unknown,
                            value: "@".to_string(),
                            line,
                        })
                    }
                    // Quoted words outside labels: `A -- "yes ok" --> B` reads
                    // the quoted span as one word token so inline edge labels
                    // keep their spacing. Unterminated quotes stop at the line
                    // end instead of swallowing following statements.
                    Some(&'"') => {
                        self.advance();
                        let mut word = String::new();
                        loop {
                            match self.peek() {
                                Some(&'"') => {
                                    self.advance();
                                    break;
                                }
                                Some(&'\n') | Some(&'\r') => break,
                                Some(&c) => {
                                    word.push(self.advance().unwrap());
                                }
                                None => break,
                            }
                        }
                        Some(Token {
                            ty: TokenType::NodeId,
                            value: word.trim().to_string(),
                            line,
                        })
                    }
                    Some(_) => {
                        self.advance();
                        Some(Token {
                            ty: TokenType::Unknown,
                            value: String::new(),
                            line,
                        })
                    }
                }
            }
        }
    }
}
