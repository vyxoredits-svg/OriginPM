# OriginPM Architecture

OriginPM is engineered as a lightweight, low-abstraction compiler matching the design principles of the CorePM standard. 

---

## 1. Modular Architecture Overview

The codebase is organized into isolated packages within a single Cargo workspace:

```mermaid
graph TD
    Source["*.opm Source File"] -->|Lexing| Lexer["Lexer (lexer/mod.rs)"]
    Lexer -->|Token Streams| Parser["Pratt Parser (parser/mod.rs)"]
    Parser -->|AST Representation| Semantic["Semantic Check (semantic/mod.rs)"]
    Semantic -->|Verified AST| Backend["LLVM Backend (backend/mod.rs)"]
    Backend -->|Textual Assembly| Lower["Lowering Engine (lowering/*)"]
    Lower -->|IR Output| Clang["Host Clang Compiler"]
    Clang -->|Linked Output| Native["Native Executable (.exe)"]
```

---

## 2. Key Architecture Benefits

* **No Opacity:** Emits clean, readable `.ll` textual files. You can inspect exactly how variables allocations, function parameters, and mathematical operands translate into low-level SSA IR.
* **Security Sandboxing:** Standardizes capability gate declarations. The compiler and runtime trapping boundary prevent unauthorized OS resource access.
* **Deterministic Code Generation:** Sequential register counters prevent build-to-build fluctuations, maintaining 100% determinism.
