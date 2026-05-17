# OriginPM — Backend Diagnostics & Linker Tracebacks

Version: 0.1.0  
Status: Gated Audits  

---

## 1. Actionable Linker Diagnostics

When native compilation fails due to C-toolchain (linker) issues, the backend captures host compiler output and maps it to high-signal diagnostics:

```text
[OPM5002] Error: Native link failure: Clang linker link failure:
  lld-link: error: undefined symbol: printLine
```
* **Remediation Guides:** Error messages are followed by step-by-step resolution hints, such as links to toolchain installers (e.g., Visual Studio Build Tools, LLVM).

---

## 2. Integrated LLVM IR Traceback

When syntax or semantic checks succeed but codegen fails during AST lowering, the backend prints diagnostic error context:

```text
[OPM5001] Error: LLVM IR Lowering Failure:
  Undeclared identifier 'y' during backend lowering.
```
* Integrates with programmatic NDJSON outputs (`--format=json`), allowing tools to capture and format compilation telemetry.
