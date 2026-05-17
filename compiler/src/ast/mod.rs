use serde::Serialize;
use crate::common::Span;

/// Root parsing entry point of a single `.opm` file.
#[derive(Debug, Clone, Serialize)]
pub struct SourceFile {
    pub module: ModuleDeclaration,
    pub imports: Vec<ImportDeclaration>,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModuleDeclaration {
    pub path: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportDeclaration {
    pub path: Vec<String>,
    pub version: Option<String>,
    pub capabilities: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum Declaration {
    Type(TypeDeclaration),
    Function(FunctionDeclaration),
}

#[derive(Debug, Clone, Serialize)]
pub struct TypeDeclaration {
    pub name: String,
    pub is_public: bool,
    pub generic_params: Vec<String>,
    pub fields: Vec<StructField>,
    pub union_variants: Vec<UnionVariant>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct StructField {
    pub name: String,
    pub signature: TypeSignature,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct UnionVariant {
    pub name: String,
    pub fields: Option<Vec<TypeSignature>>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct FunctionDeclaration {
    pub name: String,
    pub is_public: bool,
    pub is_async: bool,
    pub generic_params: Vec<String>,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<TypeSignature>,
    pub body: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct Parameter {
    pub name: String,
    pub is_reference: bool,
    pub is_mutable: bool,
    pub signature: TypeSignature,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum TypeSignature {
    Named { name: String },
    Generic { name: String, args: Vec<TypeSignature> },
    Reference { is_mutable: bool, inner: Box<TypeSignature> },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum Statement {
    LetBinding(LetBinding),
    Assignment {
        target: Expression,
        value: Expression,
        span: Span,
    },
    Return {
        value: Option<Expression>,
        span: Span,
    },
    Expression(Expression),
    If(IfStatement),
    While(WhileStatement),
    Match(MatchStatement),
    Break { span: Span },
    Continue { span: Span },
}

#[derive(Debug, Clone, Serialize)]
pub struct LetBinding {
    pub name: String,
    pub is_mutable: bool,
    pub type_annotation: Option<TypeSignature>,
    pub initializer: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct IfStatement {
    pub condition: Expression,
    pub then_branch: Vec<Statement>,
    pub else_ifs: Vec<(Expression, Vec<Statement>)>,
    pub else_branch: Option<Vec<Statement>>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct WhileStatement {
    pub condition: Expression,
    pub body: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchStatement {
    pub discriminant: Expression,
    pub cases: Vec<MatchCase>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchCase {
    pub pattern: MatchPattern,
    pub body: Vec<Statement>,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum MatchPattern {
    Identifier { name: String },
    Tagged { variant_name: String, bindings: Vec<String> },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type")]
pub enum Expression {
    Identifier {
        name: String,
        span: Span,
    },
    Literal {
        value: Literal,
        span: Span,
    },
    Binary {
        operator: String,
        left: Box<Expression>,
        right: Box<Expression>,
        span: Span,
    },
    Unary {
        operator: String,
        operand: Box<Expression>,
        span: Span,
    },
    Call {
        callee: Box<Expression>,
        arguments: Vec<Argument>,
        span: Span,
    },
    Index {
        target: Box<Expression>,
        index: Box<Expression>,
        span: Span,
    },
    Array {
        elements: Vec<Expression>,
        span: Span,
    },
}

impl Expression {
    pub fn span(&self) -> Span {
        match self {
            Self::Identifier { span, .. } => *span,
            Self::Literal { span, .. } => *span,
            Self::Binary { span, .. } => *span,
            Self::Unary { span, .. } => *span,
            Self::Call { span, .. } => *span,
            Self::Index { span, .. } => *span,
            Self::Array { span, .. } => *span,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Argument {
    pub name: Option<String>,
    pub value: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "value_type", content = "value")]
pub enum Literal {
    Int(i64),
    Float(String),
    String(String),
    Char(char),
    Bool(bool),
}
