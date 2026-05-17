# OriginPM — Language Philosophy & Architecture Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM is the flagship systems and general-purpose language of the `±` ecosystem. It is engineered from first principles to be the reference implementation of CorePM standards.

---

## 1. High-Level Objectives

OriginPM addresses the historic tension in language design between developer productivity, systems-level execution control, and AI readability. It establishes a middle ground:

* **Statically Typed & Compiled:** Compiles to highly optimized, native machine binaries (via LLVM) or compact sandboxed payloads (via WebAssembly).
* **Indentation-Based Structure:** Maximizes visual scanning speed and clean parsing. Eliminates visual clutter (braces, semicolons).
* **Zero Garbage Collection:** Uses a predictable, stack-first ownership system that eliminates GC overhead, pause times, and runtime tracing.
* **AI-First Ergonomics:** Features strict structural layouts, zero contextual syntactic ambiguity, and structured diagnostic logs to facilitate autonomous AI coding.

---

## 2. Constitutional Design Principles

OriginPM strictly adheres to the CorePM principles (`PRINCIPLES.md`). Any syntactic or semantic proposal must satisfy the following constraints:

### Readability Over Cleverness
Code must read like clear technical prose. OriginPM rejects complex meta-programming, symbol-heavy operator overloading, and "magic" implicit conversions. Developers must be able to understand the operational costs and behavior of a function simply by scanning its source.

### Simplicity Over Bloat
A smaller number of highly orthogonal primitives is always favored over a large, overlapping set of syntax sugar features. If a capability can be clean and performant when built using existing primitives in the Standard Library, it does not belong in the compiler.

### One Obvious Way
There must be only one canonical way to represent a logical concept in OriginPM. 
* Multiple loop keyword variations are consolidated.
* Formatting configurations are unified into a single ecosystem standard.
* Only one comment character (`#`) and docstring structure are permitted.

---

## 3. Structural Archetypes

OriginPM supports three primary structural concepts, cleanly matching systems and application domains:

```mermaid
graph TD
    A[OriginPM Structural Concepts] --> B(Functions)
    A --> C(Nominal Types)
    A --> D(Logical Modules)
    
    B --> B1["Pure & Predictable Execution"]
    C --> C1["Nominal Struct Composition"]
    D --> D1["Isolated Capabilities & Imports"]
```

### Functions
* Represent pure execution blocks.
* Declared using the explicit, lowercase `function` keyword.
* Indentation determines visual scope boundaries.
* Named parameters are strongly encouraged at call sites.

### Nominal Types
* Represent structured data layouts.
* Declared using the lowercase `type` keyword.
* Compose data and behaviors without heavy OOP inheritance hierarchies.
* Properties are strongly and statically typed.

### Logical Modules
* Define structural namespaces.
* Declared using the PascalCase naming standard (e.g. `module System.Buffer`).
* Isolated boundaries that require explicit permission capabilities to execute side-effect operations.

---

## 4. Key Architectural Tradeoffs

To deliver an elite developer experience, OriginPM makes deliberate architectural choices:

| What We Included | What We Excluded | Rationale |
| :--- | :--- | :--- |
| **Stack-First Lifetime Analysis** | Rust-style borrow checker complexity | Simpler cognitive model with high safety. Compiler derives lifetimes implicitly in standard scopes. |
| **Explicit Union/Result Handling** | Traditional `try/catch` exceptions | Eliminates hidden execution jumps. Errors are typed values checked at compile time. |
| **Declarative `manifest.yaml`** | Ad-hoc build scripts | Ensures reproducible, non-interactive builds and simplifies AI package updates. |
| **Indentation Scoping** | Braces (`{}`) & Semicolons (`;`) | Reduces syntactic noise, improves scanning speed, and guarantees unified layout formatting. |

---

## 5. Compliance Verification

OriginPM compiler toolchains must implement automated linter and validator rules in their frontends to guarantee:
1. Every OriginPM source file contains only line comments (`#`).
2. Visual indent blocks consist strictly of 4 spaces.
3. Every public interface is fully annotated with explicit types and standard Markdown docstrings.
