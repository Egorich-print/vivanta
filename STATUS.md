# Vivanta — current status

**Updated:** 2026-12-02 · **Scope:** current tree, not historical milestone claims.

## Evidence tiers

| Tier | What is established |
|---|---|
| **QEMU-verified** | AArch64 boot to `kernel_main`, PMM/MMU/VMM paths, scheduler, ELF64 loading, EL0 entry, syscall demos, and the serial gate matrix |
| **Host-verified** | 28 tests through `vivanta-boot/tools/host-test.sh`; formatting, script checks, Clippy correctness, workspace check, target build, and RPi image build in CI |
| **Physical Vivanta** | **None.** No Vivanta kernel has reached `kernel_main` on physical hardware |
| **Related physical evidence** | The sibling `texet-tb176fl` minimal kernel has booted on the book and driven its E Ink panel. This is reusable platform evidence, not a Vivanta boot claim |

## Active implementation

| Area | State | Main limitation |
|---|---|---|
| AArch64 boot / exceptions | Working on QEMU | FP/SIMD target preambles need per-target correction |
| PMM / MMU / VMM | Implemented | COW registry has an off-by-one ownership defect |
| Scheduler | Implemented | Timer-resume window closed 2026-12-02 (causal failpoint; control 5/5, fire 5/5, QEMU 10/10). Syscall/exit resume windows remain open |
| ELF + EL0 + syscalls | Implemented | 13 live syscalls; three reserved; no general userland platform |
| Process lifecycle | Partial | AS/mapping/kernel-stack teardown is incomplete; `execve` is not transactional |
| ARMv7-A | Portable base only | `arch-armv7a` is still a stub; no Vivanta ARMv7 execution target |
| TB-176FL | First product target | Integration has not started; sibling boot evidence is not Vivanta evidence |
| Drivers / display / storage | Not in Vivanta kernel | Reuse the sibling E Ink stack; no persistent block driver yet |
| Identity / IPC / networking / SMP | Deferred | No crypto identity, service IPC, NIC driver, or SMP |

## Current correctness blockers

1. **Scheduler race:** the timer-resume window is closed (2026-12-02: causal failpoint, control 5/5, fire 5/5, QEMU 10/10). A syscall-originated yield still has a live frame while IRQs are unmasked; that window remains open.
2. **COW refcount:** a shared frame can be returned to PMM while a parent still maps it.
3. **Lifecycle:** `waitpid`, `remove_thread`, and `sys_kill` do not share a complete teardown.
4. **Gate honesty:** some non-marker checks print PASS without sufficient assertions.
5. **ARMv7 execution:** the portable crates compiling for ARMv7 does not implement the architecture port.

The evidence and fix order are in [the state review](docs/audit/2026-11-24-state-review.md) and the [October correctness plan](docs/planning/mission-2026-10/00-mission-charter.md).

## CI truth

`main` is protected. Required checks are `lint`, `test`, `clippy`, and `build`; force-pushes are disabled. `image` also runs in the workflow. `qemu` executes the serial gate but remains advisory until the remaining syscall/exit resume windows are closed and N=30 consecutive green runs are recorded.

Releases are not the current distribution channel. Jenkins owns the repository release hook; the `assets` release stores third-party RPi boot firmware for CI and is not a Vivanta release.

## Navigation

Use [docs/INDEX.md](docs/INDEX.md) for the graph map and [docs/INVENTORY.md](docs/INVENTORY.md) for every tracked file. Historical documents remain useful evidence but are not authoritative for current state.
