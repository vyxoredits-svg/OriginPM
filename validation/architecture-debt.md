# OriginPM — Technical & Architectural Debt Analysis

Version: 1.0.0  
Status: Brutal Reality Audit  

---

## 1. Abstract Syntax Tree (AST) Node Explosion

* **Debt:** Every parsed expression is represented by a heap-allocated `Expression` enum inside Rust.
* **Problem:** Large systems files containing deep mathematical expressions or extensive matches can cause memory consumption to spike, potentially leading to stack overflow crashes during recursive lowering passes.
* **Verdict:** To support large-scale enterprise codebases, we must refactor the compiler to use flat vector structures (Arena allocators) rather than deeply nested recursive tree allocations.

---

## 2. In-Memory Environment Cloning (Interpreter)

* **Debt:** The tree-walk interpreter represents execution environments using recursive parent pointer bindings wrapped in `Rc<RefCell<Environment>>`.
* **Problem:** Cloning closures or allocating standard functions creates complex cyclic reference graphs in memory, which can lead to reference leaks and out-of-memory crashes on sandboxed WASM hosts.
* **Verdict:** The current interpreter is suitable for local ergonomics validation and simple testing, but should not be used as a production-grade execution host.
