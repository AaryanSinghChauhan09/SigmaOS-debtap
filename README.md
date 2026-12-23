# SigmaOS-debtap

Dependency analysis and visualization. Inspired by Arch Linux `debtap`.

## Overview

`sigmaos-debtap` analyzes package dependencies and provides insights into the package management system. It can show dependency trees, find circular dependencies, identify orphaned packages, and explain why packages are installed.

## Features

- **Dependency analysis**: Analyze package dependencies and reverse dependencies
- **Dependency tree**: Visualize dependency hierarchy
- **Circular detection**: Find circular dependencies
- **Orphan detection**: Identify packages with no reverse dependencies
- **Why analysis**: Explain why a package is installed
- **What-if analysis**: Show impact of removing a package

## Installation

```bash
./tools-sigmaos.sh install
```

## Commands

`sigmaos-debtap` — DEB to Arch package converter.

- `convert/build/install`

## What's next

- Declared next milestone: Integration with sigmaos-pkg-solver
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — declared dependency
- [SigmaOS-pkg-solver](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-solver) — declared dependency
