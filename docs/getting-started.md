# Getting Started with OriginPM

Welcome to OriginPM! This guide walks you through writing your first OriginPM program and compiling it down to native machine instructions.

---

## 1. Write Your First Program

Create a new file named `hello_world.opm` using your favorite text editor:

```python
# A simple hello world example
module Hello.World

# Declare host standard print FFI
declare function printLine(msg: String)

pub function main() -> Int:
    printLine(msg: "Hello, World from OriginPM!")
    return 0
```

---

## 2. Compile to Native Binary

Run the compiler release binary, specifying the output executable path:

```bash
originpm-compiler hello_world.opm -o hello_world.exe
```

This compiles your source code directly to textual LLVM IR assembly `hello_world.exe.ll` and links it into a native binary `hello_world.exe`.

---

## 3. Run the Executable

Run the compiled machine binary directly on your system:

```bash
./hello_world.exe
```

Output:
```text
Hello, World from OriginPM!
```
