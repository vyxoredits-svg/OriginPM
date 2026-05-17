# OriginPM — Package Management & Build Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!IMPORTANT]
> OriginPM package management and compilation rules are entirely declarative. Imperative build scripts, customized build environments, and non-deterministic compile sequences are prohibited.

---

## 1. Declarative Project Manifest (`manifest.yaml`)

OriginPM leverages **`manifest.yaml`** in the project root as the single, authoritative metadata, build target, and dependency container.

```yaml
name: telemetry-daemon
version: 1.4.2
summary: High-performance systems telemetry gathering service.
corepm:
  version: 0.1.0
  reference: COREPM_REFERENCE
license: Apache-2.0
authors:
  - name: Core Dev Team <dev@plus.org>

dependencies:
  http-client: "^1.2.0"
  cbor-serializer: "^0.8.5"

targets:
  telemetry-cli:
    type: executable
    main: src/Main.opm
    optimization: release
    capabilities:
      - disk_read
      - socket_write

  telemetry-lib:
    type: library
    main: src/Lib.opm
```

---

## 2. Standard Build Profiles

To maintain simplicity, the compiler toolchain natively recognizes only two mutually exclusive build profiles. Ad-hoc compile flags that fragment compiler outputs are replaced by standard settings:

### The `debug` Profile
* **Purpose:** High developer velocity, real-time diagnostic reporting.
* **Characteristics:** Optimization level `O0` (none), full debugging symbols (`gdb/lldb` compatible), detailed runtime bounds-checking active, explicit stack-traces on panics.
* **Command:** `originpm build --profile=debug`

### The `release` Profile
* **Purpose:** Maximum hardware utilization, production-grade performance.
* **Characteristics:** Optimization level `O3`, dead-code elimination (tree-shaking), loop vectorization, compile-time static safety guarantees verified, debugging symbols omitted, minimum binary size footprint.
* **Command:** `originpm build --profile=release`

---

## 3. OPkg Dependency Resolution

Dependencies are managed by **`OPkg`**, the ± standard ecosystem package manager.

* **Semantic Strictness:** Standard semantic version ranges (`^`, `~`, `=`) are locked in a generated `manifest.lock` file upon resolution to prevent version drift.
* **Cryptographic Signatures:** Every downloaded dependency package must be cryptographically signed by its author. OPkg verifies the signature against a secure public key registry before extracting code to local workspaces.
* **Local-First Caching:** OPkg caches verified packages in the ecosystem's local directory (e.g. `C:\Users\<user>\.gemini\antigravity\packages` or similar platform-specific store) to ensure rapid, offline-capable builds.

---

## 4. Byte-for-Byte Reproducible Builds

OriginPM guarantees that compilation is entirely deterministic:
1. **Identical Checksums:** Given the exact same source code files, compiler version, and target profile, the generated binary output will yield identical cryptographic checksums (e.g. SHA-256), regardless of the compilation machine or path structures.
2. **Metadata Neutrality:** The compiler ignores system-specific compilation paths, compilation timestamps, and local environment variables when outputting compiled binary metadata, eliminating silent environmental contamination.
