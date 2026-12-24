# SigmaOS-coreutils Component Wiki

Core utilities suite dispatcher for SigmaOS — busybox-style multicall resolving sigmaos-<applet> binaries on PATH

## Overview

SigmaOS-coreutils is a SigmaOS component. **Language:** rust · **Tier:** 1

**Provides:** `sigmaos-coreutils`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** Implemented

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Debian-Track Readiness (Debian/Mint-style stability)

Core utilities are the foundation of any Debian-track installed system:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-coreutils`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] Coreutils behave identically to Debian `coreutils` on trixie (exit codes, stdout/stderr, `--help` output).

## Maintenance & R&D (Debian-like stability)

- Track Debian `coreutils` stable releases and backport safe utility semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every coreutils command/flag vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run coreutils tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible binary builds (deterministic timestamps, embedded build IDs) for bit-identical utilities across rebuilds.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
