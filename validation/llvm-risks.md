# OriginPM — LLVM Backend Limitations & Native Risks

Version: 1.0.0  
Status: Brutal Reality Audit  

---

## 1. Direct Textual Assembly Emitter Vulnerabilities

* **Limitation:** The backend does not use native LLVM API bindings (like `inkwell` or `llvm-sys`), meaning it cannot verify that the generated textual IR assembly is correct prior to writing it to disk.
* **Risk:** The compiler will successfully write structurally invalid LLVM IR assembly to disk, only to fail later during the Clang linking pass with cryptic linker errors.
* **Verdict:** Adding a verification pass that runs `opt -verify` or links to native LLVM C++ validation libraries is essential for ensuring backend stability.

---

## 2. Naive Memory Allocations

* **Limitation:** OriginPM relies on naive `alloca` stack allocations for all variables, without implementing register optimization passes.
* **Risk:** Emits massive amounts of redundant memory transfer commands (`alloca`, `store`, `load` cycles) for simple operations.
* **Verdict:** While Clang's downstream O2/O3 optimization passes compile these redundant instructions away, the unoptimized output is highly inefficient and difficult to read.
