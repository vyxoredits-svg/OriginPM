# Contributing to OriginPM

Thank you for your interest in contributing to OriginPM! Please follow these guidelines to ensure a smooth contribution process.

---

## 1. Local Setup Instructions

1. Clone the repository and install the Rust toolchain:
   ```bash
   git clone https://github.com/origin-pm/originpm.git
   cd originpm
   ```
2. Build the project and run the integration tests:
   ```bash
   ./run.ps1
   ```
3. Run the repository integrity scan:
   ```bash
   ./validate.ps1
   ```

---

## 2. Coding Standards

* **Rust Code:** Format your Rust code using `cargo fmt` before submitting.
* **OriginPM Code:** Follow the standard naming conventions:
  * Modules: `PascalCase` (e.g. `Examples.Async.ChannelPool`).
  * Functions/Variables: `camelCase` (e.g. `printLine`, `processCount`).
  * Indentation: **4 spaces**. Tabs are strictly prohibited.
* **No Unnecessary Dependencies:** Keep the compiler codebase simple and clean. Avoid adding third-party libraries without maintainer approval.
