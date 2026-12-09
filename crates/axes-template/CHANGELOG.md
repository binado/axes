# Changelog

All notable changes to this crate will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.1](https://github.com/binado/axes/compare/axes-template-v0.2.0...axes-template-v0.2.1) - 2026-12-09

### Other

- configure lints in the workspace manifest ([#4](https://github.com/binado/axes/pull/4))

## [0.2.0](https://github.com/binado/axes/compare/axes-template-v0.1.0...axes-template-v0.2.0) - 2026-12-04

### Added

- [**breaking**] index notation (%i{...}) replaces -s loop|matrix ([#2](https://github.com/binado/axes/pull/2))

### Changed

- **Breaking:** placeholders take an optional one-letter index, as in `%i{a,b}` and `%j{file:target/*}`. Placeholders with the same index pair by captured keys (inline lists by position) and different indices cross, the last varying fastest. `Expander::order` takes an `Order` (parsed from text such as `ji`) to reorder the indices. `%%i{` is a literal `%i{`.
- **Breaking:** `ExpandError::StrategyRequired`, `LoopMismatch` and `MatrixTooLarge` are now `IndexRequired`, `IndexMismatch` and `TooLarge`; `OrderMismatch` and `OrderError` are new. Expand errors write placeholders whole, index included.

### Removed

- **Breaking:** `Strategy` and `Expander::strategy`; give placeholders indices instead.

## [0.1.0]

### Added

- First release of `axes-template`, renamed from `vai-template` 0.2.0 of [`vai`](https://github.com/binado/vai). Loads a TOML or JSON document with `load_config` (behind the default `load` feature), parses `%{...}` placeholders into a `Template`, and expands it with `Expander` and a `Strategy` into rows of words.
