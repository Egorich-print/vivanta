# Миссия 2026-12 — правда, гонка, владение, teardown

> **Статус:** исполняемый план ближайшего фронта. Тестирование на реальном железе не выполняется; проверки — QEMU AArch64 и host-тесты. Код готовится к ARMv7/TB-176FL, но никаких заявлений о кремнии не делается. Долгосрочная карта — [long-term-ladder.md](../long-term-ladder.md).

## 0. Цель и границы

Ближайший фронт закрывает Stage 0 из [ROADMAP.md](../../../ROADMAP.md) настолько, чтобы ADR-040 можно было начинать без лжи:

1. **Гейты не врут.** Точные предикаты, обязательный terminal marker, отсутствие вакуумного PASS.
2. **Гонка планировщика.** Причинный failpoint, закрытое primary timer-окно, серия чистых прогонов; CI-флип — только после N=30.
3. **COW ownership.** Refcount и владелец кадра корректны под churn.
4. **Lifecycle.** Один teardown для `waitpid`/`kill`/`execve`/reaper; AS-слоты не текут.
5. **Hardware-ready.** ARMv7 execution skeleton, linker stacks, FP/SIMD preamble, platform stub; только build-гейты.

**Не входит:** реальное железо, SMP, IPC, ФС, квоты, vCPU, снапшоты, телефон.

## 1. Порядок

| Волна | Работа | Почему здесь | Параллельность |
|---|---|---|---|
| **W0** | Честные гейты | Нельзя проверять фикс гейтом, который врёт | Одна ветка, `lib.rs` + `qemu-gates.sh` |
| **W1** | Гонка планировщика | P0-блокер, уже есть failpoint и reproducer | `scheduler/mod.rs` — один писатель |
| **W2** | COW ownership | Следующий P0; трогает `vmm/address_space.rs` | Только после W1 |
| **W3** | Lifecycle teardown | Общий `S-AS`/`S-PROC`; зависит от W2 | Только после W2 |
| **W4** | Hardware-ready | Другие файлы, можно вести параллельно W1–W3 | `arch-armv7a`, `target-*`, `platform-*` |
| **W5** | Ledger readiness | ADR-040 phase 0; без квот | После W1–W3 |

Правило сериализации: `kernel/src/scheduler/mod.rs`, `kernel/src/lib.rs`, `kernel/src/vmm/address_space.rs`, `kernel/src/syscall/process.rs` — по одному писателю на волну. W4 не трогает эти файлы.

## 2. W0 — честные гейты

**Что сделать.**

- Новый `kernel/src/gate.rs`: счётчики проверок/провалов, `check(name, condition)` с паникой на ложном условии, `summary()`. Маркер печатается только после проверки.
- `qemu-gates.sh`: точный предикат для `[G4]` (сейчас `grep -qF` принимает `running_count=10` за `running_count=1`); terminal marker обязателен; отдельный FAIL, если terminal не достигнут.
- `lib.rs`: `[G4]` печатать после `assert_eq!` или печатать точное значение и падать до маркера.
- `verify.rs`: `verify_pmm` не должен быть тавтологией; добавить сверку битмапа с `allocated_count`.
- `vmm/mapping.rs`: `MappingSet::len()` должен совпадать с числом непустых слотов; host-тест.
- `verify_hardware_consistency`: добавить проверку PA (`m.pa_of(va) == desc & ADDR_MASK`), если она ещё не входит.

**Гейт.** Host-тесты зелёные; QEMU-матрица зелёная; негативный контроль (испорченное утверждение) валит гейт.

## 3. W1 — гонка планировщика

**Текущий baseline (2026-12-02).** `race-harness.sh control 1` — clean 1/1; `race-harness.sh fire 1` — воспроизведение 1/1 (`VIVANTA EXCEPTION`, `CPU halted`, ESR `0x02000000`). Failpoint F3 сейчас вызывает `schedule_tick()` + `maybe_reschedule()` безусловно после resume-side `enable_interrupts()`, то есть доказывает следствие, а не причину.

**Шаг 1 — причинный замер и primary timer-окно.**

- Добавить `interrupts_enabled()` в `arch-api` и `arch-aarch64` (чтение PSTATE.I).
- В `yield_now_with` считать `resume_in_frame` для `frame != 0`; F3 инжектировать только при `frame != 0 && interrupts_enabled()`.
- На resume включать IRQ только при `frame == 0`; при `frame != 0` оставить маску до эпилога (`mem::forget` guard сохраняется).
- `failpoint::report()` печатает `resume_in_frame`; harness проверяет, что окно действительно исполнялось.

**Результат (2026-12-02).** Control clean 5/5; fire clean 5/5; `resume_in_frame` 46/48; `nested_entries=0`; QEMU 10/10; host 28/28. Причинный failpoint больше не срабатывает, потому что условия «живой frame + IRQs unmasked» нет. Timer-resume окно закрыто; syscall/exit — шаг 2.

**Шаг 2 — syscall/exit-пути (следующая волна).** Ввести per-thread `frame_live`/IRQ-состояние в `Thread` и сохранять/восстанавливать его при switch; либо `IN_IRQ_EPILOGUE`-счётчик в диспетчере с корректным per-thread сохранением. Проверить F3/F5; не менять семантику преемпции. `thread_exit` resume-путь обработать отдельно.

**Шаг 3 — сделать QEMU blocking.** Только после N=30 последовательных зелёных прогонов с новыми предикатами; branch protection уже включена.

**Гейт.** `race-harness.sh control 5` — 5/5 clean; `race-harness.sh fire 5` — 5/5 clean, `resume_in_frame > 0`, `nested_entries=0`; `qemu-gates.sh` — 10/10; ни одного `EXCEPTION`.

## 4. W2 — COW ownership

**Что сделать.** Заменить реестр `cow_refcount.rs` владением кадра в `mapping.rs`/`address_space.rs` по ADR-034: `frame_owner`, `duplicate_as`, `revoke`, удаление отдельного реестра. Проверить fork/COW/teardown на churn.

**Гейт.** `[COW]` break+isolation; `[E2E]` дельты нулевые; 70 create/reap; PMM `free_count` возвращается к baseline.

## 5. W3 — Lifecycle teardown

**Что сделать.** Один `release_task`: адресное пространство, mappings, kernel stack, слот process table, wait queue, signals. `waitpid`, `sys_kill`, reaper и `execve` используют один путь. `execve` транзакционен: старый образ жив до успешной загрузки нового.

**Гейт.** `[KILL]` SIGKILL→Zombie + SIGCHLD; `[FORK-EL0]` round-trip и child teardown; 70 create/reap без роста AS-слотов; неудачный `execve` сохраняет старый образ.

## 6. W4 — Hardware-ready

**Что сделать.** `arch-armv7a`: reset/VBAR, CPSR masking, CPACR/FPEXC, exception context, target skeleton. Linker stacks 16→256 KiB по платформе. FP/SIMD преамбула для каждого target. `platform-tb176fl` stub с evidence labels: RAM `0x60000000`, load `0x60408000`, EBC `0x10114000` (IRQ 47), UART1 `0x20060000` (IRQ 67), NANDC `0x10500000`, `dtb = None`, `cpu_count = 1`, `interrupt_controller = None`.

**Гейт.** `tools/armv7-portability.sh`; сборка ARMv7; QEMU `realview-pb-a8` как core-level proxy. Никакого `[TB176FL] kernel_main` без UART-лога.

## 7. W5 — Ledger readiness

**Что сделать.** После W1–W3: `kernel/src/resource/` — per-task ledger: CPU ticks, switches, memory charge, I/O wait. Только учёт и read-only метрики; никаких квот и политики. Это ADR-040 phase 0.

**Гейт.** Суммы CPU сходятся с wall clock; memory charge совпадает с owned pages; метрики монотонны; policy отсутствует.

## 8. Первый фронт (выполнен)

Выполнены W0 в части `[G4]` и W1 шаг 1: причинный failpoint + условный unmask для timer-resume. Baseline до правки: control clean 1/1, fire reproduced 1/1. Результат после: control 5/5 clean, fire 5/5 clean, `resume_in_frame` 46/48, `nested_entries=0`, QEMU 10/10, host 28/28. Попутно исправлен harness: `[G4]` больше не используется как regex (иначе `[G4]` — character class, и каждый чистый прогон ждал полный 300-секундный deadline). Syscall/exit-пути остаются шагом 2; heisenfix не допускался.

## 9. Команды приёмки

```bash
cd vivanta-boot
./tools/host-test.sh
./tools/qemu-gates.sh
./tools/race-harness.sh control 5
./tools/race-harness.sh fire 5
```

Результаты записываются в отчёт волны. CI-флип QEMU — только после N=30.

## 10. Риски и откат

- **Timer-окно не единственное.** Syscall/exit resume могут дать тот же класс; после шага 1 это отдельная волна с per-thread состоянием, а не откат.
- **COW-рефактор трогает AS.** Один писатель, только после W1.
- **Гейты могут сломать CI.** Сначала локальные host/QEMU, потом коммит.
- **Hardware-ready код дрейфует.** Никаких claim без UART; evidence labels обязательны.
- **Откат.** Условный unmask откатывается отдельным коммитом; failpoint-инструментация и точные предикаты остаются.

## 11. Владение файлами

| ID | Файлы | Правило |
|---|---|---|
| S-SCHED | `kernel/src/scheduler/mod.rs` | Один писатель на волну |
| S-LIB | `kernel/src/lib.rs` | Только агент гейтов |
| S-AS | `kernel/src/vmm/address_space.rs` | Один писатель; W2/W3 последовательно |
| S-PROC | `kernel/src/syscall/process.rs` | W3 целиком |
| S-ARCH | `arch-aarch64/src/{vectors,dispatcher,user}.rs` | W1 шаг 2 |
| S-CI | `tools/qemu-gates.sh`, `.github/workflows/` | W0; флип только после N=30 |

## 12. Что после этого фронта

W2 → W3 → W4 → W5, затем ADR-040 фазы 1–5: память, CPU, I/O, домены ёмкости, freeze. Только после ledger и teardown имеют смысл квоты; только после R1 — физические заявления.
