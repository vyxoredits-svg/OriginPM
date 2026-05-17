# CorePM Ecosystem Design

OriginPM is the flagship systems language of the ± ecosystem, built in strict compliance with CorePM standards.

---

## 1. CorePM Design Laws

### Law 1: Simplicity
Systems programming languages must prioritize readability. OriginPM removes standard visual noise:
* No semicolons.
* No curly braces.
* No parentheses around conditionals.

### Law 2: Capabilities Security
OriginPM isolates access to host OS resources:
* Resource imports must declare matching capability permissions (e.g. `file_read`, `socket_connect`).
* Unauthorized OS interactions trigger immediate compilation errors or runtime traps.

---

## 2. Sandboxing Rules

Programs compiled with OriginPM compile to clean WebAssembly linear memory heaps or native binary executables.
* Emits zero unsafe pointers by default.
* Out-of-bounds memory accesses are trapped at the hardware layer, ensuring robust execution safety.
