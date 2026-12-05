//! Byte encoding of command parameters.

use crate::ToBits;

/// Parameters encoded as bytes into a caller-provided buffer.
///
/// Every type whose [`ToBits`] target is a byte array implements this trait, so a transport can
/// send fixed and variable-length parameters through one path. Implement it directly for
/// parameters whose length depends on the value: a payload, a string, a `SysEx` body.
pub trait Parameters {
    /// The number of bytes [`encode`](Self::encode) writes.
    fn encoded_len(&self) -> usize;

    /// Writes the parameters to the start of `out` and returns the number of bytes written.
    ///
    /// # Errors
    ///
    /// Returns [`BufferTooSmall`] if `out` is shorter than [`encoded_len`](Self::encoded_len).
    /// Nothing is written in that case.
    fn encode(&self, out: &mut [u8]) -> Result<usize, BufferTooSmall>;
}

impl<T, const N: usize> Parameters for T
where
    T: ToBits<Target = [u8; N]>,
{
    #[inline]
    fn encoded_len(&self) -> usize {
        N
    }

    #[inline]
    fn encode(&self, out: &mut [u8]) -> Result<usize, BufferTooSmall> {
        let available = out.len();
        let slot = out.get_mut(..N).ok_or(BufferTooSmall {
            needed: N,
            available,
        })?;
        slot.copy_from_slice(&self.to_bits());
        Ok(N)
    }
}

/// Raw bytes, such as a payload a protocol does not interpret.
impl Parameters for [u8] {
    #[inline]
    fn encoded_len(&self) -> usize {
        self.len()
    }

    #[inline]
    fn encode(&self, out: &mut [u8]) -> Result<usize, BufferTooSmall> {
        let (needed, available) = (self.len(), out.len());
        let slot = out
            .get_mut(..needed)
            .ok_or(BufferTooSmall { needed, available })?;
        slot.copy_from_slice(self);
        Ok(needed)
    }
}

/// The buffer passed to [`Parameters::encode`] is too short.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct BufferTooSmall {
    /// Bytes the parameters need.
    pub needed: usize,
    /// Bytes the buffer has.
    pub available: usize,
}

impl core::fmt::Display for BufferTooSmall {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "parameters need {} bytes, the buffer has {}",
            self.needed, self.available
        )
    }
}

impl core::error::Error for BufferTooSmall {}
