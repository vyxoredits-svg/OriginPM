# Compiler Panic Recovery & Crash Telemetry

This directory contains validation tests designed to verify that the compiler driver recovers gracefully from unexpected parser or backend codegen panics.

## Verification Scopes

* **Panic Catching Boundaries:** Confirms that compiler driver failures return a structured `OPM5004` diagnostic instead of an unrecoverable crash.
* **Structured NDJSON Reports:** Verifies that error telemetry exports precise source spans and recommended remediation steps.
