#[derive(Debug, Clone)]
pub enum Type {
    I1, I8, I16, I32, I64,
    F32, F64,
    Unit,
    Ptr(Box<Type>),
    Array(u64, Box<Type>),
    Struct(Vec<Type>),
    Func(Vec<Type>, Box<Type>), // params, return_type
    Named(String),
}

#[derive(Debug, Clone)]
pub enum ConstValue {
    Int(i64),
    Float(f64),
    String(String),
    Bool(bool),
    Null,
    Array(Vec<ConstValue>),
    Struct(Vec<ConstValue>),
    ZeroInit(Type),
}

#[derive(Debug, Clone)]
pub enum Operand {
    Var(String), // %name or @name
    Const(ConstValue),
}

#[derive(Debug, Clone)]
pub enum Instruction {
    Assign(String, Expr), // %name = Expr
    Store(Type, Operand, Type, Operand), // store ty val, ty ptr
    Expr(Expr), // Standalone expression (e.g. call unit)
    Free(Type, Operand),
    // Terminators are separate in AST usually, but here we might mix them or have BasicBlock struct
}

#[derive(Debug, Clone)]
pub enum Expr {
    Binary(BinaryOp, Type, Operand, Operand),
    Unary(UnaryOp, Type, Operand),
    Cast(CastOp, Type, Operand, Type),
    Load(Type, Type, Operand), // load ty, ty* ptr
    AllocStack(Type),
    AllocHeap(Type),
    GetElementPtr(Type, Operand, Vec<Operand>),
    Call(Type, Operand, Vec<Operand>),
    Syscall(i64, Vec<Operand>),
    Phi(Type, Vec<(Operand, String)>), // val, label
    Select(Type, Operand, Type, Operand, Type, Operand),
    Value(Operand),
}

#[derive(Debug, Clone)]
pub enum BinaryOp { Add, Sub, Mul, Div, Rem, And, Or, Xor, Shl, Lshr, Ashr, Eq, Ne, Lt, Le, Gt, Ge }
#[derive(Debug, Clone)]
pub enum UnaryOp { Not, Neg }
#[derive(Debug, Clone)]
pub enum CastOp { Trunc, Zext, Sext, Fptoui, Fptosi, Uitofp, Sitofp, Fptrunc, Fpext, Bitcast, PtrCast }

#[derive(Debug, Clone)]
pub enum Terminator {
    Ret(Type, Operand),
    Br(String),
    BrCond(Operand, String, String),
    Switch(Type, Operand, String, Vec<(Type, Operand, String)>), // val, default, cases
}

#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub label: String,
    pub instrs: Vec<Instruction>,
    pub terminator: Terminator,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<(Type, String)>,
    pub ret_type: Type,
    pub blocks: Vec<BasicBlock>,
    pub is_decl: bool,
    pub is_pub: bool,
    pub is_variadic: bool,
}

#[derive(Debug, Clone)]
pub struct Global {
    pub name: String,
    pub ty: Option<Type>, // Optional explicit type
    pub value: ConstValue,
    pub is_pub: bool,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<Type>,
}

#[derive(Debug, Clone)]
pub enum TopLevel {
    Function(Function),
    Struct(StructDef),
    Global(Global),
    Import(String, String),
}

#[derive(Debug)]
pub struct Program {
    pub decls: Vec<TopLevel>,
}
