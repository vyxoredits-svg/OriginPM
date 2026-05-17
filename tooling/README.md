# OriginPM Tooling & Editor Specifications

This directory holds the Language Server Protocol (LSP) message schemas, formatter standards, and OStudio integration bindings.

## Focus Areas

* **LSP Message Contracts:** JSON-RPC method structures (`textDocument/didChange`, `textDocument/publishDiagnostics`, `textDocument/codeAction`) optimized for OriginPM.
* **Unified Formatter:** Deterministic code rewriting algorithms (enforcing 4 spaces, line wraps at 100 characters, no-semicolons).
* **AI Auto-Fix Integration:** Command interfaces and stdin pipelines that accept code modifications directly from AI agents.
