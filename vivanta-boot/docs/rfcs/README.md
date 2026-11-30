# Request for Comments and design intent

[Documentation graph](../README.md) · [ADR index](../adr/README.md)

RFCs are **reference** documents. They preserve motivation and possible designs; they are not current runtime evidence and do not override an ADR or source contract.

```mermaid
graph LR
    R001[RFC-001 Identity] --> R013[RFC-013 Capabilities]
    R012[RFC-012 Memory object] --> R013
    R012 --> R015[RFC-015 Tiered memory]
    R015 --> R016[RFC-016 Placement policy]
    R014[RFC-014 Hardware graph] --> R013
    R014 --> R015
    R001 --> A023[ADR-023 Identity state]
    R012 --> A030[ADR-030…034 Current memory decisions]
    R014 --> A022[ADR-022 Driver lifecycle]
```

## Reference RFCs

| RFC | Lifecycle | Relationship to the current tree |
|---|---|---|
| [001 — Persistent Device Identity](RFC-001-identity-model.md) | Design intent | Long-term goal; secure persistence is not implemented. Related: ADR-023 |
| [012 — Memory Object](RFC-012-memory-object.md) | **Stale “Frozen” header** | Original design and revival questions. Memory/VMM code now exists, but differs from this experiment; current authority is ADR-030…034 plus source |
| [013 — Capability System](RFC-013-capability-system.md) | **Stale “Frozen” header** | Capability enforcement remains deferred; isolation and syscall preconditions alone do not implement it |
| [014 — Hardware Graph](RFC-014-hardware-graph.md) | Vision | Long-term device topology direction; not proof of a runtime graph or driver framework |
| [015 — Tiered Memory](RFC-015-tiered-memory.md) | **Stale “Frozen” header** | Backend abstractions exist; multiple measured physical tiers do not |
| [016 — Placement Policy](RFC-016-placement-policy.md) | **Stale “Frozen” header** | Policy code exists; multiple backends, measured properties and calibration remain absent |
| [Network services vision](../rfc/network-services-vision.md) | Vision, deferred | Unnumbered exploration; protocols belong in userspace, not the kernel |

## Why the old Frozen headers remain visible

The original text is evidence of the design state under ADR-011. The navigation banner identifies the RFC as reference and points to this index for the current interpretation. This avoids both failure modes: treating an old RFC as a shipped specification, or silently rewriting history.

The separate [legacy RFC registry](../../../specs/rfc/README.md) documents older frozen specifications, including RFC number collisions. Do not add new documents there.

## Rules

1. New numbered RFCs use `RFC-NNN-kebab-title.md` in this directory.
2. Unnumbered visions go to `../rfc/`.
3. An RFC that specifies implemented behaviour must link its ADR, source and verification.
4. When an ADR replaces an RFC contract, mark the RFC **Superseded** with an explicit target; partial implementation alone is not supersession.
5. Update this index and the [documentation graph](../README.md), then regenerate the repository inventory.
