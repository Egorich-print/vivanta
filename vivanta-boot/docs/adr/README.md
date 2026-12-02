# Architecture Decision Records

[Documentation graph](../README.md) · [RFC index](../rfcs/README.md) · [Current architecture](../architecture/current-architecture.md)

An ADR records a decision, not proof of implementation. **Navigation** says whether the document belongs to the current design graph; **lifecycle** preserves its own Accepted / Proposed / Superseded status. Source and QEMU gates establish what actually runs.

## Decision graph

```mermaid
graph TD
    A011[ADR-011 Engineering order] --> A014[ADR-014 Boundaries]
    A014 --> A015[ADR-015 Arch contracts]
    A012[ADR-012 Execution model] -. superseded by .-> A017[ADR-017 Unified context]
    A017 --> A018[ADR-018 User entry]
    A018 --> A019[ADR-019 User permissions]
    A014 --> A020[ADR-020 Runtime ownership]
    A020 --> A021[ADR-021 BootInfo lifetime]
    A020 --> A022[ADR-022 Driver lifecycle]
    A011 --> A023[ADR-023 Identity state]
    A015 --> A030[ADR-030 Paging]
    A030 --> A031[ADR-031 VA and table ownership]
    A031 --> A032[ADR-032 VM fault policy]
    A032 --> A033[ADR-033 Syscall ABI]
    A032 --> A034[ADR-034 COW]
    A034 --> A035[ADR-035 Process lifecycle]
    A011 --> A036[ADR-036 ARMv7-A portable base]
    A017 --> A040[ADR-040 Resource contracts]
    A020 --> A040
    A035 --> A040
```

## Active decisions

| ADR | Decision | Lifecycle | Implementation / verification |
|---|---|---|---|
| [011](ADR-011-phase-transition.md) | Validated primitives before abstractions | Accepted | Engineering policy; RFC preconditions require current re-evaluation |
| [013](ADR-013-privilege-transition.md) | EL1 ↔ EL0 privilege transition | Accepted | `arch-aarch64`; EL0/SVC QEMU gates |
| [014](ADR-014-architectural-boundaries.md) | Dependency direction and ownership | Accepted | `Cargo.toml`; workspace build |
| [015](ADR-015-arch-boundary-contracts.md) | ISA boundary contracts | Accepted | `arch-api`, `arch-aarch64`; ARMv7 portability build |
| [017](ADR-017-unified-execution-context.md) | Unified execution context | Accepted; supersedes ADR-012 | Scheduler source; context-switch and preemption gates |
| [018](ADR-018-user-entry-transition.md) | Single EL0 entry transition | **Proposed** | EL0 path exists; proposal is not silently promoted to Accepted |
| [019](ADR-019-user-page-permissions.md) | User permissions and W^X | **Proposed**, amended | MMU source; W^X investigation and QEMU gates |
| [020](ADR-020-system-runtime-ownership.md) | Runtime state ownership | Accepted | Design authority; compare aggregation with current source |
| [021](ADR-021-bootinfo-escape-prevention.md) | BootInfo lifetime boundary | Accepted | `boot-info`, kernel initialization |
| [022](ADR-022-driver-lifecycle-contract.md) | Minimal driver lifecycle | Accepted | Design contract; not proof of a general driver framework |
| [023](ADR-023-identity-state-model.md) | Volatile → persistent identity | Accepted | Future-facing contract; persistent identity is not implemented |
| [030](ADR-030-paging-architecture.md) | Paging mechanism / policy split | Accepted | `arch-aarch64/src/{paging,mmu.rs}`; VM gates |
| [031](ADR-031-va-page-table-ownership.md) | VA allocation and table ownership | Accepted | `vm`, `kernel/src/vmm`; host tests and VM gates |
| [032](ADR-032-user-vm-fault-policy.md) | Fault classification and backing ownership | Accepted | `kernel/src/vmm`; fault and mapping gates |
| [033](ADR-033-syscall-abi.md) | User/kernel syscall ABI | Accepted | `kernel/src/syscall.rs`, `user-init`; syscall gates |
| [034](ADR-034-cow-semantics.md) | Anonymous private-memory COW | Accepted | `kernel/src/vmm`; COW gates; open ownership debt remains in status |
| [035](ADR-035-process-lifecycle.md) | Process lifecycle model | **Proposed** | Partial process support; lifecycle/reaping remains a correctness path |
| [036](ADR-036-armv7a-portable-base.md) | ARMv7-A portable-base build target | Accepted | `tools/armv7-portability.sh`; CI build job; no ARMv7 boot claim |
| [040](ADR-040-resource-contracts.md) | Resource contracts and critical-set reservation | **Proposed** | Design only; no ledger or enforcement; blocked by the stage-0 correctness work |

## Superseded decisions

| ADR | Original subject | Replaced by | Why retain it |
|---|---|---|---|
| [012](ADR-012-execution-model.md) | Dual cooperative / preemptive execution model | [ADR-017](ADR-017-unified-execution-context.md) | Explains the frame-ownership problem that motivated the unified model |

## Writing and changing ADRs

1. Use `ADR-NNN-kebab-title.md`; do not fill historical number gaps merely for consecutive numbering.
2. Include Date, Status, Context, Decision and Consequences.
3. Link the implementing source and its verification separately.
4. Do not change **Proposed** to **Accepted** merely because some code exists: ratify the decision explicitly.
5. A superseding ADR must name its predecessor; add the reverse link and update both this table and the graph.
6. Update [the documentation graph](../README.md) and regenerate the repository inventory after adding a file.
