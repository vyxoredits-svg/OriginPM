use crate::common::Span;
use crate::diagnostics::{Diagnostic, DiagnosticSeverity, DiagnosticLocation};

/// Represents an execution-time failure inside the OriginPM tree-walk evaluator.
#[derive(Debug, Clone)]
pub struct RuntimeError {
    /// Standard error code (e.g. OPM3001)
    pub code: String,
    pub message: String,
    pub span: Span,
    pub remediation: String,
}

impl RuntimeError {
    pub fn new(code: &str, message: String, span: Span, remediation: String) -> Self {
        Self {
            code: code.to_string(),
            message,
            span,
            remediation,
        }
    }

    /// Converts this runtime error into a standard compile-format Diagnostic.
    pub fn to_diagnostic(&self, file: &str) -> Diagnostic {
        let length = if self.span.end.offset > self.span.start.offset {
            self.span.end.offset - self.span.start.offset
        } else {
            1
        };

        Diagnostic {
            code: self.code.clone(),
            severity: DiagnosticSeverity::Error,
            location: DiagnosticLocation {
                file: file.to_string(),
                line: self.span.start.line,
                column: self.span.start.column,
                span_length: length,
            },
            message: self.message.clone(),
            remediation: self.remediation.clone(),
        }
    }
}
