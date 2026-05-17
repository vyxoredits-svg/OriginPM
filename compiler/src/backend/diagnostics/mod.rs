use crate::common::Span;
use crate::diagnostics::{Diagnostic, DiagnosticSeverity, DiagnosticLocation};

/// Formats a backend lowering error into a standard compiler diagnostic telemetry object.
pub fn emit_backend_error(
    code: &str,
    file: &str,
    message: String,
    remediation: String,
) -> Diagnostic {
    Diagnostic {
        code: code.to_string(),
        severity: DiagnosticSeverity::Error,
        location: DiagnosticLocation {
            file: file.to_string(),
            line: 1,
            column: 1,
            span_length: 1,
        },
        message,
        remediation,
    }
}
