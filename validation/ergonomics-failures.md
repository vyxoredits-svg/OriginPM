# OriginPM — Ergonomic Frictions & Syntax Bottlenecks

Version: 1.0.0  
Status: Brutal Reality Audit  

---

## 1. Named Parameters Friction

* **Friction:** Enforcing named parameters at call sites (e.g. `fibonacci(n: 10)`) is highly readable, but can feel excessively verbose for simple mathematical utilities or casting helpers.
* **Impact:** Developer productivity can suffer when writing heavily nested mathematical expressions or data manipulations.
* **Verdict:** We must implement a standard shorthand notation or selectively exempt single-argument math functions from strict named parameter rules.

---

## 2. Option & Result Propagation Noise

* **Friction:** Recoverable failures must return a tagged union `Result[T, E]`.
* **Impact:** Without a standard monadic propagation operator (like Rust's `?` or Go's explicit `if err`), developers are forced to write deeply nested `match` statements to bubble up simple errors.
* **Verdict:** Introducing a standard error propagation operator (e.g. `try` keyword) is essential for keeping error-handling code clean and readable.
