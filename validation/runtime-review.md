# OriginPM — Runtime Sandbox Execution Audit

Version: 0.1.0  
Status: Gated Audits  

---

> [!NOTE]
> This review evaluates sandboxing boundaries, WASM targets, stack-frame performance optimizations, and capabilities verification during execution.

---

## 1. WebAssembly (WASM) Target Sandboxing

OriginPM compiles to clean WASM and native LLVM targets. In WebAssembly execution mode, the runtime sandboxes raw memory bounds:

```text
+---------------------------------------------------------+
|                  WASM Runtime Sandbox                   |
|                                                         |
|  +---------------------+        +--------------------+  |
|  |     OriginPM VM     |        |   Linear Memory    |  |
|  |   Execution Stack   | <----> |  (Secure Bound)    |  |
|  +---------------------+        +--------------------+  |
|             |                             |             |
|             v                             v             |
|  +---------------------------------------------------+  |
|  |               Capabilities Monitor                |  |
|  +---------------------------------------------------+  |
+---------------------------|-----------------------------+
                            | (System Calls Blocked)
                            v
                    [ Host OS Kernel ]
```

### Sandbox Security Assertions
* **Linear Memory Bounds:** OriginPM execution blocks cannot read or write memory locations outside the linear WASM page heap allocation, preventing buffer overflow exploits.
* **FFI Call Control:** External C-libraries imports require explicit token permissions checks, blocking unauthorized system access.

---

## 2. Stack-First Optimizations

To avoid expensive runtime heap collections (like Garbage Collection), OriginPM uses stack-first allocation strategies:
* Large values are bound locally to the execution frame stack.
* Memory allocations are tracked using lexical ownership boundaries and compiled away during LLVM generation.

---

## 3. Explicit Sandbox System Traps

Any instruction block that attempts to perform unsanctioned OS actions (like opening a raw network socket without declaring the `socket_connect` capability) triggers an instant runtime capability trap:

```text
[Runtime Trap] OPM4001 Security Exception: Missing capability 'socket_connect'.
  Host system call blocked.
```
* Capability traps terminate the process cleanly, protecting parent system instances.
* Completely aligns with secure, multi-tenant cloud edge compute runtimes.
