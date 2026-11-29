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

## Usage

```bash
# Analyze package dependencies
sigmaos-debtap analyze firefox

# Show dependency tree
sigmaos-debtap tree firefox

# Find circular dependencies
sigmaos-debtap circular

# Find orphaned packages
sigmaos-debtap orphans

# Explain why package is installed
sigmaos-debtap why python

# Show removal impact
sigmaos-debtap whatif firefox
```

## Commands

| Command | Description |
|---------|-------------|
| `analyze` | Analyze package dependencies |
| `tree` | Show dependency tree |
| `circular` | Find circular dependencies |
| `orphans` | Find orphaned packages |
| `why` | Explain why a package is installed |
| `whatif` | Show what would happen if package is removed |

## See Also

- [SigmaOS-pkg-solver](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-solver) - Package solver
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) - Pacman wrapper
- [SigmaOS-pacman-contrib](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman-contrib) - pacman-contrib utilities
