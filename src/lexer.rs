use crate::token::{Token, TokenType};
use std::iter::Peekable;
use std::str::Chars;

pub struct Lexer<'a> {
    input: &'a str,
    chars: Peekable<Chars<'a>>,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input,
            chars: input.chars().peekable(),
            line: 1,
            col: 1,
        }
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.chars.next();
        if let Some(ch) = c {
            if ch == '\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
        }
        c
    }

    fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.peek() {
            if c.is_whitespace() {
                self.advance();
            } else if c == ';' { // Comment
                while let Some(&ch) = self.peek() {
                    if ch == '\n' {
                        break;
                    }
                    self.advance();
                }
            } else if c == '/' {
                // Check for //
                // We need to peek ahead without advancing if possible, or advance and handle.
                // Since we can't easily peek 2 chars with current struct (only 1 char peek),
                // we might need to change how we handle this.
                // But wait, `chars` is Peekable. We can clone it to peek further? No.
                // Let's just check if it is a comment.
                // If we consume '/' and it's NOT a comment, we messed up because next_token expects to find it.
                // BUT, `skip_whitespace` is called inside `next_token`.
                // If we find it's NOT a comment, we can't easily "unread".
                // However, `next_token` calls `skip_whitespace` FIRST.
                // If `skip_whitespace` consumes a `/` that is a division, `next_token` won't see it.

                // FIX: Don't handle `/` in skip_whitespace unless we are SURE.
                // But we can't be sure without peeking 2 chars.
                // Let's modify `peek` or just handle `//` in `next_token` as a comment?
                // No, comments should be skipped transparently.

                // Let's try to peek the iterator?
                // `self.chars` is `Peekable<Chars>`. `peek()` returns reference to next item.
                // We can't peek 2 items.
                // We can implement a 1-token lookahead buffer or similar.
                // OR, we can just say: comments start with `;`.
                // If user wants `//`, we need better lexer.
                // Let's stick to `;` for now to avoid breaking `div`.
                // Wait, I can clone the iterator to peek!
                let mut lookahead = self.chars.clone();
                lookahead.next(); // Skip current '/'
                if let Some(&'/') = lookahead.peek() {
                    // It IS a comment '//'
                    self.advance(); // consume first /
                    self.advance(); // consume second /
                    while let Some(&ch) = self.peek() {
                        if ch == '\n' {
                            break;
                        }
                        self.advance();
                    }
                } else {
                    // It is NOT a comment (e.g. division), so stop skipping whitespace
                    break;
                }
            } else {
                break;
            }
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let start_line = self.line;
        let start_col = self.col;

        let c = match self.advance() {
            Some(c) => c,
            None => return Token { kind: TokenType::EOF, line: start_line, col: start_col },
        };

        let kind = match c {
            '(' => TokenType::LParen,
            ')' => TokenType::RParen,
            '{' => TokenType::LBrace,
            '}' => TokenType::RBrace,
            '[' => TokenType::LBracket,
            ']' => TokenType::RBracket,
            ',' => TokenType::Comma,
            ':' => TokenType::Colon,
            '=' => TokenType::Equal,
            '*' => TokenType::Star,
            '<' => TokenType::Lt,
            '>' => TokenType::Gt,
            '-' => {
                if let Some(&'>') = self.peek() {
                    self.advance();
                    TokenType::Arrow
                } else {
                    // Could be sub or neg, but we handle keywords/identifiers separately?
                    // Actually sub/neg are keywords in our grammar.
                    // But wait, '-' could be part of a number?
                    // Let's assume negative numbers are handled or separate tokens.
                    // For now, let's treat it as a char, but wait, our grammar uses "sub", "neg".
                    // So '-' is likely not an operator in IR, IR uses "sub".
                    // But wait, what about negative integers? "-10".
                    // We'll handle that in number parsing or as a separate token.
                    // Let's return a generic Unknown or handle it if needed.
                    // Actually, IR usually uses `sub` instruction, but constants might be negative.
                    // Let's peek for digit.
                    if let Some(d) = self.peek() {
                        if d.is_digit(10) {
                            return self.lex_number(c, start_line, start_col);
                        }
                    }
                    // If not number, what is it? IR doesn't use '-' for operators usually.
                    // Maybe it's just a char.
                    TokenType::Identifier("-".to_string())
                }
            }
            '.' => {
                if let Some(&'.') = self.peek() {
                    self.advance();
                    if let Some(&'.') = self.peek() {
                        self.advance();
                        TokenType::DotDotDot
                    } else {
                        panic!("Unexpected character '.' at line {}", self.line);
                    }
                } else {
                    // Could be part of a float? But lex_number handles floats starting with digit.
                    // If we have .123, lex_number should handle it?
                    // Current lex_number starts with digit.
                    // Let's assume .123 is not supported or handled here.
                    panic!("Unexpected character '.' at line {}", self.line);
                }
            },
            '%' => {
                // Local identifier
                let mut name = String::new();
                while let Some(&ch) = self.peek() {
                    if ch.is_alphanumeric() || ch == '_' || ch == '.' {
                        name.push(self.advance().unwrap());
                    } else {
                        break;
                    }
                }
                TokenType::Identifier(format!("%{}", name))
            }
            '@' => {
                // Global identifier
                let mut name = String::new();
                while let Some(&ch) = self.peek() {
                    if ch.is_alphanumeric() || ch == '_' || ch == '.' {
                        name.push(self.advance().unwrap());
                    } else {
                        break;
                    }
                }
                TokenType::Identifier(format!("@{}", name))
            }
            '"' => {
                let mut s = String::new();
                while let Some(&ch) = self.peek() {
                    if ch == '"' {
                        self.advance();
                        break;
                    }
                    if ch == '\\' {
                        self.advance();
                        match self.advance() {
                            Some('n') => s.push('\n'),
                            Some('t') => s.push('\t'),
                            Some('0') => {
                                // Handle \00
                                if let Some(&'0') = self.peek() {
                                    self.advance();
                                    s.push('\0');
                                } else {
                                    s.push('\0');
                                }
                            }
                            Some(other) => s.push(other),
                            None => break,
                        }
                    } else {
                        s.push(self.advance().unwrap());
                    }
                }
                TokenType::StringLiteral(s)
            }
            _ if c.is_digit(10) => {
                return self.lex_number(c, start_line, start_col);
            }
            _ if c.is_alphabetic() || c == '_' => {
                let mut ident = String::new();
                ident.push(c);
                while let Some(&ch) = self.peek() {
                    if ch.is_alphanumeric() || ch == '_' || ch == '.' {
                        ident.push(self.advance().unwrap());
                    } else {
                        break;
                    }
                }

                // Check for keywords
                match ident.as_str() {
                    "func" => TokenType::Func,
                    "decl" => TokenType::Decl,
                    "global" => TokenType::Global,
                    "type" => TokenType::Type,
                    "struct" => TokenType::Struct,
                    "import" => TokenType::Import,
                    "as" => TokenType::As,
                    "pub" => TokenType::Pub,
                    "add" => TokenType::Add,
                    "sub" => TokenType::Sub,
                    "mul" => TokenType::Mul,
                    "div" => TokenType::Div,
                    "rem" => TokenType::Rem,
                    "and" => TokenType::And,
                    "or" => TokenType::Or,
                    "xor" => TokenType::Xor,
                    "shl" => TokenType::Shl,
                    "lshr" => TokenType::Lshr,
                    "ashr" => TokenType::Ashr,
                    "eq" => TokenType::Eq,
                    "ne" => TokenType::Ne,
                    "lt" => TokenType::Lt,
                    "le" => TokenType::Le,
                    "gt" => TokenType::Gt,
                    "ge" => TokenType::Ge,
                    "not" => TokenType::Not,
                    "neg" => TokenType::Neg,
                    "load" => TokenType::Load,
                    "store" => TokenType::Store,
                    "alloc_stack" => TokenType::AllocStack,
                    "alloc_heap" => TokenType::AllocHeap,
                    "free_heap" => TokenType::FreeHeap,
                    "getelementptr" => TokenType::GetElementPtr,
                    "call" => TokenType::Call,
                    "syscall" => TokenType::Syscall,
                    "phi" => TokenType::Phi,
                    "select" => TokenType::Select,
                    "ret" => TokenType::Ret,
                    "br" => TokenType::Br,
                    "br_cond" => TokenType::BrCond,
                    "switch" => TokenType::Switch,
                    "i1" => TokenType::I1,
                    "i8" => TokenType::I8,
                    "i16" => TokenType::I16,
                    "i32" => TokenType::I32,
                    "i64" => TokenType::I64,
                    "f32" => TokenType::F32,
                    "f64" => TokenType::F64,
                    "unit" => TokenType::Unit,
                    "ptr" => TokenType::Ptr,
                    "array" => TokenType::Array,
                    _ => {
                        // Check if it's a label (ends with :)
                        if let Some(&':') = self.peek() {
                            // It's a label definition, but the colon is a separate token in our logic?
                            // Actually, BasicBlock ::= LABEL ":" ...
                            // So we can return Identifier here and Colon next.
                            // Or we can have a Label token.
                            // Let's stick to Identifier and let parser handle it,
                            // OR if we want to be strict about LABEL regex.
                            TokenType::Identifier(ident)
                        } else {
                            TokenType::Identifier(ident)
                        }
                    }
                }
            }
            _ => TokenType::Identifier(c.to_string()), // Fallback
        };

        Token { kind, line: start_line, col: start_col }
    }

    fn lex_number(&mut self, first: char, line: usize, col: usize) -> Token {
        let mut s = String::new();
        s.push(first);
        let mut is_float = false;

        while let Some(&ch) = self.peek() {
            if ch.is_digit(10) {
                s.push(self.advance().unwrap());
            } else if ch == '.' && !is_float {
                is_float = true;
                s.push(self.advance().unwrap());
            } else {
                break;
            }
        }

        if is_float {
            Token { kind: TokenType::Float(s.parse().unwrap_or(0.0)), line, col }
        } else {
            Token { kind: TokenType::Integer(s.parse().unwrap_or(0)), line, col }
        }
    }
}
