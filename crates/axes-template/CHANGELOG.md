# Changelog

All notable changes to this crate will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0]

### Added

- First release of `axes-template`, renamed from `vai-template` 0.2.0 of [`vai`](https://github.com/binado/vai). Loads a TOML or JSON document with `load_config` (behind the default `load` feature), parses `%{...}` placeholders into a `Template`, and expands it with `Expander` and a `Strategy` into rows of words.
