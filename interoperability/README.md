# OriginPM Interoperability Specifications

This directory contains the C-ABI linkage specifications, LLVM Intermediate Representation alignments, and WebAssembly boundary descriptors.

## Focus Areas

* **C-ABI Bindings:** Safe linkage interfaces, parameter mapping rules (e.g. passing `String` descriptors to C buffers), and stack alignments.
* **LLVM Code Generation Compatibility:** Standard structure layout mapping, calling conventions (`ccall`), and binary target profiles.
* **WASM boundary FFI:** Data serialization boundaries, capability bindings, and guest-host memory copying routines.
