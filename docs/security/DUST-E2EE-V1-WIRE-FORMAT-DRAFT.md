# Dust E2EE v1 wire envelope — provisional draft

**Status:** Provisional framing proposal; not approved for network deployment.  
**Implementation:** `rust/dust-e2ee/src/wire.rs` contains a bounded codec for this draft only. It performs no cryptography.

## Encoding rules

- All integers are unsigned big-endian.
- The fixed header is exactly 181 bytes.
- No optional fields, duplicate fields, padding, extensions or trailing bytes are accepted in v1.
- Unknown versions and suite identifiers fail closed.
- The only currently recognized candidate suite ID is `0x0001` (candidate AES-256-GCM profile); this is an identifier reservation, not cryptographic approval.
- The maximum ciphertext length is 1,048,576 bytes.
- The authentication tag is exactly 16 bytes.
- The 12-byte nonce is explicit in the header. Nonce/key uniqueness remains a session-layer responsibility and is not provided by this codec.

## Fixed header layout

| Offset | Length | Field | Encoding / rule |
|---:|---:|---|---|
| 0 | 4 | Magic | ASCII `DUST` |
| 4 | 1 | Version | `0x01` |
| 5 | 2 | Suite ID | `0x0001` candidate only |
| 7 | 2 | Flags | Must be zero in v1 |
| 9 | 32 | Sender device ID | Non-zero opaque identifier |
| 41 | 32 | Recipient device ID | Non-zero opaque identifier |
| 73 | 16 | Session ID | Non-zero opaque identifier |
| 89 | 16 | Message ID | Non-zero opaque identifier |
| 105 | 32 | Ratchet public key | Non-zero opaque bytes; semantic validation belongs to ratchet layer |
| 137 | 4 | Previous chain length | Unsigned counter |
| 141 | 4 | Message number | Unsigned counter |
| 145 | 2 | Message type | Non-zero registry value |
| 147 | 2 | Content encoding | Non-zero registry value |
| 149 | 8 | Created-at | Unix milliseconds |
| 157 | 8 | Expires-at | Unix milliseconds; zero means no expiry; otherwise must be >= created-at |
| 165 | 12 | AEAD nonce | 96-bit nonce |
| 177 | 4 | Ciphertext length | 0..1,048,576 |
| 181 | N | Ciphertext | Exactly N bytes |
| 181+N | 16 | AEAD tag | Exactly 16 bytes |

Total envelope length is exactly `181 + ciphertext_length + 16`. Integer overflow, truncation, and trailing bytes are errors.

## Authenticated-data rule

For the eventual crypto profile, the exact 181 header bytes (including the ciphertext length) are intended to be supplied as AEAD associated data. This codec does not calculate an authentication tag or verify one. No application may treat parsing success as authenticity.

## Provisional validation

The codec rejects:
- Incorrect magic/version/suite.
- Non-zero reserved flags.
- All-zero sender, recipient, session, message or ratchet identifiers.
- Zero message-type or content-encoding values.
- Expiry earlier than creation.
- Ciphertext above the configured cap.
- Truncated or trailing data and mismatched encoded lengths.

The codec deliberately does not validate ratchet public-key encodings, message-type registry values, clock freshness, replay state, signatures, AEAD tags or identity trust.

## Review gates

- [ ] Review field set and identifier derivation.
- [ ] Define stable registries for suite, message type and content encoding.
- [ ] Decide whether timestamps/expiry belong in the authenticated header and define clock policy.
- [ ] Confirm nonce strategy with the selected ratchet and AEAD.
- [ ] Define authenticated outer routing envelope and canonical transcript composition.
- [ ] Add independent test vectors and fuzzing.
- [ ] Run Rust formatting, Clippy and tests in CI.
- [ ] Obtain protocol/security review before network use.

This draft is not wire-compatible with Ixian legacy messages and must never be applied to legacy payloads.
