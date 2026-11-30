# teXet TB-176FL — первое продуктовое устройство Vivanta

**Решение владельца (2026-11-30):** teXet TB-176FL — первое реальное устройство и целевой daily-driver Vivanta. RK3568 остаётся вторичной AArch64 diagnostic/bring-up платформой, но больше не определяет первый визуал или продуктовый критический путь.

## 1. Почему это устройство

| Свойство | Значение | Статус |
|---|---|---|
| SoC / CPU | Rockchip RK2906, один Cortex-A8 r3p2, ARMv7-A | Подтверждено маркировкой и live `/proc/cpuinfo` в проекте устройства |
| RAM | 256 MiB физически; 190 MiB доступного kernel window | Подтверждено проектом устройства |
| Дисплей | E Ink ED060SCET1, 600×800, 4 bpp, parallel EBC | Подтверждено; успешный panel drive зафиксирован 2026-11-10 |
| Носитель | Micron NAND 4 GB | Подтверждено; bare-metal NAND driver ещё не готов |
| Загрузка | Factory loader, handover `0x60408000` | Собственный minimal bare-metal kernel уже загружался на устройстве |
| Консоль | UART1, 115200 8N1 | Подтверждено |

Это первый путь, где одновременно существуют реальное устройство, подтверждённый boot, измеренная карта памяти/MMIO и прикладной E Ink/reader stack. Поэтому он информативнее для продукта, чем восстановление RK3568 и создание HDMI-консоли с нуля.

## 2. Что уже принято между проектами

В sibling-проекте `texet-tb176fl` принят **ADR-0013: The firmware starts from Vivanta's base; the TB-176FL becomes a platform target** (2026-11-09):

- Vivanta предоставляет kernel base, memory/process model и boot handover.
- `texet-tb176fl` сохраняет E Ink, document engine, reader UI, исследования и hardware evidence.
- `arch-armv7a` в Vivanta должен быть разморожен и реализован; одной portable-base сборки недостаточно.
- E Ink stack уже разделён на переносимые `no_std` crates и должен быть **переиспользован**, а не переписан.

Источник истины по handover — `docs/board/HANDOVER-TABLE.md` и `crates/platform-rk29/src/handover.rs` в проекте устройства. Копии адресов в Vivanta должны ссылаться на evidence ID; RK2918-derived адреса нельзя молча считать RK2906-фактами.

## 3. Граница репозиториев

**Vivanta:** `arch-armv7a`, exceptions/VBAR, CPACR/FPEXC, MMU, IRQ/timer, `platform-tb176fl`, scheduler/process integration, portable BootInfo, storage/identity primitives.

**texet-tb176fl:** EBC/waveform/panel power, compositor, document formats, reader state/application, UI model/render, calibration, factory-firmware evidence и безопасные board-image/flashing gates.

Два существующих ядра не объединяются механически. Minimal kernel устройства — работающий reference implementation и источник проверенных boot sequences; целевой системный kernel — Vivanta. До завершения порта проект устройства остаётся независимо загружаемым и тестируемым.

## 4. Порядок интеграции

### T0 — безопасный контракт и воспроизводимый baseline

1. Зафиксировать текущий known-good commit и board image проекта устройства, включая успешный panel-drive capture.
2. Перенести handover как данные с evidence labels: RAM `0x60000000`, load address `0x60408000`, EBC `0x10114000` (16 KiB, IRQ 47), UART1 `0x20060000` (IRQ 67), NANDC `0x10500000` (16 KiB).
3. Явно сохранить `dtb = None`, `cpu_count = 1`, `interrupt_controller = None`: GIC base на устройстве не измерен.
4. Не выполнять destructive flashing из Vivanta. Board image создаётся только штатным `scripts/build-board-image.sh` проекта устройства и проходит его preflight/read-back правила.

### T1 — ARMv7-A execution base

1. Разморозить `arch-armv7a` отдельным ADR/изменением roadmap.
2. Реализовать reset/vector path, VBAR, ARM exception frames, CPSR interrupt masking, CPACR + FPEXC и architecture ABI.
3. Сначала QEMU `realview-pb-a8` как core-level proxy, затем UART trace на TB-176FL. QEMU не доказывает RK2906 MMU/peripheral correctness.
4. Гейты: `[ARMV7] vectors+VBAR PASS`, `[ARMV7] VFP PASS`, `[TB176FL] kernel_main PASS` по реальному UART-логу.

### T2 — memory, interrupts и scheduler

1. Адаптировать PMM к вложенным reserved regions и framebuffer/waveform windows; framebuffer RAM не должна попасть в PMM.
2. Реализовать ARMv7 VMM/EL0 только после измеренного MMU/exception baseline.
3. Получить GIC evidence на устройстве; до этого не подставлять RK2918 distributor base.
4. Закрыть существующую scheduler race на AArch64 до переноса scheduler semantics на ARMv7; не создавать второй вариант гонки.

### T3 — первый E Ink визуал на Vivanta

1. Подключить существующие `eink-*`, `ui-*`, `reader-*` crates через узкие seams, без desktop/Tauri-зависимости в firmware.
2. Воспроизвести known-good register/waveform path; отдельно проверять VCOM probe и panel-drive policy.
3. Гейты: `[DISPLAY] EBC frame done`, затем фотографический/визуальный контроль стекла и отсутствие недопустимого ghosting.
4. Это заменяет virtio-gpu как **первый продуктовый визуал**. QEMU framebuffer остаётся optional developer tool, не блокером устройства.

### T4 — daily-driver

Минимум для ежедневного чтения, а не абстрактная полноценная ОС:

- надёжный boot и возврат в factory/recovery path;
- полноценный page turn, навигация и шрифты;
- устойчивый panel refresh и безопасное power management;
- NAND read path для книг и append-only persistent state для позиции/закладок;
- recovery после повреждённой записи;
- touch и кнопки;
- измеренное энергопотребление и приемлемое время отклика.

Wi-Fi, общий network stack, SMP и универсальная POSIX FS не блокируют первый daily-driver. RTL8188EUS/USB networking идут после стабильного локального reader.

## 5. Немедленные ограничения

- Не объявлять Vivanta загруженной на книге до UART-лога именно Vivanta `kernel_main`.
- Не считать успешный minimal-kernel boot доказательством Vivanta ARMv7 support.
- Не копировать vendor blobs и не менять originals.
- Не связывать board image вручную: неверный link base даёт молчаливый hang.
- Не объединять репозитории и не удалять самостоятельный build/test loop проекта устройства.
- Гонка планировщика, COW и lifecycle остаются ступенью 0; смена hardware priority их не отменяет.
