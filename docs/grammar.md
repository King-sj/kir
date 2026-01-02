# Kir LL(k) Grammar Definition

This document defines the LL(k) grammar for the Kir Intermediate Representation (IR).

## Lexical Conventions

- **IDENTIFIER**: `[%@][a-zA-Z_][a-zA-Z0-9_]*` (Variables start with `%`, global symbols/functions start with `@`)
- **LABEL**: `[a-zA-Z_][a-zA-Z0-9_]*`
- **INTEGER**: `[0-9]+`
- **FLOAT**: `[0-9]+\.[0-9]+`
- **STRING**: `"[^"]*"`

## Grammar Rules

Described using EBNF style.

```ebnf
/* Top Level Structure */
Program         ::= TopLevelDecl*

TopLevelDecl    ::= FunctionDef
                  | FunctionDecl
                  | StructDef
                  | GlobalDef
                  | ImportStmt

/* Imports and Modules */
ImportStmt      ::= "import" STRING "as" IDENTIFIER

/* Declarations (External Functions) */
FunctionDecl    ::= "decl" IDENTIFIER "(" ParamList? ")" "->" Type

/* Struct Definitions */
StructDef       ::= "type" IDENTIFIER "=" "struct" "{" FieldList? "}"
FieldList       ::= Type ("," Type)*

/* Global Variables */
GlobalDef       ::= "global" IDENTIFIER "=" ConstValue

/* Function Definitions */
FunctionDef     ::= "func" IDENTIFIER "(" ParamList? ")" "->" Type "{" BasicBlock+ "}"

ParamList       ::= Param ("," Param)* ("," "...")? | "..."
Param           ::= Type IDENTIFIER

/* Basic Blocks */
BasicBlock      ::= LABEL ":" Instruction* Terminator

/* Instructions */
Instruction     ::= AssignInstr
                  | StoreInstr
                  | CallVoidInstr
                  | FreeInstr

AssignInstr     ::= IDENTIFIER "=" Expr
StoreInstr      ::= "store" Type Operand "," Type Operand
CallVoidInstr   ::= "call" "unit" Operand "(" ArgList? ")"
FreeInstr       ::= "free_heap" Type Operand

/* Expressions (R-values) */
Expr            ::= BinaryOp Type Operand "," Operand
                  | UnaryOp Type Operand
                  | CastOp Type Operand "to" Type
                  | "load" Type "," Type Operand
                  | "alloc_stack" Type
                  | "alloc_heap" Type
                  | "get_element_ptr" Type Operand "," OperandList
                  | "call" Type Operand "(" ArgList? ")"
                  | "syscall" INTEGER "," OperandList
                  | "phi" Type PhiArgs
                  | "select" Type Operand "," Type Operand "," Type Operand

/* Terminators */
Terminator      ::= "ret" Type Operand
                  | "br" LABEL
                  | "br_cond" Operand "," LABEL "," LABEL
                  | "switch" Type Operand "," LABEL "[" SwitchCases? "]"

SwitchCases     ::= SwitchCase ("," SwitchCase)*
SwitchCase      ::= Type Operand ":" LABEL

/* Operands and Arguments */
Operand         ::= IDENTIFIER | ConstValue
ConstValue      ::= INTEGER | FLOAT | STRING | "true" | "false" | "null"
                  | "zeroinitializer"

ConstList       ::= ConstValue ("," ConstValue)*
ArgList         ::= Operand ("," Operand)*
OperandList     ::= Operand ("," Operand)*
PhiArgs         ::= "[" Operand "," LABEL "]" ("," "[" Operand "," LABEL "]")*

/* Type System */
Type            ::= PrimitiveType
                  | "ptr" "<" Type ">"
                  | "array" "[" INTEGER "x" Type "]"
                  | "struct" "{" FieldList "}"
                  | "func" "(" FieldList? ")" "->" Type
                  | IDENTIFIER  /* User Defined Type Alias */

PrimitiveType   ::= "i" INTEGER_WIDTH  /* e.g., i32 */
                  | "u" INTEGER_WIDTH  /* e.g., u32 */
                  | "f" FLOAT_WIDTH    /* e.g., f32 */
                  | "unit"

INTEGER_WIDTH   ::= "1" | "8" | "16" | "32" | "64"
FLOAT_WIDTH     ::= "32" | "64"

/* Operators */
BinaryOp        ::= "add" | "sub" | "mul" | "div" | "rem"
                  | "and" | "or" | "xor" | "shl" | "lshr" | "ashr"
                  | "eq" | "ne" | "lt" | "le" | "gt" | "ge"

UnaryOp         ::= "not" | "neg"

CastOp          ::= "trunc" | "zext" | "sext"
                  | "fptoui" | "fptosi" | "uitofp" | "sitofp"
                  | "fptrunc" | "fpext"
                  | "bitcast" | "ptr_cast"
```

## Optimization Notes

To support SSA and more efficient code generation, the grammar includes the following key instructions:

1.  **phi**: Used to select values at the convergence of basic blocks, an essential component of SSA form.
2.  **select**: Similar to the ternary operator `cond ? true_val : false_val`, allowing value selection without branching.
3.  **switch**: Used for multi-way branching, more efficient than consecutive `br_cond` instructions.
