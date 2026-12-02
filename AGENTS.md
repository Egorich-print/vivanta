# AGENTS.md — Vivanta

> Карточка собрана 2026-12-01 из README/STATUS/docs, а не по памяти. Проверяй факты файлом;
> при расхождении прав файл, а не карточку.

## Что это

Bare-metal no_std ОС на Rust для AArch64: загрузка под QEMU до EL0; продуктовая цель — E Ink-ридер teXet TB-176FL (RK2906, ARMv7-A). Долгосрочное направление — переносимая архитектурно-независимая система (Gentoo-подобная) с Dex-режимом и Ara-подобной модульностью; первый продукт — ридер, телефон — после него (ADR-040, Proposed).

## Состояние

2026-12-02: QEMU-загрузка, MMU, планировщик, ELF/EL0 работают; timer-resume окно гонки планировщика закрыто (causal failpoint, control 5/5, fire 5/5, QEMU 10/10); syscall/exit окна и COW/teardown остаются. На физическом железе не грузилась; ARMv7 — заглушка.

- Стек: —
- Git: https://github.com/Egorich-print/vivanta.git · ветка `main` · последний upstream-коммит 2026-12-01

## С чего начать

1. `README.md, STATUS.md, docs/INDEX.md`

## Команды

```bash
cd vivanta-boot && ./tools/ci-local.sh | ./tools/host-test.sh (из vivanta-boot) | ./tools/gate.sh
```

## Где что лежит

| Путь | Что это |
|---|---|
| `docs/` | документация (карта: docs/INDEX.md) |
| `specs/` | каталог (3 объектов) |
| `tools/` | инструменты |
| `vivanta-boot/` | каталог (39 объектов) |

## Документация

docs/INDEX.md — граф документов; docs/INVENTORY.md — все файлы; vivanta-boot/docs/adr/; журнал — STATUS.md и docs/audit/.

- `docs/INDEX.md` — карта всех документов проекта
- `docs/REPOSITORY_GUIDE.md` — правила размещения и три контура (active/reference/frozen)
- `docs/planning/long-term-ladder.md` — долгосрочная лестница; `docs/planning/mission-2026-12/00-front.md` — ближайший фронт
- `docs/history/` — журналы сессий и handoff (растёт, здесь не дублируется)
- Vault: `~/Documents/Obsidian Vault/Projects/Vivanta/`

## Правила

- Секретов в репозитории нет: ключи — вне рабочего дерева (0600).
- Не выдумывать числа и статусы: указывать файл-источник.
- Push только после подтверждения владельца; коммиты — по факту работы.
- Журналы и длинные разборы — в `docs/history/`, не в корень и не сюда.

## Известные проблемы

Старые планы рядом с живыми (session-summary-2026-07-17, plan-next-phase-2026-08-01); docs/history и docs/archive дублируют дерево.
