use crate::ast::*;
use std::collections::HashMap;

pub struct CodeGen {
    output: String,
    string_literals: Vec<(String, String)>, // (label, content)
    string_counter: usize,
    locals: HashMap<String, isize>, // Map %var to offset from FP (x29)
    current_stack_offset: isize,
    current_func_name: String,
}

impl CodeGen {
    pub fn new() -> Self {
        CodeGen {
            output: String::new(),
            string_literals: Vec::new(),
            string_counter: 0,
            locals: HashMap::new(),
            current_stack_offset: -16,
            current_func_name: String::new(),
        }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        self.output.push_str(".global _main\n");
        self.output.push_str(".align 2\n\n");

        // Generate text section
        self.output.push_str(".text\n");

        for decl in &program.decls {
            match decl {
                TopLevel::Function(func) => self.gen_function(func),
                TopLevel::Global(global) => self.gen_global(global),
                _ => {}
            }
        }

        // Generate data section (strings, globals)
        self.output.push_str("\n.data\n");
        for (label, content) in &self.string_literals {
            self.output.push_str(&format!("{}:\n", label));
            self.output.push_str(&format!("    .asciz \"{}\"\n", content.replace("\n", "\\n").replace("\0", "")));
        }

        self.output.clone()
    }

    fn gen_global(&mut self, global: &Global) {
        // Handle global variables
        // Switch to data section
        self.output.push_str(".data\n");
        self.output.push_str(".align 3\n"); // Align 8 bytes just in case

        // If global is a string constant:
        if let ConstValue::String(s) = &global.value {
            let label = global.name.trim_start_matches('@');
            self.output.push_str(&format!("\n.global _{}\n", label));
            self.output.push_str(&format!("_{}:\n", label));
            // .asciz adds null terminator automatically, but our string might have explicit \0
            // If s contains \0, .asciz might stop early or we should use .ascii
            // Let's assume .asciz is fine for C-strings.
            // Escape newlines
            let escaped = s.replace("\n", "\\n").replace("\0", "");
            self.output.push_str(&format!("    .asciz \"{}\"\n", escaped));
        }

        // Switch back to text section for safety, though gen_function should handle it
        self.output.push_str(".text\n");
    }

    fn get_instruction_result_name(&self, instr: &Instruction) -> Option<String> {
        match instr {
            Instruction::Assign(name, _) => Some(name.clone()),
            _ => None,
        }
    }

    fn gen_function(&mut self, func: &Function) {
        if func.is_decl {
            return;
        }

        self.locals.clear();
        self.current_stack_offset = 0;

        let name = func.name.trim_start_matches('@');
        self.current_func_name = name.to_string();

        self.output.push_str(".text\n");
        self.output.push_str(".align 2\n");

        let asm_name = if name == "main" { "_main".to_string() } else { format!("_{}", name) };

        self.output.push_str(&format!("\n.global {}\n", asm_name));
        self.output.push_str(&format!("{}:\n", asm_name));

        // Prologue
        self.output.push_str("    stp x29, x30, [sp, #-16]!\n");
        self.output.push_str("    mov x29, sp\n");

        // 1. Assign offsets for parameters
        for (i, (_, param_name)) in func.params.iter().enumerate() {
            if i < 8 {
                self.current_stack_offset -= 16;
                self.locals.insert(param_name.clone(), self.current_stack_offset);
            }
        }

        // 2. Scan for all other variables
        for block in &func.blocks {
            for instr in &block.instrs {
                if let Some(var_name) = self.get_instruction_result_name(instr) {
                    if !self.locals.contains_key(&var_name) {
                        self.current_stack_offset -= 16;
                        self.locals.insert(var_name, self.current_stack_offset);
                    }
                }
            }
        }

        // 3. Allocate stack space
        let total_stack_size = (-self.current_stack_offset + 15) & !15;
        if total_stack_size > 0 {
             self.output.push_str(&format!("    sub sp, sp, #{}\n", total_stack_size));
        }

        // 4. Store parameters to their slots
        for (i, (_, param_name)) in func.params.iter().enumerate() {
            if i < 8 {
                if let Some(offset) = self.locals.get(param_name) {
                    if *offset >= -256 && *offset <= 255 {
                        self.output.push_str(&format!("    str x{}, [x29, #{}]\n", i, offset));
                    } else {
                        self.output.push_str(&format!("    mov x9, #{}\n", offset));
                        self.output.push_str(&format!("    str x{}, [x29, x9]\n", i));
                    }
                }
            }
        }

        for block in &func.blocks {
            self.output.push_str(&format!("{}_{}:\n", self.current_func_name, block.label));
            for instr in &block.instrs {
                self.gen_instruction(instr);
            }
            self.gen_terminator(&block.terminator);
        }
    }

    fn load_operand(&mut self, op: &Operand, reg: &str) {
        match op {
            Operand::Const(ConstValue::Int(val)) => {
                if *val >= 0 && *val <= 65535 {
                    self.output.push_str(&format!("    mov {}, #{}\n", reg, val));
                } else {
                    self.output.push_str(&format!("    ldr {}, ={}\n", reg, val));
                }
            }
            Operand::Var(name) => {
                if let Some(offset) = self.locals.get(name) {
                    if *offset >= -256 && *offset <= 255 {
                        self.output.push_str(&format!("    ldr {}, [x29, #{}]\n", reg, offset));
                    } else {
                        self.output.push_str(&format!("    mov x9, #{}\n", offset));
                        self.output.push_str(&format!("    ldr {}, [x29, x9]\n", reg));
                    }
                } else if name.starts_with('@') {
                     let label = name.trim_start_matches('@');
                     self.output.push_str(&format!("    adrp {}, _{}@PAGE\n", reg, label));
                     self.output.push_str(&format!("    add {}, {}, _{}@PAGEOFF\n", reg, reg, label));
                }
            }
            _ => {}
        }
    }

    fn store_result(&mut self, reg: &str, name: &str) {
        if let Some(offset) = self.locals.get(name) {
            if *offset >= -256 && *offset <= 255 {
                self.output.push_str(&format!("    str {}, [x29, #{}]\n", reg, offset));
            } else {
                self.output.push_str(&format!("    mov x9, #{}\n", offset));
                self.output.push_str(&format!("    str {}, [x29, x9]\n", reg));
            }
        }
    }

    fn get_type_size(&self, ty: &Type) -> usize {
        match ty {
            Type::I1 | Type::I8 => 1,
            Type::I16 => 2,
            Type::I32 | Type::F32 => 4,
            Type::I64 | Type::F64 | Type::Ptr(_) => 8,
            Type::Array(size, inner) => *size as usize * self.get_type_size(inner),
            Type::Unit => 0,
            _ => 8,
        }
    }

    fn gen_instruction(&mut self, instr: &Instruction) {
        match instr {
            Instruction::Store(ty, val, _, ptr) => {
                self.load_operand(val, "x0");
                self.load_operand(ptr, "x1");
                match ty {
                    Type::I8 => self.output.push_str("    strb w0, [x1]\n"),
                    Type::I16 => self.output.push_str("    strh w0, [x1]\n"),
                    Type::I32 => self.output.push_str("    str w0, [x1]\n"),
                    _ => self.output.push_str("    str x0, [x1]\n"),
                }
            }
            Instruction::CallVoid(func, args) => {
                for (i, arg) in args.iter().enumerate() {
                    if i < 8 {
                        let reg = format!("x{}", i);
                        self.load_operand(arg, &reg);
                    }
                }

                if let Operand::Var(name) = func {
                    let func_name = name.trim_start_matches('@');
                    self.output.push_str(&format!("    bl _{}\n", func_name));
                }
            }
            Instruction::Assign(name, expr) => {
                match expr {
                    Expr::Binary(op, ty, lhs, rhs) => {
                        self.load_operand(lhs, "x0");
                        self.load_operand(rhs, "x1");

                        let is_32 = matches!(ty, Type::I32);
                        let r0 = if is_32 { "w0" } else { "x0" };
                        let r1 = if is_32 { "w1" } else { "x1" };

                        match op {
                            BinaryOp::Add => self.output.push_str(&format!("    add {}, {}, {}\n", r0, r0, r1)),
                            BinaryOp::Sub => self.output.push_str(&format!("    sub {}, {}, {}\n", r0, r0, r1)),
                            BinaryOp::Mul => self.output.push_str(&format!("    mul {}, {}, {}\n", r0, r0, r1)),
                            BinaryOp::Div => self.output.push_str(&format!("    sdiv {}, {}, {}\n", r0, r0, r1)),
                            BinaryOp::Eq => {
                                self.output.push_str(&format!("    cmp {}, {}\n", r0, r1));
                                self.output.push_str("    cset x0, eq\n");
                            }
                            BinaryOp::Ne => {
                                self.output.push_str(&format!("    cmp {}, {}\n", r0, r1));
                                self.output.push_str("    cset x0, ne\n");
                            }
                            BinaryOp::Lt => {
                                self.output.push_str(&format!("    cmp {}, {}\n", r0, r1));
                                self.output.push_str("    cset x0, lt\n");
                            }
                            BinaryOp::Le => {
                                self.output.push_str(&format!("    cmp {}, {}\n", r0, r1));
                                self.output.push_str("    cset x0, le\n");
                            }
                            BinaryOp::Gt => {
                                self.output.push_str(&format!("    cmp {}, {}\n", r0, r1));
                                self.output.push_str("    cset x0, gt\n");
                            }
                            BinaryOp::Ge => {
                                self.output.push_str(&format!("    cmp {}, {}\n", r0, r1));
                                self.output.push_str("    cset x0, ge\n");
                            }
                            _ => {}
                        }
                        self.store_result("x0", name);
                    }
                    Expr::Load(ty, _, ptr) => {
                        self.load_operand(ptr, "x0");
                        match ty {
                            Type::I8 => self.output.push_str("    ldrb w0, [x0]\n"),
                            Type::I16 => self.output.push_str("    ldrh w0, [x0]\n"),
                            Type::I32 => self.output.push_str("    ldr w0, [x0]\n"),
                            _ => self.output.push_str("    ldr x0, [x0]\n"),
                        }
                        self.store_result("x0", name);
                    }
                    Expr::AllocStack(ty) => {
                        let size = self.get_type_size(ty);
                        let aligned_size = (size + 15) & !15;
                        self.output.push_str(&format!("    sub sp, sp, #{}\n", aligned_size));
                        self.output.push_str("    mov x0, sp\n");
                        self.store_result("x0", name);
                    }
                    Expr::GetElementPtr(ty, ptr, indices) => {
                        self.load_operand(ptr, "x0");
                        let mut element_ty = ty.clone();

                        for (i, idx) in indices.iter().enumerate() {
                            self.load_operand(idx, "w1");
                            self.output.push_str("    sxtw x1, w1\n");
                            let step_size = if i == 0 {
                                self.get_type_size(&element_ty)
                            } else {
                                match element_ty {
                                    Type::Array(_, inner) => {
                                        let s = self.get_type_size(&inner);
                                        element_ty = *inner;
                                        s
                                    }
                                    Type::Ptr(inner) => {
                                        let s = self.get_type_size(&inner);
                                        element_ty = *inner;
                                        s
                                    }
                                    _ => 0
                                }
                            };
                            self.output.push_str(&format!("    mov x2, #{}\n", step_size));
                            self.output.push_str("    mul x1, x1, x2\n");
                            self.output.push_str("    add x0, x0, x1\n");
                        }
                        self.store_result("x0", name);
                    }
                    Expr::Syscall(id, args) => {
                        for (i, arg) in args.iter().enumerate() {
                            if i < 8 {
                                let reg = format!("x{}", i);
                                self.load_operand(arg, &reg);
                            }
                        }
                        if *id >= 0 && *id <= 65535 {
                            self.output.push_str(&format!("    mov x16, #{}\n", id));
                        } else {
                            self.output.push_str(&format!("    ldr x16, ={}\n", id));
                        }
                        self.output.push_str("    svc #0\n");
                        self.store_result("x0", name);
                    }
                    Expr::Call(_, func, args) => {
                         for (i, arg) in args.iter().enumerate() {
                            if i < 8 {
                                let reg = format!("x{}", i);
                                self.load_operand(arg, &reg);
                            }
                        }
                        if let Operand::Var(fname) = func {
                            let func_name = fname.trim_start_matches('@');
                            self.output.push_str(&format!("    bl _{}\n", func_name));
                        }
                        self.store_result("x0", name);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn gen_terminator(&mut self, term: &Terminator) {
        match term {
            Terminator::Ret(_, op) => {
                self.load_operand(op, "x0");
                self.output.push_str("    mov sp, x29\n");
                self.output.push_str("    ldp x29, x30, [sp], #16\n");
                self.output.push_str("    ret\n");
            }
            Terminator::Br(label) => {
                self.output.push_str(&format!("    b {}_{}\n", self.current_func_name, label));
            }
            Terminator::BrCond(cond, then_label, else_label) => {
                self.load_operand(cond, "x0");
                self.output.push_str("    cmp x0, #1\n");
                self.output.push_str(&format!("    b.eq {}_{}\n", self.current_func_name, then_label));
                self.output.push_str(&format!("    b {}_{}\n", self.current_func_name, else_label));
            }
            _ => {}
        }
    }
}
