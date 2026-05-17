# Recursion Stack Safety & Depth Limits

This directory contains integration benchmarks verifying stack depth limits and recursive call traps within both the compiler backend and runtime VM.

## Verification Scopes

* **VM Recursion Traps:** Confirms that recursive calls breach the maximum frame depth limits (e.g. 500 frames in REPL) cleanly, throwing `OPM3004` rather than causing stack overflows.
* **LLVM Stack Alignments:** Verifies that deep native recursive calling conventions retain stable pointer alignments.
