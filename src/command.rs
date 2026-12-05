//! Commands and queries.

use crate::TryFromBits;

/// An operation the host sends to a device, named by a fixed opcode.
///
/// A command with parameters also implements [`ToBits`](crate::ToBits) (fixed width) or
/// [`Parameters`](crate::Parameters) (variable length), which encode them. A command without
/// parameters implements only this trait.
///
/// The opcode is a constant: each command type is one operation. A protocol whose opcode is only
/// known at run time (a raw passthrough, an unknown frame) handles those frames itself.
pub trait Command {
    /// The opcode type: an integer such as `u8` or `u16`, a protocol's own enum, or a tuple when
    /// a command is named by more than one field (a command byte and a register id, a MIDI
    /// sub-ID pair).
    type Opcode: Copy;

    /// The opcode that names this operation. In a command word, the fixed bits.
    const OPCODE: Self::Opcode;
}

/// A command the device answers with a response.
///
/// Matching a response to its query (by order, by a tag, or by the opcode it echoes) is the
/// transport's job; this trait only types and decodes the response once it is found.
pub trait Query: Command {
    /// The response as it arrives, after framing is removed: `u16`, `[u8; N]` or `[u8]`.
    type Raw: ?Sized;

    /// The decoded response.
    type Response: TryFromBits<Self::Raw>;

    /// Decodes a response to this query.
    ///
    /// # Errors
    ///
    /// Returns the response type's decode error if `raw` is not a valid response.
    #[inline]
    fn decode(
        raw: &Self::Raw,
    ) -> Result<Self::Response, <Self::Response as TryFromBits<Self::Raw>>::Error> {
        Self::Response::try_from_bits_ref(raw)
    }
}
