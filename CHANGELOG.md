# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.1](https://github.com/binado/axes/compare/v0.2.0...v0.2.1) - 2026-12-09

### Other

- configure lints in the workspace manifest ([#4](https://github.com/binado/axes/pull/4))

## [0.2.0](https://github.com/binado/axes/compare/v0.1.0...v0.2.0) - 2026-12-04

### Added

- [**breaking**] index notation (%i{...}) replaces -s loop|matrix ([#2](https://github.com/binado/axes/pull/2))

### Changed

- **Breaking:** placeholders take an optional one-letter index, as in `%i{a,b}` and `%j{file:target/*}`. The same index pairs placeholders by captured keys (inline lists by position), and different indices cross, the last varying fastest. Two or more varying placeholders must all have an index. `%%i{` is a literal `%i{`.

### Added

- `-o/--order INDICES` sets the order indices are crossed in, outermost first, as in `-o ji`.

### Removed

- **Breaking:** `-s/--strategy loop|matrix`; give the placeholders the same index to pair them, or different indices to cross them.

## [0.1.0]

### Added

- First release of `axes`, split out of [`vai`](https://github.com/binado/vai) 0.2.0, which becomes a runner only. `axes` keeps the expander: the optional TOML or JSON file (including standard input and process substitution), `%{file:pattern}` and `%{a,b,c}` placeholders, `-s loop|matrix`, shell-quoted printing, and `--check`.

### Changed

- **Breaking (from vai):** `--json` prints JSON Lines, one array of strings per command, instead of one JSON array of arrays. It is the format `vai` reads.

### Removed

- **Breaking (from vai):** everything about running commands: `-j/--jobs`, `--keep-going`, `--progress`, `--log-dir`, `$VAI_LOG_DIR` and `-n`. Pipe the output to `vai`, `sh` or GNU `parallel` instead.
