# Multi-Platform layout & ABI Alignment Validations

This directory contains layout validations designed to verify that dynamic target layouts compile cleanly on Windows, macOS, and Linux systems.

## Verification Scopes

* **Data Layout Signatures:** Confirms target layout alignments (e.g. `e-m:w-p270:32:32-i64:64`) match the current host platform.
* **FFI Structure Alignment:** Confirms double-precision float registers align cleanly, preventing runtime faults on host operating systems.
