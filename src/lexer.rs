use crate::token::{Token, TokenType};
use crate::automata::{LexerGenerator, CombinedDFA};
use std::str::Chars;

pub struct Lexer<'a> {
    input: &'a str,
    pos: usize,
    line: usize,
    col: usize,
    dfa: CombinedDFA,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input,
            pos: 0,
            line: 1,
            col: 1,
            dfa: Self::build_dfa(),
        }
    }

    fn build_dfa() -> CombinedDFA {
        let mut generator = LexerGenerator::new();

        // Definitions
        generator.define("DIGIT", "[0-9]").unwrap();
        generator.define("LETTER", "[a-zA-Z_]").unwrap();
        generator.define("ALPHANUM", "[a-zA-Z0-9_.]").unwrap();

        // Keywords
        generator.add_token("KW_FUNC", "func").unwrap();
        generator.add_token("KW_DECL", "decl").unwrap();
        generator.add_token("KW_GLOBAL", "global").unwrap();
        generator.add_token("KW_TYPE", "type").unwrap();
        generator.add_token("KW_STRUCT", "struct").unwrap();
        generator.add_token("KW_IMPORT", "import").unwrap();
        generator.add_token("KW_AS", "as").unwrap();
        generator.add_token("KW_PUB", "pub").unwrap();

        // Instructions
        generator.add_token("KW_ADD", "add").unwrap();
        generator.add_token("KW_SUB", "sub").unwrap();
        generator.add_token("KW_MUL", "mul").unwrap();
        generator.add_token("KW_DIV", "div").unwrap();
        generator.add_token("KW_REM", "rem").unwrap();
        generator.add_token("KW_AND", "and").unwrap();
        generator.add_token("KW_OR", "or").unwrap();
        generator.add_token("KW_XOR", "xor").unwrap();
        generator.add_token("KW_SHL", "shl").unwrap();
        generator.add_token("KW_LSHR", "lshr").unwrap();
        generator.add_token("KW_ASHR", "ashr").unwrap();
        generator.add_token("KW_EQ", "eq").unwrap();
        generator.add_token("KW_NE", "ne").unwrap();
        generator.add_token("KW_LT", "lt").unwrap();
        generator.add_token("KW_LE", "le").unwrap();
        generator.add_token("KW_GT", "gt").unwrap();
        generator.add_token("KW_GE", "ge").unwrap();
        generator.add_token("KW_NOT", "not").unwrap();
        generator.add_token("KW_NEG", "neg").unwrap();
        generator.add_token("KW_LOAD", "load").unwrap();
        generator.add_token("KW_STORE", "store").unwrap();
        generator.add_token("KW_ALLOC_STACK", "alloc_stack").unwrap();
        generator.add_token("KW_ALLOC_HEAP", "alloc_heap").unwrap();
        generator.add_token("KW_FREE_HEAP", "free_heap").unwrap();
        generator.add_token("KW_GETELEMENTPTR", "getelementptr").unwrap();
        generator.add_token("KW_CALL", "call").unwrap();
        generator.add_token("KW_SYSCALL", "syscall").unwrap();
        generator.add_token("KW_PHI", "phi").unwrap();
        generator.add_token("KW_SELECT", "select").unwrap();
        generator.add_token("KW_RET", "ret").unwrap();
        generator.add_token("KW_BR_COND", "br_cond").unwrap(); // Must be before br
        generator.add_token("KW_BR", "br").unwrap();
        generator.add_token("KW_SWITCH", "switch").unwrap();

        // Types
        generator.add_token("TY_I1", "i1").unwrap();
        generator.add_token("TY_I8", "i8").unwrap();
        generator.add_token("TY_I16", "i16").unwrap();
        generator.add_token("TY_I32", "i32").unwrap();
        generator.add_token("TY_I64", "i64").unwrap();
        generator.add_token("TY_F32", "f32").unwrap();
        generator.add_token("TY_F64", "f64").unwrap();
        generator.add_token("TY_UNIT", "unit").unwrap();
        generator.add_token("TY_PTR", "ptr").unwrap();
        generator.add_token("TY_ARRAY", "array").unwrap();
        generator.add_token("KW_ZEROINIT", "zeroinitializer").unwrap();

        // Symbols
        generator.add_token("SYM_ARROW", "->").unwrap();
        generator.add_token("SYM_DOTDOTDOT", "\\.\\.\\.").unwrap();
        generator.add_token("SYM_LPAREN", "\\(").unwrap();
        generator.add_token("SYM_RPAREN", "\\)").unwrap();
        generator.add_token("SYM_LBRACE", "\\{").unwrap();
        generator.add_token("SYM_RBRACE", "\\}").unwrap();
        generator.add_token("SYM_LBRACKET", "\\[").unwrap();
        generator.add_token("SYM_RBRACKET", "\\]").unwrap();
        generator.add_token("SYM_COMMA", ",").unwrap();
        generator.add_token("SYM_COLON", ":").unwrap();
        generator.add_token("SYM_EQUAL", "=").unwrap();
        generator.add_token("SYM_STAR", "\\*").unwrap();
        generator.add_token("SYM_LT", "<").unwrap();
        generator.add_token("SYM_GT", ">").unwrap();

        // Identifiers
        generator.add_token("ID_LOCAL", "%{ALPHANUM}+").unwrap();
        generator.add_token("ID_GLOBAL", "@{ALPHANUM}+").unwrap();
        generator.add_token("ID", "{LETTER}{ALPHANUM}*").unwrap();

        // Numbers
        // Note: Negative numbers are handled by optional -?
        generator.add_token("FLOAT", "-?{DIGIT}+\\.{DIGIT}*").unwrap();
        generator.add_token("INTEGER", "-?{DIGIT}+").unwrap();

        // Fallback for single chars that might be identifiers or symbols not covered
        // generator.add_token("CHAR", ".").unwrap(); // Too broad?

        generator.generate()
    }

    fn advance_n(&mut self, n: usize) {
        for _ in 0..n {
            if self.pos < self.input.len() {
                let c = self.input[self.pos..].chars().next().unwrap();
                if c == '\n' {
                    self.line += 1;
                    self.col = 1;
                } else {
                    self.col += 1;
                }
                self.pos += c.len_utf8();
            }
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            if self.pos >= self.input.len() {
                break;
            }
            let remaining = &self.input[self.pos..];
            let c = remaining.chars().next().unwrap();

            if c.is_whitespace() {
                self.advance_n(c.len_utf8());
            } else if c == ';' {
                // Comment ;
                while self.pos < self.input.len() {
                    let ch = self.input[self.pos..].chars().next().unwrap();
                    if ch == '\n' {
                        break;
                    }
                    self.advance_n(ch.len_utf8());
                }
            } else if remaining.starts_with("//") {
                // Comment //
                while self.pos < self.input.len() {
                    let ch = self.input[self.pos..].chars().next().unwrap();
                    if ch == '\n' {
                        break;
                    }
                    self.advance_n(ch.len_utf8());
                }
            } else {
                break;
            }
        }
    }

    fn lex_string(&mut self) -> Token {
        let start_line = self.line;
        let start_col = self.col;

        self.advance_n(1); // Skip "
        let mut s = String::new();

        while self.pos < self.input.len() {
            let c = self.input[self.pos..].chars().next().unwrap();
            if c == '"' {
                self.advance_n(1);
                break;
            }

            if c == '\\' {
                self.advance_n(1);
                if self.pos < self.input.len() {
                    let escaped = self.input[self.pos..].chars().next().unwrap();
                    match escaped {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        '0' => s.push('\0'),
                        _ => s.push(escaped),
                    }
                    self.advance_n(escaped.len_utf8());
                }
            } else {
                s.push(c);
                self.advance_n(c.len_utf8());
            }
        }

        Token { kind: TokenType::StringLiteral(s), line: start_line, col: start_col }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace_and_comments();

        if self.pos >= self.input.len() {
            return Token { kind: TokenType::EOF, line: self.line, col: self.col };
        }

        let start_line = self.line;
        let start_col = self.col;
        let remaining = &self.input[self.pos..];

        // Handle String Literal manually
        if remaining.starts_with('"') {
            return self.lex_string();
        }

        // Try DFA
        if let Some((token_name, text)) = self.dfa.match_token(remaining) {
            let kind = match token_name.as_str() {
                "KW_FUNC" => TokenType::Func,
                "KW_DECL" => TokenType::Decl,
                "KW_GLOBAL" => TokenType::Global,
                "KW_TYPE" => TokenType::Type,
                "KW_STRUCT" => TokenType::Struct,
                "KW_IMPORT" => TokenType::Import,
                "KW_AS" => TokenType::As,
                "KW_PUB" => TokenType::Pub,

                "KW_ADD" => TokenType::Add,
                "KW_SUB" => TokenType::Sub,
                "KW_MUL" => TokenType::Mul,
                "KW_DIV" => TokenType::Div,
                "KW_REM" => TokenType::Rem,
                "KW_AND" => TokenType::And,
                "KW_OR" => TokenType::Or,
                "KW_XOR" => TokenType::Xor,
                "KW_SHL" => TokenType::Shl,
                "KW_LSHR" => TokenType::Lshr,
                "KW_ASHR" => TokenType::Ashr,
                "KW_EQ" => TokenType::Eq,
                "KW_NE" => TokenType::Ne,
                "KW_LT" => TokenType::Lt,
                "KW_LE" => TokenType::Le,
                "KW_GT" => TokenType::Gt,
                "KW_GE" => TokenType::Ge,
                "KW_NOT" => TokenType::Not,
                "KW_NEG" => TokenType::Neg,
                "KW_LOAD" => TokenType::Load,
                "KW_STORE" => TokenType::Store,
                "KW_ALLOC_STACK" => TokenType::AllocStack,
                "KW_ALLOC_HEAP" => TokenType::AllocHeap,
                "KW_FREE_HEAP" => TokenType::FreeHeap,
                "KW_GETELEMENTPTR" => TokenType::GetElementPtr,
                "KW_CALL" => TokenType::Call,
                "KW_SYSCALL" => TokenType::Syscall,
                "KW_PHI" => TokenType::Phi,
                "KW_SELECT" => TokenType::Select,
                "KW_RET" => TokenType::Ret,
                "KW_BR" => TokenType::Br,
                "KW_BR_COND" => TokenType::BrCond,
                "KW_SWITCH" => TokenType::Switch,

                "TY_I1" => TokenType::I1,
                "TY_I8" => TokenType::I8,
                "TY_I16" => TokenType::I16,
                "TY_I32" => TokenType::I32,
                "TY_I64" => TokenType::I64,
                "TY_F32" => TokenType::F32,
                "TY_F64" => TokenType::F64,
                "TY_UNIT" => TokenType::Unit,
                "TY_PTR" => TokenType::Ptr,
                "TY_ARRAY" => TokenType::Array,
                "KW_ZEROINIT" => TokenType::ZeroInit,

                "SYM_ARROW" => TokenType::Arrow,
                "SYM_DOTDOTDOT" => TokenType::DotDotDot,
                "SYM_LPAREN" => TokenType::LParen,
                "SYM_RPAREN" => TokenType::RParen,
                "SYM_LBRACE" => TokenType::LBrace,
                "SYM_RBRACE" => TokenType::RBrace,
                "SYM_LBRACKET" => TokenType::LBracket,
                "SYM_RBRACKET" => TokenType::RBracket,
                "SYM_COMMA" => TokenType::Comma,
                "SYM_COLON" => TokenType::Colon,
                "SYM_EQUAL" => TokenType::Equal,
                "SYM_STAR" => TokenType::Star,
                "SYM_LT" => TokenType::Lt,
                "SYM_GT" => TokenType::Gt,

                "ID_LOCAL" | "ID_GLOBAL" | "ID" => TokenType::Identifier(text.clone()),

                "INTEGER" => TokenType::Integer(text.parse().unwrap_or(0)),
                "FLOAT" => TokenType::Float(text.parse().unwrap_or(0.0)),

                _ => TokenType::Identifier(text.clone()),
            };

            self.advance_n(text.len());
            return Token { kind, line: start_line, col: start_col };
        }

        // Fallback for single chars (like - if not matched by number, or others)
        let c = remaining.chars().next().unwrap();
        let kind = TokenType::Identifier(c.to_string());
        self.advance_n(c.len_utf8());
        Token { kind, line: start_line, col: start_col }
    }
}

