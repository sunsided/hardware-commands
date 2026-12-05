//! MIDI: a channel message and a `SysEx` query, framed by the test's own transport.

use hardware_commands::{BufferTooSmall, Command, Parameters, Query, ToBits, TryFromBits};

/// Control Change (`Bn`): the channel shares the status byte with the opcode.
struct ControlChange {
    /// MIDI channel, 0–15.
    channel: u8,
    /// Controller number, 0–127.
    controller: u8,
    /// Controller value, 0–127.
    value: u8,
}

impl Command for ControlChange {
    type Opcode = u8;
    const OPCODE: u8 = 0xB0;
}

impl ToBits for ControlChange {
    type Target = [u8; 3];

    fn to_bits(&self) -> [u8; 3] {
        [
            self.channel & 0x0F,
            self.controller & 0x7F,
            self.value & 0x7F,
        ]
    }
}

/// Universal Non-Real-Time Identity Request (`F0 7E <device> 06 01 F7`).
struct IdentityRequest {
    /// Target device id; `7F` addresses all devices.
    device: u8,
}

impl Command for IdentityRequest {
    /// Universal Non-Real-Time, then the sub-ID pair.
    type Opcode = (u8, u8, u8);
    const OPCODE: (u8, u8, u8) = (0x7E, 0x06, 0x01);
}

impl ToBits for IdentityRequest {
    type Target = [u8; 1];

    fn to_bits(&self) -> [u8; 1] {
        [self.device & 0x7F]
    }
}

impl Query for IdentityRequest {
    type Raw = [u8];
    type Response = Identity;
}

/// The identity reply: a one-byte manufacturer id, family and model, version.
#[derive(Debug, PartialEq, Eq)]
struct Identity {
    /// Manufacturer id.
    manufacturer: u8,
    /// Family and model code, little-endian 14-bit pairs as sent.
    family_model: [u8; 4],
    /// Software revision.
    version: [u8; 4],
}

impl TryFromBits<[u8]> for Identity {
    type Error = ();

    fn try_from_bits_ref(value: &[u8]) -> Result<Self, ()> {
        // After the framing: 7E <device> 06 02, then the fields.
        match value {
            [
                0x7E,
                _,
                0x06,
                0x02,
                manufacturer,
                f0,
                f1,
                m0,
                m1,
                v0,
                v1,
                v2,
                v3,
            ] => Ok(Self {
                manufacturer: *manufacturer,
                family_model: [*f0, *f1, *m0, *m1],
                version: [*v0, *v1, *v2, *v3],
            }),
            _ => Err(()),
        }
    }
}

/// Frames a channel message: the channel goes into the status byte.
fn channel_message<C>(command: &C, out: &mut [u8]) -> Result<usize, BufferTooSmall>
where
    C: Command<Opcode = u8> + ToBits<Target = [u8; 3]>,
{
    let [channel, first, second] = command.to_bits();
    let frame = [C::OPCODE | channel, first, second];
    frame.as_slice().encode(out)
}

/// Frames a `SysEx` query: `F0`, the opcode fields with the parameters in place, `F7`.
fn sysex_query<Q>(query: &Q, out: &mut [u8]) -> Result<usize, BufferTooSmall>
where
    Q: Query<Opcode = (u8, u8, u8)> + Parameters,
{
    let (universal, sub_id_1, sub_id_2) = Q::OPCODE;
    let needed = query.encoded_len().saturating_add(5);
    let available = out.len();
    let frame = out
        .get_mut(..needed)
        .ok_or(BufferTooSmall { needed, available })?;
    let (head, rest) = frame.split_at_mut(2);
    head.copy_from_slice(&[0xF0, universal]);
    let written = query.encode(rest)?;
    let tail = rest
        .get_mut(written..)
        .ok_or(BufferTooSmall { needed, available })?;
    tail.copy_from_slice(&[sub_id_1, sub_id_2, 0xF7]);
    Ok(needed)
}

#[test]
fn control_change_puts_the_channel_into_the_status_byte() {
    let mut out = [0; 3];
    let message = ControlChange {
        channel: 2,
        controller: 7,
        value: 100,
    };
    assert_eq!(channel_message(&message, &mut out), Ok(3), "three bytes");
    assert_eq!(out, [0xB2, 0x07, 0x64], "volume on channel 3");
}

#[test]
fn identity_request_round_trip() {
    let mut out = [0; 8];
    let request = IdentityRequest { device: 0x7F };
    assert_eq!(sysex_query(&request, &mut out), Ok(6), "six bytes");
    assert_eq!(
        out.get(..6),
        Some(&[0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7][..]),
        "identity request to all devices"
    );

    let reply = [
        0x7E, 0x00, 0x06, 0x02, 0x41, 0x10, 0x00, 0x01, 0x00, 1, 2, 3, 4,
    ];
    assert_eq!(
        IdentityRequest::decode(&reply),
        Ok(Identity {
            manufacturer: 0x41,
            family_model: [0x10, 0x00, 0x01, 0x00],
            version: [1, 2, 3, 4],
        }),
        "identity reply"
    );
    assert_eq!(
        IdentityRequest::decode(&reply[..5]),
        Err(()),
        "truncated reply"
    );
}

#[test]
fn small_buffer_is_reported() {
    let mut out = [0; 4];
    let request = IdentityRequest { device: 0 };
    assert_eq!(
        sysex_query(&request, &mut out),
        Err(BufferTooSmall {
            needed: 6,
            available: 4
        }),
        "frame does not fit"
    );
}
