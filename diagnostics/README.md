# OriginPM Diagnostics & Errors Catalog

This directory holds the educational error catalogs, JSON schemas for linter warnings, and auto-remediation templates.

## Focus Areas

* **Educational catalog:** Markdown-formatted documentation of every error code (`OPM1001` through `OPM5000`) explaining syntax issues, type mismatches, and memory moves.
* **LSP Integration Schemas:** Declarations for location spans, diagnostic messages, and automated remediation recommendations.
* **Auto-Fix Templates:** Standardized text manipulation rules for the LSP to inject type castings (e.g. `int(val)`) or mutability modifiers (`let mut`) instantly.
