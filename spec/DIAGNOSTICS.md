# OriginPM — Compiler Diagnostics & Error Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!IMPORTANT]
> OriginPM compiler diagnostics are designed to be educational, precise, and AI-compatible. Vague error logs, missing span context, and unhelpful stack dumps are prohibited.

---

## 1. Educational Diagnostics Philosophy

Every compilation failure or warning is a learning opportunity. The compiler must not simply state *what* went wrong, but must explain *why* it is invalid, and suggest a *remediation* to resolve it.

* **Clear Span Annotation:** Error logs highlight the exact source code span using carets (`^`) and line pointers.
* **Friendly Terminology:** Avoid deep academic jargon. Use plain, precise language to describe type mismatches, syntax problems, or safety violations.
* **Automated Actionability:** Every error diagnostic must provide a clear remediation suggestion that can be automatically parsed and applied by AI agents or the OStudio IDE.

---

## 2. Standard Structured JSON Output Schema

When invoked with `--format=json` or `--format=ndjson`, the compiler toolchain bypasses pretty printing and emits structured diagnostic objects over standard stream pipelines:

```json
{
  "tool": "originpm",
  "command": "build",
  "corepm": {
    "version": "0.1.0"
  },
  "timestamp": "2026-05-17T21:46:00Z",
  "results": [
    {
      "code": "OPM1004",
      "severity": "error",
      "location": {
        "file": "src/Network/Client.opm",
        "line": 14,
        "column": 23,
        "span_length": 6
      },
      "message": "Type Mismatch: Expected 'Int', found 'Float'.",
      "remediation": "Explicitly convert the Float value to an Int using 'int(value)' to prevent implicit loss of precision."
    }
  ]
}
```

---

## 3. Human-Readable Console Format

For CLI developers, the compiler pretty-prints errors using high-fidelity color highlights and line context:

```text
[OPM1004] Error: Type Mismatch
  --> src/Network/Client.opm:14:23

13 |     let mut port = 80.0
14 |     let connection = connect(address: "127.0.0.1", port: port)
   |                                                           ^^^^ Type Mismatch

  Reason: Function 'connect' expects parameter 'port' to be of type 'Int', but found type 'Float'.
  Hint:   OriginPM prohibits implicit numerical coercions.
  Fix:    Cast the variable to an integer: 'int(port)'
```

---

## 4. Canonical Error Code Catalog

OriginPM compiler error codes are prefixed with **`OPM`** followed by a 4-digit stable index, grouped logically into architectural domains:

### Lexer & Parser Errors (`OPM1xxx`)
* `OPM1001` — Invalid character or token in source.
* `OPM1002` — Missing colon (`:`) to initiate block scoping.
* `OPM1003` — Mixed visual indentation (e.g. spaces and tabs mixed).
* `OPM1004` — Invalid block indentation level.

### Type System Errors (`OPM2xxx`)
* `OPM2001` — Type mismatch between expected and actual expression.
* `OPM2002` — Unresolved symbol or type identifier.
* `OPM2003` — Generic parameter count mismatch.
* `OPM2004` — Implicit numerical coercion attempt.

### Memory & Ownership Errors (`OPM3xxx`)
* `OPM3001` — Use of moved variable (exclusive ownership violation).
* `OPM3002` — Mutable borrow exists alongside active read-only reference.
* `OPM3003` — Multiple mutable references in same scope.
* `OPM3004` — Reference outlives owner scope.

### Modules & Capabilities Errors (`OPM4xxx`)
* `OPM4001` — Module name does not match file path.
* `OPM4002` — Circular module dependency graph detected.
* `OPM4003` — Attempt to access private module symbol.
* `OPM4004` — Missing required sandbox capability for system operation.
