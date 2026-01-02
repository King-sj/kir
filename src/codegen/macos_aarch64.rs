use crate::ast::*;
use std::collections::HashMap;

pub struct CodeGen {
    output: String,
    string_literals: Vec<(String, String)>, // (label, content)
    string_counter: usize,
    locals: HashMap<String, isize>, // Map %var to offset from FP (x29)
    current_stack_offset: isize,
    current_func_name: String,
    module_name: String,
    decls: HashMap<String, bool>, // name -> is_decl
    func_signatures: HashMap<String, (usize, bool)>, // name -> (param_count, is_variadic)
    struct_defs: HashMap<String, Vec<Type>>, // name -> fields
}

impl CodeGen {
    pub fn new(module_name: String) -> Self {
        CodeGen {
            output: String::new(),
            string_literals: Vec::new(),
            string_counter: 0,
            locals: HashMap::new(),
            current_stack_offset: -16,
            current_func_name: String::new(),
            module_name,
            decls: HashMap::new(),
            func_signatures: HashMap::new(),
            struct_defs: HashMap::new(),
        }
    }

    fn get_symbol_name(&self, name: &str, is_pub: bool, is_decl: bool) -> String {
        if name == "main" {
            return "_main".to_string();
        }
        if is_decl {
            // External declarations are assumed to be C symbols or already mangled
            if name.starts_with("@") {
                return format!("_{}", &name[1..]);
            }
            return format!("_{}", name);
        }

        // For defined functions
        let raw_name = if name.starts_with("@") { &name[1..] } else { name };

        if is_pub {
            // Public symbols are mangled with module name to avoid collision
            format!("_{}_{}", self.module_name, raw_name)
        } else {
            // Private symbols are local, but we still give them a unique name for debugging
            // We don't export them in .global
            format!("_{}_{}", self.module_name, raw_name)
        }
    }

    fn resolve_asm_name(&self, name: &str) -> String {
        let raw_name = name.trim_start_matches('@');

        if raw_name == "main" {
            return "_main".to_string();
        }
        if raw_name == "print" {
            return "_printf".to_string();
        }
        if raw_name == "input" {
            return "_scanf".to_string();
        }

        if raw_name.contains('.') {
             let parts: Vec<&str> = raw_name.split('.').collect();
             return format!("_{}_{}", parts[0], parts[1]);
        }

        let is_decl = self.decls.get(raw_name).cloned().unwrap_or(false);
        if is_decl {
            format!("_{}", raw_name)
        } else if self.decls.contains_key(raw_name) {
            format!("_{}_{}", self.module_name, raw_name)
        } else {
            // If it starts with @, assume external/global
            if name.starts_with('@') {
                format!("_{}", raw_name)
            } else {
                // Fallback for unknown symbols
                format!("_{}", raw_name)
            }
        }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        // Collect decls and signatures first
        for decl in &program.decls {
            match decl {
                TopLevel::Function(func) => {
                    self.decls.insert(func.name.clone(), func.is_decl);
                    self.func_signatures.insert(func.name.clone(), (func.params.len(), func.is_variadic));
                }
                TopLevel::Global(global) => {
                    self.decls.insert(global.name.clone(), false);
                }
                TopLevel::Struct(def) => {
                    self.struct_defs.insert(def.name.clone(), def.fields.clone());
                }
                _ => {}
            }
        }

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

        let symbol_name = self.get_symbol_name(&global.name, global.is_pub, false);

        // If global is a string constant:
        match &global.value {
            ConstValue::String(s) => {
                if global.is_pub {
                    self.output.push_str(&format!("\n.global {}\n", symbol_name));
                }
                self.output.push_str(&format!("{}:\n", symbol_name));
                let escaped = s.replace("\n", "\\n").replace("\0", "");
                self.output.push_str(&format!("    .asciz \"{}\"\n", escaped));
            }
            ConstValue::Int(i) => {
                if global.is_pub {
                    self.output.push_str(&format!("\n.global {}\n", symbol_name));
                }
                self.output.push_str(&format!("{}:\n", symbol_name));
                self.output.push_str(&format!("    .quad {}\n", i));
            }
            ConstValue::ZeroInit(ty) => {
                if global.is_pub {
                    self.output.push_str(&format!("\n.global {}\n", symbol_name));
                }
                self.output.push_str(&format!("{}:\n", symbol_name));
                let size = self.get_type_size(ty);
                self.output.push_str(&format!("    .space {}\n", size));
            }
            _ => {}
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

        let asm_name = self.get_symbol_name(name, func.is_pub, false);

        if func.is_pub || name == "main" {
            self.output.push_str(&format!("\n.global {}\n", asm_name));
        }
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
            Operand::Const(ConstValue::String(s)) => {
                let label = format!("str_{}", self.string_counter);
                self.string_counter += 1;
                self.string_literals.push((label.clone(), s.clone()));
                self.output.push_str(&format!("    adrp {}, {}@PAGE\n", reg, label));
                self.output.push_str(&format!("    add {}, {}, {}@PAGEOFF\n", reg, reg, label));
            }
            Operand::Var(name) => {
                if let Some(offset) = self.locals.get(name) {
                    if *offset >= -256 && *offset <= 255 {
                        self.output.push_str(&format!("    ldr {}, [x29, #{}]\n", reg, offset));
                    } else {
                        self.output.push_str(&format!("    mov x9, #{}\n", offset));
                        self.output.push_str(&format!("    ldr {}, [x29, x9]\n", reg));
                    }
                } else {
                    let asm_name = self.resolve_asm_name(name);
                    self.output.push_str(&format!("    adrp {}, {}@PAGE\n", reg, asm_name));
                    self.output.push_str(&format!("    add {}, {}, {}@PAGEOFF\n", reg, reg, asm_name));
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
            Type::Struct(fields) => {
                let mut size = 0;
                for field in fields {
                    size += self.get_type_size(field);
                }
                size
            }
            Type::Named(name) => {
                if let Some(fields) = self.struct_defs.get(name) {
                    let mut size = 0;
                    for field in fields {
                        size += self.get_type_size(field);
                    }
                    size
                } else {
                    8
                }
            }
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
            Instruction::Expr(expr) => {
                self.gen_expr(expr, None);
            }
            Instruction::Assign(name, expr) => {
                self.gen_expr(expr, Some(name));
            }
            _ => {}
        }
    }

    fn gen_expr(&mut self, expr: &Expr, dest: Option<&str>) {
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
                    BinaryOp::Rem => {
                        let r2 = if is_32 { "w2" } else { "x2" };
                        self.output.push_str(&format!("    mov {}, {}\n", r2, r0));
                        self.output.push_str(&format!("    sdiv {}, {}, {}\n", r0, r0, r1));
                        self.output.push_str(&format!("    msub {}, {}, {}, {}\n", r0, r0, r1, r2));
                    }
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
                if let Some(d) = dest { self.store_result("x0", d); }
            }
            Expr::Load(ty, _, ptr) => {
                self.load_operand(ptr, "x0");
                match ty {
                    Type::I8 => self.output.push_str("    ldrb w0, [x0]\n"),
                    Type::I16 => self.output.push_str("    ldrh w0, [x0]\n"),
                    Type::I32 => self.output.push_str("    ldr w0, [x0]\n"),
                    _ => self.output.push_str("    ldr x0, [x0]\n"),
                }
                if let Some(d) = dest { self.store_result("x0", d); }
            }
            Expr::AllocStack(ty) => {
                let size = self.get_type_size(ty);
                let aligned_size = (size + 15) & !15;
                self.output.push_str(&format!("    sub sp, sp, #{}\n", aligned_size));
                self.output.push_str("    mov x0, sp\n");
                if let Some(d) = dest { self.store_result("x0", d); }
            }
            Expr::GetElementPtr(ty, ptr, indices) => {
                self.load_operand(ptr, "x0");
                let mut element_ty = ty.clone();

                for (i, idx) in indices.iter().enumerate() {
                    if i == 0 {
                        self.load_operand(idx, "w1");
                        self.output.push_str("    sxtw x1, w1\n");
                        let step_size = self.get_type_size(&element_ty);
                        self.output.push_str(&format!("    mov x2, #{}\n", step_size));
                        self.output.push_str("    mul x1, x1, x2\n");
                        self.output.push_str("    add x0, x0, x1\n");
                        continue;
                    }

                    // Resolve Named type
                    while let Type::Named(name) = &element_ty {
                        if let Some(fields) = self.struct_defs.get(name) {
                             element_ty = Type::Struct(fields.clone());
                        } else {
                            break;
                        }
                    }

                    match element_ty.clone() {
                        Type::Array(_, inner) => {
                            self.load_operand(idx, "w1");
                            self.output.push_str("    sxtw x1, w1\n");
                            let step_size = self.get_type_size(&inner);
                            self.output.push_str(&format!("    mov x2, #{}\n", step_size));
                            self.output.push_str("    mul x1, x1, x2\n");
                            self.output.push_str("    add x0, x0, x1\n");
                            element_ty = *inner;
                        }
                        Type::Struct(fields) => {
                            let field_idx = match idx {
                                Operand::Const(ConstValue::Int(val)) => *val as usize,
                                _ => panic!("Struct index must be constant integer"),
                            };

                            let mut offset = 0;
                            for k in 0..field_idx {
                                offset += self.get_type_size(&fields[k]);
                            }

                            self.output.push_str(&format!("    add x0, x0, #{}\n", offset));
                            element_ty = fields[field_idx].clone();
                        }
                        Type::Ptr(inner) => {
                            self.load_operand(idx, "w1");
                            self.output.push_str("    sxtw x1, w1\n");
                            let step_size = self.get_type_size(&inner);
                            self.output.push_str(&format!("    mov x2, #{}\n", step_size));
                            self.output.push_str("    mul x1, x1, x2\n");
                            self.output.push_str("    add x0, x0, x1\n");
                            element_ty = *inner;
                        }
                        _ => {}
                    }
                }
                if let Some(d) = dest { self.store_result("x0", d); }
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
                if let Some(d) = dest { self.store_result("x0", d); }
            }
            Expr::Call(_, func, args) => {
                // Determine if variadic
                let mut is_variadic = false;
                let mut fixed_params = args.len(); // Default to all fixed if unknown

                if let Operand::Var(name) = func {
                    let clean_name = name.trim_start_matches('@');
                    if let Some((count, variadic)) = self.func_signatures.get(clean_name) {
                        fixed_params = *count;
                        is_variadic = *variadic;
                    }
                }

                if is_variadic {
                    // Apple AArch64 Variadic ABI:
                    // Fixed arguments are passed in registers (x0-x7).
                    // Variadic arguments are passed on the STACK.
                    // Each arg is 8 bytes (for now).

                    // 1. Pass fixed args in registers
                    for i in 0..fixed_params {
                        if i < args.len() {
                            let reg = format!("x{}", i);
                            self.load_operand(&args[i], &reg);
                        }
                    }

                    // 2. Pass variadic args on stack
                    let variadic_args = &args[fixed_params..];
                    let variadic_count = variadic_args.len();

                    // Align stack to 16 bytes
                    let stack_space = (variadic_count * 8 + 15) & !15;

                    if stack_space > 0 {
                        self.output.push_str(&format!("    sub sp, sp, #{}\n", stack_space));
                    }

                    for (i, arg) in variadic_args.iter().enumerate() {
                        // Load arg into temporary register (x8)
                        self.load_operand(arg, "x8");
                        // Store onto stack
                        self.output.push_str(&format!("    str x8, [sp, #{}]\n", i * 8));
                    }

                    // Call function
                    match func {
                        Operand::Var(name) => {
                            if name.starts_with('%') {
                                self.load_operand(func, "x8");
                                self.output.push_str("    blr x8\n");
                            } else {
                                let asm_name = self.resolve_asm_name(name);
                                self.output.push_str(&format!("    bl {}\n", asm_name));
                            }
                        }
                        _ => {
                            self.load_operand(func, "x8");
                            self.output.push_str("    blr x8\n");
                        }
                    }

                    // Restore stack
                    if stack_space > 0 {
                        self.output.push_str(&format!("    add sp, sp, #{}\n", stack_space));
                    }

                } else {
                    // Standard call
                    for (i, arg) in args.iter().enumerate() {
                        if i < 8 {
                            let reg = format!("x{}", i);
                            self.load_operand(arg, &reg);
                        }
                    }
                    // TODO: Handle >8 args on stack

                    match func {
                        Operand::Var(name) => {
                            if name.starts_with('%') {
                                self.load_operand(func, "x8");
                                self.output.push_str("    blr x8\n");
                            } else {
                                let asm_name = self.resolve_asm_name(name);
                                self.output.push_str(&format!("    bl {}\n", asm_name));
                            }
                        }
                        _ => {
                            self.load_operand(func, "x8");
                            self.output.push_str("    blr x8\n");
                        }
                    }
                }

                if let Some(d) = dest { self.store_result("x0", d); }
            }
            Expr::Value(op) => {
                self.load_operand(op, "x0");
                if let Some(d) = dest { self.store_result("x0", d); }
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
