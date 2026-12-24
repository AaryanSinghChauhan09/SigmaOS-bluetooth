# SigmaOS-bluetooth — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `Scaffold`

## 1. Current Working Status

- **Description:** Bluetooth control CLI for SigmaOS over org.bluez D-Bus — devices/info/power/pairable/discoverable/scan/pair/connect/disconnect/remove
- **Category / Domain:** `system` (Networking, IPC & Protocols)
- **Primary Language:** `Rust` · **Source Files:** 1 (55 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** None declared
- **Depends On:** SigmaOS-system

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-bluetooth-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** NetworkManager, systemd-networkd, iproute2, OpenBSD pf, WireGuard, Redox scheme IPC, D-Bus.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Agent/pairing bonding flow with PIN/passkey callbacks, GATT profiles, battery/UUID detail views
- **Test evidence:** 4 AAA unit tests; clippy/fmt clean; live org.bluez verified (adapter props + managed objects on real hci0); mutating ops gated by rfkill/polkit as expected
- Declared next milestone: Agent/pairing bonding flow with PIN/passkey callbacks, GATT profiles, battery/UUID detail views
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
