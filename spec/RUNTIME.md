# OriginPM — Runtime & Sandbox Architecture Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM supports two native runtime execution pathways: High-Performance Compiled Native Execution and Secure Sandboxed Extension Execution (WASM).

---

## 1. High-Performance Compiled Native Execution

When compiling for systems targets, the compiler translates OriginPM AST directly into optimized machine assembly (via LLVM), producing zero-overhead executable binaries.

### Zero-Overhead Characteristics
* **No Interpreter / VM Layer:** Executables run directly on physical hardware CPU cores.
* **Predictable Thread Stack Framing:** Memory allocations reside directly in standard stack frames, yielding direct address offsets with zero dynamic translation penalties.
* **Direct System Linkage:** Interacts with the Operating System kernel using direct C-ABI system calls, ensuring optimal disk, socket, and memory throughput.

---

## 2. Secure WebAssembly Sandboxing (WASM Baseline)

For third-party plugins, logical extensions, and untrusted execution, the compiler targets WebAssembly. The standard OriginPM runtime implements a secure guest-host boundary:

```mermaid
graph TD
    Host["OriginPM Parent Host Process (Full Capabilities)"]
    Guest["WASM Sandboxed Guest (Restricted Environment)"]
    Bridge["Strict Host-Guest API Bridge"]
    
    Host <--> Bridge
    Bridge <--> Guest
    
    Guest -.-> Mem["Strict 64MB Pre-allocated Memory Boundary"]
    Guest -.-> Budget["Instruction Count Budget (Traps Infinite Loops)"]
```

### Host-Guest Bridge
* The guest sandbox is isolated by default. It has no direct access to host file systems, network connections, or memory registers.
* The host exposes a highly restricted, statically verified set of functions to the guest. All dynamic function imports are validated before loading.

### Memory Boundaries
* The sandbox operates inside a strictly partitioned, pre-allocated memory segment (e.g. capped at 64MB).
* If a guest plugin triggers an out-of-memory condition or attempts a buffer overflow, the sandbox traps the execution immediately, terminating the guest fiber safely without destabilizing the host process.

### Instruction Budgeting
* To prevent malicious or accidental infinite loops from freezing host operations, guest sandboxes operate on a strict instruction budget.
* The runtime counts executed WASM assembly instructions. If a guest runs out of budget, the host intercepts and halts execution with error `OPM5001`.

---

## 3. Runtime Telemetry and Logs

Runtimes emit operations logs in clean JSON format directly over standard streams (`stdout` and `stderr`), ensuring seamless monitoring:

* **Minimal Footprint:** Telemetry is strictly opt-in, private, and local.
* **Unified Payload:** Log lines include stable identifiers to facilitate aggregation:
  ```json
  {"timestamp": "2026-05-17T21:46:12Z", "trace_id": "01af34de", "severity": "info", "message": "Fiber spawning completed."}
  ```
