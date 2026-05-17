# OriginPM

OriginPM is a compiled systems programming language designed for the ± ecosystem. It enforces CorePM standards, providing a visual-block syntax that reads like structured pseudocode while compiling directly to native machine instructions.

```text
  [ OriginPM Source Code (*.opm) ]
                 |
                 v
     [ Hand-written Pratt Parser ]
                 |
                 v
   [ Scoped Semantic Type Checker ]
                 |
                 v
   [ Direct Textual LLVM IR (.ll) ]
                 |
                 v
     [ System Clang Linker ]
                 |
                 v
    [ Native Target Binary (.exe) ]
```

---

## Technical Overview

The compiler pipeline consists of:
1. **Lexer:** Performs Unicode-safe tokenization, transforming whitespace indents into virtual `Indent` and `Outdent` block markers. Tabs are rejected immediately.
2. **Parser:** A hand-written Pratt parser that handles expression precedence recursively without external parser generators.
3. **Checker:** A static analyzer that enforces block scoping, type safety, and default variable immutability.
4. **Backend:** Emits clean, textual LLVM assembly (`.ll`) which is assembled and linked into native binaries using the system's `clang`.

---

## Installation & Setup

Building the compiler requires the Rust toolchain and Clang.

### Prerequisites

#### Windows
```powershell
winget install Rust.Rustup
winget install LLVM.LLVM
```

#### macOS
```bash
xcode-select --install
```

#### Linux (Debian/Ubuntu)
```bash
sudo apt update
sudo apt install clang llvm curl -y
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Building & Verification

Run the automated verification scripts:
```powershell
# Run the test suite
./run.ps1

# Run the release compiler build
./build.ps1

# Run the repository compliance scan
./validate.ps1
```

---

## Quickstart Guide

Write a basic program:
```python
# examples/hello.opm
module Examples.Hello

# Bind standard FFI print function
declare function printLine(msg: String)

pub function main() -> Int:
    printLine(msg: "Hello from OriginPM!")
    return 0
```

Compile it to a native executable:
```bash
originpm-compiler examples/hello.opm -o examples/hello.exe
./examples/hello.exe
```
