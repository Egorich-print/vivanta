<div align="center">

# Vivanta

**A bare-metal Rust OS built around continuity, explicit resource ownership, and useful hardware.**

[Русский](README.ru.md) · [Documentation map](docs/INDEX.md) · [Current status](STATUS.md) · [Roadmap](ROADMAP.md)

[![CI](https://github.com/Egorich-print/vivanta/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Egorich-print/vivanta/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.98.0-orange)
![Kernel](https://img.shields.io/badge/kernel-no__std-blue)
![License](https://img.shields.io/badge/license-GPL--3.0-green)

</div>

## Where the project is

Vivanta's **AArch64 kernel boots under QEMU**, reaches EL0 userland, and exercises memory, scheduling, ELF loading, and syscall paths. It is an experimental kernel, not a stable operating system.

The first product target is the **teXet TB-176FL E Ink reader** (RK2906, ARMv7-A). Its sibling project already provides a measured board handover, a physical-boot baseline, and portable E Ink/document/reader crates. Vivanta still needs a real ARMv7-A execution port before it can run there.

> **Evidence boundary:** Vivanta itself has not booted on physical hardware. The teXet boot and panel evidence belongs to the sibling minimal bare-metal kernel, not to Vivanta.

## Start here

```bash
git clone https://github.com/Egorich-print/vivanta.git
cd vivanta/vivanta-boot
./tools/ci-local.sh
```

To run the QEMU kernel manually:

```bash
./tools/build-user-init.sh
cargo build -p vivanta-target-qemu-aarch64
qemu-system-aarch64 -M virt -cpu cortex-a53 -m 512M -nographic \
  -kernel target/aarch64-unknown-none/debug/vivanta-target-qemu-aarch64 \
  -serial mon:stdio
```

Build runnable targets individually. A bare `cargo build --workspace` unifies a Raspberry Pi feature into the QEMU binary and hangs it at MMU enable.

## Repository graph

```text
BootInfo + arch-api
        ↓
AArch64 execution → kernel memory / scheduler / syscalls → EL0 user-init
        ↓
QEMU target → serial gate matrix → CI

ARMv7-A execution port → TB-176FL platform → existing E Ink / reader stack
```

Every directory, document class, verification path, and historical area is indexed in the **[documentation graph](docs/INDEX.md)**. A complete machine-generated list of tracked files is in **[docs/INVENTORY.md](docs/INVENTORY.md)**.

## Current priorities

1. Make correctness gates honest; close the scheduler race, COW refcount, and lifecycle teardown defects.
2. Implement the ARMv7-A execution base and validate it on the TB-176FL through UART.
3. Reuse the existing E Ink and reader stack for the first physical display.
4. Add minimal persistent storage for books and reader state before broader OS subsystems.

SMP, a general network stack, and a POSIX-first filesystem are not on the daily-driver critical path.

## Documentation

- **[Documentation graph](docs/INDEX.md)** — the fastest route to any area.
- **[Kernel docs](vivanta-boot/docs/README.md)** — architecture, ADR/RFC lifecycle, and verification links.
- **[STATUS.md](STATUS.md)** — verified state and known correctness limits.
- **[ROADMAP.md](ROADMAP.md)** — active sequence, not aspirational feature lists.
- **[Repository guide](docs/REPOSITORY_GUIDE.md)** — ownership, placement, and archive rules.
- **[TB-176FL dossier](docs/hardware/texet-tb176fl/README.md)** — product target and integration gates.
- **[CI/CD](docs/tooling/ci-cd.md)** — local and hosted verification.
- **[ADRs](vivanta-boot/docs/adr/)** — architecture decisions.
- **[Audits](docs/audit/)** — evidence-backed defect history.

## License

[GPL-3.0](LICENSE). Copyright © 2026 Egor Korostelev.
