# OriginPM Runtime Execution Specifications

This directory contains the runtime models, register simulators, fiber allocators, and WebAssembly (WASM) host sandboxing specifications.

## Focus Areas

* **Fibers Allocator:** Stack frame partition rules, work-stealing scheduling thread pool parameters, and async IO fiber state transitions.
* **WASM Sandbox Boundary:** Host-Guest API structures, memory allocation traps (e.g. 64MB hard partition limit), and execution instruction budgets (preventing infinite loops).
* **Observability Pipelines:** Structured standard stream telemetry emitters (`stdout`/`stderr` JSON payloads).
