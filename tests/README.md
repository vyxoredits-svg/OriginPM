# OriginPM Validation Test Harness

This directory contains the test assets and configurations for validating the OriginPM compiler, interpreter, and standard library APIs.

## Test Subdirectories

* **`lexer/`**: Verifies Unicode scanning, identifier maps, and virtual INDENT/OUTDENT token insertions.
* **`parser/`**: Validates expression parsing, math precedence hierarchies, and statement synchronized error recovery boundaries.
* **`semantics/`**: Validates block-level scoping, variable redeclarations, and immutable assignment violations.
* **`runtime/`**: Stress-tests tree-walk execution paths, conditional loops, pattern matching, and function calls.
* **`stdlib/`**: Validates core Standard Library APIs (Std.Io, Std.Net, Std.Process) and capabilities gate check matrices.

## Running Tests

All unit validations are implemented in `compiler/src/tests.rs` and run via the root runner tool:

```powershell
./run.ps1
```
