# OriginPM — Long Term Maintenance & Upgrades

Version: 1.1.0  
Status: Gated Audits  

---

## 1. Upgrades Path

To prevent architectural drift and maintain compatibility as dependencies evolve, the project defines clear upgrade paths:

* **LLVM Compatibility:** The textual IR generator is designed to be compatible with multiple LLVM versions (`LLVM 14` through `LLVM 18`). Function declarations and data layout configurations adhere strictly to LLVM's stable assembly specifications.
* **Rust Dependency Upgrades:** Dependencies are audited and updated quarterly using cargo-update tools, ensuring the project remains secure and stable.

---

## 2. Contributor Maintenance Guidelines

* **Code Simplicity:** New contributions must adhere to CorePM's "simplicity-first" engineering philosophy. Opaque macros or complex abstractions should be avoided.
* **Testing Requirements:** All pull requests that add language features or modify parsing rules must include accompanying technical specifications and regression test suites.
