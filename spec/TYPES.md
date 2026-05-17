# OriginPM — Type System Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM employs a nominal, statically typed, compile-time verified type system. It guarantees high-performance native binary compilation with zero-overhead abstractions.

---

## 1. Built-in Primitive Types

OriginPM defines a minimal, clean set of standard primitive types, each mapping directly to native processor registers and memory alignments.

| Type Identifier | Description | Native Byte Width | Example Literal |
| :--- | :--- | :--- | :--- |
| **`Int`** | Signed 64-bit integer (Ecosystem default integer) | 8 bytes | `42`, `-1024` |
| **`Float`** | 64-bit floating-point (IEEE 754) | 8 bytes | `3.14159`, `-0.007` |
| **`Bool`** | Logical true/false value | 1 byte | `True`, `False` |
| **`Byte`** | Unsigned 8-bit octet | 1 byte | `0xFF`, `0b0010_1010` |
| **`Char`** | 32-bit Unicode scalar character | 4 bytes | `'a'`, `'±'` |
| **`String`** | Immutable UTF-8 string | 16 bytes (Descriptor) | `"CorePM Compliance"` |

---

## 2. Structured & Nominal Types

OriginPM rejects complex object-oriented class structures, inheritance hierarchies, and dynamic type casting. Instead, it utilizes **nominal structures** (`type`) that compose data fields statically.

### Structure Definition
Structs are declared with PascalCase names. Field properties are strongly typed and statically compiled:

```python
type NetworkPacket:
    id: Int
    payloadSize: Int
    data: List[Byte]
    isEncrypted: Bool
```

### Methods and Behaviors
Behaviors are associated with nominal types by declaring functions inside the type's logical namespace or explicitly binding a self-reference parameter:

```python
function NetworkPacket.isValid(self: NetworkPacket) -> Bool:
    return self.payloadSize > 0 and self.payloadSize == length(self.data)
```

---

## 3. Algebraic Data Types (Tagged Unions)

Errors, states, and variants are modeled cleanly using Tagged Unions. This represents the constitutional pattern for representing runtime choices without null references or class-casting exceptions.

```python
type TaskStatus:
    Idle
    Pending(workerId: Int, progress: Float)
    Completed(durationMs: Int)
    Failed(errorCode: String)
```

Usage is pattern-matched at compile time to guarantee safety:

```python
match task.status:
    Idle:
        start_task()
    Pending(worker, progress):
        update_progress_bar(progress)
    Completed(duration):
        log_success(duration)
    Failed(err):
        remediate_error(err)
```

---

## 4. Generic Parameterization

Generics use square brackets `[]` for type parameters, avoiding angle brackets `<>` to eliminate parsing ambiguities. Generics are resolved and monomorphized at compile time, guaranteeing zero runtime dynamic dispatch cost.

```python
type Option[T]:
    None
    Some(value: T)
```

```python
type Result[T, E]:
    Ok(value: T)
    Err(error: E)
```

---

## 5. Type Inference Philosophy

To preserve **Python Simplicity**, OriginPM performs aggressive static type inference on local variables. Developers do not need to repeat redundant type names:

```python
let threshold = 50.0                    # Inferred as Float
let mut packet = create_empty_packet()  # Inferred as NetworkPacket
```

### The Explicitness Boundary
To ensure **Readability Over Cleverness**, type inference is strictly bounded:
1. **Public/Module Functions:** Function signatures, parameters, and return types must declare explicit types.
2. **Nominal Type Fields:** All properties within a custom `type` block must state explicit types.
3. **No Implicit Coercions:** Int and Float cannot be implicitly mixed without explicit casting (e.g. `float(count)`). This prevents hidden runtime rounding and conversion bugs.
