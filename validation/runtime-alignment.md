# OriginPM — Runtime Alignment & Security Mandates

Version: 0.1.0  
Status: Gated Audits  

---

> [!IMPORTANT]
> This review confirms absolute alignment with secure runtime boundaries, sandboxed OS call protections, and native calling conversions.

---

## 1. Sandboxed OS Calls Protection

OriginPM enforces security boundaries when compiled to native executables or WebAssembly targets:
* **Capabilities Isolation:** Subsystems (like network connections or file access) must declare matching capabilities inside `manifest.yaml`. 
* **OS Call Trapping:** The runtime blocks system calls that lack declared capabilities.

---

## 2. ABI Safety Guarantees

Native targets employ runtime stack boundary checks:
* Stack sizes are allocated deterministically to prevent stack overflow exploits.
* Functions parameters are bound strictly to caller scopes, preventing memory leaks and buffer manipulation.
* String constants use pointer buffers with length boundaries, matching standard security practices.
