# OriginPM — Safety & Error Handling Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!IMPORTANT]
> OriginPM prioritizes compile-time safety and explicit, predictable error handling. Dynamic exceptions, null-pointer dereferences, and hidden panics are prohibited.

---

## 1. Compile-Time Null Safety (Banish the Null Pointer)

Null-pointer exceptions represent the single most expensive runtime bug class in history. OriginPM eliminates nulls completely from the language core.

* **Non-Nullable by Default:** All standard variables, properties, and parameters cannot hold a null value.
* **The Option Container:** Optional or nullable values must be explicitly declared using the standard `Option[T]` generic tagged union:

```python
# Compile Error: None is not a valid String
# let name: String = None

# Correct: Explicitly option-wrapped
let name: Option[String] = Option.Some("Yasin")
let emptyName: Option[String] = Option.None
```

* **Safe Unwrapping:** Optional values cannot be accessed directly. Developers must unwrap them safely using pattern matching:

```python
match name:
    Some(val):
        print(val)
    None:
        print("No name specified")
```

---

## 2. Explicit Numerical Conversion

To prevent silent numerical accuracy loss, overflow vulnerabilities, and rounding bugs:
* **No Implicit Coercions:** The compiler rejects implicit mixing of numeric types (e.g. adding an `Int` to a `Float`).
* **Explicit Casting:** Conversions must be explicitly stated using native functions:

```python
let count = 10                  # Int
let ratio = 1.5                 # Float
# let result = count * ratio      # Compile Error OPM2004

let result = float(count) * ratio  # OK: explicit cast
```

---

## 3. The Result-Based Error Architecture

OriginPM rejects the traditional `try/catch` exception propagation model. Exceptions introduce non-local execution jumps, hide performance side-effects, and make APIs unpredictable.

### Errors as Values
All recoverable failures are treated as simple, statically typed values. Functions that can fail return a standard **`Result[T, E]`** tagged union:

```python
type Result[T, E]:
    Ok(value: T)
    Err(error: E)
```

```python
# A function demonstrating safe error returns
function divide(numerator: Int, denominator: Int) -> Result[Int, String]:
    if denominator == 0:
        return Result.Err("Division by zero error.")
    
    return Result.Ok(numerator / denominator)
```

### Explicit Propagation
Developers must explicitly handle error variant returns at the call site, ensuring no failure path is silently swallowed:

```python
let divisionResult = divide(numerator: 10, denominator: 0)
match divisionResult:
    Ok(val):
        log_success(val)
    Err(err):
        remediate_failure(err)
```
---

## 4. Array Bounds Verification

* **Runtime Traps (Debug):** All array index operations undergo strict boundary checking in debug mode. Attempting to access an index out of bounds halts execution with a high-fidelity stack trace.
* **Static Verification (Release):** The compiler analyzes index variables statically. If an index can be mathematically proven to be within bounds, runtime checks are omitted to ensure zero execution overhead.
