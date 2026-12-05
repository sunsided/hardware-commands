//! A 16-bit command word bus: opcode bits and parameter bits share one word.

use hardware_commands::{Command, Query, ToBits, TryFromBits};

/// The status query: the all-zero word, answered with the status word.
struct Status;

impl Command for Status {
    type Opcode = u16;
    const OPCODE: u16 = 0x0000;
}

impl Query for Status {
    type Raw = u16;
    type Response = StatusWord;
}

/// The decoded status word; only words with a clear low byte are valid.
#[derive(Debug, PartialEq, Eq)]
struct StatusWord(u16);

impl TryFromBits<u16> for StatusWord {
    type Error = u16;

    fn try_from_bits_ref(value: &u16) -> Result<Self, u16> {
        if value.trailing_zeros() >= 8 {
            Ok(Self(*value))
        } else {
            Err(*value)
        }
    }
}

/// A command with parameter bits: a 7-bit divider below the fixed bits `C6h`.
struct DataRate(u8);

impl Command for DataRate {
    type Opcode = u16;
    const OPCODE: u16 = 0xC600;
}

impl ToBits for DataRate {
    type Target = u16;

    fn to_bits(&self) -> u16 {
        u16::from(self.0 & 0x7F)
    }
}

/// The word a driver puts on the bus.
fn word<C: Command<Opcode = u16> + ToBits<Target = u16>>(command: &C) -> u16 {
    C::OPCODE | command.to_bits()
}

#[test]
fn query_decodes_and_passes_errors_through() {
    assert_eq!(Status::OPCODE, 0, "the status query is the all-zero word");
    assert_eq!(
        Status::decode(&0x8000),
        Ok(StatusWord(0x8000)),
        "valid word"
    );
    assert_eq!(Status::decode(&0x8001), Err(0x8001), "invalid word");
}

#[test]
fn parameter_bits_join_the_opcode() {
    assert_eq!(word(&DataRate(6)), 0xC606, "divider 6");
    assert_eq!(word(&DataRate(0xFF)), 0xC67F, "divider is masked to 7 bits");
}
