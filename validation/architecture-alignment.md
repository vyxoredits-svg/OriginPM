# OriginPM — CorePM Architectural Alignment

Version: 1.0.0  
Status: Final Audit Pass  

---

## 1. Zero-Magic Compiler Philosophy

OriginPM is engineered as a clean, low-abstraction compiler matching the core tenets of CorePM:
* **No Unnecessary Macros:** Avoids complex macro systems in Rust, making the compiler easy to maintain.
* **Readable Hand-written Pratt Parser:** Uses explicit recursive descent instead of opaque parser generator tools.
* **Textual LLVM Assembly Emitter:** Emits clean, readable `.ll` assembly rather than relying on heavy third-party intermediate C++ libraries.

---

## 2. Capabilities Gate Audits

Host resources access boundaries map directly to CorePM mandates:
* Compiler verifies capabilities gates before standard module inclusion.
* Standard library declarations declare clear permissions keys.
* WASM target structures are isolated by design inside linear memory heaps, preventing sandboxing violations.
