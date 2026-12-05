# Hardware commands

[![Crates.io](https://img.shields.io/crates/v/hardware-commands)](https://crates.io/crates/hardware-commands)
[![Docs](https://docs.rs/hardware-commands/badge.svg)](https://docs.rs/hardware-commands/)
[![License](https://img.shields.io/badge/license-EUPL--1.2%20OR%20MIT%20OR%20Apache--2.0-blue)](#license)
[![Safety Dance](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)

> `no_std` traits for devices that take commands: an opcode, parameters, and maybe a response.

A register holds state, reads back what was written and can be changed by read-modify-write;
[`hardware-registers`](https://crates.io/crates/hardware-registers) models that. A command is an
operation that takes effect once and need not have a readable counterpart. The traits describe
*what* is sent, not *how*, so they fit any transport: the 16-bit command words of the RFM12B
radio on SPI, the opcode and parameter bytes of MIPI DCS displays, the command frames of a lab
power supply on USB serial, MIDI messages and `SysEx` requests, or the submission entries of a
PCIe queue.

- `Command`: a constant `OPCODE`, which may be a tuple when more than one field names the
  operation.
- Parameters: `ToBits` for fixed-width parameters, `Parameters` for byte encoding of any length
  into a caller buffer. Every `ToBits<Target = [u8; N]>` type and every `[u8]` is `Parameters`.
- `Query`: a command the device answers; `Query::decode` turns the raw response (a word, an array
  or a slice) into a typed `Response` with `TryFromBits`.

Framing (a D/C pin, a Quad-SPI instruction, a frame header and checksum, a USB endpoint, a MIDI
channel nibble) and matching responses to queries stay in the driver.

```rust
use hardware_commands::{Command, ToBits};

struct DataRate {
    prescaler: bool,
    divider: u8,
}

impl ToBits for DataRate {
    type Target = u16;

    fn to_bits(&self) -> u16 {
        (u16::from(self.prescaler) << 7) | u16::from(self.divider & 0x7F)
    }
}

impl Command for DataRate {
    type Opcode = u16;
    const OPCODE: u16 = 0xC600;
}

let rate = DataRate { prescaler: false, divider: 6 };
assert_eq!(DataRate::OPCODE | rate.to_bits(), 0xC606);
```

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/hardware-commands/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/hardware-commands/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/hardware-commands/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)
