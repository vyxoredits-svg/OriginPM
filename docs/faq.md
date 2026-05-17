# Frequently Asked Questions (FAQ)

Here are answers to common questions about the OriginPM language, compiler backend, and runtime design.

---

## 1. Why Visual Block Indentation?
OriginPM uses Python-style visual blocks because it reads like high-quality pseudocode. This visual clarity makes it easy for AI coding agents to scan, write, and verify codebases.

---

## 2. Does OriginPM Require LLVM Installed locally?
Yes, if you wish to link generated textual IR assembly `.ll` files into native executable binaries (`.exe` or ELF). 
* **If LLVM is missing:** The compiler will still execute, perform semantic analysis, and output perfect `.ll` IR assembly files on disk. 
* **For full linking:** Install Clang via your standard package manager (e.g. `winget install LLVM.LLVM` on Windows).

---

## 3. How Does Immutability By Default Work?
All let-bindings in OriginPM are immutable by default:

```python
let x = 10
# x = 20 # Error! Immutable assignment.
```

To allow mutations, declare the variable using `let mut`:

```python
let mut y = 10
y = 20 # Allowed.
```
