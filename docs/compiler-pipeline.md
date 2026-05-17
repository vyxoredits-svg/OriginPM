# OriginPM Compiler Pipeline

This document details the visual compilation steps from raw OriginPM source code down to LLVM assembly.

---

## 1. Visual Indentation Stack (Lexer)
The Lexer manages indentation levels using a simple stack:
* Space counts are mapped sequentially.
* If indentation is deep, virtual `Indent` tokens are inserted.
* If indentation is shallow, virtual `Outdent` tokens are emitted.
* Tabs (`\t`) are strictly banned, triggering an immediate `OPM1003` error.

---

## 2. Hand-Written Pratt Parser (Parser)
Expression parsing leverages a classic Pratt (precedence climbing) parser:
* Eliminates the need for bulky parser generator libraries.
* Operates recursively: matches sub-expressions according to operator precedence (e.g., multiplication binds tighter than addition).
* Statement recovery uses token synchronization, allowing the parser to skip malformed lines and collect subsequent compilation errors.

---

## 3. Scoped Semantic Checker (Semantic)
The semantic pass verifies variable bindings and scopes:
* **Default Immutability:** Variables are read-only. Assigning values to immutable bindings triggers an immediate `OPM3001` error.
* **Scope Shadowing:** Shadowed let bindings are isolated and resolved to separate LLVM memory addresses.
