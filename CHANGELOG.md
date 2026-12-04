# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0]

### Added

- First release of `axes`, split out of [`vai`](https://github.com/binado/vai) 0.2.0, which becomes a runner only. `axes` keeps the expander: the optional TOML or JSON file (including standard input and process substitution), `%{file:pattern}` and `%{a,b,c}` placeholders, `-s loop|matrix`, shell-quoted printing, and `--check`.

### Changed

- **Breaking (from vai):** `--json` prints JSON Lines, one array of strings per command, instead of one JSON array of arrays. It is the format `vai` reads.

### Removed

- **Breaking (from vai):** everything about running commands: `-j/--jobs`, `--keep-going`, `--progress`, `--log-dir`, `$VAI_LOG_DIR` and `-n`. Pipe the output to `vai`, `sh` or GNU `parallel` instead.
