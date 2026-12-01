# Vivanta kernel documentation

Start with the repository [status](../../STATUS.md) and [roadmap](../../ROADMAP.md). This index explains how the engineering documents relate; it does not replace source code or runtime evidence.

## Documentation graph

```mermaid
graph LR
    Goal[Product goal and roadmap] --> Arch[Current architecture]
    Arch --> ADR[Accepted decisions]
    Arch --> Proposal[Proposed decisions]
    ADR --> Code[Kernel and architecture source]
    Proposal --> Code
    RFC[Reference RFCs] --> ADR
    RFC --> Proposal
    Code --> Host[Host tests]
    Code --> QEMU[QEMU gate matrix]
    Investigation[Investigations] --> ADR
    Investigation --> QEMU
    Milestone[Milestone close-outs] --> QEMU
    QEMU --> Status[Current status]
    Host --> Status
```

Use the chain **purpose → decision → implementation → verification**. An RFC or a proposed ADR can explain intent, but cannot prove that the behaviour exists. Milestones and investigations retain the evidence of their own time; current status always wins when they disagree.

## Entry points by question

| Question | Authority | Verification / companion |
|---|---|---|
| What works now? | [Repository status](../../STATUS.md) | [CI](../../.github/workflows/ci.yml), [QEMU gates](../tools/qemu-gates.sh) |
| What comes next? | [Repository roadmap](../../ROADMAP.md) | [ARMv7-A decision](adr/ADR-036-armv7a-portable-base.md) |
| How is the kernel structured? | [Current architecture](architecture/current-architecture.md) | [Repository layout](architecture/repository-layout.md), ADR-014/015 |
| Which decisions are binding? | [ADR index](adr/README.md) | Linked source and runtime gates |
| What is still only proposed? | ADR-018, ADR-019, ADR-035, ADR-040 in the [ADR index](adr/README.md) | Implementation is not ratification |
| What explains long-term intent? | [RFC index](rfcs/README.md), [network vision](rfc/network-services-vision.md) | Reference only; no feature claim |
| What failed or needed diagnosis? | [Investigations](investigations/) | Linked fixes and QEMU evidence |
| What did a milestone prove? | [Milestones](milestones/), [architecture milestones](architecture/milestones/) | Historical scope and evidence |

## Active engineering documents

| Area | Read | Decision / verification |
|---|---|---|
| Architecture | [Current snapshot](architecture/current-architecture.md), [principles](architecture/principles.md), [repository layout](architecture/repository-layout.md) | ADR-014/015; workspace dependency graph |
| Execution | [Execution context](architecture/execution-context.md), [scheduler invariants](scheduler-invariants.md) | ADR-017/018/019; scheduler and EL0 QEMU gates |
| Memory | [Address space](architecture/address-space.md), [memory geometry](architecture/memory-geometry.md), [resource model](memory_architecture.md) | ADR-030…034; ADR-040 (proposed); host tests and VM QEMU gates |
| Interrupts | [Interrupt model](architecture/interrupt-model.md) | ADR-017; INV-002; preemption gates |
| Platform bring-up | [Hardware checklist](architecture/hardware-bringup-checklist.md), [validation matrix](architecture/platform-validation-matrix.md), [platform guide](../PLATFORM_BRINGUP.md) | ADR-036; target builds and measured hardware evidence |

`current-architecture.md` is a dated snapshot, not a permanent live status page. Check its revision date and prefer root `STATUS.md` for current claims.

## Reference and historical contours

- **Reference:** [RFCs](rfcs/README.md), [investigations](investigations/), [milestone close-outs](milestones/), [review reports](review/). Preserve their technical context, but verify claims against current code.
- **Historical plans:** [Evolution plan](architecture/evolution-plan.md), [architecture cleanup summary](architecture/acs-summary.md), [M4 audit](architecture/m4-audit-checklist.md), [next-phase plan dated 2026-08-01](plan-next-phase-2026-08-01.md). These explain how the tree evolved; they are not the current roadmap.
- **Session records:** [2026-07-17](session-summary-2026-07-17.md), [2026-07-30](session-summary-2026-07-30.md). Point-in-time notes, not current architecture.

## Status vocabulary

- **Active:** a current design authority or engineering guide. It may still have open implementation work.
- **Reference:** design intent, investigation, review, or milestone evidence. It informs decisions but is not the current contract.
- **Superseded:** another identified document replaces the decision. The file remains for rationale and history.
- **Accepted / Proposed / Design intent:** lifecycle metadata preserved from the document itself. Navigation status never silently upgrades it.

New kernel decisions belong in [adr/](adr/README.md). Numbered RFCs belong in [rfcs/](rfcs/README.md); unnumbered long-term visions belong in `rfc/`. Do not move old files solely to make the tree look tidy: update this graph instead.
