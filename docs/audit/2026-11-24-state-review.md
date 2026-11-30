# Vivanta — разбор состояния на 2026-11-24

## 1. Резюме

Этот отчёт фиксирует состояние репозитория, причины красного CI и очерёдность работ. Факты получены чтением кода, Git-истории, логов GitHub Actions и GitHub API. В исходном проходе замеров на QEMU или кремнии не выполнялось; утверждения ниже не следует читать как новые результаты запуска.

| Проблема | Severity | Доказательство | Решение |
|---|---:|---|---|
| `clippy` падает до проверки кода: отсутствует встроенный `user-init.elf` | P0 | GitHub Actions run 43929482523; `kernel/src/syscall/process.rs` использует `include_bytes!` | Собирать EL0 userland в начале job `clippy` |
| Jenkins не находит родной гейт | P0 | `Jenkinsfile` ищет `tools/gate.sh`; реальный гейт — `vivanta-boot/tools/ci-local.sh` | Корневая обёртка `tools/gate.sh` с `exec` |
| `main` не защищена | P0 | GitHub API возвращал 404 для branch protection | Включить защиту после зелёного CI; `qemu` пока advisory |
| Гонка на resume-стороне планировщика | P0 | `kernel/src/scheduler/mod.rs`; failpoint F3 | Отдельная волна: честный failpoint, детерминированный reproducer, условное включение IRQ |
| COW refcount off-by-one | P0 | `kernel/src/vmm/mapping.rs`, `kernel/src/vmm/address_space.rs` | Отдельная волна с гейтами владения и churn |
| Lifecycle не освобождает все ресурсы | P0 | `kernel/src/syscall/process.rs`, `kernel/src/scheduler/mod.rs` | Единый teardown для AS, mappings и kernel stacks |
| Rust 1.98 устарел | P1 | `vivanta-boot/rust-toolchain.toml` | Миграция только после закрытия гонки; форматирование отдельным коммитом |
| RK3568 HDMI не готов | P1 | REA прошитого U-Boot: нет HDMI/DRM/VOP display drivers | QEMU-first; RK3568 HDMI после пересборки U-Boot |

## 2. Состояние репозитория

На момент исходного разбора реальный `origin/main` был `bb12c6ef`, локальный `main` — переписанным дубликатом `9fa6703`. Десять локальных правок путей были сохранены и опубликованы отдельным fast-forward коммитом `a636ef7`. История не переписывалась и force-push не применялся.

Старые backup-ветки не содержат уникальных коммитов относительно `origin/main`. `diag/exit-code-race` содержит уникальную диагностику и должна остаться на remote. Диагностические коммиты `049465a196bbdebe1cc54aa011e834ba7153dcf6` и `25eb29b06d844c934341aa46bf6cefe591a5447e` закреплены тегами; остальные недостижимые объекты не являются основанием для текущих выводов.

CI переведён на Jenkins (`Jenkinsfile`), а GitHub Actions остаётся проверкой и зеркалом. `main` уже является default branch; публичность репозитория означает, что любой push публикует содержимое.

## 3. Проблемы и решения

### P0-A. GitHub Actions: `clippy`

Job `clippy` запускал `cargo clippy --workspace --target aarch64-unknown-none`, но не создавал `user-init/user-init.elf`. Файл исключён из Git и встраивается ядром через `include_bytes!`, поэтому компиляция завершалась `couldn't read ... user-init.elf`. Четыре последовательных прогона с 2026-10-28 падали именно здесь; `build` и `qemu` не запускались из-за зависимости.

Выбранный вариант: вызвать `./tools/build-user-init.sh` в начале job `clippy`. Перестановка зависимостей между `build` и `clippy` дала бы цикл; ослабление `include_bytes!` изменило бы контракт ядра.

Приёмка: новый run имеет успешные `lint`, `test`, `clippy`, `build` и `image`; advisory `qemu` проверяется отдельно по фактическому результату.

### P0-B. Jenkins: родной гейт

`Jenkinsfile` ищет гейт в корне. Fallback на generic Rust-команды неприменим: workspace имеет cross-target конфигурацию, а `--all-features` может включить `spec-table-desc` и повесить QEMU.

Выбранный вариант: `tools/gate.sh` с `set -euo pipefail`, определением корня репозитория и `exec vivanta-boot/tools/ci-local.sh "$@"`. Скрипт должен иметь режим 755 и проходить `bash -n`.

### P0-C. Branch protection

До включения защиты нужен зелёный базовый CI. Required checks: `lint`, `test`, `clippy`, `build`. `qemu` остаётся advisory до закрытия гонки и накопления стабильных прогонов; поспешное включение сделает защиту источником случайных блокировок.

### P0-D. Гонка планировщика

Открытое окно находится на resume-стороне: после `enable_interrupts()` в `kernel/src/scheduler/mod.rs`, до завершения `eret`. `mem::forget(_guard)` отбрасывает сохранённое состояние DAIF. Комментарий, утверждающий, что IRQ в ядре не маскируются, противоречит `arch-aarch64/src/interrupts.rs`.

Существующий F3 инжектирует следствие, а не доказывает причину. Следующая волна должна измерять непосредственно `DAIF.I == 0 && frame != 0`, расширить окно под failpoint-конфигурацией, сделать reproducer детерминированным и затем включать IRQ только для добровольного resume с `frame == 0`. Счётчик глубины IRQ как фикс отвергнут: он подавил бы преемпцию.

Приёмка: control остаётся чистым, fire воспроизводит дефект до исправления и чист после него, все 18 маркеров проходят, G4 подтверждает работающую преемпцию.

### P0-E. Rust 1.100

Порядок: сначала стабильный CI и закрытая гонка, затем установка toolchain, отдельный коммит `rustfmt`, отдельный коммит смены пина на точную версию `1.100.0`, полный `ci-local.sh`, clippy и race control. Код использует edition 2024; never-type fallback для старых editions не затрагивает проект. Основной практический риск миграции — изменение форматирования, а не состав path-only зависимостей.

### P0-F. Кремниевые стопгэпы

Отдельной волной требуются: увеличение boot stack у аппаратных targets; корректная FP/SIMD-преамбула с разделением EL2 и EL1; Meson UART и безопасный panic-path; исправление MMIO-окна suma-q5; связывание `target-rk3568` с `vivanta-kernel`; переход EL2→EL1 у suma-q5. Никакой кремниевый результат нельзя объявлять без UART-лога.

### P0-G. DAIF

Индекс исходного дерева содержал ложную поправку карты DAIF. Для `DAIFSet/DAIFClr` бит 1 выбирает I (IRQ), поэтому immediate `#2` корректно маскирует IRQ. Эта поправка не должна возвращаться. Комментарий в scheduler исправляется вместе с фактическим фиксом гонки.

### P0-H. Память и lifecycle

- COW registry может уменьшить refcount до нуля, пока родитель ещё отображает frame.
- `waitpid` удаляет процесс из таблицы, но не освобождает адресное пространство и mappings.
- `remove_thread` и путь `sys_kill` не гарантируют освобождение kernel stack.
- `execve` удаляет старые mappings до успешной загрузки нового ELF и не транзакционен.
- Несколько гейтов печатают PASS без достаточных проверок; `[G4] running_count=1` сравнивается как префикс.
- `arch-api` описывает восемь syscall-параметров при фактических девяти.

Эти пункты не входят в Волну 0 и требуют отдельных коммитов с честными гейтами.

## 4. Найденные факты

| Диапазон | Содержание |
|---|---|
| F-1…F-7 | Git lineage, ложная staged-правка, причина CI, Jenkins, отсутствие HDMI-драйверов и защиты main |
| F-8…F-10 | Resume-окно гонки, неверный комментарий и потеря DAIF guard |
| F-11…F-18 | `execve`, AS teardown, уточнения DRAM/reclaim, нечестные немаркерные гейты, CPACR и syscall signature |
| F-19…F-20 | Отсутствие криптографии и устаревшие ссылки mission-документов |
| F-21…F-25 | COW off-by-one, stack leak, неверный F3, отвергнутый IRQ-depth fix и EL2-only `CPTR_EL2` |
| F-26…F-30 | Heisenbug-механизм, незакоммиченная «45/45» инструментация, недостижимые коммиты и уникальная правка путей |

Проверено в исходном разборе как работающее: QEMU boot до `kernel_main`, PMM с учётом DTB, MMU 4 KiB, VMM с demand paging/COW (с оговоркой refcount), EL0/SVC/W^X, 13 живых syscalls, host-тесты и ARMv7 portable base. Отсутствуют FS, сеть, IPC, storage/display/USB drivers, SMP/PSCI и реальная crypto identity.

## 5. Отложенные идеи и лестница приоритетов

Vivanta не является UNIX/NT-клоном. Отложенные функции делятся на три класса: корректно отложенные; частично реализованные номинально; реализованные и несущие, но ошибочно названные frozen/deferred. Модель памяти относится к третьему классу: `kernel/src/memory/` и `AsPageTableAllocator` участвуют в загрузке и VMM.

Порядок после стабилизации:

1. Честность: гонка, COW, ownership, ADR-021, framebuffer classification, execution context всех shared mutable states.
2. Документы: identity ADR/RFC, CBOR против JSON, ownership ключа, энтропия, secure boot, ratification MRM.
3. Плоский owned device IR по ADR-022 V3.0, без полного driver graph.
4. Блочный доступ и append-only record log с CRC, без VFS/inode/POSIX-first файловой системы.
5. Identity и подписанная state continuity.
6. Capability ownership и единый owner ресурсов после нового ADR.
7. IPC и service framework.
8. Сетевой framework: кадры в ядре, протоколы в userspace.
9. Tiered memory при наличии второго backend и аппаратных предусловий.
10. SMP как терминальный пункт, не критический путь.

Файловая система как commodity не является целью. Для continuity необходим доказуемый постоянный лог. Полный RFC-014 graph, IOMMU, PM, generic DriverManager и ACPI остаются припаркованными до выполнения условий ревивизии.

Пять решений требуют явной ратификации: отделение secure boot; record log вместо FS; только V3.0 device IR; ратификация memory model; выбор источника энтропии.

## 6. Кремний и визуал

**Уточнение владельца 2026-11-30:** первое продуктовое устройство и daily-driver — **teXet TB-176FL (RK2906, Cortex-A8 r3p2, ARMv7-A, E Ink 600×800)**. RK3568 становится вторичной AArch64 diagnostic/bring-up платформой.

В sibling-проекте `texet-tb176fl` уже принят ADR-0013 о Vivanta как базе; его minimal bare-metal kernel загружался на физическом устройстве, а panel drive был зафиксирован 2026-11-10. Vivanta должна переиспользовать measured handover и существующие portable `no_std` E Ink/document/reader crates, но сама на книге ещё не загружалась. Первый продуктовый визуал — существующий E Ink path на TB-176FL, а не новый virtio-gpu/HDMI path. Подробности и гейты: `docs/hardware/texet-tb176fl/README.md`.

Это требует настоящей реализации `arch-armv7a`, а не только portable-base compile gate. Отсутствие DTB и неподтверждённый GIC base являются явными входными ограничениями. Гонка планировщика, COW и lifecycle остаются обязательной ступенью 0; смена приоритета железа не разрешает переносить нестабильный scheduler без фикса.

## 7. План действий и приёмка

Волна 0 ограничена Git, CI, отчётом, branch protection и архивом. Волны 1–4 последовательно закрывают честные гейты, гонку, memory/lifecycle и silicon. Волна 5 меняет toolchain. Волна 6 добавляет визуал.

Для Волны 0: только fast-forward push; без force, без изменения кода ядра, toolchain и массового форматирования. Скрипты проходят syntax/exec-bit checks; новый GitHub Actions run зелёный по базовым jobs; защита включается только после этого; архив создаётся из опубликованного commit и содержит план, отчёт, review brief и SHA-256 manifest.
