# Compiler Engineering Realism & Architecture Pain Points

This document provides a realistic evaluation of compiler scaling limits, future rewrite risks, and engineering trade-offs.

---

## 1. Top Future Rewrite Risks

### A. Direct AST-to-LLVM IR Translation
* **Pain Point:** Generating LLVM assembly directly from AST nodes is simple and readable, but makes implementing advanced middle-end optimizations exceptionally complex.
* **Risk:** High. As the language grows, we will need to rewrite the lowering engine to support a proper Control Flow Graph or Static Single Assignment (SSA) intermediate representation.

### B. Tree-Walk Interpreter VM Memory
* **Pain Point:** The interpreter tracks variables scope using reference-counted pointers (`Rc<RefCell<Environment>>`).
* **Risk:** Moderate. Cyclic references or deep closures can cause memory leaks and runtime overhead on sandboxed WASM hosts.
* **Verdict:** The current interpreter is suitable for development and REPL usage, but should be replaced with an explicit loop-based instruction stack for production.

---

## 2. Dynamic Scaling Bottlenecks

* **Module Loading:** Standard import processes eager dependency resolution, which can lead to excessive file reads in large projects.
* **Solution:** Incremental compilation and pre-compiled modules caching will be necessary as the package manager expands.
