# OriginPM — Memory Safety & Allocation Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!IMPORTANT]
> OriginPM operates with zero runtime garbage collection. It relies on a predictable, stack-first, scope-based ownership model to achieve safe, native systems performance.

---

## 1. The Stack-First Philosophy

In OriginPM, memory is allocated on the CPU stack by default to achieve microsecond-level performance and prevent memory fragmentation.

* **Stack-Allocated Structures:** All primitives, user-defined nominal structures (`type`), fixed-size arrays, and tagged union states are allocated directly on the thread stack.
* **Heap-Allocated Containers:** Only dynamically sized collections (e.g. `List[T]`, `Map[K, V]`, `String`) and objects explicitly transferred to the heap are allocated on the system heap.
* **Deterministic Execution:** Because stack layout is determined entirely at compile time, memory access maps directly to standard CPU pointer offsets, achieving maximum execution velocity.

---

## 2. Scope-Bound Ownership (RAII)

Heap-allocated resources are governed by a strict, compiler-enforced single-owner model:

1. **Resource Initialization:** When a heap resource is initialized (e.g. via `create_list()`), the returned variable becomes the unique owner.
2. **Deterministic Cleanup:** When the owner variable falls out of scope (e.g. at a function return or loop boundary), the compiler automatically injects a deallocation instruction. No garbage collection tracing or manual `free()` operations are ever required.
3. **Ownership Transfer (Move Semantics):** Passing an owning variable as an argument to another function or assigning it to another variable transfers ownership. The original variable becomes invalid at compile time:

```python
let listA = [1, 2, 3]
let listB = listA           # Ownership moves to listB
# listA is now invalid. Accessing it triggers a compiler error OPM201.
```

---

## 3. Reference Ergonomics (Simpler Borrowing)

To eliminate Rust-level borrow checker annotations (lifetimes like `'a`) while guaranteeing absolute safety, OriginPM implements a streamlined reference model:

### Read-Only References
Multiple read-only references can be created inside a scope using the explicit `ref` keyword or passing parameters by reference. The compiler guarantees that no reference outlives the owner:

```python
function process_packet(packet: ref NetworkPacket):
    log_id(packet.id)
    # packet is read-only. Mutating it triggers OPM204.
```

### Single Mutable Reference
To prevent data races and memory corruption (iterator invalidation), only **one** mutable reference to a resource can exist in a given scope. If a mutable reference is active, no read-only references are allowed:

```python
let mut config = DatabaseConfig(port: 5432)
let mutConfig = ref mut config      # OK: single mutable reference
# let readConfig = ref config        # Compile Error OPM207: active mutable borrow
```

### Reference Lifetime Tracking
The compiler tracks reference scopes lexically. A reference is structurally bound to the block in which it was created. It cannot be returned from a function or stored in a parent structure unless the parent share-safely owns the resource.

---

## 4. Explicit Memory Operations

OriginPM rejects hidden performance penalties. Copying large data structures must be explicit.

* **Explicit Cloning:** Heap-allocated objects are never silently copied on assignment. Assignment is always a move unless `.clone()` is explicitly invoked.
* **No Raw Pointers by Default:** Unsafe, raw memory operations are restricted to special `unsafe` blocks and are only permitted in libraries declaring direct capability permissions in their package manifests.

```python
# Copying is explicit, making the cost transparent
let dataBackup = payload.clone()
```
