# OriginPM — Parser Hardening & Visual Blocks Resilience

Version: 1.1.0  
Status: Gated Audits  

---

## 1. Visual Indentation Storm Recovery

OriginPM uses visual block indentation structure rather than curly braces. To ensure stability, the Lexer must recover gracefully from malformed spacing:

```python
# Spacing error edge case
function process() -> Int:
    let x = 10
      let y = 20 # Ambiguous: Nested scope or indent error?
```

### Spacing Resolution Policy
* **Spacing Alignment Errors:** Indentation changes that are not multiples of **4 spaces** trigger `OPM1004` (Indentation Alignment Warning). The lexer rounds to the nearest multiple of 4 to recover.
* **Mixed Tab Errors:** Tab characters (`\t`) trigger `OPM1003` (Tab Character Rejection Error) instantly. The lexer replaces the tab with 4 spaces to allow parsing to continue.

---

## 2. Statement Synchronization Recovery

If a parsing error occurs within an expression, the parser synchronizes tokens:
* It skips malformed tokens until it reaches a newline or statement block delimiter.
* It recovers compiler state to continue parsing subsequent statements, ensuring all compilation errors are captured in a single pass.
