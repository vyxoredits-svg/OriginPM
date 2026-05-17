# OriginPM — Target Layout & Portability Matrix

Version: 1.1.0  
Status: Gated Audits  

---

## 1. Cross-Platform Target Layouts

OriginPM compiles to standard target layouts configured dynamically at compile time:

```text
Platform ABI Portability Mapping:
+---------+--------------------------+-----------------------+------------------------+
| OS      | Calling Convention       | Target Triple         | Data Layout            |
+---------+--------------------------+-----------------------+------------------------+
| Windows | Windows x64 ABI          | x86_64-pc-windows-msvc| e-m:w-p270:32:32-i64:64|
| macOS   | System V AMD64 ABI       | x86_64-apple-darwin   | e-m:o-i64:64-i128:128  |
| Linux   | System V AMD64 ABI       | x86_64-unknown-linux  | e-m:e-p270:32:32-i64:64|
+---------+--------------------------+-----------------------+------------------------+
```

---

## 2. Dynamic Platform Alignment

* **Floating Point Alignment:** Floats map to 64-bit double precision registers (`double`), matching standard host processor requirements.
* **Vector Registers Alignment:** Structure and array memory allocations align cleanly to 64-bit boundaries (align 8), preventing platform alignment faults.
