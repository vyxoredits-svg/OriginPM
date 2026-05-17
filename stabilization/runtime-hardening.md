# OriginPM — Runtime Sandbox & Stack Hardening

Version: 1.1.0  
Status: Gated Audits  

---

> [!WARNING]
> This review evaluates runtime sandbox stack limitations, recursion depth tracking, and capabilities isolation strategies.

---

## 1. Explicit Recursion Depth Traps

To prevent recursive functions (like Fibonacci calculation) from exhausting the host OS thread stack, the runtime environment implements strict depth checks:

```text
Host Call Stack Safety Boundaries:
+----------------------+-----------------------------+------------------------------------+
| Target Platform      | Max Stack Frame Depth       | Breach Exception Action            |
+----------------------+-----------------------------+------------------------------------+
| Native Windows Exec  | 2000 Frames                 | Exit code 139 (Stack Overflow)    |
| WebAssembly Sandbox  | 1000 Frames                 | WASM trap exception boundary       |
| Interpreter REPL     | 500 Frames                  | REPL error OPM3004 stack overflow  |
+----------------------+-----------------------------+------------------------------------+
```

### Depth Checking Algorithm
```rust
fn enter_frame(&mut self) -> Result<(), RuntimeError> {
    self.current_depth += 1;
    if self.current_depth > MAX_RECURSION_DEPTH {
        return Err(RuntimeError::StackOverflow(OPM3004));
    }
    Ok(())
}
```

---

## 2. Capabilities Sandbox Isolation

Host OS resource imports must declare permissions in `manifest.yaml` (e.g. `file_read`, `socket_connect`). Any system call made without these permissions throws a capability violation error.
