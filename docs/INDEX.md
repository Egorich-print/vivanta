# Vivanta documentation graph

Start with a question, follow the edge to its source, then use the linked verification. This graph separates **active**, **reference**, and **frozen** material so a historical claim cannot masquerade as current state.

## System graph

```mermaid
graph TD
    U[User / developer] --> R[README.md]
    R --> S[STATUS.md]
    R --> M[ROADMAP.md]
    R --> I[docs/INVENTORY.md]

    S --> Q[QEMU gate matrix]
    Q --> K[vivanta-boot/kernel]
    Q --> A[vivanta-boot/arch-aarch64]
    Q --> E[vivanta-boot/user-init]

    M --> T[TB-176FL product target]
    T --> V[ARMv7 execution port]
    V --> AA[vivanta-boot/arch-armv7a]
    T --> H[Measured handover in sibling project]
    T --> X[Sibling E Ink and reader crates]

    K --> ADR[ADRs]
    A --> ADR
    S --> AUD[Current audits]
    M --> AUD

    REF[Architecture and RFC reference] --> ADR
    FRZ[Frozen history and abandoned research] -. not current truth .-> S
```

## Question → authority → verification

| Question | Authority | Verification / companion |
|---|---|---|
| What works now? | [STATUS.md](../STATUS.md) | `vivanta-boot/tools/qemu-gates.sh`, [CI/CD](tooling/ci-cd.md) |
| What happens next? | [ROADMAP.md](../ROADMAP.md) | [State review](audit/2026-11-24-state-review.md) |
| What is the long-term order of work? | [Long-term ladder](planning/long-term-ladder.md) | Each rung has exit evidence; ROADMAP is the current critical path |
| What is the current front? | [Mission 2026-12](planning/mission-2026-12/00-front.md) | W0–W5; no hardware testing; gates in the document |
| Where is a file? | [INVENTORY.md](INVENTORY.md) | Regenerate with `python3 tools/inventory.py` |
| Where may new material go? | [REPOSITORY_GUIDE.md](REPOSITORY_GUIDE.md) | Path ownership table below |
| What is the product target? | [TB-176FL dossier](hardware/texet-tb176fl/README.md) | Sibling ADR-0013 and measured handover |
| What defines the kernel boundary? | [Kernel documentation graph](../vivanta-boot/docs/README.md), [ADRs](../vivanta-boot/docs/adr/README.md) | `arch-api`, `boot-info`, kernel source |
| How are CPU, memory and I/O governed under load? | [ADR-040](../vivanta-boot/docs/adr/ADR-040-resource-contracts.md) (Proposed) | No ledger or enforcement yet; stage-0 correctness gates block it |
| Which ADR or RFC is current? | [ADR registry](../vivanta-boot/docs/adr/README.md), [RFC registry](../vivanta-boot/docs/rfcs/README.md) | Lifecycle, supersession, implementation links |
| What is broken? | [State review](audit/2026-11-24-state-review.md), [Global audit](audit/2026-09-24-global-audit.md) | Correctness mission and QEMU gates |
| How do I run checks? | [CI/CD](tooling/ci-cd.md) | `.github/workflows/ci.yml`, `tools/gate.sh` |
| What is historical? | [History](history/), [archive](archive/), [legacy specs](../specs/) | Not authoritative for current code |

## Active contour

| Area | Paths |
|---|---|
| Public entry | `README.md`, `README.ru.md`, `STATUS.md`, `ROADMAP.md` |
| Kernel and architecture | `vivanta-boot/{kernel,arch-api,arch-aarch64,arch-armv7a,boot-info,boot_common,vm,exec}/` |
| Runnable targets | `vivanta-boot/target-*/`, `vivanta-boot/user-init/` |
| Platform support | `vivanta-boot/platform-*/`, `docs/hardware/` |
| Decisions | `vivanta-boot/docs/adr/` |
| Active architecture | `vivanta-boot/docs/architecture/`, `docs/architecture/` |
| Current plans and defects | `docs/planning/`, `docs/audit/`, `docs/OS_MATURITY.md` |
| Verification and operations | `.github/workflows/ci.yml`, `Jenkinsfile`, `tools/`, `vivanta-boot/tools/`, `docs/tooling/` |

## Reference contour

`vivanta-boot/docs/rfcs/` and `vivanta-boot/docs/investigations/` contain design and diagnostic evidence. Read them alongside the corresponding ADR and source, not as proof that a feature exists.

`docs/milestones/` and `vivanta-boot/docs/milestones/` record completed or planned milestone scopes. Their headings can predate implementation; current evidence always wins.

## Frozen contour

- `docs/history/` — previous project names, old goals, prompts, exports, and pre-R2 history.
- `docs/archive/` — abandoned distributed/research track and unratified drafts.
- `specs/` — legacy Theseus-era RFCs and schema notes; not the implemented BootInfo contract.
- `vivanta-boot/archive/`, `kernel-memory-frozen/`, `user/`, `tests/` — non-workspace reference code; do not add to the build.

These paths are preserved deliberately. Do not cite them as current status and do not “clean” them by destroying evidence.

## Path ownership

| New material | Destination |
|---|---|
| Kernel mechanism | `vivanta-boot/kernel/src/` |
| ISA implementation | `vivanta-boot/arch-{name}/` |
| Board support | `vivanta-boot/platform-{board}/` + `docs/hardware/{board}/` |
| Bootable target | `vivanta-boot/target-{board}/` |
| Architecture decision | `vivanta-boot/docs/adr/ADR-NNN-title.md` |
| Investigation | `vivanta-boot/docs/investigations/` |
| Audit or current defect review | `docs/audit/` |
| Build/test automation | `tools/` for repo entry points, `vivanta-boot/tools/` for kernel pipelines |
| Historical material | Keep under the frozen contour; never mix into active entry documents |
