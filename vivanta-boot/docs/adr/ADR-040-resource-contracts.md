# ADR-040: Resource contracts and critical-set reservation

> **Navigation:** Active proposal · **Lifecycle:** Proposed — a design direction; no ledger, reservation or enforcement exists in the tree · [ADR index](README.md)

## Status
Proposed

## Date
2026-12-01

## Context

### The scheduler orders threads; it does not allocate resources

Five priority classes (`kernel/src/scheduler/thread.rs:8`) and a strict-class scan (`runqueue.rs:79`) decide who runs next. The timer is 100 Hz (`arch-aarch64/src/timer.rs:8`), and every tick re-enters the scheduling path (`scheduler/mod.rs:484`). `Thread` carries state, priority, context and stack — no consumption, no budget (`thread.rs:27`). The effective quantum is a fixed 10 ms inside a class, and a CPU-bound `High` thread keeps `Normal` and `Low` from running at all.

`Task` is declared "the unit of resource ownership" (`task.rs:31`), but `owned_objects` is always empty (`task.rs:43`) and `MemoryCapability::check` always returns true (`memory/capability.rs:76`). Ownership is a declared model, not an enforced one.

Stage 0 is still open: the scheduler resume race, the COW refcount defect and the incomplete teardown (`STATUS.md`). Accounting built before those close measures a moving target. This ADR records a direction and a staged plan; it does not start implementation.

### Priority is not a guarantee

A priority orders ready threads. It does not reserve capacity, bound waiting on a lock, prevent priority inversion, or keep the critical path out of synchronous reclaim and blocking I/O queues. Two familiar failures make the distinction concrete:

* A CPU-saturating background job leaves the shell and the task manager competing at the same weight; with many runnable threads, latency grows until the interface appears frozen. The missing mechanism is a reserved share for the critical set and a ceiling on the background job — not a higher priority for the shell.
* Under memory pressure, a desktop stalls in compression, swap and page-fault handling on the critical path. A per-process cap does not remove that stall; asynchronous reclaim, a defined kill order and a reserve do.

The requirement is **bounded latency under saturation**, not a better ordering. That is a reservation problem, and reservations need accounting, admission and enforcement.

### What the product direction requires

The long-term direction is a portable system: source-built and target-adapted in the Gentoo sense, with an architecture-independent user environment, a docked desktop mode on mobile hardware (DeX-like), and a modular, hot-pluggable device topology (Ara-like). Project Ara is a design reference, not an available platform. The first product is the teXet TB-176FL reader (one Cortex-A8, 190 MiB of usable RAM); an 8-core heterogeneous phone with 12 GiB is a later device class, not a supported platform.

Each part of that direction changes the resource model:

| Direction | Requirement |
|---|---|
| Source-built, target-adapted | build jobs are capped background contracts; the interactive path keeps its reserve |
| Docked desktop mode | role transitions (foreground, docked, background); compositor and input are critical; background domains freeze |
| Modular, hot-pluggable topology | capacity comes from the hardware graph (RFC-014); contracts are renegotiated when a module appears or disappears |
| Reader baseline (1 core, 190 MiB) | memory is the scarce resource; no vCPU fiction |
| Phone class (8 cores, 1+3+4, 12 GiB) | heterogeneous capacity domains; energy and thermal envelopes are part of the contract |

This ADR exists so the single-core, single-role assumptions of the first device do not become an ABI.

### What the tree already contains

The memory model separates a static descriptor from dynamic state (`memory/resource.rs`, `policy.rs`). The archived research track explored capability-oriented node descriptors and two-level heterogeneous scheduling (`docs/archive/research-track/ADR-033-node-resource-model.md`, `ADR-036-heterogeneous-scheduler.md`; frozen, cluster-level). The "static descriptor + dynamic state" split is reusable; the cluster scheduler is not.

### Prior art

* **seL4 MCS** — scheduling contexts with budgets: a guaranteed share is a first-class object, not a priority.
* **QNX** — priority inheritance across message passing; needed as soon as IPC exists.
* **ARINC-653** — time partitioning: fixed slots and hard isolation; an optional class, not the general model.
* **KeyKOS/EROS** — persistent object store and checkpoint/restart; the ancestor of "virtual processes as snapshots".
* **IBM i** — single-level store and hardware-independent objects; commercial proof that an environment can survive hardware replacement.
* **Fuchsia/Zircon** — component capability routing, job policies, fair and deadline scheduling.
* **Genode** — capability-based resource trading between components.
* **Linux cgroups v2 + PSI + EEVDF, Android cpusets/uclamp/LMKD** — floor and ceiling, pressure metrics, and the practical containment model on a phone.
* **Windows EcoQoS/job objects, macOS QoS/jetsam** — the failure cases that motivate this decision.

## Decision

**Resources are governed by explicit contracts attached to a resource domain, and guarantees are reservations with ceilings; a priority remains a scheduling hint, never a promise.**

A *domain* is a task, or a group of tasks that share a contract: a reader and its indexer are one domain; a build job is another. The first implementation may use a single task as a domain; grouping is a policy construct, not a new kernel object yet. The contract is the unit of policy and the unit of accounting.

### Contract shape

| Field | Meaning | First enforcement point |
|---|---|---|
| `cpu_floor` | guaranteed share of a capacity class | scheduler admission |
| `cpu_ceiling` | maximum share | scheduler admission |
| `mem_reserve` | pages protected from other domains | allocator / reclaim |
| `mem_cap` | maximum owned pages | allocator |
| `io_class` | latency or throughput class | I/O submission |
| `energy_class` | power/thermal envelope (battery devices) | platform policy |
| `placement` | capacity domain / core class | scheduler placement |

The fields are mechanism; the numbers are policy. A contract has an owner, a lifetime and a teardown; dropping the domain releases its budgets.

### Enforcement points

1. **Admission.** The scheduler refuses to run a domain above its ceiling and keeps the critical set's reserve out of the general pool.
2. **Allocation.** Every owned page is charged to a domain; `mem_cap` fails explicitly, and `mem_reserve` is not available to other domains.
3. **Submission.** I/O requests carry a class; a bulk stream cannot occupy the queue needed by an interactive or display path.
4. **Pressure.** Per-domain CPU wait, memory pressure and I/O wait are observable; a supervisor can throttle, freeze or kill in a defined order.

### Mechanism and policy

The kernel owns the ledger, the enforcement points, the pressure metrics and the reservation mechanism. Policy — which role a domain has, what its numbers are, when it transitions — belongs to a resource manager outside the kernel. This follows the repository principle "Mechanism Before Policy" (`docs/architecture/master-roadmap.md`) and the runtime-ownership boundary of ADR-020. Until a service/IPC channel exists, a minimal in-kernel policy table is permitted, but it must be replaceable and must not become the ABI.

### Invariants

1. **Priority ≠ reservation.** A priority may order work; only a contract can guarantee it.
2. **No global stall on the critical path.** Reclaim, OOM handling and blocking I/O are bounded or run off the critical path.
3. **Every budget has an owner, a lifetime and a teardown.**
4. **Failure is explicit and observable** — deny, throttle, freeze or kill, in a defined order; no silent overcommit.
5. **Capacity, not core count.** The ABI exposes capacity and placement, not "N identical cores"; a heterogeneous domain carries its core class.
6. **Energy is a resource on battery devices.** Containment includes frequency and thermal policy, not only CPU share.
7. **The critical set is reserved.** Input, compositor, watchdog and kernel workers cannot be starved by background contracts.
8. **Freeze before snapshot.** Freezing a domain (stop scheduling, keep its address space) is the first "virtual process" mechanism; checkpointing is a separate decision.
9. **Device deadlines are not process priorities.** An E Ink waveform or an audio buffer has a device-level deadline class; a process contract cannot substitute for it.

### Staging and gates

| Phase | Deliverable | Gate |
|---|---|---|
| 0 | Ledger and pressure metrics | per-domain CPU totals match wall clock and are monotonic; a domain's memory charge matches its owned pages |
| 1 | Memory reserve, cap, reclaim order, OOM policy | a cap is never exceeded; a reserve survives pressure; background is reclaimed first; no critical-path stall above a measured bound |
| 2 | CPU floor/ceiling and the critical set | two CPU-bound domains with weights 1:3 get 25/75 ±5%; a floor is not starved; input/compositor latency stays bounded under a saturated background |
| 3 | I/O latency classes | a bulk writer cannot starve an interactive reader beyond a bound |
| 4 | Capacity domains (the "virtual cores" direction) | a domain cannot run outside its placement class |
| 5 | Freeze | a frozen domain consumes no CPU and thaws without state loss |

The ledger phase is blocked by the roadmap's Stage 0 correctness work in `STATUS.md`. Each gate must assert, not print PASS (`STATUS.md`, "Gate honesty").

## Consequences

**Positive.** Predictable behaviour under saturation; one model for the reader, docked mode and modular hardware; a foundation for later virtual cores without an ABI lie; the ledger is also the evidence for future optimisation.

**Negative.** Accounting and enforcement touch every allocation and scheduling path; memory attribution cannot be honest before COW and teardown are fixed; the policy channel outside the kernel does not exist yet; the 100 Hz tick and a Cortex-A8 make per-tick accounting non-free; the design can over-engineer a reader that only needs page turns.

**Risks.** The ledger may be built before the correctness blockers and then need rework; "critical set" membership can become a political constant instead of a policy; a cap without reclaim is a denial-of-service primitive; energy classes may be unimplementable on the first platform.

**What this decision does not do.** It does not implement SMP, a vCPU ABI, phone bring-up, IPC, snapshots or new syscalls. It does not remove the existing priority classes; they become a scheduling hint inside a contract. It does not change `ROADMAP.md` or promote itself to Accepted.

## Alternatives

* **Priority-only (the current model).** Rejected: it orders ready threads but cannot reserve capacity or bound waiting.
* **Weights only (cgroups-style).** Rejected as the whole answer: weights are relative and give no guarantee against an unbounded background load; a ceiling and a reserve are also required.
* **Fixed time partition (ARINC-653) as the only model.** Rejected: too rigid for a general-purpose device; time partitioning may be an optional class for the display/audio path.
* **Static per-process priorities.** Rejected: roles change (foreground, docked, background); the contract must follow the role.
* **"N virtual cores" as an ABI.** Rejected: it promises symmetric parallelism that heterogeneous hardware does not provide; capacity domains carry the real meaning.
* **Policy in the kernel.** Rejected: it contradicts Mechanism Before Policy and turns every tuning change into a kernel ABI change.

## Links

* Source: `kernel/src/scheduler/{thread,runqueue,task,mod}.rs`, `kernel/src/memory/{resource,policy,capability}.rs`, `kernel/src/vmm/cow_refcount.rs`, `kernel/src/syscall/process.rs`.
* Decisions: ADR-017 (execution context), ADR-020 (runtime ownership), ADR-030…034 (paging, ownership, COW), ADR-035 (process lifecycle).
* Reference: RFC-014 (hardware graph), RFC-013 (capabilities), RFC-012 (memory object).
* Frozen prior art: `docs/archive/research-track/ADR-033-node-resource-model.md`, `ADR-036-heterogeneous-scheduler.md` — cluster-level, not current truth.
* External references: seL4 MCS scheduling contexts; QNX priority inheritance; ARINC-653 time partitioning; KeyKOS/EROS persistent store and checkpointing; IBM i single-level store; Fuchsia/Zircon jobs, capability routing and fair+deadline scheduling; Genode resource trading; Linux cgroups v2, PSI and EEVDF; Android cpusets, uclamp and LMKD; Windows EcoQoS and job objects; macOS QoS classes and jetsam.
* Numbering: the active ADR track ends at 036; the frozen research track occupies 031…039 (`docs/archive/research-track/`), including ADR-037. This record takes 040 so the number is unique.
