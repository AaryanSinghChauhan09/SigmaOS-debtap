# SigmaOS-debtap — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-debtap` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Dependency analysis and visualization. Analyze package dependencies, find circular dependencies, identify orphans, and explain package relationships. Inspired by Arch Linux debtap.
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `sigmaos-debtap` · Version `0.1.0` · Kind `package_manager` · Category `sigmaos`
- **Declared Maturity:** `Stable` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Shell script syntax validated
- **Next Milestone:** Integration with sigmaos-pkg-solver
- **Primary Language & Build:** `Shell / Config` (no build manifest)
- **Codebase Footprint:** 2 source file(s), 73 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-debtap.git` · Last Commit: `0fa7d11 (2026-12-09) docs: refresh AI-AGENT-STATUS.md (generated status, connections, agent rules)` · Dirty Paths: 1

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `package_manager`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (2, 2 unresolved):**
- `sigmaos-pacman` -> **UNRESOLVED** (no matching sibling repo `sigmaos-pacman` found in `sigmaos-work/`)
- `sigmaos-pkg-solver` -> **UNRESOLVED** (no matching sibling repo `sigmaos-pkg-solver` found in `sigmaos-work/`)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Run `bash -n` on every shell script and enforce `set -euo pipefail`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Package Management, Build Systems & ISO/Installer)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** pacman & libalpm (atomic package transactions & lockfiles); Nix & Cargo (reproducible, content-addressed build graphs); archiso & Calamares (live-ISO pipelines & defensive installers).

- Guard all destructive disk/package operations behind explicit `--dry-run` / confirmation checks and transaction lockfiles.
- Verify cryptographic signatures/checksums before extracting or installing artifacts; fail closed on mismatch.
- Keep builds reproducible and chroot-clean without relying on host-mutable global state.
- Validate shell pipelines with `bash -n`, `set -euo pipefail`, and QEMU/container smoke tests where applicable.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Resolve or implement the 2 unresolved `depends_on` sibling reference(s) and verify via `./tools-sigmaos.sh check`.
- [ ] Deliver declared next milestone: Integration with sigmaos-pkg-solver.

### 4.2 Architecture & Feature Roadmap (Package Management, Build Systems & ISO/Installer)

1. Implement atomic, lockfile-guarded transactions with pre/post-transaction hooks and rollback snapshots (pacman/Nix pattern).
2. Enforce cryptographic signature + SHA-256/BLAKE3 manifest verification across all build and install pipelines.
3. Wire reproducible chroot/container builds and QEMU boot/install smoke tests into CI.

## Debian-Edition Readiness

SigmaOS ships two base tracks (Arch pacman / Debian trixie apt). Debian-track obligations for this component:

- [ ] `.deb` packaging: lintian-clean build (component `build-deb.sh` or the
      `SigmaOS-pkgs-deb` `trixie-sigmaos` overlay) with a
      `dpkg-parsechangelog`-valid `debian/changelog`.
- [ ] Debian-track semantics: match the reference tool's Debian behavior
      (config paths, exit codes, systemd units). If consumed by the live
      image, add it via `SigmaOS-ISO/iso/debian-live` package lists or `includes.chroot`
      and verify through the `debian-installer-e2e` / `debian-live-build`
      gates rather than the Arch ISO path.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Stable`
- **Next milestone:** Integration with sigmaos-pkg-solver
- **Test evidence:** Shell script syntax validated
- Declared next milestone: Integration with sigmaos-pkg-solver
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
