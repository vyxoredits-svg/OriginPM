# OriginPM Type System Layout Specification

This directory holds the static byte alignments, layout alignments, nominal struct mappings, and monomorphization rules of the OriginPM type engine.

## Focus Areas

* **Primitive Core Mapping:** Binary alignment specs for `Int` (8 bytes), `Float` (8 bytes), `Bool` (1 byte), `Char` (4 bytes), and stack-based descriptors.
* **Struct Packing Rules:** Static field packing, data field alignment parameters, and zero-cost composition designs (no virtual tables or object headers).
* **Generics Monomorphization:** Compiler code expansion schemas for generic types (`Option[T]`, `Result[T, E]`), translating generic declarations into high-performance, strongly bound native type signatures.
