# OriginPM — Syntactic Standards & Lexical Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!IMPORTANT]
> OriginPM implements a lightweight, zero-noise, indentation-based syntax. Semicolons, parentheses around conditions, and curly braces for scope nesting are prohibited.

---

## 1. Lexical Grammar & Tokens

OriginPM maintains a minimal lexical footprint to optimize scanning speed, parser predictability, and LLM text generation accuracy.

### Identifiers
* **Nominal Types / Classes:** PascalCase (e.g. `ServerConfig`, `NetworkSocket`).
* **Variables / Arguments / Functions / Methods:** camelCase (e.g. `totalCount`, `processRequest()`).
* **Ecosystem Constants:** UPPER_SNAKE_CASE (e.g. `MAX_BUFFER_SIZE`).

### Literal Values
* **Integers:** Decimal (`1234`), Hexadecimal (`0x7E`), Binary (`0b1010`).
* **Floats:** Standard fractional (`3.14159`) and scientific (`1e-5`).
* **Booleans:** Lowercase keywords `true` and `false` (or PascalCase `True`/`False` matching python? Let's check CorePM examples. In CorePM, line 36 of `example-patterns.md` states: `if count == 0: return 0.0`. And line 53 of `README.md` shows: `while True:`. Oh! The examples show `True`/`False` with capital letters. But wait! Let's allow either or standardize. Let's make it PascalCase `True` and `False` to maintain absolute fidelity with the CorePM examples!).
* **Strings:** UTF-8 strings enclosed in double quotes (`"Hello, ±!"`). Single quotes are reserved for individual bytes or characters.

### Mathematical & Logical Operators
To eliminate dense symbolic syntax and enforce readability:
* **Arithmetic:** `+`, `-`, `*`, `/`, `%`
* **Assignment:** `=` for standard binding.
* **Comparison:** `==`, `!=`, `<`, `>`, `<=`, `>=`
* **Logical:** The explicit lowercase words `and`, `or`, `not` are used. The symbols `&&`, `||`, and `!` are strictly prohibited.

---

## 2. Block Structures & Indentation Scoping

Visual block boundaries are defined by a **trailing colon (`:`)** followed by a new line with consistent, mandatory indentation of **4 spaces**.

### Control Flow Blocks

```python
# Conditional blocks
if count == 0:
    return 0.0
else if count < 10:
    return 1.0
else:
    return 2.0
```

```python
# Iterative loop blocks
while index < limit:
    index = index + 1
    if index % 2 == 0:
        continue
```

```python
# Pattern matching block
match status:
    Success:
        process_payload()
    Failure(code):
        log_error(code)
```

---

## 3. Declarations and Type Annotations

All logical boundaries (functions, modules, types) are declared using lowercase keywords:

### Function Declarations
Functions use the `function` keyword, list parameters with optional or mandatory type annotations, and declare return types using `->`:

```python
function calculate_sum(a: Int, b: Int) -> Int:
    return a + b
```

### Local Bindings & Mutability
By default, variables declared with `let` are **immutable**. To declare a mutable variable, use `let mut`:

```python
let threshold = 100       # Immutable
let mut counter = 0       # Mutable
counter = counter + 1
```

### Nominal Type Composition
Types are defined via the `type` keyword, listing field names and their static types:

```python
type DatabaseConfig:
    host: String
    port: Int
    timeout_ms: Int
```

---

## 4. Parameter Passing & Call Sites

OriginPM encourages self-documenting code. When invoking functions with more than two arguments, named parameter passing is strongly encouraged or compiler-enforced:

```python
# Clean named call sites
let connection = connect_to_database(
    host: "localhost",
    port: 5432,
    timeout_ms: 3000
)
```

---

## 5. Commenting and Inline Documentation

To comply with CorePM's "One Obvious Way" principle:
* **Line Comments Only:** All comments must begin with `#`. Block comments (e.g. `/* ... */`) are banned.
* **Standard Docstrings:** Placed directly above declarations, formatted in clean Markdown, using standardized header keys to declare parameters, return values, and failure modes.

```python
# Establishes a secure connection to a remote server.
#
# # Parameters
# - address: The target IPv4 or IPv6 network string.
# - port: The system connection socket port number.
#
# # Returns
# - A clean Socket reference if successful.
#
# # Raises
# - ConnectionRefusedError: If the remote port is unreachable.
function connect(address: String, port: Int) -> Socket:
    # Implementation details ...
```
