//! # Hardware commands
//!
//! Traits for devices that take **commands**: an opcode that names the operation, parameters
//! that go with it, and for some commands a response. They describe *what* is sent, not *how*,
//! so they apply to any transport:
//!
//! - SPI and I²C chips: the 16-bit command words of the HopeRF RFM12B radio, the opcode and
//!   parameter bytes of MIPI DCS displays (ILI9341, CO5300);
//! - serial and USB protocols: the command frames of a lab power supply (a command byte and a
//!   register id, a payload, a checksum);
//! - MIDI: channel messages and `SysEx` requests such as the identity request;
//! - PCIe and other queue-based interfaces: an opcode and fields in a submission entry, answered
//!   by a completion entry.
//!
//! A register holds state, reads back what was written and can be changed by read-modify-write;
//! [`hardware-registers`](hardware_registers) models that. A command takes effect once and need
//! not have a readable counterpart.
//!
//! - [`Command`]: a type with a constant [`OPCODE`](Command::OPCODE).
//! - Parameters: [`ToBits`] for fixed-width parameters (a word, `[u8; N]`), [`Parameters`] for
//!   byte encoding of any length. Every `ToBits<Target = [u8; N]>` type is also `Parameters`.
//! - [`Query`]: a command with a response, decoded with [`TryFromBits`] from a word, an array or
//!   a slice.
//!
//! Framing (a D/C pin, a Quad-SPI instruction, a frame header and checksum, a USB endpoint, a
//! MIDI status byte's channel, a queue doorbell) and matching responses to queries belong to the
//! driver. One type can be both the parameter of a write command and the response of the matching
//! query, because both use the bit conversions of `hardware-registers`.
//!
//! ## Command word
//!
//! Opcode bits and parameter bits share one word:
//!
//! ```
//! use hardware_commands::{Command, ToBits};
//!
//! /// Data rate command of the RFM12B: `C6h`, then the prescaler flag and the divider.
//! struct DataRate {
//!     prescaler: bool,
//!     divider: u8,
//! }
//!
//! impl ToBits for DataRate {
//!     type Target = u16;
//!
//!     fn to_bits(&self) -> u16 {
//!         (u16::from(self.prescaler) << 7) | u16::from(self.divider & 0x7F)
//!     }
//! }
//!
//! impl Command for DataRate {
//!     type Opcode = u16;
//!     const OPCODE: u16 = 0xC600;
//! }
//!
//! let rate = DataRate { prescaler: false, divider: 6 };
//! assert_eq!(DataRate::OPCODE | rate.to_bits(), 0xC606);
//! ```
//!
//! ## Opcode with parameter bytes, and a query
//!
//! A DCS display writes the memory access control with `36h` and reads it back with `0Bh`:
//!
//! ```
//! use hardware_commands::{Command, FromBits, Query, ToBits};
//!
//! /// The memory access control value.
//! #[derive(Debug, Copy, Clone, PartialEq, Eq)]
//! struct Madctl(u8);
//!
//! impl ToBits for Madctl {
//!     type Target = [u8; 1];
//!
//!     fn to_bits(&self) -> [u8; 1] {
//!         [self.0]
//!     }
//! }
//!
//! impl FromBits<[u8; 1]> for Madctl {
//!     fn from_bits_ref(value: &[u8; 1]) -> Self {
//!         let [byte] = *value;
//!         Self(byte)
//!     }
//! }
//!
//! /// `MADCTL` (36h): the value is the parameter.
//! impl Command for Madctl {
//!     type Opcode = u8;
//!     const OPCODE: u8 = 0x36;
//! }
//!
//! /// `RDDMADCTL` (0Bh): no parameters, answered with the value.
//! struct ReadMadctl;
//!
//! impl Command for ReadMadctl {
//!     type Opcode = u8;
//!     const OPCODE: u8 = 0x0B;
//! }
//!
//! impl Query for ReadMadctl {
//!     type Raw = [u8; 1];
//!     type Response = Madctl;
//! }
//!
//! /// A driver sends any byte-oriented command with parameters the same way.
//! fn transfer<C>(command: &C) -> Vec<u8>
//! where
//!     C: Command<Opcode = u8> + ToBits,
//!     C::Target: AsRef<[u8]>,
//! {
//!     let mut bytes = vec![C::OPCODE];
//!     bytes.extend_from_slice(command.to_bits().as_ref());
//!     bytes
//! }
//!
//! assert_eq!(transfer(&Madctl(0x48)), [0x36, 0x48]);
//! assert_eq!(ReadMadctl::OPCODE, 0x0B);
//! assert_eq!(ReadMadctl::decode(&[0x48]), Ok(Madctl(0x48)));
//! ```
//!
//! ## Variable-length parameters and responses
//!
//! A framed protocol reads a value with a `Get` command that names a register id and returns a
//! payload whose length the device chooses:
//!
//! ```
//! use hardware_commands::{BufferTooSmall, Command, Parameters, Query, TryFromBits};
//!
//! #[derive(Copy, Clone, Debug, PartialEq, Eq)]
//! enum Op {
//!     Get,
//!     Set,
//! }
//!
//! /// Writes the device name.
//! struct SetName<'a>(&'a str);
//!
//! impl Command for SetName<'_> {
//!     type Opcode = (Op, u8);
//!     const OPCODE: (Op, u8) = (Op::Set, 0xDE);
//! }
//!
//! impl Parameters for SetName<'_> {
//!     fn encoded_len(&self) -> usize {
//!         self.0.len()
//!     }
//!
//!     fn encode(&self, out: &mut [u8]) -> Result<usize, BufferTooSmall> {
//!         let (needed, available) = (self.0.len(), out.len());
//!         let slot = out.get_mut(..needed).ok_or(BufferTooSmall { needed, available })?;
//!         slot.copy_from_slice(self.0.as_bytes());
//!         Ok(needed)
//!     }
//! }
//!
//! /// Reads the device name.
//! struct GetName;
//!
//! impl Command for GetName {
//!     type Opcode = (Op, u8);
//!     const OPCODE: (Op, u8) = (Op::Get, 0xDE);
//! }
//!
//! /// A name of up to 16 bytes.
//! #[derive(Debug, PartialEq, Eq)]
//! struct Name {
//!     bytes: [u8; 16],
//!     len: usize,
//! }
//!
//! impl TryFromBits<[u8]> for Name {
//!     type Error = usize;
//!
//!     fn try_from_bits_ref(value: &[u8]) -> Result<Self, usize> {
//!         let mut bytes = [0; 16];
//!         bytes.get_mut(..value.len()).ok_or(value.len())?.copy_from_slice(value);
//!         Ok(Self { bytes, len: value.len() })
//!     }
//! }
//!
//! impl Query for GetName {
//!     type Raw = [u8];
//!     type Response = Name;
//! }
//!
//! let mut payload = [0; 32];
//! let len = SetName("PSU-1").encode(&mut payload)?;
//! assert_eq!(&payload[..len], b"PSU-1");
//!
//! let name = GetName::decode(b"PSU-1").unwrap();
//! assert_eq!(&name.bytes[..name.len], b"PSU-1");
//! assert_eq!(GetName::decode(&[0; 17]), Err(17));
//! # Ok::<(), BufferTooSmall>(())
//! ```

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod command;
mod parameters;

pub use command::{Command, Query};
pub use hardware_registers::{FromBits, ToBits, TryFromBits};
pub use parameters::{BufferTooSmall, Parameters};

/// Runs the README example as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_doctests {}
