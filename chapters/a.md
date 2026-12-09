# A · Software basics

## A.1 The bridge from proofs to programs

A concurrent algorithm assumes operations with particular atomicity, visibility, and progress properties. Translate each assumption to a language guarantee rather than to an API name. A test that passes on your laptop does not verify this mapping: the runtime and machine can permit other executions.

## A.2 Choosing Java concurrency primitives

Start with high-level task submission and standard concurrent collections when the pattern fits. Use raw threads or monitors when studying the protocol or when the application has specific ownership requirements. A custom primitive needs its own safety and progress arguments even if each of its components is standard.

### A.2.1 Starting and joining workers

Calling start schedules a new thread; calling its run method directly does not. Joining establishes that the worker has finished and gives the caller visibility of its preceding actions. Use this for a small fixed set of owned workers; choose managed executors when job lifetimes differ from thread lifetimes.

### A.2.2 Waiting with an object lock

A monitor gives mutual exclusion and a condition-waiting protocol. Use the same monitor for the guarded state and for testing the predicate; wait releases that monitor while blocking and reacquires it before returning. Test the predicate in a loop because notification does not reserve the resource.

### A.2.3 Pausing is not coordination

Yield may let other work run; sleep delays the current thread without giving up a monitor it owns. Neither establishes visibility of shared state. Use them as scheduling or delay tools, not as a substitute for an explicit join, guarded predicate, or other documented synchronization.

### A.2.4 Keep private state with its thread

Thread-local objects can remove contention for scratch buffers or per-thread counters. They belong to threads, not conceptual tasks. A pool may reuse the same worker across many tasks, so clear state whose lifetime should end at task completion rather than relying on the next task obtaining a fresh thread.

### A.2.5 Separate random streams

Independent per-thread random generators can avoid a contended global generator and provide a practical source of jitter. Use explicit seed management where reproducibility matters, and remember that identical seeds do not make thread schedules reproducible. Ordinary pseudorandom streams are for simulation or control policies, not secrets.

## A.3 Visibility under the Java rules

The memory model constrains which values reads may see. Establish a happens-before relationship between publication and use; physical elapsed time is not evidence of one. Prefer standard publication mechanisms over attempting to infer a guarantee from one compiler or processor's observed behavior.

### A.3.1 Pair entry and exit on the same lock

A monitor unlock synchronizes with a later lock of the same monitor. Use one identified lock for every access participating in a protected invariant. Two different locks may each be implemented correctly and still fail to protect the shared relationship between a queue and its length.

### A.3.2 A volatile field is not a transaction

A volatile write and subsequent volatile read of that field can carry publication ordering. Use a single flag for a suitable one-way state handoff. Do not replace locking with volatile for a compound update: a volatile increment still includes separate read, compute, and write operations.

### A.3.3 Constructor guarantees are narrow

Properly constructed objects receive special visibility guarantees for final fields. Avoid leaking the object reference before construction completes. A final reference prevents reassignment of that reference, not later mutations to the referenced object; those mutations require their own thread-safety strategy.

## A.4 C++ ownership and synchronization

In C++, a conflicting unsynchronized non-atomic access can make a program's behavior undefined. Establish ownership or ordering explicitly. Use resource-management wrappers as building blocks for a design that handles thread lifetimes, associated object lifetimes, and synchronization without relying on comments alone.

### A.4.1 Manage the lifetime of a worker

A thread that captures an object must not use it after destruction. Join workers as part of a clear ownership policy or choose a scope-bound thread abstraction where available. Detaching a worker transfers responsibility for lifetime and shutdown elsewhere; it does not make those concerns disappear.

### A.4.2 Scope-bound mutex ownership

Use a scoped guard to release a mutex reliably on normal and exceptional exits. If operations need multiple locks, use a consistent lock policy or an appropriate facility that acquires them without ordinary ordering deadlocks. Keep the operation that preserves the whole invariant within the protected scope.

### A.4.3 Wait for a predicate, not a notification

Associate a condition variable with protected state and check that state after reacquisition. The condition variable is not an event ledger: a signal can occur before the worker waits, or the worker can wake without work available. The predicate is what determines whether continuing is correct.

### A.4.4 Match atomics to the relationship

A relaxed atomic can count events when it need not order other accesses. An acquire load that reads the value of a release store can observe preceding writes from the publishing thread. Select ordering from the desired cross-thread relationship rather than from benchmark results alone.

### A.4.5 Thread-local lifetime in C++

A thread-local object gives each thread distinct storage, with lifetime tied to the thread. This works well for reusable scratch state. It is less suitable for per-request ownership in a worker pool, and handing out references to thread-local objects can reintroduce sharing and lifetime concerns.

## A.5 Concurrency facilities in C#

Distinguish dedicated threads, tasks that represent work, monitors that protect shared invariants, and thread-local storage. Use the facility whose lifetime matches the abstraction. Asynchronous work may resume elsewhere, so a state value tied to a worker thread is not necessarily tied to that work.

### A.5.1 Separate work scheduling from thread ownership

Dedicated threads offer explicit lifetime control; tasks allow the runtime to schedule work and communicate results through an abstraction. Use a dedicated thread for a reason such as ownership of a specific loop, rather than creating one per small work item and paying avoidable scheduling overhead.

### A.5.2 Guard state with a C# monitor

Use an ordinary lock object consistently for a monitor-protected invariant. Waiting releases that monitor while the caller blocks; after notification it must reacquire and recheck the predicate. Keep the lock private so unrelated callers cannot unexpectedly extend the critical section or change its ordering.

### A.5.3 Separate scratch objects by worker

Thread-local storage can give workers independent temporary state and reduce synchronization. Use it for resources bound to the executing thread rather than for logical request identity. Account for retention when pool workers remain alive longer than the workload whose data was first stored there.

## A.6 Where to check the guarantees

Consult each language's memory and concurrency specifications for guarantees and its runtime documentation for lifecycle details. Compare access, notification, and object lifetime separately when translating examples. Similar method names across Java, C++, and C# do not establish the same complete contract.

**Q: A Java producer assigns an ordinary payload, then writes true to a volatile flag. A consumer reads true and then reads the payload. Is it published?** Yes for that single handoff: the flag access orders the earlier payload write before its later read. This does not make subsequent unsynchronized mutations safe.
