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
