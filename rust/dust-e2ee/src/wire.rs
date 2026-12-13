//! Provisional, non-cryptographic Dust v1 envelope framing.
//!
//! This module only parses/serializes bounded public framing. It does not
//! authenticate, encrypt, decrypt, or advance session state. The format is a
//! draft and must not be used for production traffic before protocol review.

use core::convert::TryInto;

pub const MAGIC: [u8; 4] = *b"DUST";
pub const VERSION: u8 = 1;
pub const SUITE_CANDIDATE_AES256_GCM: u16 = 1;
pub const HEADER_LEN: usize = 181;
pub const TAG_LEN: usize = 16;
pub const MAX_CIPHERTEXT_LEN: usize = 1_048_576;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WireHeader {
    pub suite_id: u16,
    pub flags: u16,
    pub sender_device_id: [u8; 32],
    pub recipient_device_id: [u8; 32],
    pub session_id: [u8; 16],
    pub message_id: [u8; 16],
    pub ratchet_public_key: [u8; 32],
    pub previous_chain_length: u32,
    pub message_number: u32,
    pub message_type: u16,
    pub content_encoding: u16,
    pub created_at_ms: u64,
    /// Zero means no expiry.
    pub expires_at_ms: u64,
    pub nonce: [u8; 12],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WireError {
    Truncated,
    BadMagic,
    UnsupportedVersion,
    UnsupportedSuite,
    ReservedFlags,
    InvalidIdentifier,
    InvalidMessageType,
    InvalidContentEncoding,
    InvalidExpiry,
    CiphertextTooLarge,
    InvalidLength,
    LengthOverflow,
}

pub struct ParsedEnvelope<'a> {
    pub header: WireHeader,
    pub ciphertext: &'a [u8],
    pub tag: &'a [u8; TAG_LEN],
}

impl WireHeader {
    fn validate(&self) -> Result<(), WireError> {
        if self.suite_id != SUITE_CANDIDATE_AES256_GCM {
            return Err(WireError::UnsupportedSuite);
        }
        if self.flags != 0 {
            return Err(WireError::ReservedFlags);
        }
        if self.sender_device_id.iter().all(|b| *b == 0)
            || self.recipient_device_id.iter().all(|b| *b == 0)
            || self.session_id.iter().all(|b| *b == 0)
            || self.message_id.iter().all(|b| *b == 0)
            || self.ratchet_public_key.iter().all(|b| *b == 0)
        {
            return Err(WireError::InvalidIdentifier);
        }
        if self.message_type == 0 {
            return Err(WireError::InvalidMessageType);
        }
        if self.content_encoding == 0 {
            return Err(WireError::InvalidContentEncoding);
        }
        if self.expires_at_ms != 0 && self.expires_at_ms < self.created_at_ms {
            return Err(WireError::InvalidExpiry);
        }
        Ok(())
    }
}

pub fn encode_envelope(
    header: &WireHeader,
    ciphertext: &[u8],
    tag: &[u8; TAG_LEN],
) -> Result<Vec<u8>, WireError> {
    header.validate()?;
    if ciphertext.len() > MAX_CIPHERTEXT_LEN {
        return Err(WireError::CiphertextTooLarge);
    }
    let ciphertext_len: u32 = ciphertext
        .len()
        .try_into()
        .map_err(|_| WireError::CiphertextTooLarge)?;
    let total = HEADER_LEN
        .checked_add(ciphertext.len())
        .and_then(|n| n.checked_add(TAG_LEN))
        .ok_or(WireError::LengthOverflow)?;

    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&header.suite_id.to_be_bytes());
    out.extend_from_slice(&header.flags.to_be_bytes());
    out.extend_from_slice(&header.sender_device_id);
    out.extend_from_slice(&header.recipient_device_id);
    out.extend_from_slice(&header.session_id);
    out.extend_from_slice(&header.message_id);
    out.extend_from_slice(&header.ratchet_public_key);
    out.extend_from_slice(&header.previous_chain_length.to_be_bytes());
    out.extend_from_slice(&header.message_number.to_be_bytes());
    out.extend_from_slice(&header.message_type.to_be_bytes());
    out.extend_from_slice(&header.content_encoding.to_be_bytes());
    out.extend_from_slice(&header.created_at_ms.to_be_bytes());
    out.extend_from_slice(&header.expires_at_ms.to_be_bytes());
    out.extend_from_slice(&header.nonce);
    out.extend_from_slice(&ciphertext_len.to_be_bytes());
    debug_assert_eq!(out.len(), HEADER_LEN);
    out.extend_from_slice(ciphertext);
    out.extend_from_slice(tag);
    Ok(out)
}

pub fn parse_envelope(input: &[u8]) -> Result<ParsedEnvelope<'_>, WireError> {
    if input.len() < HEADER_LEN {
        return Err(WireError::Truncated);
    }
    if input[0..4] != MAGIC {
        return Err(WireError::BadMagic);
    }
    if input[4] != VERSION {
        return Err(WireError::UnsupportedVersion);
    }

    let mut cursor = 5;
    let suite_id = take_u16(input, &mut cursor)?;
    let flags = take_u16(input, &mut cursor)?;
    let sender_device_id = take_array::<32>(input, &mut cursor)?;
    let recipient_device_id = take_array::<32>(input, &mut cursor)?;
    let session_id = take_array::<16>(input, &mut cursor)?;
    let message_id = take_array::<16>(input, &mut cursor)?;
    let ratchet_public_key = take_array::<32>(input, &mut cursor)?;
    let previous_chain_length = take_u32(input, &mut cursor)?;
    let message_number = take_u32(input, &mut cursor)?;
    let message_type = take_u16(input, &mut cursor)?;
    let content_encoding = take_u16(input, &mut cursor)?;
    let created_at_ms = take_u64(input, &mut cursor)?;
    let expires_at_ms = take_u64(input, &mut cursor)?;
    let nonce = take_array::<12>(input, &mut cursor)?;
    let ciphertext_len = take_u32(input, &mut cursor)? as usize;

    if cursor != HEADER_LEN {
        return Err(WireError::InvalidLength);
    }
    if ciphertext_len > MAX_CIPHERTEXT_LEN {
        return Err(WireError::CiphertextTooLarge);
    }
    let expected = HEADER_LEN
        .checked_add(ciphertext_len)
        .and_then(|n| n.checked_add(TAG_LEN))
        .ok_or(WireError::LengthOverflow)?;
    if input.len() < expected {
        return Err(WireError::Truncated);
    }
    if input.len() != expected {
        return Err(WireError::InvalidLength);
    }

    let header = WireHeader {
        suite_id,
        flags,
        sender_device_id,
        recipient_device_id,
        session_id,
        message_id,
        ratchet_public_key,
        previous_chain_length,
        message_number,
        message_type,
        content_encoding,
        created_at_ms,
        expires_at_ms,
        nonce,
    };
    header.validate()?;

    let ciphertext_end = HEADER_LEN + ciphertext_len;
    let tag: &[u8; TAG_LEN] = input[ciphertext_end..expected]
        .try_into()
        .map_err(|_| WireError::InvalidLength)?;

    Ok(ParsedEnvelope {
        header,
        ciphertext: &input[HEADER_LEN..ciphertext_end],
        tag,
    })
}

fn take_array<const N: usize>(input: &[u8], cursor: &mut usize) -> Result<[u8; N], WireError> {
    let end = cursor.checked_add(N).ok_or(WireError::LengthOverflow)?;
    let bytes = input.get(*cursor..end).ok_or(WireError::Truncated)?;
    *cursor = end;
    bytes.try_into().map_err(|_| WireError::Truncated)
}

fn take_u16(input: &[u8], cursor: &mut usize) -> Result<u16, WireError> {
    Ok(u16::from_be_bytes(take_array(input, cursor)?))
}

fn take_u32(input: &[u8], cursor: &mut usize) -> Result<u32, WireError> {
    Ok(u32::from_be_bytes(take_array(input, cursor)?))
}

fn take_u64(input: &[u8], cursor: &mut usize) -> Result<u64, WireError> {
    Ok(u64::from_be_bytes(take_array(input, cursor)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_header() -> WireHeader {
        WireHeader {
            suite_id: SUITE_CANDIDATE_AES256_GCM,
            flags: 0,
            sender_device_id: [1; 32],
            recipient_device_id: [2; 32],
            session_id: [3; 16],
            message_id: [4; 16],
            ratchet_public_key: [5; 32],
            previous_chain_length: 7,
            message_number: 9,
            message_type: 1,
            content_encoding: 1,
            created_at_ms: 1_800_000_000_000,
            expires_at_ms: 1_800_000_060_000,
            nonce: [6; 12],
        }
    }

    #[test]
    fn envelope_round_trip_preserves_canonical_fields() {
        let header = sample_header();
        let ciphertext = b"draft-only";
        let tag = [0xA5; TAG_LEN];
        let encoded = encode_envelope(&header, ciphertext, &tag).unwrap();
        assert_eq!(encoded.len(), HEADER_LEN + ciphertext.len() + TAG_LEN);
        assert_eq!(&encoded[..5], b"DUST\x01");

        let parsed = parse_envelope(&encoded).unwrap();
        assert_eq!(parsed.header, header);
        assert_eq!(parsed.ciphertext, ciphertext);
        assert_eq!(parsed.tag, &tag);
    }

    #[test]
    fn rejects_truncation_and_trailing_bytes() {
        let encoded = encode_envelope(&sample_header(), b"x", &[0; TAG_LEN]).unwrap();
        assert_eq!(
            parse_envelope(&encoded[..encoded.len() - 1]).err(),
            Some(WireError::Truncated)
        );
        let mut trailing = encoded;
        trailing.push(0);
        assert_eq!(
            parse_envelope(&trailing).err(),
            Some(WireError::InvalidLength)
        );
    }

    #[test]
    fn rejects_bad_magic_version_suite_and_reserved_flags() {
        let valid = encode_envelope(&sample_header(), b"x", &[0; TAG_LEN]).unwrap();

        let mut bad = valid.clone();
        bad[0] = b'X';
        assert_eq!(parse_envelope(&bad).err(), Some(WireError::BadMagic));

        let mut bad = valid.clone();
        bad[4] = 2;
        assert_eq!(
            parse_envelope(&bad).err(),
            Some(WireError::UnsupportedVersion)
        );

        let mut bad = valid.clone();
        bad[5..7].copy_from_slice(&99u16.to_be_bytes());
        assert_eq!(
            parse_envelope(&bad).err(),
            Some(WireError::UnsupportedSuite)
        );

        let mut bad = valid;
        bad[7..9].copy_from_slice(&1u16.to_be_bytes());
        assert_eq!(parse_envelope(&bad).err(), Some(WireError::ReservedFlags));
    }

    #[test]
    fn rejects_zero_identifiers_and_invalid_expiry() {
        let mut header = sample_header();
        header.message_id = [0; 16];
        assert_eq!(
            encode_envelope(&header, b"", &[0; TAG_LEN]).err(),
            Some(WireError::InvalidIdentifier)
        );

        let mut header = sample_header();
        header.expires_at_ms = header.created_at_ms - 1;
        assert_eq!(
            encode_envelope(&header, b"", &[0; TAG_LEN]).err(),
            Some(WireError::InvalidExpiry)
        );
    }

    #[test]
    fn rejects_oversized_ciphertext_length_before_slicing() {
        let mut encoded = encode_envelope(&sample_header(), b"", &[0; TAG_LEN]).unwrap();
        encoded[177..181].copy_from_slice(&((MAX_CIPHERTEXT_LEN as u32) + 1).to_be_bytes());
        assert_eq!(
            parse_envelope(&encoded).err(),
            Some(WireError::CiphertextTooLarge)
        );
    }

    #[test]
    fn rejects_every_truncated_prefix_without_panicking() {
        let encoded =
            encode_envelope(&sample_header(), b"bounded-payload", &[0x5A; TAG_LEN]).unwrap();

        for end in 0..encoded.len() {
            assert!(
                parse_envelope(&encoded[..end]).is_err(),
                "unexpectedly accepted truncated prefix of length {end}"
            );
        }
    }

    #[test]
    fn rejects_declared_ciphertext_lengths_larger_than_available_data() {
        let mut encoded = encode_envelope(&sample_header(), b"x", &[0; TAG_LEN]).unwrap();

        encoded[177..181].copy_from_slice(&2u32.to_be_bytes());
        assert_eq!(
            parse_envelope(&encoded).err(),
            Some(WireError::Truncated)
        );

        encoded[177..181].copy_from_slice(&(MAX_CIPHERTEXT_LEN as u32).to_be_bytes());
        assert_eq!(parse_envelope(&encoded).err(), Some(WireError::Truncated));

        encoded[177..181].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(
            parse_envelope(&encoded).err(),
            Some(WireError::CiphertextTooLarge)
        );
    }
}
