# OriginPM — Module System & Namespaces Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM modules partition codebases into explicit, isolated logical boundaries. Imports are statically declared and explicitly bind version requirements and sandbox capabilities.

---

## 1. Module Declarations & File Mapping

OriginPM enforces a direct, predictable mapping between logical module namespaces and physical directories. This avoids chaotic, relative file system references.

### Module Syntax
Every source file must declare its logical module path at the top of the file using the PascalCase `module` keyword:

```python
module Network.Http
```

### Physical Location Rules
Logical dots map directly to directory separators:
* Logical module `module Network.Http` must reside in the physical path `Network/Http.opm`.
* Logical module `module System.Io.Buffer` must reside in the physical path `System/Io/Buffer.opm`.
* The standard file extension for all OriginPM source files is **`.opm`** (Origin± Module).

---

## 2. Symbol Visibility (Explicit Exports)

To ensure encapsulation and secure defaults:
* **Private by Default:** All structures (`type`), functions (`function`), constants, and globals are private to the declaring module.
* **Public Exporting:** To expose a symbol to external modules, prefix its declaration with the explicit lowercase keyword `pub`:

```python
module Data.Parser

# Only visible within module Data.Parser
let DEFAULT_BUFFER_LIMIT = 2048

# Accessible by external modules importing Data.Parser
pub type ParseResult:
    success: Bool
    recordsCount: Int

# Accessible function
pub function parseString(payload: String) -> ParseResult:
    # Implementation ...
```

---

## 3. Explicit Imports & Capabilities

Imports are declared at the beginning of the file, immediately below the module statement. To enforce the **Ecosystem Capability Model**, imports declare the exact system-level privileges required by the imported module:

```python
module Client.Application

import Network.Http:
    version: "1.2.0"
    capabilities: [socket_connect, socket_write]
```

### Capability Enforcement
* If `Network.Http` attempts to perform an operation requiring `socket_listen` (which was not granted in the capability list), the compiler flags this as a security contract violation (`OPM304`).
* Capabilities are bubbled up to the project's root `manifest.yaml` metadata.

---

## 4. Banning Circular Dependencies

To guarantee deterministic, ultra-fast compilation:
* **Zero Cycle Tolerance:** Circular dependencies between modules (e.g., Module A imports Module B, and Module B imports Module A) are strictly prohibited.
* **Compile-Time Rejection:** The compiler's dependency graph analyzer resolves import hierarchies before parsing symbols. If a cycle is detected, compilation halts immediately with diagnostic code `OPM302`, outputting a visualization of the cyclic chain.

```text
[OPM302] Compile Error: Circular Dependency Chain Detected
  --> Application/Main.opm
  --> Network/Client.opm imports Data/Parser.opm
  --> Data/Parser.opm imports Network/Client.opm
```
