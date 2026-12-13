# Dust E2EE v1 — protocol design draft

**Status:** Design draft; not approved for production  
**Version:** 0.1  
**Scope:** One-to-one, per-device encrypted messaging over an untrusted store-and-forward transport.

This document defines security requirements and a candidate wire/session architecture. It is not a claim that the protocol or its cryptography has been implemented, formally verified, or independently audited. No Rust crypto API may be exposed until the open review gates below are closed.

## 1. Security goals and limits

Dust E2EE v1 is intended to provide:

- Confidentiality and message integrity against the relay and network attackers.
- Mutual authentication of device identities and binding of the negotiated protocol/suite to the handshake.
- Forward secrecy for past messages after deletion of consumed message keys.
- Post-compromise recovery after fresh authenticated DH and post-quantum KEM contributions have been mixed into the session.
- Replay rejection, bounded out-of-order delivery, and safe recovery after process death.
- Explicit separation between Dust E2EE v1 and legacy Ixian encryption.

Out of scope for this version: group messaging, anonymous sender metadata, traffic-analysis resistance, multi-device synchronization, and deniable authentication. These require separate designs.

**Important cryptographic limitation:** Ed25519 authentication is not post-quantum. A hybrid X25519 + ML-KEM-1024 key establishment can add post-quantum confidentiality, but an attacker with a sufficiently capable quantum computer could eventually forge Ed25519 signatures. Do not describe the whole protocol as quantum-secure. A post-quantum signature migration (for example, a separately reviewed ML-DSA profile or a hybrid signature construction) is a future compatibility and size decision.

## 2. Versioning and cipher suite

The initial candidate suite identifier is:

`DUST1_X25519_MLKEM1024_ED25519_HKDFSHA256_AES256GCM`

Algorithms:
- Ephemeral classical key agreement: X25519 (RFC 7748).
- Post-quantum KEM: ML-KEM-1024 (FIPS 203).
- Identity authentication: Ed25519.
- Key derivation: HKDF-SHA-256.
- Message AEAD: AES-256-GCM with a 256-bit key and 96-bit nonce.

The suite is a candidate, not a final dependency approval. ML-KEM implementation audit status, side-channel properties, Android ABI behavior, MSRV, feature flags, licenses and transitive dependencies must be reviewed before pinning crates. AES-GCM must be tested on every supported Android ABI; do not assume hardware acceleration or constant-time behavior on every device.

A session selects exactly one suite. No silent fallback is permitted. Unknown versions/suites, missing mandatory fields, or invalid negotiation must fail closed. Legacy Ixian messages are handled only by the legacy adapter and cannot be reinterpreted as Dust v1.

## 3. Identity and prekey model

Each device has a distinct device identity:
- Ed25519 identity signing key pair.
- Stable device identifier derived from a canonical encoding of the public identity key (not a user-visible account name).
- Signed prekey material with explicit key IDs, creation/expiry metadata and rotation.
- A bounded pool of one-time ML-KEM prekeys for asynchronous session initiation.

The signed prekey package must bind, in its signed canonical encoding:
- Protocol version and supported suite identifiers.
- Account identity and device identifier.
- Ed25519 identity public key.
- X25519 signed-prekey public key and key ID.
- ML-KEM-1024 public key and key ID.
- Expiry, package sequence number and relevant capabilities.

The Ed25519 identity signature authenticates this package. One-time prekeys are single-use and consumed atomically. Reuse, expiry, unknown key IDs, identity changes, and duplicate package sequence numbers must be handled explicitly. A device identity change requires a user-visible trust transition; it must not silently overwrite a previously trusted identity.

The one-time KEM key must be deleted after successful decapsulation and durable session creation. Crash-safe consumption must prevent a second session from reusing the same one-time private key.

## 4. Handshake transcript and key schedule

The handshake must be deterministic and canonically encoded. Use a versioned, length-delimited binary encoding with fixed field ordering. Reject duplicate, missing, oversized, non-canonical or trailing fields.

The authenticated transcript includes at minimum:
- Protocol version and exact suite identifier.
- Initiator and responder account/device identifiers.
- Both identity public keys and the signed prekey package bytes/signature.
- Initiator ephemeral X25519 public key.
- Responder X25519 signed-prekey public key and selected ML-KEM prekey identifier.
- ML-KEM encapsulation ciphertext.
- Negotiated mandatory capabilities and handshake role labels.
- Fresh handshake/session identifier and protocol-specific context label.

Compute a transcript hash over the canonical handshake messages, including the exact serialized bytes that were authenticated. Bind this hash and both roles into every subsequent key derivation and confirmation message. Do not derive keys from an unlabelled concatenation or from fields reconstructed after parsing.

Candidate key schedule (subject to cryptographic review):
1. Validate identity package signature, key IDs, expiry, public-key encodings and handshake state.
2. Compute the X25519 shared secret and ML-KEM-1024 shared secret.
3. Encode both secrets with explicit algorithm labels and fixed lengths in a canonical hybrid input. Do not concatenate ambiguous variable-length values.
4. Use HKDF-SHA-256 with domain-separated labels and the transcript hash as context to derive the handshake secret and distinct directional confirmation secrets.
5. Exchange authenticated key-confirmation messages that bind the transcript hash, session ID, role and negotiated suite.
6. Create the initial ratchet state only after both confirmation checks pass.

The exact hybrid combiner and extraction salt construction are **not yet approved**. It requires independent cryptographic review against the relevant hybrid-combiner guidance and must have published test vectors before implementation. Do not substitute an ad-hoc combiner or treat successful primitive tests as proof of combiner security.

Handshake state is explicit and monotonic: package validated → secrets derived → local confirmation sent → peer confirmation verified → session active. Duplicate, stale, cross-session or out-of-order handshake messages must not move state backwards or create a second active session accidentally.

## 5. Message framing and authentication

A Dust v1 message uses a new outer protocol discriminator and canonical authenticated header. The authenticated header contains:
- Version and suite.
- Sender and recipient account/device identifiers.
- Session identifier.
- Message identifier.
- Ratchet public key and message number.
- Previous sending-chain length.
- Message type and content encoding.
- Creation time and optional expiry.
- Explicit flags affecting delivery or processing.

The AEAD associated data is the exact canonical header bytes plus a fixed domain-separation string. The encrypted plaintext contains only application content and any fields deliberately specified as encrypted. A relay may route using a minimal outer envelope, but it must not be able to alter an authenticated field without causing authentication failure.

AES-256-GCM uses a 96-bit nonce and 128-bit tag. A message key is single-use. Nonce generation and message-key consumption must be crash-safe; the same key/nonce pair must never be used twice. Authentication failure must not expose partial plaintext or advance persistent ratchet state.

Message IDs are unique within a device/session scope and replay detection is durable. Time fields are not trusted as the sole replay defense.

## 5.1 Provisional binary envelope draft

A separate, explicitly provisional byte-level proposal is recorded in `docs/security/DUST-E2EE-V1-WIRE-FORMAT-DRAFT.md`. The Rust module `rust/dust-e2ee/src/wire.rs` implements only bounded serialization/parsing for that proposal. Its fixed header is 181 bytes and the envelope carries a bounded ciphertext followed by a 16-byte tag.

This implementation is not evidence that the format is final or authenticated. The codec checks framing and selected structural invariants only; it does not verify signatures or AEAD tags, validate the ratchet key, enforce replay state, or establish peer identity. The candidate suite ID is a reservation only. Do not send this format over the production network until the field set, registries, nonce policy, AAD/transcript composition and security review are complete.

## 6. Ratchet and delivery behavior

The session layer must use a reviewed Double Ratchet construction with:
- Independent sending and receiving chain keys.
- DH ratchet steps and explicit authenticated ratchet headers.
- Per-message keys derived with domain-separated KDF labels.
- Bounded skipped-message-key storage for out-of-order delivery.
- Hard limits on skipped keys, message gaps, header sizes and retained sessions.
- Replay detection and duplicate-message handling.
- Key erasure after successful use, subject to platform/runtime limitations.

Post-quantum recovery requires a separately specified and reviewed PQ ratchet or periodic authenticated ML-KEM rekey contribution. The initial handshake alone does not provide ongoing post-quantum recovery after a later compromise. The PQ ratchet cadence, state machine, KEM public-key distribution, denial-of-service limits and failure recovery remain open design work; do not claim PCS or continuous post-quantum protection until this is specified and tested.

Ratchet state changes must be transactional: authenticate/decrypt first, then atomically persist the new state and consumed-key/replay metadata before acknowledging delivery to the application. A crash must result in either the old valid state or the complete new valid state, never a partially advanced state.

## 7. Persistence and device storage

Persist only the minimum session state needed for recovery:
- Device identity references and prekey lifecycle metadata.
- Session identifiers and ratchet public/private state.
- Sending/receiving chain state and bounded skipped keys.
- Replay/deduplication metadata and protocol version.

Secret state must be encrypted at rest using a random storage key wrapped by Android Keystore. The format must be versioned, authenticated and atomically replaced. Keystore unavailability, device lock state, restore to another device, corruption and interrupted writes need defined error paths.

Do not serialize plaintext private keys or message keys into logs, crash reports, analytics, backups or exported diagnostics. Backup/restore policy must be decided explicitly; restoring a session without the matching protected key material must fail safely and trigger a documented re-establishment flow. Migration must preserve legacy records and include rollback.

## 8. Downgrade, identity and error policy

- Dust v1 is opt-in only through authenticated capability negotiation.
- Once a peer/device has established a Dust v1 session, transport or parsing errors must not silently downgrade that session to legacy encryption.
- A peer that lacks Dust v1 may remain on the separately identified legacy path, with an explicit security indicator.
- A suite/version mismatch, invalid signature, failed key confirmation, invalid KEM ciphertext, AEAD failure, replay, or identity-key change is a hard protocol error.
- Do not send detailed cryptographic failure distinctions to an untrusted remote peer where they create an oracle.
- User-facing trust changes must be clear and actionable.

## 9. FFI and application boundary

The Rust core is the sole owner of cryptographic state. The C ABI must use opaque handles, bounded input/output buffers, explicit ownership, stable numeric error codes and panic containment. No Rust panic may unwind across the C ABI. Sensitive temporary buffers should be zeroized where supported, while documenting that zeroization cannot guarantee removal of all compiler/runtime copies.

The MAUI layer must not implement cryptographic primitives or retain raw ratchet secrets. It passes validated message envelopes and receives plaintext only after successful core authentication. FFI calls must not block the UI thread. Native library absence, ABI mismatch or core errors must fail closed for Dust sessions; no silent fallback.

## 10. Required test plan

### Primitive and encoding tests
- Official X25519 and ML-KEM-1024 known-answer tests.
- Ed25519 signing/verification vectors and malformed signature tests.
- HKDF-SHA-256 vectors and domain-separation tests.
- AES-256-GCM vectors, invalid tags, nonce handling and per-ABI tests.
- Canonical encoding round trips, non-canonical encodings, truncation, oversized lengths and trailing bytes.

### Handshake tests
- Alice initiates to Bob and Bob initiates to Alice.
- Transcript tampering, identity substitution, suite downgrade, wrong roles, stale/replayed handshake, duplicate one-time prekey use and key-confirmation failure.
- Classical component failure and KEM component failure behavior.
- Identity-key change and prekey expiry/rotation.

### Session tests
- Bidirectional messages, offline delivery, out-of-order delivery, duplicates, replay, large gaps, skipped-key cap and expired messages.
- Process death at every persistence boundary, interrupted writes and recovery.
- Compromised-state simulation followed by fresh authenticated ratchet/PQ rekey to test recovery claims.
- Fuzz parsers and FFI boundaries; malformed inputs must not panic or corrupt state.

### Platform and migration tests
- Build/load/test Android arm64-v8a, armeabi-v7a if retained, and x86_64.
- Verify ABI exports and native library packaging in the actual APK.
- Android Keystore lock/unavailable/restore behavior.
- Legacy message/contact golden vectors and non-destructive migration.
- Two independently installed clients, not just in-process test doubles.

## 11. Open decisions / production gates

- [ ] Independent review of the hybrid KEM combiner and transcript construction.
- [ ] Select ML-KEM implementation only after audit/maintenance and supply-chain review.
- [ ] Confirm X25519, Ed25519, HKDF and AES-GCM implementations and target-CPU behavior.
- [ ] Decide whether Ed25519-only authentication is acceptable for the stated threat horizon or define a PQ/hybrid signature migration.
- [ ] Complete the PQ ratchet design before claiming post-compromise post-quantum recovery.
- [ ] Freeze canonical wire encoding and publish deterministic protocol vectors.
- [ ] Threat-model review and independent implementation review.
- [ ] Implement and pass Alice/Bob, offline, replay, ordering, crash-recovery and Android ABI tests.
- [ ] Define legacy coexistence, identity verification UX and migration/rollback.

Until these gates are complete, this is a design draft and must not be advertised as production-ready, formally verified, audited, or fully post-quantum secure.
