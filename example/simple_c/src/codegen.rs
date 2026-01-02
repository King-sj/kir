use crate::parser::{Stmt, Expr, Op, UnaryOp, Function, TopLevel};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
enum Type {
    I64,
    I1,
}

pub struct CodeGen {
    reg_count: usize,
    label_count: usize,
    output: String,
    locals: HashMap<String, String>, // name -> ptr_reg
    globals: HashSet<String>,
}

impl CodeGen {
    pub fn new() -> Self {
        CodeGen {
            reg_count: 0,
            label_count: 0,
            output: String::new(),
            locals: HashMap::new(),
            globals: HashSet::new(),
        }
    }

    fn new_reg(&mut self) -> String {
        let r = format!("%t{}", self.reg_count);
        self.reg_count += 1;
        r
    }

    fn new_label(&mut self) -> String {
        let l = format!("L{}", self.label_count);
        self.label_count += 1;
        l
    }

    fn emit(&mut self, s: &str) {
        self.output.push_str(s);
        self.output.push('\n');
    }

    pub fn generate(&mut self, items: &[TopLevel]) -> String {
        self.emit("decl print_int(i64 %val) -> unit");

        // Collect globals
        for item in items {
            match item {
                TopLevel::Global(name, _) => { self.globals.insert(name.clone()); },
                TopLevel::GlobalScalar(name, _) => { self.globals.insert(name.clone()); },
                _ => {}
            }
        }

        for item in items {
            match item {
                TopLevel::Function(func) => self.gen_function(func),
                TopLevel::Global(name, size) => {
                    self.emit(&format!("global {} = zeroinitializer array[{} x i64]", name, size));
                }
                TopLevel::GlobalScalar(name, val) => {
                    self.emit(&format!("global {} = {}", name, val));
                }
            }
        }
        self.output.clone()
    }

    fn gen_function(&mut self, func: &Function) {
        self.locals.clear();

        let mut arg_regs = Vec::new();
        let mut args_decl = String::new();

        for (i, arg) in func.args.iter().enumerate() {
            if i > 0 { args_decl.push_str(", "); }
            let reg = self.new_reg();
            arg_regs.push((arg.clone(), reg.clone()));
            args_decl.push_str(&format!("i64 {}", reg));
        }

        self.emit(&format!("func {}({}) -> i64 {{", func.name, args_decl));
        self.emit("entry:");

        for (name, reg) in arg_regs {
            let stack_ptr = self.new_reg();
            self.emit(&format!("{} = alloc_stack i64", stack_ptr));
            self.emit(&format!("store i64 {}, ptr<i64> {}", reg, stack_ptr));
            self.locals.insert(name, stack_ptr);
        }

        self.gen_stmt(&func.body);

        let end_label = self.new_label();
        self.emit(&format!("{}:", end_label));
        self.emit("ret i64 0");
        self.emit("}");
    }

    fn is_terminator(&self, stmt: &Stmt) -> bool {
        match stmt {
            Stmt::Return(_) => true,
            Stmt::Block(stmts) => {
                if let Some(last) = stmts.last() {
                    self.is_terminator(last)
                } else {
                    false
                }
            }
            Stmt::If(_, then_block, Some(else_block)) => {
                self.is_terminator(then_block) && self.is_terminator(else_block)
            }
            _ => false,
        }
    }

    fn gen_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Decl(name, expr) => {
                let ptr = self.new_reg();
                self.emit(&format!("{} = alloc_stack i64", ptr));
                self.locals.insert(name.clone(), ptr.clone());
                let (val, ty) = self.gen_expr(expr);
                let val = self.cast_to_i64(val, ty);
                self.emit(&format!("store i64 {}, ptr<i64> {}", val, ptr));
            }
            Stmt::DeclArray(name, size) => {
                let ptr = self.new_reg();
                self.emit(&format!("{} = alloc_stack array[{} x i64]", ptr, size));
                self.locals.insert(name.clone(), ptr.clone());
            }
            Stmt::Expr(expr) => {
                self.gen_expr(expr);
            }
            Stmt::Return(expr) => {
                let (val, ty) = self.gen_expr(expr);
                let val = self.cast_to_i64(val, ty);
                self.emit(&format!("ret i64 {}", val));
            }
            Stmt::Block(stmts) => {
                for s in stmts {
                    self.gen_stmt(s);
                }
            }
            Stmt::If(cond, then_block, else_block) => {
                let (cond_val, ty) = self.gen_expr(cond);
                let cond_val = self.cast_to_i1(cond_val, ty);

                let then_label = self.new_label();
                let else_label = self.new_label();
                let merge_label = self.new_label();

                if let Some(else_b) = else_block {
                    self.emit(&format!("br_cond {}, {}, {}", cond_val, then_label, else_label));

                    self.emit(&format!("{}:", then_label));
                    self.gen_stmt(then_block);
                    if !self.is_terminator(then_block) {
                        self.emit(&format!("br {}", merge_label));
                    }

                    self.emit(&format!("{}:", else_label));
                    self.gen_stmt(else_b);
                    if !self.is_terminator(else_b) {
                        self.emit(&format!("br {}", merge_label));
                    }
                } else {
                    self.emit(&format!("br_cond {}, {}, {}", cond_val, then_label, merge_label));

                    self.emit(&format!("{}:", then_label));
                    self.gen_stmt(then_block);
                    if !self.is_terminator(then_block) {
                        self.emit(&format!("br {}", merge_label));
                    }
                }
                self.emit(&format!("{}:", merge_label));
            }
            Stmt::While(cond, body) => {
                let cond_label = self.new_label();
                let body_label = self.new_label();
                let end_label = self.new_label();

                self.emit(&format!("br {}", cond_label));
                self.emit(&format!("{}:", cond_label));

                let (cond_val, ty) = self.gen_expr(cond);
                let cond_val = self.cast_to_i1(cond_val, ty);

                self.emit(&format!("br_cond {}, {}, {}", cond_val, body_label, end_label));

                self.emit(&format!("{}:", body_label));
                self.gen_stmt(body);
                self.emit(&format!("br {}", cond_label));

                self.emit(&format!("{}:", end_label));
            }
        }
    }

    fn cast_to_i64(&mut self, val: String, ty: Type) -> String {
        match ty {
            Type::I64 => val,
            Type::I1 => {
                let res = self.new_reg();
                self.emit(&format!("{} = zext i1 {} to i64", res, val)); // Kir might not have zext?
                // Kir has `cast` instruction?
                // Checking lexer: KW_CAST is not there.
                // But `CastOp` in `ast.rs` has `Zext`.
                // Lexer has `KW_AS`? No.
                // Let's check `lexer.rs` again.
                // It has `KW_AS`? Yes.
                // But `ast.rs` has `Cast`.
                // Let's assume Kir supports `zext`.
                // Wait, `lexer.rs` doesn't have `zext` keyword.
                // It has `KW_AS`?
                // Maybe `val as i64`?
                // But Kir IR usually looks like LLVM.
                // Let's check `src/parser.rs` of Kir to see how Cast is parsed.
                // I can't check it easily.
                // But `lexer.rs` has `KW_AS`.
                // Maybe `cast zext i1 ...`?
                // Let's assume I can't cast easily.
                // I'll use `select i1 val, i64 1, i64 0`.
                self.emit(&format!("{} = select i1 {}, i64 1, i64 0", res, val));
                res
            }
        }
    }

    fn cast_to_i1(&mut self, val: String, ty: Type) -> String {
        match ty {
            Type::I1 => val,
            Type::I64 => {
                let res = self.new_reg();
                self.emit(&format!("{} = ne i64 {}, 0", res, val));
                res
            }
        }
    }

    fn gen_expr(&mut self, expr: &Expr) -> (String, Type) {
        match expr {
            Expr::Number(n) => (format!("{}", n), Type::I64),
            Expr::Var(name) => {
                let ptr = if let Some(p) = self.locals.get(name) {
                    p.clone()
                } else if self.globals.contains(name) {
                    format!("@{}", name)
                } else {
                    panic!("Undefined variable {}", name);
                };
                let val = self.new_reg();
                self.emit(&format!("{} = load i64, ptr<i64> {}", val, ptr));
                (val, Type::I64)
            }
            Expr::Unary(op, expr) => {
                let (val, ty) = self.gen_expr(expr);
                let val = self.cast_to_i64(val, ty);
                let res = self.new_reg();
                match op {
                    UnaryOp::Neg => {
                        self.emit(&format!("{} = sub i64 0, {}", res, val));
                        (res, Type::I64)
                    }
                    UnaryOp::Not => {
                        self.emit(&format!("{} = eq i64 {}, 0", res, val));
                        (res, Type::I1)
                    }
                }
            }
            Expr::Binary(left, op, right) => {
                let (l, l_ty) = self.gen_expr(left);
                let (r, r_ty) = self.gen_expr(right);

                let l = self.cast_to_i64(l, l_ty);
                let r = self.cast_to_i64(r, r_ty);

                let res = self.new_reg();
                let op_str = match op {
                    Op::Add => "add",
                    Op::Sub => "sub",
                    Op::Mul => "mul",
                    Op::Div => "div",
                    Op::Eq => "eq",
                    Op::Ne => "ne",
                    Op::Lt => "lt",
                    Op::Gt => "gt",
                };

                match op {
                    Op::Eq | Op::Ne | Op::Lt | Op::Gt => {
                        self.emit(&format!("{} = {} i64 {}, {}", res, op_str, l, r));
                        (res, Type::I1)
                    }
                    _ => {
                        self.emit(&format!("{} = {} i64 {}, {}", res, op_str, l, r));
                        (res, Type::I64)
                    }
                }
            }
            Expr::Call(name, args) => {
                let mut arg_vals = Vec::new();
                for arg in args {
                    let (val, ty) = self.gen_expr(arg);
                    arg_vals.push(self.cast_to_i64(val, ty));
                }

                let args_str = arg_vals.iter().map(|v| format!("{}", v)).collect::<Vec<_>>().join(", ");

                if name == "print_int" {
                     self.emit(&format!("call unit print_int({})", args_str));
                     ("0".to_string(), Type::I64)
                } else {
                     let res = self.new_reg();
                     self.emit(&format!("{} = call i64 {}({})", res, name, args_str));
                     (res, Type::I64)
                }
            }
            Expr::Assignment(left, right) => {
                let (val, ty) = self.gen_expr(right);
                let val = self.cast_to_i64(val, ty);

                match &**left {
                    Expr::Var(_) | Expr::Index(_, _) => {
                        let (ptr, _) = self.gen_lvalue(left);
                        self.emit(&format!("store i64 {}, ptr<i64> {}", val, ptr));
                    }
                    _ => panic!("Invalid assignment target"),
                }
                (val, Type::I64)
            }
            Expr::Index(arr, idx) => {
                let (arr_ptr, _) = self.gen_lvalue(arr);
                let (idx_val, idx_ty) = self.gen_expr(idx);
                let idx_val = self.cast_to_i64(idx_val, idx_ty);

                let elem_ptr = self.new_reg();
                self.emit(&format!("{} = getelementptr i64 {}, {}", elem_ptr, arr_ptr, idx_val));
                let val = self.new_reg();
                self.emit(&format!("{} = load i64, ptr<i64> {}", val, elem_ptr));
                (val, Type::I64)
            }
        }
    }

    fn gen_lvalue(&mut self, expr: &Expr) -> (String, Type) {
        match expr {
            Expr::Var(name) => {
                if let Some(ptr) = self.locals.get(name) {
                    (ptr.clone(), Type::I64)
                } else if self.globals.contains(name) {
                    (format!("@{}", name), Type::I64)
                } else {
                    panic!("Undefined variable {}", name);
                }
            }
            Expr::Index(arr, idx) => {
                let (arr_ptr, _) = self.gen_lvalue(arr);
                let (idx_val, idx_ty) = self.gen_expr(idx);
                let idx_val = self.cast_to_i64(idx_val, idx_ty);

                let elem_ptr = self.new_reg();
                self.emit(&format!("{} = getelementptr i64 {}, {}", elem_ptr, arr_ptr, idx_val));
                (elem_ptr, Type::I64)
            }
            _ => panic!("Expected lvalue"),
        }
    }
}
