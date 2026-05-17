# OriginPM — LLVM IR Quality & Visual Readability

Version: 0.1.0  
Status: Gated Audits  

---

> [!NOTE]
> This review evaluates generated LLVM IR layout readability, dead allocations, and visual cleanliness.

---

## 1. Human-Readable LLVM Assembly Layouts

Generated LLVM assembly is clean, structured, and visually highlighted using comments:
* **Section Dividers:** Comments clearly separate sections (e.g. `; --- Global Strings ---`, `; --- Compiled Custom Functions ---`).
* **Clean Gutters:** Code lines are cleanly indented (2 spaces) relative to function signatures and block labels.

---

## 2. SSA Readability Audit

A comparison of visual layout complexity against typical compilers shows that our direct AST-to-textual-IR lowering produces remarkably clean code:

```llvm
; OriginPM Direct SSA Output (Extremely Clean)
define i64 @main() {
  %x.addr = alloca i64
  store i64 10, ptr %x.addr
  %1 = load i64, ptr %x.addr
  ret i64 %1
}
```

### Key Qualities
* **No Spurious Allocations:** Only explicit user variable declarations trigger `alloca` memory operations.
* **Predictable Register Lifetimes:** SSA registers map one-to-one with AST node expressions, making it easy to debug lowered code.
