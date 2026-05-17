# RC1 Stabilization Roadmap

This document outlines the stabilization phases planned for the OriginPM compiler prototype.

---

## 1. Stabilization Milestones

```mermaid
graph TD
    S1["Phase 1: Parser Spacing Hardening"] --> S2["Phase 2: Scoped Arena Memory"]
    S2 --> S3["Phase 3: LLVM IR Validation Loops"]
```

### Phase 1: Parser Spacing Hardening (Q2 2026)
* **Goal:** Improve parser resilience against trailing spacing variations and mixed indentation configurations.

### Phase 2: Scoped Arena Memory (Q3 2026)
* **Goal:** Replace deeply nested heap AST nodes with flat contiguously allocated memory arenas.

### Phase 3: LLVM IR Validation Loops (Q4 2026)
* **Goal:** Integrate automated LLVM IR correctness checks (e.g. static assembly validators) prior to native compilation.
