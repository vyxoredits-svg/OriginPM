# OriginPM — Tooling & Formatter Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM enforces an opinionated, local-first, highly unified tooling ecosystem. Multiple formatting styles and complex configurations are replaced by standard ecosystem behavior.

---

## 1. Unified CLI Command ergonomics

The OriginPM compiler toolchain (`originpm`) implements the shared command model defined in CorePM `TOOLING.md`. Commands are non-interactive, fast, and suitable for CI and automation scripts.

### Standard Command Set
* **`originpm init`** — Creates a new declarative workspace containing a default `manifest.yaml`, `COREPM_REFERENCE`, and a basic `src/Main.opm` entry point.
* **`originpm build`** — Compiles the target packages defined in `manifest.yaml` to native binaries or WASM payloads.
* **`originpm test`** — Executes unit and integration validation suites.
* **`originpm lint`** — Validates source and package configuration settings against CorePM rules.
* **`originpm format`** — Re-writes source files to the canonical formatting standard.
* **`originpm publish`** — Packages and cryptographically signs module artifacts for registry publishing.
* **`originpm clean`** — Deletes compiler cache files and generated target outputs.

### Uniform CLI Flags
Every command supports these flags:
* `-v`, `--verbose` — Activates detailed compilation step traces.
* `--format=json` / `--format=ndjson` — Output machine-readable JSON payloads on standard streams.
* `--profile=debug` / `--profile=release` — Override standard target optimization levels.
* `-y`, `--yes` — Non-interactive execution fallback; auto-approves prompts.

---

## 2. Zero-Config Official Formatter

To achieve **One Obvious Way** and eliminate team styling debates, OriginPM defines a single formatting standard. There are **zero configuration settings** allowed for formatting rules.

### Rules Enforced by the Formatter
1. **Indentation:** Every nesting block must be indented using exactly **4 spaces**. Tabs are rejected.
2. **Line Length:** Maximum horizontal line width is locked at **100 characters**. Long expressions are split cleanly.
3. **Punctuation:** Trailing commas in multi-line parameter lists are auto-inserted to simplify visual comparisons. Semicolons and redundant braces are auto-deleted.
4. **Import Sorting:** Imports are grouped alphabetically: first-party `Std` imports, then third-party dependency imports.
5. **Whitespace:** Clean horizontal padding around math operators (e.g. `a + b`, not `a+b`).

---

## 3. LSP & OStudio Integration Standards

OriginPM compiler toolchains include a native Language Server Protocol (**LSP**) implementation to expose IDE-grade services directly:

* **Fast Diagnostic Pushing:** Evaluates syntactical correctness and type safety on-the-fly inside OStudio, returning structured error lists in real-time.
* **Semantic Token Highlighting:** Provides absolute token mapping to the editor, ensuring high-fidelity keyword, type, and comment highlighting.
* **Safe Auto-Fix Provider:** Integrates directly with the compiler's diagnostic engine to automatically rewrite code fragments based on OPM error remediation recommendations.
