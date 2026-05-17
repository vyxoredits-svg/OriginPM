# OriginPM — Standard Library (Std) API Audit

Version: 0.1.0  
Status: Gated Audits  

---

> [!NOTE]
> This audit establishes naming conventions, streams design, and dynamic capabilities gates across all core Standard Library packages.

---

## 1. Unified Namespace Casing

Standard Library modules strictly inherit standard `Std` prefix mappings, using clean `PascalCase` module naming and `camelCase` method bindings:

```python
# Mapped Namespaces
import Std.Io
import Std.Net
import Std.Data
import Std.Diagnostics
import Std.Process
```

### Method Naming Standardizations
* All standard methods employ `camelCase` naming: `printLine`, `readLine`, `openReader`, `currentTimeSeconds`.
* Standard type qualifiers utilize `camelCase` properties: `exitCode`, `stdout`, `stderr`.

---

## 2. Capabilities Gate Checking Matrices

Standard library operations that interact with Host resources must define explicit capability bounds in imports:

```mermaid
graph TD
    UserCode["Developer Import Block"] -->|Requires| Caps["Declared Capability permissions"]
    Caps -->|Verified by| Compiler["OriginPM Compiler (manifest.yaml)"]
    Compiler -->|Loads| StdLib["Std Resource Bindings"]
```

### Core Security Capability Mappings

| Module Namespace | Operational Capability | System Access Permission |
| :--- | :--- | :--- |
| **`Std.Io`** | `file_read` | Allow read operations on local file paths. |
| **`Std.Io`** | `file_write` | Allow write/delete operations on local file paths. |
| **`Std.Net`** | `socket_listen` | Allow socket binding on incoming ports. |
| **`Std.Net`** | `socket_connect` | Allow outgoing network socket connections. |
| **`Std.Process`** | `process_exec` | Allow spawning system subprocesses. |
| **`Std.Process`** | `env_read` | Allow reading host environment variables. |

---

## 3. Explicit Streams & Yield Bounds

To achieve zero-overhead native execution, standard IO files and sockets implement non-blocking chunked buffering:
* File and socket streams read chunk arrays by reference: `await stream.read(buffer: ref buffer)`.
* Eliminates in-memory dynamic buffer resizing, preventing out-of-memory sandboxing traps.
