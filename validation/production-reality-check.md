# Compiler Prototype Reality Check & Roadmap

This review evaluates the current state of the OriginPM compiler prototype, identifying key limitations, architectural trade-offs, and immediate stabilization goals.

---

## Technical Status Summary

The current implementation serves as a functional proof-of-concept for the language design and compiler pipeline.

### Verified Subsystems
* **Frontend:** Unicode tokenization, indentation-block lexing, and Pratt parsing are stable.
* **Semantic Analysis:** Basic type checking and default variable immutability checks are complete.
* **Backend:** Emits deterministic textual LLVM IR assembly which compiles down to native targets via Clang.

### Identified Limitations
* **Direct AST-to-IR Emission:** Lowering is performed directly from the AST, skipping an intermediate SSA optimization layer. This makes middle-end optimizations (such as dead code elimination) difficult.
* **Linker Dependency:** Requires a local `clang` installation on the host system to link target binaries.
* **Error Handling Noise:** Tagged union result types require nested `match` blocks due to the lack of monadic propagation operators (like `?` or `try`).

---

## Stabilization Roadmap

The roadmap focus is divided into three key milestones:

```mermaid
graph TD
    M1["Milestone 1: Flat AST Arenas"] --> M2["Milestone 2: Middle-End IR Passes"]
    M2 --> M3["Milestone 3: Monadic Try Operators"]
```

* **Milestone 1:** Refactor the AST parser to allocate nodes within contiguous arenas, reducing pointer overhead and memory allocations.
* **Milestone 2:** Introduce a basic intermediate representation (IR) to support constant folding and early optimization passes before IR emission.
* **Milestone 3:** Add short-hand syntax (e.g. a `try` block or postfix operator) to simplify error propagation for `Result` types.
