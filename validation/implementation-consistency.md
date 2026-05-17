# Compiler Implementation & API Consistency

This audit validates compiler API consistency, visual spacing compliance, and data conversion correctness.

---

## 1. Unified Visual Spacing Rules

* **Indentation Standards:** All 12 real-world examples and 4 backend validation files are written using strictly **4 spaces**. The use of tab characters is prohibited.
* **No Semicolons:** All statements terminate on newlines. Semicolons are prohibited throughout the codebase.

---

## 2. API Alignment

* **Function Signatures:** API bindings across our 12 standard examples conform to a single named parameter convention (e.g. `printLine(msg: "Hello")`).
* **Type Signatures Lowering:** Front-end language types map directly to standard LLVM primitive representations:
  * `Int` -> `i64`
  * `Float` -> `double`
  * `Bool` -> `i1`
  * `String` -> `ptr` (Standard pointer)
