# OriginPM — LLVM Backend Pipelines Audit

Version: 0.1.0  
Status: Gated Audits  

---

> [!NOTE]
> This review evaluates general modular pipeline separations, Lowering registers state boundaries, and target platform compatibility.

---

## 1. Modular Pipeline Separations

The compiler backend segregates operations cleanly into standard passes, preventing state leakage:

```mermaid
graph TD
    AST["AST Tree (ast::SourceFile)"] -->|Lower Module| ModuleLower["lowering::modules"]
    ModuleLower -->|Spawns| Context["llvm::LlvmContext (Registers)"]
    ModuleLower -->|Invokes| FnLower["lowering::functions"]
    FnLower -->|Invokes| StmtLower["lowering::statements"]
    StmtLower -->|Invokes| ExprLower["lowering::expressions"]
    ExprLower -->|Emits to| Builder["llvm::LlvmBuilder (Textual IR)"]
    Builder -->|Writes| LLFile["Output .ll File"]
    LLFile -->|Invoke Linker| Linker["linker::link_executable"]
    Linker -->|Builds| Native["Executable Binary (.exe / elf)"]
```

---

## 2. Low Abstraction Architecture

By avoiding heavy third-party intermediate C++ libraries, the compiler remains lightweight and highly maintainable:
* **Zero overhead:** Generation consists of pure string emission and registers tracking.
* **Build safety:** Can be compiled on any development host since it has no compile-time external LLVM dependency.
* **Deterministic compilation:** SSA block builders are fully platform-independent.
