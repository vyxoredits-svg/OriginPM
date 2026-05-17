# Syntax Synchronization & Error Recovery Tests

This directory evaluates the compiler's parser error synchronization, ensuring it can gracefully skip malformed expressions and continue parsing subsequent statements.

## Verification Scopes

* **Expression Skip Boundaries:** Confirms that errors within sub-expressions are isolated, allowing subsequent let-bindings to parse successfully.
* **Diagnostics Completeness:** Verifies that multiple compilation errors are reported in a single pass, rather than exiting on the first error.
