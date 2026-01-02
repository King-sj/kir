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
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        SemanticAnalyzer {
            symbol_table: SymbolTable::new(),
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
                if callee.params.len() != args.len() {
                    // VarArgs handling could be added here (if is_var_arg)
                    return Err(format!("Function {} expects {} arguments, got {}", name, callee.params.len(), args.len()));
                }
            } else {
                // If it starts with @, it should be in the symbol table (as a decl or def)
                // If it's not, it's undefined.
                if name.starts_with("@") {
                     // But wait, maybe it's a runtime function that wasn't declared?
                     // The user said: "undef_func中的foo虽然声明了，若runtime 中有定义的话不应该报错，若 runtime 中无定义则应该报链接错误"
                     // This implies that if it IS declared, it should be in symbol table.
                     // If it is NOT declared, but used, it should be a linker error?
                     // No, "undef_func中的foo虽然声明了" means "foo IS declared in the test case".
                     // So it SHOULD be in the symbol table.
                     // If it is in the symbol table, we check args.
                     // If it is NOT in the symbol table, it means it wasn't declared.
                     // If it wasn't declared, should we allow it?
                     // "若 runtime 中无定义则应该报链接错误" implies we should allow implicit declaration?
                     // Or maybe the user implies that `decl` might be missing but we should still allow it if it exists in runtime?
                     // No, "undef_func中的foo虽然声明了" -> "foo IS declared".
                     // So the test case HAS `decl foo`.
                     // So `foo` IS in symbol table.
                     // So why did it fail before?
                     // Because `name` was `@foo` and key was `foo`.
                     // So stripping `@` should fix the "Undefined function" error for declared functions.

                     // What if it is NOT declared?
                     // "若 runtime 中有定义的话不应该报错" -> If defined in runtime, shouldn't error.
                     // This implies we should allow calling functions that are NOT in the symbol table, assuming they might be in runtime.
                     // So we should NOT return error here. We should just warn or ignore.
                     // The linker will catch it if it's missing.
                     // So I should remove the "Undefined function" error.
                }
                // Otherwise it might be a local function pointer, skip for now
            }
        }
        Ok(())
    }
}
