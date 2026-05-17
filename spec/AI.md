# OriginPM — AI-Native Specifications & Workflow

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM is engineered from the ground up to support high-fidelity AI-assisted coding. Visual predictability, standard documentation formats, and structured CLI outputs ensure precise LLM code generation.

---

## 1. High Signal-to-Noise Ratio

Traditional codebases rely on heuristic parsing to understand modules, structures, and documentation. OriginPM eliminates parsing ambiguity:

* **Concise prose:** Source code reads like structured technical prose. It has zero character placement tricks, eliminating bracket misalignment errors during LLM refactorings.
* **Deterministic Layouts:** Configuration settings and capabilities are separated entirely in the root `manifest.yaml`, leaving the code files clean and focused.

---

## 2. Standardized Inline Docstring Specifications

To enable compilers and AI agents to build high-fidelity documentation graphs, all standard code symbols (functions, types, modules) must feature standardized Markdown docstrings placed directly above their declarations:

```python
# Calculates the modular inverse of a number.
#
# # Parameters
# - value: The base integer value.
# - modulus: The target prime modulo.
#
# # Returns
# - The calculated integer inverse.
#
# # Raises
# - ArithmeticError: If modular inverse does not exist.
pub function modular_inverse(value: Int, modulus: Int) -> Int:
    # Implementation ...
```

### Docstring Formatting Standards
1. **Comment Token:** All lines of the docstring must begin with a single `#` followed by a single space.
2. **First Line:** Serves as the concise, one-sentence summary of the symbol's role.
3. **Sections:** Standard headings utilize the Markdown header format (`# Parameters`, `# Returns`, `# Raises`). This allows regex or compiler AST parsers to isolate metadata effortlessly.

---

## 3. LSP Grounding & Workspace Discovery

Ecosystem toolchains and OStudio leverage standard grounding techniques to assist local AI coding models:

* **Ecosystem Compliance Verification:** The presence of `COREPM_REFERENCE` at the root workspace immediately informs the AI model of the compiler standards, preventing syntax hallucination.
* **Metadata groundings:** The AI uses `manifest.yaml` to discover project dependencies and capability models instantly, eliminating expensive file system crawling.

---

## 4. Machine-Readable Auto-Fix Pipeline

The compiler's structured diagnostic outputs (`--format=json`) integrate directly with AI coding workflows:

```mermaid
graph LR
    Code["Developer Code (.opm)"] --> Compiler["OriginPM Compiler"]
    Compiler -->|"Fail: JSON Error"| AI["AI Refactoring Agent"]
    AI -->|"Apply Remediations"| Diffs["Precision Diffs"]
    Diffs --> Code
```

1. **Step 1:** The AI agent invokes `originpm build --format=json`.
2. **Step 2:** If compilation fails, the compiler returns structured JSON containing span details and remediation hints.
3. **Step 3:** The AI agent reads the exact file location, line number, column, and remediation text.
4. **Step 4:** The AI applies the precise code fix with zero character offsets, achieving automatic, self-healing compilation loops.
