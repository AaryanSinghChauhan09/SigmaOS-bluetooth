# SigmaOS-bluetooth — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `Scaffold`

## 1. Current Working Status

- **Description:** Bluetooth component for SigmaOS — currently a minimal scaffold; see STATUS.md for maturity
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

- **Declared maturity:** `Scaffold`
- **Test evidence:** cargo test
- Implement the declared `[contract] provides` surface with real, tested code — no placeholders (see AGENTS.md).
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
