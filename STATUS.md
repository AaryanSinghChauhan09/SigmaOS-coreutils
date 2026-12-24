# SigmaOS-coreutils — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `Scaffold`

## 1. Current Working Status

- **Description:** Core utilities suite dispatcher for SigmaOS — busybox-style multicall resolving sigmaos-<applet> binaries on PATH
- **Category / Domain:** `system` (CLI Utilities, Coreutils, Developer Tools & Libraries)
- **Primary Language:** `Rust` · **Source Files:** 1 (55 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** sigmaos-coreutils
- **Depends On:** None declared

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-coreutils-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

## 4. Debian-Track Readiness (Debian/Mint-style stability)

Core utilities are the foundation of any Debian-track installed system:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-coreutils`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] Coreutils behave identically to Debian `coreutils` on trixie (exit codes, stdout/stderr, `--help` output).

## 5. Maintenance & R&D (Debian-like stability)

- Track Debian `coreutils` stable releases and backport safe utility semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every coreutils command/flag vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run coreutils tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible binary builds (deterministic timestamps, embedded build IDs) for bit-identical utilities across rebuilds.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Applet registry table with --help passthrough, shell-completion generation, ISO bundling of the sigmaos-* applet set
- **Test evidence:** 4 AAA unit tests (exec-bit detection, applet resolution, PATH scanning/dedup, usage); clippy/fmt clean; dispatch smoke-tested
- Declared next milestone: Applet registry table with --help passthrough, shell-completion generation, ISO bundling of the sigmaos-* applet set
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
