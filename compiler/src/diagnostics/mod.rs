use serde::Serialize;
use crate::common::Span;

/// Severity levels for compiler diagnostics, conforming to CorePM criteria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
}

/// A serialized representation of a diagnostic source span location.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiagnosticLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub span_length: usize,
}

/// A structured educational diagnostic warning or error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    /// Standardized compiler code, e.g. "OPM1004"
    pub code: String,
    pub severity: DiagnosticSeverity,
    pub location: DiagnosticLocation,
    pub message: String,
    pub remediation: String,
}

/// Collector containing all captured compiler warnings and errors during frontend execution.
#[derive(Debug, Clone, Default)]
pub struct DiagnosticsCollector {
    pub diagnostics: Vec<Diagnostic>,
}

impl DiagnosticsCollector {
    pub fn new() -> Self {
        Self {
            diagnostics: Vec::new(),
        }
    }

    /// Captures a new compiler diagnostic.
    pub fn emit(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Helper to directly emit a standard error.
    pub fn emit_error(&mut self, code: &str, file: &str, span: Span, message: String, remediation: String) {
        let length = if span.end.offset > span.start.offset {
            span.end.offset - span.start.offset
        } else {
            1
        };

        self.emit(Diagnostic {
            code: code.to_string(),
            severity: DiagnosticSeverity::Error,
            location: DiagnosticLocation {
                file: file.to_string(),
                line: span.start.line,
                column: span.start.column,
                span_length: length,
            },
            message,
            remediation,
        });
    }

    /// Checks if any diagnostic errors are present in the collection.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity == DiagnosticSeverity::Error)
    }

    /// Formats the active diagnostics as a JSON array matching CorePM structured CLI schemas.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&self.diagnostics).unwrap_or_else(|_| "[]".to_string())
    }

    /// Generates high-fidelity pretty-printed terminal diagnostic reports with caret pointers.
    pub fn render_to_console(&self, source_code: &str) -> String {
        let lines: Vec<&str> = source_code.lines().collect();
        let mut report = String::new();

        for diag in &self.diagnostics {
            let severity_label = match diag.severity {
                DiagnosticSeverity::Error => "Error",
                DiagnosticSeverity::Warning => "Warning",
            };

            // Header line
            report.push_str(&format!(
                "[{}] {}: {}\n",
                diag.code, severity_label, diag.message
            ));
            report.push_str(&format!(
                "  --> {}:{}:{}\n\n",
                diag.location.file, diag.location.line, diag.location.column
            ));

            // Extract the context line if valid
            if diag.location.line > 0 && diag.location.line <= lines.len() {
                let context_line = lines[diag.location.line - 1];
                let line_num_str = format!("{} | ", diag.location.line);
                let padding_str = " ".repeat(line_num_str.len());

                // Source line context
                report.push_str(&format!("{}{}\n", line_num_str, context_line));

                // Caret annotation line
                report.push_str(&padding_str);
                if diag.location.column > 1 {
                    report.push_str(&" ".repeat(diag.location.column - 1));
                }
                let caret_len = std::cmp::max(1, diag.location.span_length);
                report.push_str(&"^".repeat(caret_len));
                report.push_str(" ");
                report.push_str(severity_label);
                report.push_str("\n\n");
            }

            // Remediation guidance
            report.push_str(&format!("  Hint: {}\n", diag.remediation));
            report.push_str("--------------------------------------------------\n\n");
        }

        report
    }
}
