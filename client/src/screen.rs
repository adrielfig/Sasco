//! What both sides of a shared screen agree on. The person who shares sends picture and sound only
//! once, and the server passes them on to everyone. It has a connection of its own, so that a big
//! image does not delay the voice.

/// Each packet begins with its kind (1 byte) and the time in microseconds (8 bytes).
/// The kinds are the same as in server/src/screen.rs.
pub const HEADER: usize = 9;
pub const PARTIAL_IMAGE: u8 = 0; // only what changed since the last image
pub const FULL_IMAGE: u8 = 1;
pub const SOUND: u8 = 2;

pub fn packet(kind: u8, time: f64, data: &[u8]) -> Vec<u8> {
    [&[kind], &time.to_be_bytes()[..], data].concat()
}
