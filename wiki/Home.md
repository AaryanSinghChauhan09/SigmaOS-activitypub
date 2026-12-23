# SigmaOS-activitypub

This repository is currently a minimal no_std component identity scaffold. Its library exposes a Component named SigmaOS-activitypub.

## Overview

`SigmaOS-activitypub` — Provides ActivityPub protocol implementation for federated social networking, including actors, activities, objects, and federation with other servers. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-activitypub` provides ActivityPub federated social networking implementation used by Debian-track networking flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-activitypub`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] activitypub interoperates with Debian `activitypub` federation stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian federation/tooling stable releases and backport safe ActivityPub semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every activitypub command vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run activitypub tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible federation-fixture output for deterministic social-networking testing.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
