use crate::lexer::{Lexer, Token};

#[derive(Debug)]
pub enum TopLevel {
    Function(Function),
    Global(String, i64), // name, size (0 for scalar)
    GlobalScalar(String, i64), // name, initial_value
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub args: Vec<String>,
    pub body: Stmt,
}

#[derive(Debug)]
pub enum Stmt {
    Return(Expr),
    If(Expr, Box<Stmt>, Option<Box<Stmt>>),
    While(Expr, Box<Stmt>),
    Block(Vec<Stmt>),
    Decl(String, Expr),
    DeclArray(String, i64),
    Expr(Expr),
}

#[derive(Debug)]
pub enum Expr {
    Number(i64),
    Var(String),
    Binary(Box<Expr>, Op, Box<Expr>),
    Call(String, Vec<Expr>),
    Assignment(Box<Expr>, Box<Expr>), // lvalue, rvalue
    Index(Box<Expr>, Box<Expr>), // array, index
    Unary(UnaryOp, Box<Expr>),
}

#[derive(Debug)]
pub enum Op {
    Add, Sub, Mul, Div, Eq, Ne, Lt, Gt
}

#[derive(Debug)]
pub enum UnaryOp {
    Neg, Not
}

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
}

impl<'a> Parser<'a> {
    pub fn new(mut lexer: Lexer<'a>) -> Self {
        let current_token = lexer.next_token();
        Parser { lexer, current_token }
    }

    fn eat(&mut self, token: Token) {
        let matches = match (&self.current_token, &token) {
            (Token::Identifier(_), Token::Identifier(_)) => true,
            (Token::Number(_), Token::Number(_)) => true,
            (a, b) => a == b,
        };
        if matches {
            self.current_token = self.lexer.next_token();
        } else {
            panic!("Expected {:?}, got {:?}", token, self.current_token);
        }
    }

    pub fn parse_program(&mut self) -> Vec<TopLevel> {
        let mut items = Vec::new();
        while self.current_token != Token::EOF {
            items.push(self.parse_top_level());
        }
        items
    }

    fn parse_top_level(&mut self) -> TopLevel {
        self.eat(Token::Int);
        let name = match &self.current_token {
            Token::Main => {
                self.eat(Token::Main);
                "main".to_string()
            },
            Token::Identifier(s) => {
                let n = s.clone();
                self.eat(Token::Identifier(String::new()));
                n
            },
            _ => panic!("Expected function or global name, got {:?}", self.current_token),
        };

        if self.current_token == Token::LParen {
            self.eat(Token::LParen);
            let mut args = Vec::new();
            if self.current_token != Token::RParen {
                loop {
                    self.eat(Token::Int);
                    if let Token::Identifier(arg_name) = &self.current_token {
                        args.push(arg_name.clone());
                        self.eat(Token::Identifier(String::new()));
                    } else {
                        panic!("Expected argument name");
                    }

                    if self.current_token == Token::Comma {
                        self.eat(Token::Comma);
                    } else {
                        break;
                    }
                }
            }
            self.eat(Token::RParen);
            let body = self.parse_block();
            TopLevel::Function(Function { name, args, body })
        } else if self.current_token == Token::LBracket {
            self.eat(Token::LBracket);
            let size = if let Token::Number(n) = self.current_token {
                self.eat(Token::Number(0));
                n
            } else {
                panic!("Expected number for array size");
            };
            self.eat(Token::RBracket);
            self.eat(Token::Semi);
            TopLevel::Global(name, size)
        } else if self.current_token == Token::Assign {
            self.eat(Token::Assign);
            let val = if let Token::Number(n) = self.current_token {
                self.eat(Token::Number(0));
                n
            } else {
                panic!("Expected number for global init");
            };
            self.eat(Token::Semi);
            TopLevel::GlobalScalar(name, val)
        } else if self.current_token == Token::Semi {
             self.eat(Token::Semi);
             TopLevel::GlobalScalar(name, 0)
        } else {
            panic!("Unexpected token at top level: {:?}", self.current_token);
        }
    }

    fn parse_block(&mut self) -> Stmt {
        self.eat(Token::LBrace);
        let mut stmts = Vec::new();
        while self.current_token != Token::RBrace && self.current_token != Token::EOF {
            stmts.push(self.parse_stmt());
        }
        self.eat(Token::RBrace);
        Stmt::Block(stmts)
    }

    fn parse_stmt(&mut self) -> Stmt {
        match self.current_token {
            Token::Int => {
                self.eat(Token::Int);
                if let Token::Identifier(name) = self.current_token.clone() {
                    self.eat(Token::Identifier("".to_string()));

                    if self.current_token == Token::LBracket {
                        // Array declaration: int a[10];
                        self.eat(Token::LBracket);
                        let size = if let Token::Number(n) = self.current_token {
                            self.eat(Token::Number(0));
                            n
                        } else {
                            panic!("Expected number for array size");
                        };
                        self.eat(Token::RBracket);
                        self.eat(Token::Semi);
                        Stmt::DeclArray(name, size)
                    } else {
                        // Variable declaration: int a = 10;
                        self.eat(Token::Assign);
                        let expr = self.parse_expr();
                        self.eat(Token::Semi);
                        Stmt::Decl(name, expr)
                    }
                } else {
                    panic!("Expected identifier after int");
                }
            }
            Token::Return => {
                self.eat(Token::Return);
                let expr = self.parse_expr();
                self.eat(Token::Semi);
                Stmt::Return(expr)
            }
            Token::If => {
                self.eat(Token::If);
                self.eat(Token::LParen);
                let cond = self.parse_expr();
                self.eat(Token::RParen);
                let then_branch = self.parse_stmt();
                let else_branch = if self.current_token == Token::Else {
                    self.eat(Token::Else);
                    Some(Box::new(self.parse_stmt()))
                } else {
                    None
                };
                Stmt::If(cond, Box::new(then_branch), else_branch)
            }
            Token::While => {
                self.eat(Token::While);
                self.eat(Token::LParen);
                let cond = self.parse_expr();
                self.eat(Token::RParen);
                let body = self.parse_stmt();
                Stmt::While(cond, Box::new(body))
            }
            Token::LBrace => self.parse_block(),
            _ => {
                let expr = self.parse_expr();
                self.eat(Token::Semi);
                Stmt::Expr(expr)
            }
        }
    }

    fn parse_expr(&mut self) -> Expr {
        let left = self.parse_equality();
        if self.current_token == Token::Assign {
            self.eat(Token::Assign);
            let right = self.parse_expr();
            match left {
                Expr::Var(_) | Expr::Index(_, _) => {
                    return Expr::Assignment(Box::new(left), Box::new(right));
                }
                _ => panic!("Invalid lvalue for assignment"),
            }
        }
        left
    }

    fn parse_equality(&mut self) -> Expr {
        let mut left = self.parse_relational();
        loop {
            match self.current_token {
                Token::Eq => {
                    self.eat(Token::Eq);
                    let right = self.parse_relational();
                    left = Expr::Binary(Box::new(left), Op::Eq, Box::new(right));
                }
                Token::Ne => {
                    self.eat(Token::Ne);
                    let right = self.parse_relational();
                    left = Expr::Binary(Box::new(left), Op::Ne, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_relational(&mut self) -> Expr {
        let mut left = self.parse_add();
        loop {
            match self.current_token {
                Token::Lt => {
                    self.eat(Token::Lt);
                    let right = self.parse_add();
                    left = Expr::Binary(Box::new(left), Op::Lt, Box::new(right));
                }
                Token::Gt => {
                    self.eat(Token::Gt);
                    let right = self.parse_add();
                    left = Expr::Binary(Box::new(left), Op::Gt, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_add(&mut self) -> Expr {
        let mut left = self.parse_mul();
        loop {
            match self.current_token {
                Token::Plus => {
                    self.eat(Token::Plus);
                    let right = self.parse_mul();
                    left = Expr::Binary(Box::new(left), Op::Add, Box::new(right));
                }
                Token::Minus => {
                    self.eat(Token::Minus);
                    let right = self.parse_mul();
                    left = Expr::Binary(Box::new(left), Op::Sub, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_mul(&mut self) -> Expr {
        let mut left = self.parse_unary();
        loop {
            match self.current_token {
                Token::Star => {
                    self.eat(Token::Star);
                    let right = self.parse_unary();
                    left = Expr::Binary(Box::new(left), Op::Mul, Box::new(right));
                }
                Token::Slash => {
                    self.eat(Token::Slash);
                    let right = self.parse_unary();
                    left = Expr::Binary(Box::new(left), Op::Div, Box::new(right));
                }
                _ => break,
            }
        }
        left
    }

    fn parse_unary(&mut self) -> Expr {
        match self.current_token {
            Token::Minus => {
                self.eat(Token::Minus);
                let expr = self.parse_unary();
                Expr::Unary(UnaryOp::Neg, Box::new(expr))
            }
            Token::Not => {
                self.eat(Token::Not);
                let expr = self.parse_unary();
                Expr::Unary(UnaryOp::Not, Box::new(expr))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Expr {
        match self.current_token.clone() {
            Token::Number(n) => {
                self.eat(Token::Number(0));
                Expr::Number(n)
            }
            Token::Identifier(name) => {
                self.eat(Token::Identifier("".to_string()));
                if self.current_token == Token::LParen {
                    self.eat(Token::LParen);
                    let mut args = Vec::new();
                    if self.current_token != Token::RParen {
                        args.push(self.parse_expr());
                        while self.current_token == Token::Comma {
                            self.eat(Token::Comma);
                            args.push(self.parse_expr());
                        }
                    }
                    self.eat(Token::RParen);
                    Expr::Call(name, args)
                } else if self.current_token == Token::LBracket {
                    // Array access: a[i]
                    self.eat(Token::LBracket);
                    let index = self.parse_expr();
                    self.eat(Token::RBracket);
                    Expr::Index(Box::new(Expr::Var(name)), Box::new(index))
                } else {
                    Expr::Var(name)
                }
            }
            Token::LParen => {
                self.eat(Token::LParen);
                let expr = self.parse_expr();
                self.eat(Token::RParen);
                expr
            }
            _ => panic!("Unexpected token in expression: {:?}", self.current_token),
        }
    }
}
