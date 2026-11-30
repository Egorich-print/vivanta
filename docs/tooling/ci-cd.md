# CI/CD

## Entry points

| Environment | Entry point | Purpose |
|---|---|---|
| Local full gate | `tools/gate.sh` | Delegates to `vivanta-boot/tools/ci-local.sh` |
| GitHub Actions | `.github/workflows/ci.yml` | Required checks, QEMU artifact boot, RPi image |
| Jenkins | `Jenkinsfile` → `tools/gate.sh` | Repository-owned gate and release hook |
| Navigation check | `python3 tools/inventory.py --check` | Detects a stale file inventory |

## GitHub jobs

| Job | What it checks | Merge status |
|---|---|---|
| `lint` | rustfmt, shell/Python syntax, executable bits | Required |
| `test` | Native host tests through `tools/host-test.sh` | Required |
| `clippy` | Builds EL0 userland, then denies Clippy correctness findings | Required |
| `build` | EL0 image, workspace check, standalone QEMU target, ARMv7 portable base | Required |
| `qemu` | Boots the QEMU artifact and checks the serial marker matrix | Advisory until the scheduler race is closed |
| `image` | Builds the RPi3B+ SD image | Informational |

`main` is protected, requires an up-to-date branch and the four checks above, and rejects force-pushes. Changes normally arrive through pull requests.

## Local commands

```bash
# Repository-level entry point used by Jenkins
./tools/gate.sh

# Kernel pipeline directly
cd vivanta-boot
./tools/ci-local.sh

# Individual fast checks
./tools/host-test.sh
./tools/build-user-init.sh
cargo clippy --workspace --target aarch64-unknown-none -- -D clippy::correctness

# Navigation inventory
cd ..
python3 tools/inventory.py --check
```

A full local gate includes QEMU and may require emulator/image tooling. Build runnable targets individually: a bare `cargo build --workspace` unifies `spec-table-desc` into the QEMU artifact and hangs it at MMU enable. `cargo check --workspace` is valid and is part of CI.

## Release and asset hygiene

The deleted `.github/workflows/release.yml` must not be documented as an active path. Jenkins owns the release hook.

The GitHub `assets` prerelease stores third-party Raspberry Pi boot firmware for reproducible CI image builds. It is **not a Vivanta release** and must not be presented as one.

`v0.1.0-alpha` is a historical QEMU/RPi snapshot. Its RK3568 binary is a diagnostic adapter, not a kernel, and none of its physical-board images constitute current hardware validation.

## Evidence rules

- A successful `clippy` job includes building the otherwise-gitignored `user-init.elf`.
- A green required-check set does not prove the QEMU race is fixed while `qemu` is advisory.
- A built RPi image is not evidence that it booted on a Raspberry Pi.
- A sibling teXet kernel boot is not evidence that Vivanta booted on the book.
- CI statistics from September remain in historical audits; the public README does not present them as current measurements.
