# kir LL(k) Grammar Definition

本文档定义了 kir 中间语言的 LL(k) 文法。

## 词法约定 (Lexical Conventions)

- **IDENTIFIER**: `[%@][a-zA-Z_][a-zA-Z0-9_]*` (变量以 `%` 开头，全局符号/函数以 `@` 开头)
- **LABEL**: `[a-zA-Z_][a-zA-Z0-9_]*`
- **INTEGER**: `[0-9]+`
- **FLOAT**: `[0-9]+\.[0-9]+`
- **STRING**: `"[^"]*"`

## 语法规则 (Grammar Rules)

使用 EBNF 风格描述。

```ebnf
/* 顶层结构 */
Program         ::= TopLevelDecl*

TopLevelDecl    ::= FunctionDef
                  | FunctionDecl
                  | StructDef
                  | GlobalDef
                  | ImportStmt

/* 导入与模块 */
ImportStmt      ::= "import" STRING "as" IDENTIFIER

/* 声明 (外部函数) */
FunctionDecl    ::= "decl" IDENTIFIER "(" ParamList? ")" "->" Type

/* 结构体定义 */
StructDef       ::= "type" IDENTIFIER "=" "struct" "{" FieldList? "}"
FieldList       ::= Type ("," Type)*

/* 全局变量 */
GlobalDef       ::= "global" IDENTIFIER "=" ConstValue

/* 函数定义 */
FunctionDef     ::= "func" IDENTIFIER "(" ParamList? ")" "->" Type "{" BasicBlock+ "}"

ParamList       ::= Param ("," Param)* ("," "...")? | "..."
Param           ::= Type IDENTIFIER

/* 基本块 */
BasicBlock      ::= LABEL ":" Instruction* Terminator

/* 指令 */
Instruction     ::= AssignInstr
                  | StoreInstr
                  | CallVoidInstr
                  | FreeInstr

AssignInstr     ::= IDENTIFIER "=" Expr
StoreInstr      ::= "store" Type Operand "," Type Operand
CallVoidInstr   ::= "call" "unit" Operand "(" ArgList? ")"
FreeInstr       ::= "free_heap" Type Operand

/* 表达式 (右值) */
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

/* 终结指令 (Terminator) */
Terminator      ::= "ret" Type Operand
                  | "br" LABEL
                  | "br_cond" Operand "," LABEL "," LABEL
                  | "switch" Type Operand "," LABEL "[" SwitchCases? "]"

SwitchCases     ::= SwitchCase ("," SwitchCase)*
SwitchCase      ::= Type Operand ":" LABEL

/* 操作数与参数 */
Operand         ::= IDENTIFIER | ConstValue
ConstValue      ::= INTEGER | FLOAT | STRING | "true" | "false" | "null"
                  | "zeroinitializer"

ConstList       ::= ConstValue ("," ConstValue)*
ArgList         ::= Operand ("," Operand)*
OperandList     ::= Operand ("," Operand)*
PhiArgs         ::= "[" Operand "," LABEL "]" ("," "[" Operand "," LABEL "]")*

/* 类型系统 */
Type            ::= PrimitiveType
                  | "ptr" "<" Type ">"
                  | "array" "[" INTEGER "x" Type "]"
                  | "struct" "{" FieldList "}"
                  | "func" "(" FieldList? ")" "->" Type
                  | IDENTIFIER  /* 用户定义类型别名 */

PrimitiveType   ::= "i" INTEGER_WIDTH  /* e.g., i32 */
                  | "u" INTEGER_WIDTH  /* e.g., u32 */
                  | "f" FLOAT_WIDTH    /* e.g., f32 */
                  | "unit"

INTEGER_WIDTH   ::= "1" | "8" | "16" | "32" | "64"
FLOAT_WIDTH     ::= "32" | "64"

/* 运算符 */
BinaryOp        ::= "add" | "sub" | "mul" | "div" | "rem"
                  | "and" | "or" | "xor" | "shl" | "lshr" | "ashr"
                  | "eq" | "ne" | "lt" | "le" | "gt" | "ge"

UnaryOp         ::= "not" | "neg"

CastOp          ::= "trunc" | "zext" | "sext"
                  | "fptoui" | "fptosi" | "uitofp" | "sitofp"
                  | "fptrunc" | "fpext"
                  | "bitcast" | "ptr_cast"
```

## 优化说明

为了支持 SSA 和更高效的代码生成，文法中包含了以下关键指令：

1.  **phi**: 用于在基本块汇合处选择值，是 SSA 形式的必要组成部分。
2.  **select**: 类似于三元运算符 `cond ? true_val : false_val`，允许在不产生分支的情况下选择值。
3.  **switch**: 用于多路分支跳转，比连续的 `br_cond` 更高效。
