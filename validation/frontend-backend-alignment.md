# OriginPM — Frontend to Backend Lowering Alignment

Version: 1.0.0  
Status: Final Audit Pass  

---

> [!NOTE]
> This review evaluates AST node mappings, type conversions, and variable lifetimes translation from front-end parser to back-end LLVM IR.

---

## 1. Direct AST to LLVM Lowering Paths

The backend processes AST declarations using clean lowering paths:

```text
AST Node lowering Mapping:
+----------------------+-----------------------------+------------------------------------+
| AST Class            | Lowering Module             | Result LLVM IR Assembly            |
+----------------------+-----------------------------+------------------------------------+
| LetBinding           | statements::lower_statement | alloca, store instructions         |
| Assignment           | statements::lower_statement | store value into ptr instructions  |
| BinaryExpression     | expressions::lower_expr     | add, sub, mul, sdiv SSA registers  |
| IfStatement          | control_flow::lower_flow    | cond_br branch SSA labels          |
| FunctionDecl         | functions::lower_function   | define ret_ty @name(args) block    |
| SourceFile           | modules::lower_module       | complete module assembly output    |
+----------------------+-----------------------------+------------------------------------+
```

---

## 2. Type Signatures lowerings

OriginPM type signatures map directly to standard LLVM primitive declarations:
* `Int` -> `i64` (64-bit integer)
* `Float` -> `double` (64-bit float)
* `Bool` -> `i1` (1-bit boolean)
* `Char` -> `i8` (8-bit character)
* `String` -> `ptr` (Standard pointer)
* User custom types (ADTs) map to `ptr` registers for simplified, zero-magic allocations.
