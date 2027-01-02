# SigmaOS-bluetooth — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Networking, IPC & Protocols · **Maturity:** `Implemented`

## 1. Current State & Contract

- **Description:** Bluetooth control CLI for SigmaOS over org.bluez D-Bus — devices/info/power/pairable/discoverable/scan/pair/connect/disconnect/remove
- **Language / Scope:** `Rust` (1 source files, 454 non-empty LOC, 0 test files)
- **Provides:** `bluetooth-control`, `bluez-dbus`, `bluetooth-scan`, `bluetooth-pair`, `bluetooth-connect`
- **Depends On:** `SigmaOS-system`
- **Test Evidence:** 4 AAA unit tests; clippy/fmt clean; live org.bluez verified (adapter props + managed objects on real hci0); mutating ops gated by rfkill/polkit as expected

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-bluetooth` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** NetworkManager, systemd-networkd, iproute2, OpenBSD pf, WireGuard, Redox scheme IPC, D-Bus.
- **Debian / Stable Baseline:** Debian `NetworkManager` / `systemd-networkd` / `iproute2` / `nftables` clean separation
- **Cross-Distro Inspiration:** Linux Mint zero-config Wi-Fi/Bluetooth tray UX and Kali unprivileged/bounded packet-capture & network-audit diagnostics
- **Domain Engineering Rule:** Bound timeouts and buffers; validate IPv4/IPv6/URLs strictly and redact credentials from logs.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Agent/pairing bonding flow with PIN/passkey callbacks, GATT profiles, battery/UUID detail views

### Phase 2 — Open-Source OS Parity & Hardening
- Cover protocol/config parsing and timeout/malformed-packet failure paths with offline unit tests.
- Verify `--json` status output and deterministic exit codes.
- Document swappable network/firewall backend contracts.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
