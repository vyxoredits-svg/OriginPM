# OriginPM — Ergonomics & Usability Review

Version: 0.1.0  
Status: Gated Audits  

---

> [!NOTE]
> This review evaluates cognitive overhead, named parameters clarity, and variable mutation semantics inside OriginPM against high-scale usage patterns.

---

## 1. Cognitive Overhead Comparisons

OriginPM adopts a visual block, zero-noise scope design matching Python's visual density, backed by Rust's strict compile-time types checks.

### Comparison Matrix

| Language Dimension | Python | Rust | OriginPM |
| :--- | :--- | :--- | :--- |
| **Visual Scopes** | Visual Indents | Curly Braces `{}` | Visual Indents (4 Spaces) |
| **Statement Markers** | Newline | Semicolon `;` | Newline (Semicolons Banned) |
| **Mutability** | Implicit Mutable | Implicit Const (`mut` required) | Implicit Const (`mut` required) |
| **Type Bindings** | Dynamic (Runtime) | Static (Compile-time) | Static (Compile-time / Inferred) |

---

## 2. Named Parameters Ergonomics

OriginPM enforces named parameters at both declaration and call site indices:

```python
# Declaration
pub function startServer(address: String, port: Int): ...

# Call Site (Highly Readable)
startServer(address: "127.0.0.1", port: 8080)
```

### Ergonomic Pros
* **Self-Documenting Code:** Eliminates matching confusion in multi-argument functions, which represents a frequent cause of production API bugs.
* **Refactoring Resilience:** Changing parameter positions in the implementation does not break call sites, provided names match.

### Usability Tradeoffs
* **Verbosities:** Simple, single-argument helper functions (like `int("10")` or `string(val)`) feel overly verbose if forced to name arguments. 
* **Ergonomic Rule Stabilizer:** *Pure mathematical casting converters and single-parameter mathematical operators inside the standard library are exempted from call-site named parameter requirements.*

---

## 3. Explicit Variable Mutation Rules

OriginPM implements Rust's implicit immutability:

```python
let x = 10                  # Immutable binding
# x = 20                     # Compile Error: OPM3001 Mutability Violation

let mut y = 10              # Declared Mutable
y = 20                      # Successful assignment
```

### Ergonomic Verdict
* Highly readable and secure. Immutability by default forces developers to actively plan state modifications.
* Mutability tracking integrates with thread-fiber closures, guaranteeing data-race prevention.
