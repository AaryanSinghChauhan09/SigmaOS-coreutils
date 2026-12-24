# SigmaOS-coreutils Wiki

Welcome to the SigmaOS-coreutils documentation.

Core utilities suite dispatcher for SigmaOS — busybox-style multicall resolving sigmaos-<applet> binaries on PATH.

## Pages

- [coreutils_Wiki](coreutils_Wiki.md)

## Quick links

- [README](../README.md) — quick-start and usage
- [COMPONENT.toml](../COMPONENT.toml) — SigmaOS component metadata
- [STATUS.md](../STATUS.md) — component status and agent notes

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
