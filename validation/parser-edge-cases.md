# OriginPM — Parser Ambiguity & Indentation Edge Cases

Version: 1.0.0  
Status: Brutal Reality Audit  

---

> [!WARNING]
> This review evaluates parser ambiguities, indentation errors, and line splitting edge cases.

---

## 1. Indentation Parser Vulnerabilities

OriginPM tracks block scopes using a virtual indentation stack (`INDENT` and `OUTDENT` tokens):

```python
# Intended visual structure
if True:
    let x = 10
        let y = 20 # Ambiguity: Tab spacing error or nested block?
```

### Edge Case Vulnerabilities
* **Trailing Whitespace:** Spurious spaces at the end of empty lines can throw off the indentation scanner, leading to parsing failures.
* **Mixed Spaces/Tabs:** Banning tab characters cleanly avoids visual mismatches, but copying code from external editors that use mixed spacing can trigger unexpected syntax errors.
* **Line Continuation:** The current Pratt parser does not support explicit multiline expression continuation markers (e.g. `\`), meaning long equations must fit on a single line.
