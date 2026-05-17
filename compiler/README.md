# OriginPM Compiler Pipeline Specification

This directory holds the architecture guidelines, phase transitions, AST layouts, and LLVM code generation pipelines for the `originpm` compiler.

## Specifications

* **[Abstract Syntax Tree (AST) Schemas](file:///c:/Users/Yasin/Downloads/Origin±/compiler/ast.md)** — Structured JSON layout of AST nodes to assist parsers, linters, and AI refactoring agents.
* **LLVM Code Generation Pipeline:** Zero-overhead generic monomorphization, direct stack mapping, and C-ABI compatibility generation details.

## Compiler Pipeline Phases

```text
[.opm Source] 
    --> [Phase 1: Lexical Tokenizer]
    --> [Phase 2: Indentation Scoping Parser]
    --> [Phase 3: AST Validator & Typings check]
    --> [Phase 4: Monomorphization & Lifetime Resolver]
    --> [Phase 5: High-Level Intermediate Representation]
    --> [Phase 6: LLVM IR Generator]
    --> [Optimizations (O3)] 
    --> [Native Executable / WASM Output]
```
