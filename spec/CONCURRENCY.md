# OriginPM — Concurrency & Parallelism Specification

Version: 0.1.0  
Compliance: CorePM 0.1.0  
Stability: Specification-First  

---

> [!NOTE]
> OriginPM implements a lightweight, cooperative concurrency model utilizing native user-space fibers, async/await primitives, and compile-time race prevention to deliver scalable parallel execution.

---

## 1. Cooperative User-Space Fibers

Instead of relying on heavy Operating System threads, OriginPM concurrency is built upon lightweight **Fibers** (also known as tasks).

* **Microsecond Spawning:** Spawning a fiber takes nanoseconds and requires less than 4KB of stack space. Millions of fibers can run concurrently.
* **Work-Stealing Executor:** Under the hood, the OriginPM compiler runtime implements a high-performance, non-blocking work-stealing executor. It schedules fibers across a dynamic pool of physical OS threads matched to CPU cores.
* **Non-Blocking IO:** The standard library integrates directly with native system multiplexing (e.g. epoll, kqueue, IOCP) to pause and resume fibers automatically when performing network or disk IO, preserving CPU cycles.

---

## 2. Async/Await Ergonomics

OriginPM uses simple `async` and `await` keywords to declare and coordinate non-blocking execution paths:

### Async Functions
Functions carrying out deferred or IO-bound operations are designated with the `async` keyword and return an implicit `Future[T]` wrapper:

```python
async function fetch_payload(url: String) -> String:
    let response = await Network.Http.get(url)
    return response.body
```

### Spawning Fibers
Parallel, fire-and-forget execution is initiated using the explicit `spawn` keyword, which registers a fiber onto the work-stealing execution loop:

```python
# Spawns a parallel fiber. Execution continues immediately.
let fiberHandle = spawn process_background_calculations(data)
```

---

## 3. Channels (Message Passing)

To support **One Obvious Way** and eliminate complex, bug-prone manual lock management, OriginPM standardizes on message passing using lock-free **Channels** (`Channel[T]`):

```python
# Create a bounded channel with a capacity of 10 items
let channel = Channel[Int](capacity: 10)

# Spawn writer fiber
spawn async function():
    await channel.send(42)

# Read from channel in main fiber
let val = await channel.receive()
```

Channels block fibers cooperatively:
* Sending to a full channel yields execution of the writer fiber.
* Receiving from an empty channel yields execution of the reader fiber.

---

## 4. Compile-Time Parallel Safety

OriginPM prevents data races statically. When a resource is passed into a concurrent scope (via `spawn` or async bounds), the compiler validates that it conforms to one of these three safety axioms:

```mermaid
graph TD
    A[Data Shared Across Fibers] --> B(Axiom 1: Immutability)
    A --> C(Axiom 2: Ownership Move)
    A --> D(Axiom 3: Synchronized Wrapper)
    
    B --> B1["Data is read-only. Safe to share with multiple fibers."]
    C --> C1["Ownership is transferred. Sender fiber loses access."]
    D --> D1["Wrapped in Mutex[T] or Atomic[T] wrapper."]
```

### Axiom 1: Absolute Immutability
If a type does not contain mutable fields or references, it is marked as thread-safe (`Safe`). It can be referenced by multiple fibers concurrently.

### Axiom 2: Exclusive Ownership Move
When passing mutable structures to a spawned fiber, ownership is completely transferred (moved). The spawning scope loses all access to the resource.

### Axiom 3: Synchronized Thread Safety
If mutable shared access is strictly required, data must be wrapped in atomic containers (`Atomic[T]`) or mutual exclusion wrappers (`Mutex[T]`):

```python
let sharedCounter = Atomic[Int](0)
sharedCounter.increment()
```
