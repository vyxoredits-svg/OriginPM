# Fuzz Testing & Token Stream Validation

This directory contains fuzzing pipelines designed to find edge-case crashes by generating and parsing random streams of characters and visual layout symbols.

## Verification Scopes

* **Parser Crash Prevention:** Feeds raw random streams directly to the Pratt precedence parser to verify it never panics.
* **Lexer Boundary Checks:** Feeds random binary buffers to the unicode visual blocks tokenizer to check memory safety limits.
