# OriginPM — Ecosystem Evolutionary Roadmap

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM progresses through clear, structured, specification-gated phases to ensure enterprise-grade stability, zero-overhead execution, and bulletproof security.

---

## 1. Phased Evolution Overview

The development of the OriginPM programming language and compiler toolchain is divided into six logical phases:

```mermaid
gantt
    title OriginPM Compiler Development Phases
    dateFormat  YYYY-MM-DD
    section Specification
    Phase 1: Spec-First (Completed) :active, p1, 2026-05-17, 2026-06-01
    section Frontend
    Phase 2: Lexer, Parser & AST    : p2, 2026-06-01, 2026-07-15
    section Prototyping
    Phase 3: High-Signal Interpreter : p3, 2026-07-15, 2026-09-01
    section Native Compile
    Phase 4: Native LLVM Backend     : p4, 2026-09-01, 2026-12-01
    section Integrations
    Phase 5: OPkg & OStudio LSP      : p5, 2026-12-01, 2027-02-01
    section Enterprise
    Phase 6: Stable Production       : p6, 2027-02-01, 2027-06-01
```

---

## 2. Detailed Phase Specifications

### Phase 1: Specification-First (Current Phase)
* **Goal:** Codify the non-negotiable ecosystem standards, syntax block constraints, memory concepts, concurrency safety rules, module mappings, and AI-native docstring structures.
* **Outputs:** Authored specification repository, declarative manifests, directory structures, and idiomatic examples in `/examples`.
* **Gate Check:** Formal review and sign-off by the CorePM Stewards.

### Phase 2: Lexer, Parser & AST Architecture
* **Goal:** Construct a highly predictable, recursive descent or PEG-based parser that reads `.opm` source files and generates a strong, type-safe Abstract Syntax Tree (AST).
* **Deliverables:**
  * Syntactic grammar schemas and operator precedence matrices.
  * Lexical token analyzer emitting structured syntax trees.
  * AST validation engine verifying block indentation rules.

### Phase 3: High-Signal Interpreter
* **Goal:** Deliver an executive environment that runs OriginPM code on the AST directly without machine compilation.
* **Deliverables:**
  * Local AST interpreter.
  * In-memory call-stack and register simulators.
  * Interactive CLI console (REPL) optimized for educational diagnostic tests.

### Phase 4: Native LLVM Backend Integration
* **Goal:** Compile AST nodes directly into LLVM Intermediate Representation (LLVM IR) and invoke LLVM optimizations to generate optimized machine executables.
* **Deliverables:**
  * AST-to-LLVM-IR translation engine.
  * Native C-ABI static binder.
  * Monomorphization of generic blocks.
  * Deterministic compilation outputs yielding reproducible byte-for-byte SHA checksums.

### Phase 5: OPkg Package Manager & LSP Integration
* **Goal:** Package management and real-time developer environment integration.
* **Deliverables:**
  * Full `OPkg` publishing and local dependency resolution features.
  * Language Server Protocol (LSP) server communicating over JSON-RPC.
  * OStudio IDE editor syntax plugins and diagnostics quick-fixes.

### Phase 6: Enterprise-Grade Ecosystem Release
* **Goal:** Achieve stable production status for massive scale development.
* **Deliverables:**
  * Complete batteries-included `Std` library.
  * Native database connectors (Postgres, Parquet, CBOR streams).
  * Formal 12-month backward-compatibility policy for enterprise systems.
