# Large Project Scaling & Imports Benchmarks

This directory contains benchmark tests evaluating the compiler's performance when processing large-scale projects with hundreds of file imports and eagerly loaded dependencies.

## Verification Scopes

* **Compiler Eager Import Overhead:** Measures the timing overhead of recursively loading and checking extensive standard library module directories.
* **Serde JSON Export Speed:** Measures AST JSON serialization times during large integration passes.
