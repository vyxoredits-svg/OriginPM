# OriginPM — Syntactic Grammar Audit

Version: 0.1.0  
Status: Gated Audits  

---

## 1. Trailing Colon Block Markers

OriginPM uses a trailing colon (`:`) at the end of statement headers to signal the start of a nested block structure:

```python
function process(val: Int):
    # Trailing colon initiates the block scope
    if val > 0:
        return val
```

### Visual Rationale
* **Structural Anchor:** Provides a clear visual boundary marking where conditional header expressions terminate and nesting blocks begin.
* **Lexer Hinting:** Acts as a parser gate, verifying that the next token must initiate an `INDENT` boundary.

---

## 2. Logical Operators Readability

OriginPM explicitly rejects visual punctuation symbols for boolean operators:
* `and` (instead of `&&`)
* `or` (instead of `||`)
* `not` (instead of `!`)

```python
# Unreadable symbol mess (Rejected)
if !(x > 0 && y < 10)

# Beautiful logical english syntax (Adopted)
if not (x > 0 and y < 10)
```

---

## 3. Algebraic Data Type Representation

Nominal Tagged Unions provide the foundation for error matching in OriginPM. The syntax uses simple nested parameter blocks:

```python
type Option[T]:
    Some(val: T)
    None

type Result[T, E]:
    Ok(val: T)
    Err(err: E)
```

Match scopes evaluate variants using structured destructuring patterns:

```python
match result:
    Ok(data):
        process(data)
    Err(msg):
        log_error(msg)
```

### Grammar Safety Review
* Fully aligned with static compiler resolving.
* Destructuring pattern syntax matches variable bindings instantly without hidden memory allocations.
