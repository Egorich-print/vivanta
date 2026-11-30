<div align="center">

# Vivanta

**Bare-metal ОС на Rust: непрерывность состояния, явное владение ресурсами и полезное железо.**

[English](README.md) · [Карта документации](docs/INDEX.md) · [Текущий статус](STATUS.md) · [Дорожная карта](ROADMAP.md)

[![CI](https://github.com/Egorich-print/vivanta/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Egorich-print/vivanta/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.98.0-orange)
![Ядро](https://img.shields.io/badge/kernel-no__std-blue)
![Лицензия](https://img.shields.io/badge/license-GPL--3.0-green)

</div>

## Где находится проект

**AArch64-ядро Vivanta загружается в QEMU**, доходит до EL0-userland и проходит пути памяти, планировщика, ELF и системных вызовов. Это экспериментальное ядро, а не стабильная операционная система.

Первое продуктовое устройство — **E Ink-ридер teXet TB-176FL** (RK2906, ARMv7-A). В sibling-проекте уже есть измеренный handover платы, подтверждённая загрузка на устройстве и переносимые E Ink/document/reader-крейты. Для запуска именно Vivanta ещё нужен настоящий ARMv7-A execution port.

> **Граница доказанного:** сама Vivanta ещё не загружалась на физическом устройстве. Загрузка и E Ink-результаты на teXet принадлежат sibling minimal bare-metal kernel.

## Быстрый старт

```bash
git clone https://github.com/Egorich-print/vivanta.git
cd vivanta/vivanta-boot
./tools/ci-local.sh
```

Ручной запуск QEMU-ядра:

```bash
./tools/build-user-init.sh
cargo build -p vivanta-target-qemu-aarch64
qemu-system-aarch64 -M virt -cpu cortex-a53 -m 512M -nographic \
  -kernel target/aarch64-unknown-none/debug/vivanta-target-qemu-aarch64 \
  -serial mon:stdio
```

Запускаемые цели собираются по отдельности. Голый `cargo build --workspace` объединяет Raspberry Pi feature с QEMU-бинарником и оставляет его зависшим на включении MMU.

## Граф репозитория

```text
BootInfo + arch-api
        ↓
AArch64 execution → память / планировщик / syscalls → EL0 user-init
        ↓
QEMU target → serial gate matrix → CI

ARMv7-A execution port → TB-176FL platform → существующий E Ink / reader stack
```

Все каталоги, классы документов, проверки и исторические зоны собраны в **[карте документации](docs/INDEX.md)**. Полный машинно-генерируемый список отслеживаемых файлов — **[docs/INVENTORY.md](docs/INVENTORY.md)**.

## Текущие приоритеты

1. Сделать гейты честными; закрыть гонку планировщика, COW refcount и lifecycle teardown.
2. Реализовать ARMv7-A execution base и подтвердить его на TB-176FL через UART.
3. Переиспользовать существующий E Ink/reader stack для первого физического экрана.
4. Добавить минимальное постоянное хранилище книг и состояния чтения до более широких подсистем.

SMP, универсальный сетевой стек и POSIX-first файловая система не находятся на критическом пути daily-driver.

## Документация

- **[Карта документации](docs/INDEX.md)** — самый быстрый путь к любой области.
- **[Документация ядра](vivanta-boot/docs/README.md)** — архитектура, статусы ADR/RFC и проверки.
- **[STATUS.md](STATUS.md)** — доказанное состояние и ограничения корректности.
- **[ROADMAP.md](ROADMAP.md)** — актуальная последовательность работ.
- **[Repository guide](docs/REPOSITORY_GUIDE.md)** — правила размещения и архивов.
- **[Досье TB-176FL](docs/hardware/texet-tb176fl/README.md)** — продуктовая цель и гейты интеграции.
- **[CI/CD](docs/tooling/ci-cd.md)** — локальные и hosted-проверки.
- **[ADR](vivanta-boot/docs/adr/)** — архитектурные решения.
- **[Аудиты](docs/audit/)** — подтверждённая история дефектов.

## Лицензия

[GPL-3.0](LICENSE). Copyright © 2026 Egor Korostelev.
