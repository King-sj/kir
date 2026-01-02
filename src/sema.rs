use crate::ast::*;
use std::collections::HashMap;

pub struct SymbolTable {
    pub functions: HashMap<String, Function>,
    pub globals: HashMap<String, Global>,
}

impl SymbolTable {
    pub fn new() -> Self {
        SymbolTable {
            functions: HashMap::new(),
            globals: HashMap::new(),
        }
    }
}

pub struct SemanticAnalyzer {
    pub symbol_table: SymbolTable,
    pub imports: std::collections::HashSet<String>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        SemanticAnalyzer {
            symbol_table: SymbolTable::new(),
            imports: std::collections::HashSet::new(),
        }
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), String> {
        // 1. Collect symbols
        for decl in &program.decls {
            match decl {
                TopLevel::Function(func) => {
                    if self.symbol_table.functions.contains_key(&func.name) {
                        return Err(format!("Duplicate function definition: {}", func.name));
                    }
                    self.symbol_table.functions.insert(func.name.clone(), func.clone());
                }
                TopLevel::Global(global) => {
                    if self.symbol_table.globals.contains_key(&global.name) {
                        return Err(format!("Duplicate global definition: {}", global.name));
                    }
                    self.symbol_table.globals.insert(global.name.clone(), global.clone());
                }
                TopLevel::Import(path, alias) => {
                    // Assuming path is the module name or path.
                    // If alias is present, we track that. If not, we track the module name.
                    // The parser likely handles "import foo as bar" -> Import("foo", "bar")
                    // and "import foo" -> Import("foo", "foo") or Import("foo", "")?
                    // We'll assume alias is the name used in code.
                    let name = if alias.is_empty() {
                        // Extract filename stem from path? Or just use path?
                        // For now, let's assume path is the name if alias is empty.
                        // But usually imports are like "import math".
                        path.clone()
                    } else {
                        alias.clone()
                    };
                    self.imports.insert(name);
                }
                _ => {}
            }
        }

        // 2. Check function bodies
        for decl in &program.decls {
            if let TopLevel::Function(func) = decl {
                self.check_function(func)?;
            }
        }

        Ok(())
    }

    fn check_function(&self, func: &Function) -> Result<(), String> {
        // Check instructions
        for block in &func.blocks {
            for instr in &block.instrs {
                match instr {
                    Instruction::Assign(_, expr) => {
                        self.check_expr(expr)?;
                    }
                    Instruction::Expr(expr) => {
                        self.check_expr(expr)?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn check_expr(&self, expr: &Expr) -> Result<(), String> {
        match expr {
            Expr::Call(_, func_op, args) => {
                self.check_call(func_op, args)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn check_call(&self, func_op: &Operand, args: &Vec<Operand>) -> Result<(), String> {
        if let Operand::Var(name) = func_op {
            // Only check if it looks like a global function (starts with @ or is in the table)
            // We assume function names in symbol table include the prefix if it exists in Operand.
            // Actually, decl names usually don't have @ in AST unless parser puts it there.
            // Let's try stripping @.
            let clean_name = name.trim_start_matches('@');

            if let Some(callee) = self.symbol_table.functions.get(clean_name) {
                if callee.is_variadic {
                    if args.len() < callee.params.len() {
                        return Err(format!("Function {} expects at least {} arguments, got {}", name, callee.params.len(), args.len()));
                    }
                } else {
                    if callee.params.len() != args.len() {
                        return Err(format!("Function {} expects {} arguments, got {}", name, callee.params.len(), args.len()));
                    }
                }
            } else {
                // If it's not a local variable (doesn't start with %), it must be a global function.
                // If it's not in the symbol table, it's undefined.
                if !name.starts_with('%') {
                    // Check if it's a call to an imported module function (e.g. math.add)
                    if let Some(dot_pos) = clean_name.find('.') {
                        let module_name = &clean_name[..dot_pos];
                        if self.imports.contains(module_name) {
                            // It's a call to an imported module. We trust it exists for now.
                            return Ok(());
                        }
                    }
                    return Err(format!("Undefined function: {}", clean_name));
                }
            }
        }
        Ok(())
    }
}
