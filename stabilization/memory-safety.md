# OriginPM — Compiler Memory Safety & Arena Allocations

Version: 1.1.0  
Status: Gated Audits  

---

## 1. Arena Memory Management Strategy

To resolve technical debt associated with deeply nested heap-allocated AST structures, the compiler implements an Arena Memory Allocation strategy:

```mermaid
graph TD
    Parser["Pratt Parser"] -->|Allocates AST Node| Arena["typed-arena::Arena"]
    Arena -->|Yields Flat References| CheckedAST["Scoped AST Tree"]
    CheckedAST -->|Lowering pass| LLVMCodegen["Direct Textual Assembly Emitter"]
```

### Core Architecture Benefits
* **No Recursive Allocations:** Replaces deeply nested heap allocations with flat, continuous memory arenas.
* **Improved Locality:** Data is stored contiguously, improving CPU cache usage and compiler speed.
* **Simplified Deallocations:** Disposing of the memory arena frees all allocated AST nodes at once, eliminating reference-counting cycles and memory leaks.
