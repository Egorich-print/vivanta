# Repository guide

The navigable map is [docs/INDEX.md](INDEX.md). The complete file-level inventory is [docs/INVENTORY.md](INVENTORY.md).

## Graphify rule

Every project area has four explicit links:

```text
purpose → implementation → verification → decision/history
```

A document without a verification or source link is prose, not proof. Code without a owning target or test is not an active path. Historical material remains reachable, but is marked frozen instead of competing with current entry points.

## Three contours

1. **Active:** current kernel, targets, hardware dossiers, ADRs, current audits, CI, and public entry documents.
2. **Reference:** RFCs, investigations, milestone close-outs, and research that explains an active area.
3. **Frozen:** `docs/history/`, `docs/archive/`, `specs/`, non-workspace legacy code, and superseded plans.

Do not mass-move frozen files merely for aesthetic symmetry: old documents and evidence contain relative links. Sort them through the graph and inventory instead.

## Canonical sources

| Topic | Source of truth |
|---|---|
| Current state | `STATUS.md` + source-linked audits |
| Current work order | `ROADMAP.md` |
| Navigation | `docs/INDEX.md` + generated `docs/INVENTORY.md` |
| Kernel decisions and RFCs | `vivanta-boot/docs/README.md` + ADR/RFC registries |
| Kernel behavior | `vivanta-boot/kernel/src/` and QEMU gates |
| ISA boundary | `vivanta-boot/arch-api/` + `arch-aarch64/` |
| Boot handover | `vivanta-boot/boot-info/` + ADR-021 |
| Syscall ABI | `vivanta-boot/kernel/src/syscall.rs` + ADR-033 |
| Decisions | `vivanta-boot/docs/adr/` |
| First product target | `docs/hardware/texet-tb176fl/README.md` + sibling measured evidence |
| CI | `.github/workflows/ci.yml`, `Jenkinsfile`, `tools/gate.sh` |

## Placement rules

- Public README files stay short and link out; they do not duplicate full audits.
- New architecture decisions use `vivanta-boot/docs/adr/ADR-NNN-kebab-title.md`.
- Hardware claims belong in `docs/hardware/<board>/` and carry evidence labels.
- New defects belong in a dated audit or an existing current review, not in README history sections.
- Repository entry scripts live in `tools/`; kernel build/gate scripts live in `vivanta-boot/tools/`.
- Do not add `kernel-memory-frozen/`, `user/`, `tests/`, or `archive/` to the Cargo workspace.
- Do not commit `target/`, `.elf`, `.img`, `.bin`, `__pycache__/`, `.DS_Store`, review packages, or sibling-repository copies.
- Do not delete hardware evidence or historical documents as “cleanup”; reclassify them in the graph.

## Inventory regeneration

```bash
python3 tools/inventory.py --check   # fail if the committed inventory is stale
python3 tools/inventory.py           # regenerate after adding/removing/renaming files
```

The inventory is derived from `git ls-files`, including quoted and non-ASCII paths. It intentionally contains no guessed status field: contour assignment is path-based, while technical truth remains in the linked current documents.
