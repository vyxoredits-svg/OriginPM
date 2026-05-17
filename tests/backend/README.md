# OriginPM Backend & Lowering Test Suite

This directory contains integration and regression tests for validating the LLVM native compiler backend, C-FFI linking, and SSA codegen.

## Verified Lowerings

* **Arithmetic Lowering**: Validates integer and double floating SSA operations.
* **Control Flow Lowering**: Validates conditional branch labels (`cond_br`).
* **Function Lowering**: Validates signatures mapping and caller arguments alignment.
* **String Lowering**: Validates global string constant allocations.
* **Result Lowering**: Validates pattern destructuring paths selection.
