# SigmaOS-bar-widgets

A Rust model for organizing status-bar widgets. It provides BarWidget values with position, visibility, enabled state, interaction metadata, and string configuration, plus a BarWidgetsManager for registration, filtering, moving, ordering, and removal.

## Overview

`SigmaOS-bar-widgets` — A Rust model for organizing status-bar widgets. It provides BarWidget values with position, visibility, enabled state, interaction metadata, and string configuration, plus a BarWidgetsManager for registration, filtering, moving, ordering, and removal. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
