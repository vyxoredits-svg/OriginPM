# OriginPM Backend snapshots & Telemetry Harness

This directory contains codegen snapshots, ABI specifications, and compiler telemetry configurations.

## Directory Substructures

* **`snapshots/`**: Contains reference `.ll` assembly files produced by successful compiler lowering passes.
* **`telemetry/`**: Stores compiler timing reports, pipeline tracers, and NDJSON diagnostics outputs.
* **`abi/`**: Maps platform calling conventions (Windows x64 vs System V AMD64 ABI) and struct alignments.
* **`execution/`**: Mapped native launch configurations for target executable validation.
* **`regression/`**: Stores regression test suites for backend validation checking.

## Lowering Traces & Telemetry

Compilation timing telemetry integrates directly with linter logs:
```bash
# Traces codegen passes timing
originpm-compiler main.opm -o main.exe --telemetry
```
