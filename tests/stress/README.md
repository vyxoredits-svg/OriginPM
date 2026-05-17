# Visual Indentation Storm stress Benchmarks

This test suite evaluates visual block parser performance and error recovery when processing source code with malformed or highly complex visual indentation layouts.

## Verification Scopes

* **Extreme Nesting Limits:** Parses nested blocks up to 50 levels deep to test indentation stack limits.
* **Malformed Spacing Recovery:** Stress-tests the lexer using mixed tab-and-space layouts, verifying that it recovers gracefully using standard alignment policies.
