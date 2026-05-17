# OriginPM — Application Binary Interface (ABI) Stability

Version: 0.1.0  
Status: Gated Audits  

---

## 1. x86_64 Calling Conventions Parameters

OriginPM native targets adhere strictly to host platform system ABI requirements:
* **Windows x64 Calling Convention:** First four integer arguments are passed in registers: `RCX`, `RDX`, `R8`, `R9`. Shadow store (32 bytes) is allocated on the stack.
* **System V AMD64 ABI (macOS / Linux):** First six integer arguments are passed in registers: `RDI`, `RSI`, `RDX`, `RCX`, `R8`, `R9`.

```text
Host System Call Register Mapping:
+---------+--------------------------+---------------------------------+
| System  | Float Registers          | Integer Registers               |
+---------+--------------------------+---------------------------------+
| Windows | XMM0, XMM1, XMM2, XMM3   | RCX, RDX, R8, R9                |
| Sys V   | XMM0 through XMM7        | RDI, RSI, RDX, RCX, R8, R9      |
+---------+--------------------------+---------------------------------+
```

---

## 2. C-FFI External Linkage

OriginPM binds to C libraries seamlessly:
* Function declarations use `declare` headers.
* Types map directly: `Int` to C's `int64_t`, `Float` to C's `double`, `String` to C's `char*` (pointer).
* The Clang linker verifies FFI symbol alignments against C system dynamic libraries automatically.
