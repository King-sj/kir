use crate::token::{Token, TokenType};
use crate::lexer::Lexer;
use crate::ast::*;

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
}

impl<'a> Parser<'a> {
    pub fn new(mut lexer: Lexer<'a>) -> Self {
        let current_token = lexer.next_token();
        Parser { lexer, current_token }
    }

    fn eat(&mut self, expected: TokenType) -> Result<(), String> {
        if std::mem::discriminant(&self.current_token.kind) == std::mem::discriminant(&expected) {
            self.current_token = self.lexer.next_token();
            Ok(())
        } else {
            Err(format!("Expected {:?}, found {:?} at {}:{}", expected, self.current_token.kind, self.current_token.line, self.current_token.col))
        }
    }

    fn check(&self, kind: &TokenType) -> bool {
        std::mem::discriminant(&self.current_token.kind) == std::mem::discriminant(kind)
    }

    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut decls = Vec::new();
        while !self.check(&TokenType::EOF) {
            decls.push(self.parse_top_level()?);
        }
        Ok(Program { decls })
    }

    fn parse_top_level(&mut self) -> Result<TopLevel, String> {
        match &self.current_token.kind {
            TokenType::Pub => {
                self.eat(TokenType::Pub)?;
                match &self.current_token.kind {
                    TokenType::Func => self.parse_function(false, true),
                    TokenType::Global => self.parse_global(true),
                    _ => Err("Expected func or global after pub".to_string()),
                }
            }
            TokenType::Func => self.parse_function(false, false),
            TokenType::Decl => {
                self.eat(TokenType::Decl)?;
                self.parse_function(true, false) // decls are implicitly external/public but we handle them separately
            }
            TokenType::Global => self.parse_global(false),
            TokenType::Type => self.parse_struct(),
            TokenType::Import => self.parse_import(),
            _ => Err(format!("Unexpected token at top level: {:?}", self.current_token)),
        }
    }

    fn parse_import(&mut self) -> Result<TopLevel, String> {
        self.eat(TokenType::Import)?;
        let path = match &self.current_token.kind {
            TokenType::StringLiteral(s) => s.clone(),
            _ => return Err("Expected string literal for import path".to_string()),
        };
        self.eat(TokenType::StringLiteral("".to_string()))?;
        self.eat(TokenType::As)?;
        let alias = match &self.current_token.kind {
            TokenType::Identifier(s) => s.clone(),
            _ => return Err("Expected identifier for import alias".to_string()),
        };
        self.eat(TokenType::Identifier("".to_string()))?;
        Ok(TopLevel::Import(path, alias))
    }

    fn parse_struct(&mut self) -> Result<TopLevel, String> {
        self.eat(TokenType::Type)?;
        let name = match &self.current_token.kind {
            TokenType::Identifier(s) => s.clone(),
            _ => return Err("Expected identifier for struct name".to_string()),
        };
        self.eat(TokenType::Identifier("".to_string()))?;
        self.eat(TokenType::Equal)?;
        self.eat(TokenType::Struct)?;
        self.eat(TokenType::LBrace)?;

        let mut fields = Vec::new();
        if !self.check(&TokenType::RBrace) {
            loop {
                fields.push(self.parse_type()?);
                if self.check(&TokenType::Comma) {
                    self.eat(TokenType::Comma)?;
                } else {
                    break;
                }
            }
        }
        self.eat(TokenType::RBrace)?;
        Ok(TopLevel::Struct(StructDef { name, fields }))
    }

    fn parse_global(&mut self, is_pub: bool) -> Result<TopLevel, String> {
        self.eat(TokenType::Global)?;
        let name = match &self.current_token.kind {
            TokenType::Identifier(s) => s.clone(),
            _ => return Err("Expected identifier for global name".to_string()),
        };
        self.eat(TokenType::Identifier("".to_string()))?;
        self.eat(TokenType::Equal)?;
        let value = self.parse_const_value()?;
        Ok(TopLevel::Global(Global { name, ty: None, value, is_pub }))
    }

    fn parse_function(&mut self, is_decl: bool, is_pub: bool) -> Result<TopLevel, String> {
        if !is_decl {
            self.eat(TokenType::Func)?;
        }

        let name = match &self.current_token.kind {
            TokenType::Identifier(s) => s.clone(),
            _ => return Err("Expected function name".to_string()),
        };
        self.eat(TokenType::Identifier("".to_string()))?;

        self.eat(TokenType::LParen)?;
        let mut params = Vec::new();
        let mut is_variadic = false;
        if !self.check(&TokenType::RParen) {
            loop {
                if self.check(&TokenType::DotDotDot) {
                    self.eat(TokenType::DotDotDot)?;
                    is_variadic = true;
                    break;
                }

                let ty = self.parse_type()?;
                let pname = if is_decl {
                    // In decl, param name is optional in some languages, but grammar says Param ::= Type IDENTIFIER
                    // Let's assume it's required or we can skip it if not present?
                    // Grammar: Param ::= Type IDENTIFIER
                    match &self.current_token.kind {
                        TokenType::Identifier(s) => {
                            let n = s.clone();
                            self.eat(TokenType::Identifier("".to_string()))?;
                            n
                        },
                        _ => return Err("Expected parameter name".to_string()),
                    }
                } else {
                    match &self.current_token.kind {
                        TokenType::Identifier(s) => {
                            let n = s.clone();
                            self.eat(TokenType::Identifier("".to_string()))?;
                            n
                        },
                        _ => return Err("Expected parameter name".to_string()),
                    }
                };
                params.push((ty, pname));

                if self.check(&TokenType::Comma) {
                    self.eat(TokenType::Comma)?;
                } else {
                    break;
                }
            }
        }
        self.eat(TokenType::RParen)?;

        self.eat(TokenType::Arrow)?;
        let ret_type = self.parse_type()?;

        if is_decl {
            Ok(TopLevel::Function(Function {
                name,
                params,
                ret_type,
                blocks: Vec::new(),
                is_decl: true,
                is_pub: true, // Decls are always public/external
                is_variadic,
            }))
        } else {
            self.eat(TokenType::LBrace)?;
            let mut blocks = Vec::new();
            while !self.check(&TokenType::RBrace) {
                blocks.push(self.parse_basic_block()?);
            }
            self.eat(TokenType::RBrace)?;

            Ok(TopLevel::Function(Function {
                name,
                params,
                ret_type,
                blocks,
                is_decl: false,
                is_pub,
                is_variadic,
            }))
        }
    }

    fn parse_basic_block(&mut self) -> Result<BasicBlock, String> {
        let label = match &self.current_token.kind {
            TokenType::Identifier(s) => s.clone(),
            _ => return Err("Expected label for basic block".to_string()),
        };
        self.eat(TokenType::Identifier("".to_string()))?;
        self.eat(TokenType::Colon)?;

        let mut instrs = Vec::new();
        let terminator;

        loop {
            if self.is_terminator() {
                terminator = self.parse_terminator()?;
                break;
            } else {
                instrs.push(self.parse_instruction()?);
            }
        }

        Ok(BasicBlock { label, instrs, terminator })
    }

    fn is_terminator(&self) -> bool {
        matches!(self.current_token.kind, TokenType::Ret | TokenType::Br | TokenType::BrCond | TokenType::Switch)
    }

    fn parse_terminator(&mut self) -> Result<Terminator, String> {
        match self.current_token.kind {
            TokenType::Ret => {
                self.eat(TokenType::Ret)?;
                let ty = self.parse_type()?;
                let op = self.parse_operand()?;
                Ok(Terminator::Ret(ty, op))
            }
            TokenType::Br => {
                self.eat(TokenType::Br)?;
                let label = match &self.current_token.kind {
                    TokenType::Identifier(s) => s.clone(),
                    _ => return Err("Expected label for br".to_string()),
                };
                self.eat(TokenType::Identifier("".to_string()))?;
                Ok(Terminator::Br(label))
            }
            TokenType::BrCond => {
                self.eat(TokenType::BrCond)?;
                let cond = self.parse_operand()?;
                self.eat(TokenType::Comma)?;
                let then_label = match &self.current_token.kind {
                    TokenType::Identifier(s) => s.clone(),
                    _ => return Err("Expected label for br_cond".to_string()),
                };
                self.eat(TokenType::Identifier("".to_string()))?;
                self.eat(TokenType::Comma)?;
                let else_label = match &self.current_token.kind {
                    TokenType::Identifier(s) => s.clone(),
                    _ => return Err("Expected label for br_cond".to_string()),
                };
                self.eat(TokenType::Identifier("".to_string()))?;
                Ok(Terminator::BrCond(cond, then_label, else_label))
            }
            // Implement others as needed
            _ => Err("Not a terminator".to_string()),
        }
    }

    fn parse_instruction(&mut self) -> Result<Instruction, String> {
        // Check for AssignInstr: %name = ...
        if let TokenType::Identifier(name) = &self.current_token.kind {
            if name.starts_with('%') {
                let var_name = name.clone();
                self.eat(TokenType::Identifier("".to_string()))?;
                self.eat(TokenType::Equal)?;
                let expr = self.parse_expr()?;
                return Ok(Instruction::Assign(var_name, expr));
            }
        }

        // Check for Store, Call, Free
        match self.current_token.kind {
            TokenType::Store => {
                self.eat(TokenType::Store)?;
                let ty1 = self.parse_type()?;
                let val = self.parse_operand()?;
                self.eat(TokenType::Comma)?;
                let ty2 = self.parse_type()?;
                let ptr = self.parse_operand()?;
                Ok(Instruction::Store(ty1, val, ty2, ptr))
            }
            TokenType::Call | TokenType::Syscall => {
                let expr = self.parse_expr()?;
                Ok(Instruction::Expr(expr))
            }
            _ => Err(format!("Unknown instruction start: {:?}", self.current_token)),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        match self.current_token.kind {
            TokenType::Add | TokenType::Sub | TokenType::Mul | TokenType::Div | TokenType::Rem |
            TokenType::And | TokenType::Or | TokenType::Xor | TokenType::Shl | TokenType::Lshr | TokenType::Ashr |
            TokenType::Eq | TokenType::Ne | TokenType::Lt | TokenType::Le | TokenType::Gt | TokenType::Ge => {
                let op = self.parse_binary_op()?;
                let ty = self.parse_type()?;
                let lhs = self.parse_operand()?;
                self.eat(TokenType::Comma)?;
                let rhs = self.parse_operand()?;
                Ok(Expr::Binary(op, ty, lhs, rhs))
            }
            TokenType::GetElementPtr => {
                self.eat(TokenType::GetElementPtr)?;
                let ty = self.parse_type()?;
                let ptr = self.parse_operand()?;
                self.eat(TokenType::Comma)?;
                let indices = self.parse_operand_list()?;
                Ok(Expr::GetElementPtr(ty, ptr, indices))
            }
            TokenType::Call => {
                self.eat(TokenType::Call)?;
                let ty = self.parse_type()?;
                let func = self.parse_operand()?;
                self.eat(TokenType::LParen)?;
                let args = self.parse_arg_list()?;
                self.eat(TokenType::RParen)?;
                Ok(Expr::Call(ty, func, args))
            }
            TokenType::Syscall => {
                self.eat(TokenType::Syscall)?;
                let id = match self.current_token.kind {
                    TokenType::Integer(i) => i,
                    _ => return Err("Expected integer for syscall id".to_string()),
                };
                self.eat(TokenType::Integer(0))?;
                self.eat(TokenType::Comma)?;
                let args = self.parse_operand_list()?;
                Ok(Expr::Syscall(id, args))
            }
            TokenType::Load => {
                self.eat(TokenType::Load)?;
                let ty = self.parse_type()?;
                self.eat(TokenType::Comma)?;
                let ptr_ty = self.parse_type()?;
                let ptr = self.parse_operand()?;
                Ok(Expr::Load(ty, ptr_ty, ptr))
            }
            TokenType::AllocStack => {
                self.eat(TokenType::AllocStack)?;
                let ty = self.parse_type()?;
                Ok(Expr::AllocStack(ty))
            }
            TokenType::Integer(_) | TokenType::Float(_) | TokenType::StringLiteral(_) | TokenType::Identifier(_) => {
                let op = self.parse_operand()?;
                Ok(Expr::Value(op))
            }
            _ => Err(format!("Unknown expression start: {:?}", self.current_token)),
        }
    }

    fn parse_binary_op(&mut self) -> Result<BinaryOp, String> {
        let op = match self.current_token.kind {
            TokenType::Add => BinaryOp::Add,
            TokenType::Sub => BinaryOp::Sub,
            TokenType::Mul => BinaryOp::Mul,
            TokenType::Div => BinaryOp::Div,
            TokenType::Rem => BinaryOp::Rem,
            TokenType::And => BinaryOp::And,
            TokenType::Or => BinaryOp::Or,
            TokenType::Xor => BinaryOp::Xor,
            TokenType::Shl => BinaryOp::Shl,
            TokenType::Lshr => BinaryOp::Lshr,
            TokenType::Ashr => BinaryOp::Ashr,
            TokenType::Eq => BinaryOp::Eq,
            TokenType::Ne => BinaryOp::Ne,
            TokenType::Lt => BinaryOp::Lt,
            TokenType::Le => BinaryOp::Le,
            TokenType::Gt => BinaryOp::Gt,
            TokenType::Ge => BinaryOp::Ge,
            _ => return Err("Expected binary operator".to_string()),
        };
        self.eat(self.current_token.kind.clone())?;
        Ok(op)
    }

    fn parse_operand(&mut self) -> Result<Operand, String> {
        match &self.current_token.kind {
            TokenType::Identifier(s) => {
                let name = s.clone();
                self.eat(TokenType::Identifier("".to_string()))?;
                Ok(Operand::Var(name))
            }
            _ => {
                let val = self.parse_const_value()?;
                Ok(Operand::Const(val))
            }
        }
    }

    fn parse_const_value(&mut self) -> Result<ConstValue, String> {
        match &self.current_token.kind {
            TokenType::Integer(i) => {
                let val = *i;
                self.eat(TokenType::Integer(0))?;
                Ok(ConstValue::Int(val))
            }
            TokenType::Float(f) => {
                let val = *f;
                self.eat(TokenType::Float(0.0))?;
                Ok(ConstValue::Float(val))
            }
            TokenType::StringLiteral(s) => {
                let val = s.clone();
                self.eat(TokenType::StringLiteral("".to_string()))?;
                Ok(ConstValue::String(val))
            }
            TokenType::ZeroInit => {
                self.eat(TokenType::ZeroInit)?;
                let ty = self.parse_type()?;
                Ok(ConstValue::ZeroInit(ty))
            }
            TokenType::LBracket => {
                // Array constant: [val, val, ...]
                self.eat(TokenType::LBracket)?;
                let mut vals = Vec::new();
                if !self.check(&TokenType::RBracket) {
                    loop {
                        vals.push(self.parse_const_value()?);
                        if self.check(&TokenType::Comma) {
                            self.eat(TokenType::Comma)?;
                        } else {
                            break;
                        }
                    }
                }
                self.eat(TokenType::RBracket)?;
                Ok(ConstValue::Array(vals))
            }
            _ => Err(format!("Expected constant value, found {:?}", self.current_token)),
        }
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        match &self.current_token.kind {
            TokenType::I1 => { self.eat(TokenType::I1)?; Ok(Type::I1) }
            TokenType::I8 => { self.eat(TokenType::I8)?; Ok(Type::I8) }
            TokenType::I16 => { self.eat(TokenType::I16)?; Ok(Type::I16) }
            TokenType::I32 => { self.eat(TokenType::I32)?; Ok(Type::I32) }
            TokenType::I64 => { self.eat(TokenType::I64)?; Ok(Type::I64) }
            TokenType::F32 => { self.eat(TokenType::F32)?; Ok(Type::F32) }
            TokenType::F64 => { self.eat(TokenType::F64)?; Ok(Type::F64) }
            TokenType::Unit => { self.eat(TokenType::Unit)?; Ok(Type::Unit) }
            TokenType::Ptr => {
                self.eat(TokenType::Ptr)?;
                self.eat(TokenType::Lt)?;
                let inner = self.parse_type()?;
                self.eat(TokenType::Gt)?;
                Ok(Type::Ptr(Box::new(inner)))
            }
            TokenType::Array => {
                self.eat(TokenType::Array)?;
                self.eat(TokenType::LBracket)?;
                let size = match self.current_token.kind {
                    TokenType::Integer(i) => i as u64,
                    _ => return Err("Expected array size".to_string()),
                };
                self.eat(TokenType::Integer(0))?;
                self.eat(TokenType::Identifier("x".to_string()))?; // Expect 'x'
                let ty = self.parse_type()?;
                self.eat(TokenType::RBracket)?;
                Ok(Type::Array(size, Box::new(ty)))
            }
            TokenType::Struct => {
                self.eat(TokenType::Struct)?;
                self.eat(TokenType::LBrace)?;
                let mut fields = Vec::new();
                if !self.check(&TokenType::RBrace) {
                    loop {
                        fields.push(self.parse_type()?);
                        if self.check(&TokenType::Comma) {
                            self.eat(TokenType::Comma)?;
                        } else {
                            break;
                        }
                    }
                }
                self.eat(TokenType::RBrace)?;
                Ok(Type::Struct(fields))
            }
            TokenType::Func => {
                self.eat(TokenType::Func)?;
                self.eat(TokenType::Lt)?;
                let ret = self.parse_type()?;
                let mut params = Vec::new();
                while self.check(&TokenType::Comma) {
                    self.eat(TokenType::Comma)?;
                    params.push(self.parse_type()?);
                }
                self.eat(TokenType::Gt)?;
                Ok(Type::Func(params, Box::new(ret)))
            }
            TokenType::Identifier(s) => {
                let name = s.clone();
                self.eat(TokenType::Identifier("".to_string()))?;
                Ok(Type::Named(name))
            }
            _ => Err(format!("Expected type, found {:?}", self.current_token)),
        }
    }

    fn parse_arg_list(&mut self) -> Result<Vec<Operand>, String> {
        let mut args = Vec::new();
        if !self.check(&TokenType::RParen) {
            loop {
                args.push(self.parse_operand()?);
                if self.check(&TokenType::Comma) {
                    self.eat(TokenType::Comma)?;
                } else {
                    break;
                }
            }
        }
        Ok(args)
    }

    fn parse_operand_list(&mut self) -> Result<Vec<Operand>, String> {
        let mut args = Vec::new();
        loop {
            args.push(self.parse_operand()?);
            if self.check(&TokenType::Comma) {
                self.eat(TokenType::Comma)?;
            } else {
                break;
            }
        }
        Ok(args)
    }
}
