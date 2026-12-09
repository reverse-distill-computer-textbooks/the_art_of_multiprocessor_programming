# B · Hardware basics

## B.1 The cost of sharing without logical conflict

Two workers can update different variables and yet run slowly if those variables occupy the same cache line. Correctness and physical contention are distinct. Compare data placement as well as the algorithm when adding threads makes a computation with apparently independent work slower.

## B.2 Map software threads to real execution resources

The operating system schedules software threads onto hardware execution contexts. Multiple contexts on one core can share execution units or caches; they are not necessarily equivalent to independent cores. Record placement and workload before interpreting throughput, especially when the program switches from one worker to two.

## B.3 Data moves across a finite fabric

Cores, caches, and memory controllers communicate across interconnects that have latency and finite bandwidth. A centralized counter can cause frequent transfers even if its arithmetic is trivial. Consider per-worker accumulation when the application needs only a periodically aggregated count rather than a globally current one.

## B.4 Placement and bandwidth matter

Shared memory addresses appear uniform to a program, but access cost can depend on location and traffic. A NUMA system may reach other sockets' memory over a slower shared path. Match worker and data placement where its governing policy allows, and measure rather than assuming a placement rule is universal.

## B.5 Cache lines are the transfer unit

Caches exploit spatial and temporal locality by moving blocks of nearby bytes. Contiguous read-mostly data often benefits, yet independent hot writes packed into one line can hurt. Use layout measurements and the actual access pattern to decide when to keep related fields together or to separate them.

### B.5.1 Coherence is about a location

Coherence constrains the visibility and ordering of writes to a location; typical systems coordinate writes using cache-line ownership or related mechanisms. It does not by itself impose one global order for distinct addresses. Use the language and architecture consistency rules for message publication and other multi-location protocols.

### B.5.2 Polling costs depend on what is polled

Spinning can avoid context-switch costs when waiting is short and the owner can run. Sustained contention consumes execution resources and can generate coherence traffic. Use blocking or adaptive waiting when the duration is unknown or CPU time is scarce, and keep the wait condition atomic or appropriately synchronized.

## B.6 Layout experiments for false sharing

If independent counters share a line, repeatedly changing owners can slow both workers. Separate the writable storage into different lines or aggregate less often if measurements implicate the layout. Padding costs memory, so compare it with batching or private accumulation rather than routinely padding every field.

## B.7 Cores and contexts offer different scaling

Multicore adds execution resources; hardware multithreading provides multiple contexts that may use those resources more fully. Both can help, but compute-heavy or bandwidth-bound workers may compete for something already saturated. Benchmark different placements and use mixed workloads if they reflect how the program actually runs.

### B.7.1 Ordering weaker than interleaving

Relaxed consistency can allow observations inconsistent with a simple interleaving of source-level loads and stores. Use atomics and documented ordering when correctness depends on the order of communication. A strong result observed on one target is not a portable proof, and per-location coherence does not fill that gap.

## B.8 Atomic instructions as building blocks

Compare-and-swap and fetch-and-add perform read-modify-write operations as indivisible updates; some architectures construct conditional updates with load-reserved and store-conditional. Use an operation that matches the intended state transition. Atomicity alone does not specify the ordering of other accesses or guarantee a bounded retry count for an algorithm.

## B.9 Tie performance claims to the machine

Read the architecture manual for ordering, the operating-system documentation for placement, and measurements for actual costs. Separate guarantees from tendencies such as cache-hit latency. Revisit assumptions when changing machines or compilers because implementation details can change without violating a programming contract.

## B.10 Predict a layout change before measuring

On a hypothetical 64-byte-line machine, two 8-byte counters at offsets 0 and 8 from a line-aligned base share a line. Moving the second to offset 64 puts them on separate lines. The change targets false sharing and does not prevent real contention on any logically shared counter.

**Q: Does padding make a shared increment thread safe?** No. Padding can change which lines are shared, but synchronizing a shared increment still requires an appropriate atomic operation or lock. **Q: Why measure again after padding?** Extra footprint and cache pressure can offset any savings.
