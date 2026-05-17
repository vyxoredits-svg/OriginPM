# OriginPM Standard Library Architecture

This directory outlines the declarative source targets, C-FFI linkages, and performance benchmarks of the batteries-included `Std` namespace.

## Standard Library Structure

* **`Std.Io`** — Streams-based file system access and fast console streams.
* **`Std.Net`** — Asynchronous TCP, UDP, DNS, and HTTP client/server frameworks.
* **`Std.Data`** — Generic lists, maps, sets, and lightning-fast JSON/CBOR serializers.
* **`Std.Diagnostics`** — Stack backtraces, profiling timers, and loggers.
* **`Std.Process`** — Subprocess execution handlers and signal handlers.

## Rules

* Standard Library operations modifying host states must declare explicit capabilities.
* All library interfaces must return a `Result[T, E]` union rather than panic or exit silently.
