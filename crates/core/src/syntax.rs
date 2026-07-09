use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenKind {
    Keyword,
    Type,
    String,
    Comment,
    Number,
    Operator,
    Function,
    Identifier,
    Whitespace,
    Punctuation,
    Lifetime,
    Attribute,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

pub trait SyntaxDefinition {
    fn name(&self) -> &str;
    fn extensions(&self) -> &[&str];
    fn highlight(&self, line: &str) -> Vec<Token>;
}

pub struct SyntaxHighlighter {
    definitions: HashMap<String, Box<dyn SyntaxDefinition>>,
    ext_map: HashMap<String, String>,
}

impl Default for SyntaxHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

impl SyntaxHighlighter {
    pub fn new() -> Self {
        let mut highlighter = Self {
            definitions: HashMap::new(),
            ext_map: HashMap::new(),
        };
        highlighter.register(Box::new(RustSyntax));
        highlighter.register(Box::new(LuaSyntax));
        highlighter.register(Box::new(TomlSyntax));
        highlighter.register(Box::new(GenericSyntax));
        highlighter
    }

    pub fn register(&mut self, def: Box<dyn SyntaxDefinition>) {
        let name = def.name().to_string();
        for ext in def.extensions() {
            self.ext_map.insert(ext.to_string(), name.clone());
        }
        self.definitions.insert(name, def);
    }

    pub fn highlight(&self, lang: &str, line: &str) -> Vec<Token> {
        self.definitions
            .get(lang)
            .map(|def| def.highlight(line))
            .unwrap_or_default()
    }

    pub fn lang_for_extension(&self, ext: &str) -> &str {
        self.ext_map
            .get(ext)
            .map(|s| s.as_str())
            .unwrap_or("generic")
    }
}

struct RustSyntax;

impl SyntaxDefinition for RustSyntax {
    fn name(&self) -> &str {
        "rust"
    }

    fn extensions(&self) -> &[&str] {
        &["rs"]
    }

    fn highlight(&self, line: &str) -> Vec<Token> {
        highlight_generic(
            line,
            &[
                "as", "async", "await", "break", "const", "continue", "crate", "else",
                "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop",
                "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
                "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
                "where", "while",
            ],
            &[
                "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize",
                "u8", "u16", "u32", "u64", "u128", "usize", "str", "String", "Vec",
                "Option", "Result", "Box", "Rc", "Arc", "HashMap", "HashSet",
            ],
        )
    }
}

struct LuaSyntax;

impl SyntaxDefinition for LuaSyntax {
    fn name(&self) -> &str {
        "lua"
    }

    fn extensions(&self) -> &[&str] {
        &["lua"]
    }

    fn highlight(&self, line: &str) -> Vec<Token> {
        highlight_generic(
            line,
            &[
                "and", "break", "do", "else", "elseif", "end", "false", "for",
                "function", "goto", "if", "in", "local", "nil", "not", "or",
                "repeat", "return", "then", "true", "until", "while",
            ],
            &[
                "string", "number", "boolean", "table", "function", "nil",
            ],
        )
    }
}

struct TomlSyntax;

impl SyntaxDefinition for TomlSyntax {
    fn name(&self) -> &str {
        "toml"
    }

    fn extensions(&self) -> &[&str] {
        &["toml"]
    }

    fn highlight(&self, line: &str) -> Vec<Token> {
        highlight_generic(line, &["true", "false"], &[])
    }
}

struct GenericSyntax;

impl SyntaxDefinition for GenericSyntax {
    fn name(&self) -> &str {
        "generic"
    }

    fn extensions(&self) -> &[&str] {
        &[]
    }

    fn highlight(&self, line: &str) -> Vec<Token> {
        highlight_generic(line, &[], &[])
    }
}

fn highlight_generic(
    line: &str,
    keywords: &[&str],
    types: &[&str],
) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let ch = chars[i];

        if ch == ' ' || ch == '\t' {
            let start = i;
            while i < len && (chars[i] == ' ' || chars[i] == '\t') {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Whitespace,
                start,
                end: i,
            });
            continue;
        }

        if ch == '/' && i + 1 < len && chars[i + 1] == '/' {
            tokens.push(Token {
                kind: TokenKind::Comment,
                start: i,
                end: len,
            });
            break;
        }

        if ch == '#' && i + 1 < len && chars[i + 1] == '!' {
            tokens.push(Token {
                kind: TokenKind::Attribute,
                start: i,
                end: len,
            });
            break;
        }

        if ch == '#' && !chars[i + 1..].starts_with(&['#']) {
            let start = i;
            i += 1;
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Attribute,
                start,
                end: i,
            });
            continue;
        }

        if ch == '\'' && i + 1 < len && chars[i + 1].is_alphabetic() {
            let start = i;
            i += 1;
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            if i < len && chars[i] == '\'' {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Lifetime,
                start,
                end: i,
            });
            continue;
        }

        if ch == '"' {
            let start = i;
            i += 1;
            while i < len && chars[i] != '"' {
                if chars[i] == '\\' && i + 1 < len {
                    i += 1;
                }
                i += 1;
            }
            if i < len {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::String,
                start,
                end: i,
            });
            continue;
        }

        if ch == '\'' {
            let start = i;
            i += 1;
            if i < len && chars[i] == '\\' {
                i += 2;
            } else {
                i += 1;
            }
            if i < len && chars[i] == '\'' {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::String,
                start,
                end: i,
            });
            continue;
        }

        if ch.is_ascii_digit() {
            let start = i;
            while i < len && (chars[i].is_ascii_hexdigit() || chars[i] == '_' || chars[i] == '.') {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Number,
                start,
                end: i,
            });
            continue;
        }

        if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let kind = if keywords.contains(&word.as_str()) {
                TokenKind::Keyword
            } else if types.contains(&word.as_str()) {
                TokenKind::Type
            } else if i < len && chars[i] == '(' {
                TokenKind::Function
            } else {
                TokenKind::Identifier
            };
            tokens.push(Token {
                kind,
                start,
                end: i,
            });
            continue;
        }

        if ch.is_ascii_punctuation() {
            tokens.push(Token {
                kind: TokenKind::Operator,
                start: i,
                end: i + 1,
            });
            i += 1;
            continue;
        }

        tokens.push(Token {
            kind: TokenKind::Identifier,
            start: i,
            end: i + 1,
        });
        i += 1;
    }

    tokens
}
