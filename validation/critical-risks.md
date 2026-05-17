# Compiler Architecture Debt & Risks

This review documents known architectural debts and compiler engineering risks identified in the prototype implementation.

---

## 1. Direct AST-to-LLVM Lowering

* **Risk:** The backend generates textual LLVM assembly directly from AST nodes.
* **Impact:** The absence of an intermediate compiler representation (IR) or Control Flow Graph makes middle-end optimizations complex to implement.
* **Resolution Plan:** Transition to a multi-stage lowering process that generates a simplified intermediate representation before IR serialization.

---

## 2. Dynamic Memory Overhead

* **Risk:** Expressions are represented as recursive heap-allocated nested structures.
* **Impact:** Deeply nested equations or extensive matches can cause high memory consumption or stack overflow errors during recursive compiler checks.
* **Resolution Plan:** Migrate AST storage to flat memory vector structures (Arenas).

---

## 3. Linker Dependency

* **Risk:** The compiler depends on the host system's `clang` linker to produce native executables.
* **Impact:** High setup friction for systems lacking LLVM dependencies.
* **Resolution Plan:** Provide pre-configured cross-compilation targets and integrate a zero-dependency ELF/PE linker.
