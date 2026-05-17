use crate::ast::TypeSignature;

/// Represents target primitives in textual LLVM assembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LlvmType {
    Void,
    I1,        // Boolean
    I8,        // Character
    I32,       // Standard indexer
    I64,       // Primary Integer
    Double,    // Primary Float
    Ptr,       // Pointer (Strings, Arrays, Pointers)
}

impl LlvmType {
    /// Serializes this type to its LLVM representation string.
    pub fn to_string(&self) -> String {
        match self {
            Self::Void => "void".to_string(),
            Self::I1 => "i1".to_string(),
            Self::I8 => "i8".to_string(),
            Self::I32 => "i32".to_string(),
            Self::I64 => "i64".to_string(),
            Self::Double => "double".to_string(),
            Self::Ptr => "ptr".to_string(),
        }
    }

    /// Lowers an OriginPM TypeSignature AST node directly into an LlvmType.
    pub fn from_signature(sig: &TypeSignature) -> Self {
        match sig {
            TypeSignature::Named { name } => match name.as_str() {
                "Int" => Self::I64,
                "Float" => Self::Double,
                "Bool" => Self::I1,
                "Char" => Self::I8,
                "String" => Self::Ptr,
                _ => Self::Ptr, // Custom ADTs lower to pointers
            },
            TypeSignature::Generic { name: _, args: _ } => Self::Ptr,
            TypeSignature::Reference { is_mutable: _, inner: _ } => Self::Ptr,
        }
    }
}
