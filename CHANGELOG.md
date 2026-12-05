# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/sunsided/hardware-commands/compare/v0.1.1...v0.1.2) - 2026-12-05

## [0.1.1](https://github.com/sunsided/hardware-commands/compare/v0.1.0...v0.1.1) - 2026-12-05

### Changed

- Crate keywords now describe the crate (`embedded`, `no-std`, `driver`,
  `commands`, `opcode`) in place of the crate names `hardware-registers`
  and `embedded-hal`.

## [0.1.0](https://github.com/sunsided/hardware-commands/releases/tag/v0.1.0) - 2026-12-05

### Added

- `Command`: an opcode; parameters, if any, are encoded with `hardware_registers::ToBits`.
- `Query`: a command with a response, decoded with `hardware_registers::TryFromBits` from a
  word, an array or a slice.
- `Parameters`: byte encoding of parameters of any length into a caller buffer, implemented for
  every `ToBits<Target = [u8; N]>` type and for `[u8]`, with the `BufferTooSmall` error.
