# Vivanta — active roadmap

This page contains the current critical path. Historical milestones and long-term research remain indexed in [the documentation graph](docs/INDEX.md), but do not compete with this sequence.

## Product direction

The first daily-driver target is the **teXet TB-176FL E Ink reader** (RK2906, single Cortex-A8, ARMv7-A). QEMU AArch64 remains the development and regression baseline. RK3568 is a secondary diagnostic platform.

## Critical path

| Stage | Deliverable | Exit evidence |
|---|---|---|
| **0. Correctness** | Honest gates, scheduler race fix, COW ownership fix, unified lifecycle teardown | Deterministic race harness, complete assertions, clean QEMU matrix, resource-churn checks |
| **1. Contract** | Current ARMv7/TB-176FL ADR and measured handover imported with evidence labels | One authority for memory/MMIO/interrupt facts; unknown GIC and absent DTB remain explicit |
| **2. ARMv7 execution** | Reset, VBAR/vectors, CPSR masking, CPACR/FPEXC, exception context, target skeleton | QEMU Cortex-A8 gates, then TB-176FL UART proof of Vivanta `kernel_main` |
| **3. Memory + interrupts** | ARMv7 MMU/VMM adaptation and measured interrupt-controller support | Memory isolation gates; no RK2918 addresses promoted without RK2906 evidence |
| **4. E Ink visual** | Existing sibling E Ink/reader crates hosted by Vivanta | EBC frame completion and visual glass verification |
| **5. Daily-driver reader** | Books, navigation, touch/buttons, persistent position/bookmarks, safe recovery | Cold boot → open book → page turns → reboot → restored state |
| **6. Differentiators** | Device IR, append-only state log, identity continuity, capability ownership | Persistent two-boot tests and architecture-specific acceptance gates |

## Explicitly not blocking the first reader

- SMP or multi-core support;
- a general TCP/IP stack or Wi-Fi driver;
- POSIX-first VFS and broad desktop compatibility;
- RK3568 HDMI;
- a universal driver graph or generic `DriverManager`;
- a new E Ink/document/UI implementation duplicating the sibling project.

## Repository maintenance

The [documentation graph](docs/INDEX.md) is the navigation authority. [docs/INVENTORY.md](docs/INVENTORY.md) is regenerated from Git by `tools/inventory.py`. Active documents must link to verification or source; frozen history is preserved but not used as current truth.

Long-horizon order: [long-term ladder](docs/planning/long-term-ladder.md). Current front: [mission 2026-12](docs/planning/mission-2026-12/00-front.md).

Detailed research remains in [the master roadmap](docs/architecture/master-roadmap.md), the [TB-176FL dossier](docs/hardware/texet-tb176fl/README.md), and the [state review](docs/audit/2026-11-24-state-review.md).
