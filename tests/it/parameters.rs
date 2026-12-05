//! The blanket `Parameters` impl for byte-array `ToBits` and the impl for byte slices.

use hardware_commands::{BufferTooSmall, Parameters, ToBits};

/// Two fixed parameter bytes.
struct Window(u8, u8);

impl ToBits for Window {
    type Target = [u8; 2];

    fn to_bits(&self) -> [u8; 2] {
        [self.0, self.1]
    }
}

#[test]
fn fixed_width_parameters_encode_through_the_blanket_impl() {
    let mut out = [0xAA; 4];
    assert_eq!(Window(1, 2).encoded_len(), 2, "length is the array length");
    assert_eq!(Window(1, 2).encode(&mut out), Ok(2), "two bytes written");
    assert_eq!(out, [1, 2, 0xAA, 0xAA], "rest of the buffer untouched");
}

#[test]
fn short_buffer_writes_nothing() {
    let mut out = [0xAA; 1];
    let expected = Err(BufferTooSmall {
        needed: 2,
        available: 1,
    });
    assert_eq!(Window(1, 2).encode(&mut out), expected, "array");
    assert_eq!(b"ab".as_slice().encode(&mut out), expected, "slice");
    assert_eq!(out, [0xAA], "buffer untouched");
}

#[test]
fn byte_slices_are_parameters() {
    let mut out = [0; 8];
    assert_eq!(b"PSU".as_slice().encode(&mut out), Ok(3), "three bytes");
    assert_eq!(out.get(..3), Some(b"PSU".as_slice()), "payload copied");
    assert_eq!([].as_slice().encode(&mut out), Ok(0), "empty payload");
}

#[test]
fn error_message_names_both_sizes() {
    let error = BufferTooSmall {
        needed: 6,
        available: 4,
    };
    assert_eq!(
        error.to_string(),
        "parameters need 6 bytes, the buffer has 4",
        "display"
    );
}
