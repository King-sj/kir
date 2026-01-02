#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Func, Decl, Global, Type, Struct, Import, As, Pub,
    Identifier(String),
    Label(String),
    Integer(i64),
    Float(f64),
    StringLiteral(String),

    // Instructions
    Add, Sub, Mul, Div, Rem, And, Or, Xor, Shl, Lshr, Ashr,
    Eq, Ne, Lt, Le, Gt, Ge,
    Not, Neg,
    Load, Store, AllocStack, AllocHeap, FreeHeap,
    GetElementPtr, Call, Syscall, Phi, Select,
    Ret, Br, BrCond, Switch,

    // Types
    I1, I8, I16, I32, I64,
    F32, F64,
    Unit, Ptr, Array,
    ZeroInit,

    // Symbols
    Colon, Comma, Equal, LParen, RParen, LBrace, RBrace, LBracket, RBracket,
    Arrow, // ->
    Star, // *
    Percent, // %
    At, // @
    DotDotDot, // ...

    EOF,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenType,
    pub line: usize,
    pub col: usize,
}
