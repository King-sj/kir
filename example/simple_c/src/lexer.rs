#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Int,
    Main,
    Return,
    If,
    Else,
    While,
    Identifier(String),
    Number(i64),
    Plus,
    Minus,
    Star,
    Slash,
    Assign,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Semi,
    Eq, // ==
    Ne, // !=
    Lt, // <
    Gt, // >
    Not, // !
    Comma,
    EOF,
}

pub struct Lexer<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer { input, pos: 0 }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();
        if self.pos >= self.input.len() {
            return Token::EOF;
        }

        let c = self.current_char();
        match c {
            '+' => { self.advance(); Token::Plus }
            '-' => { self.advance(); Token::Minus }
            '*' => { self.advance(); Token::Star }
            '/' => { self.advance(); Token::Slash }
            '(' => { self.advance(); Token::LParen }
            ')' => { self.advance(); Token::RParen }
            '{' => { self.advance(); Token::LBrace }
            '}' => { self.advance(); Token::RBrace }
            '[' => { self.advance(); Token::LBracket }
            ']' => { self.advance(); Token::RBracket }
            ';' => { self.advance(); Token::Semi }
            ',' => { self.advance(); Token::Comma }
            '=' => {
                self.advance();
                if self.current_char() == '=' {
                    self.advance();
                    Token::Eq
                } else {
                    Token::Assign
                }
            }
            '!' => {
                self.advance();
                if self.current_char() == '=' {
                    self.advance();
                    Token::Ne
                } else {
                    Token::Not
                }
            }
            '<' => { self.advance(); Token::Lt }
            '>' => { self.advance(); Token::Gt }
            _ if c.is_digit(10) => self.read_number(),
            _ if c.is_alphabetic() || c == '_' => self.read_identifier(),
            _ => panic!("Unexpected char: {}", c),
        }
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() && self.current_char().is_whitespace() {
            self.advance();
        }
    }

    fn current_char(&self) -> char {
        if self.pos >= self.input.len() {
            '\0'
        } else {
            self.input[self.pos..].chars().next().unwrap()
        }
    }

    fn advance(&mut self) {
        if self.pos < self.input.len() {
            self.pos += self.current_char().len_utf8();
        }
    }

    fn read_number(&mut self) -> Token {
        let start = self.pos;
        while self.pos < self.input.len() && self.current_char().is_digit(10) {
            self.advance();
        }
        let text = &self.input[start..self.pos];
        Token::Number(text.parse().unwrap())
    }

    fn read_identifier(&mut self) -> Token {
        let start = self.pos;
        while self.pos < self.input.len() && (self.current_char().is_alphanumeric() || self.current_char() == '_') {
            self.advance();
        }
        let text = &self.input[start..self.pos];
        match text {
            "int" => Token::Int,
            "main" => Token::Main,
            "return" => Token::Return,
            "if" => Token::If,
            "else" => Token::Else,
            "while" => Token::While,
            _ => Token::Identifier(text.to_string()),
        }
    }
}
