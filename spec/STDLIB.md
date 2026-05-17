# OriginPM — Standard Library (StdLib) Architecture Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM implements a "batteries-included" standard library standard (`Std`). All standard namespaces prioritize predictable systems APIs, clean performance, and unified error handling.

---

## 1. Standard Library Design Principles

To ensure consistency and scalability across the ± ecosystem, the Standard Library aligns with the following principles:

* **No Side-Effects by Default:** Operations that interact with the host system (disk, network, processes) are isolated. They are only callable in modules that explicitly import their respective namespaces with verified system-level capabilities.
* **Unified Ergonomics:** Naming conventions leverage camelCase functions (e.g. `readAllBytes()`, `writeString()`) and PascalCase types (e.g. `FileStream`, `SocketAddress`).
* **Explicit Failure Representation:** Every Standard Library function that can fail returns a `Result[T, E]` union type. Silent failures, unchecked return statuses, and panic-heavy APIs are banned.

---

## 2. Core Namespace Architecture

The standard library is grouped under the master **`Std`** root namespace:

```mermaid
graph TD
    Std[Std Root Namespace] --> Io[Std.Io]
    Std --> Net[Std.Net]
    Std --> Data[Std.Data]
    Std --> Diagnostics[Std.Diagnostics]
    Std --> Process[Std.Process]
    
    Io --> Io1["File System & Console Stream Operations"]
    Net --> Net1["Socket Connections, Http & Dns Control"]
    Data --> Data1["Lists, Maps, JSON & CBOR Serializers"]
    Diagnostics --> Diag1["Trace Logs, Timers & Panic Handling"]
    Process --> Proc1["Process Spawning, Envs & Signals"]
```

### `Std.Io` (System Input/Output)
* **Goal:** High-performance, streams-based disk and console access.
* **Core APIs:** `Console` (structured output writing), `File` (static helpers), `FileStream` (buffered, non-blocking, asynchronous read/write streams).
* **Sample API signature:**
  ```python
  pub function readFile(path: String) -> Result[String, IoError]
  ```

### `Std.Net` (Networking Engine)
* **Goal:** High-performance async networking for servers, web clients, and distributed APIs.
* **Core APIs:** `TcpStream`, `TcpListener`, `UdpSocket`, `Dns`, `Http.Client`, `Http.Server`.
* **Sample API signature:**
  ```python
  pub async function TcpListener.bind(address: String, port: Int) -> Result[TcpListener, NetError]
  ```

### `Std.Data` (Data Collections & Serialization)
* **Goal:** Standard memory containers and ultra-fast, zero-overhead encoding.
* **Core APIs:** `List[T]`, `Map[K, V]`, `Set[T]`, `Json` (native parser/encoder), `Cbor` (fast binary serialization standard).
* **Sample API signature:**
  ```python
  pub function Json.parse[T](payload: String) -> Result[T, ParseError]
  ```

### `Std.Diagnostics` (Runtime Instrumentation)
* **Goal:** Zero-overhead profiling, tracing, and educational auditing.
* **Core APIs:** `Log` (structured logging), `Timer` (high-resolution microsecond duration counters), `Backtrace` (exact stack trace capture tools).

### `Std.Process` (Operating System Boundaries)
* **Goal:** Coordination with host environment, signals, and CLI orchestration.
* **Core APIs:** `Env` (retrieve/modify system environment parameters), `Subprocess` (spawn system executables), `Signal` (trap OS-level termination traps).

---

## 3. Capability-Gated Security Matrix

All standard operations interacting with the OS require explicit sandbox permissions declared in the importing module. The following matrix binds Std namespaces to system capabilities:

| Namespace | Required Capability | Operational Purpose |
| :--- | :--- | :--- |
| **`Std.Io.File`** | `disk_read` | Reading files from target workspace directory. |
| **`Std.Io.File`** | `disk_write` | Modifying, writing, or deleting files. |
| **`Std.Net.TcpListener`** | `socket_listen` | Binding socket ports to accept incoming network connections. |
| **`Std.Net.TcpStream`** | `socket_connect` | Spawning socket connections to remote IP addresses. |
| **`Std.Process`** | `process_spawn` | Spawning and executing child processes on the host. |
