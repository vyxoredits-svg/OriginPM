# OriginPM — SSA Lowering Consistency & Determinism

Version: 0.1.0  
Status: Gated Audits  

---

> [!IMPORTANT]
> This audit validates SSA registers allocation consistency, variable allocations shadowing safety, and compile-time determinism across successive compiler executions.

---

## 1. 100% Build Determinism

OriginPM guarantees that compiling the same source file twice produces identical, byte-for-byte textual LLVM IR assembly files:
* **No Randomized IDs:** All registers and label markers use strictly sequential counters starting from 1 (e.g. `%1`, `%2`, `label_1`, `label_2`).
* **Deterministic Dictionary Iteration:** Top-level functions and type declarations are processed in the exact order they appear in the AST array lists (no unordered hash maps traversals during module serialization).

---

## 2. Variable Allocations Shadowing Safety

To support variable shadowing inside nested block structures, the register manager binds local variables to scope-extended names:

```python
# OriginPM Shadowing
let x = 10
if True:
    let x = 20
```

Lowers to distinct, isolated stack address pointers in LLVM IR:

```llvm
; Outer scope 'x' allocation
%x.addr = alloca i64
store i64 10, ptr %x.addr

; Inner shadowed 'x' allocation inside the conditional block
%x.addr.1 = alloca i64
store i64 20, ptr %x.addr.1
```

### Safety Verdict
Variable shadowing is fully isolated, preventing stack memory corruption or incorrect SSA register overrides inside nested scopes.
