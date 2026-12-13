# Transport, handshake and key-storage audit

**Scope:** read-only audit of the Ixian-Core source currently referenced by Dust Chat. This document records observed implementation details; it is not a cryptographic certification or a claim that the current protocol is secure against every attack.

**Source revision:** `ixian-platform/Ixian-Core` commit `1ff5435ab89de45f960d111f5fc853516b877061`.

## 1. StreamMessage framing and authenticated data

Primary source: `Streaming/StreamMessage.cs`.

- StreamMessage has a versioned binary representation. Version 0 and version 1 use different serialization paths; version 1 uses Ixian variable-length integers.
- The network representation contains version, message ID, message type, encryption type, sender, recipient, encrypted data, timestamp, signature and receipt-confirmation flag (with format-specific differences).
- The checksum representation deliberately omits some fields, including the signature, and is used as the input to the signature operation.
- `getAdditionalData()`, passed to MessageCrypto for encryption/decryption, currently serializes message ID, message type and timestamp.
- The source contains a TODO in that method to add `requireRcvConfirmation` and other relevant fields in a future version.
- `sign()` signs the calculated checksum. For version > 0, `verifySignature()` uses `originalChecksum` when available; decryption stores the encrypted data and checksum before replacing data with plaintext.

### Implications

1. Do not alter legacy checksum or signature semantics in-place: old messages and persisted pending messages may depend on them.
2. For a new protocol version, define a canonical, length-delimited transcript/header encoding and bind protocol version, suite, sender/recipient device identities, session ID, message ID, message type, timestamp/expiry, ratchet header and relevant delivery semantics.
3. Authenticate the ciphertext and all security-relevant header fields with one reviewed AEAD. Do not rely on a mutable outer header being protected merely because a subset is currently AAD.
4. Test signature verification before/after decrypt and serialization round trips with golden legacy vectors.

## 2. Existing v2 contact handshake

Primary sources:
- `Streaming/CoreStreamProcessor.cs`
- `Streaming/Models/AcceptAdd2Message.cs`
- `Streaming/Models/Keys2Message.cs`

Observed handshake fields:
- AcceptAdd2 carries a protocol version, RSA public key, ECDH public key, ML-KEM public key, AES salt and stream capabilities.
- Keys2 carries the peer ECDH public key, ML-KEM ciphertext, ChaCha salt and stream capabilities.
- The parsers accept older messages without a capabilities field and assign a legacy default capability set.

Observed key derivation:
- The initiator creates an ECDH key pair and ML-KEM key pair, retains both private keys on the Friend object, and creates a 32-byte AES salt.
- The responder derives ECDH, encapsulates to the peer ML-KEM public key, concatenates the ECDH and ML-KEM shared secrets, then derives separate AES and ChaCha keys with distinct salts and info labels.
- The initiator later derives ECDH and decapsulates ML-KEM, concatenates the two secrets, and derives the corresponding symmetric keys.
- The inspected derivation path does not show a transcript hash or explicit binding of the complete handshake messages, peer identities, negotiated suite and protocol version into the KDF context.
- The inspected path uses the existing ECDH implementation (previous audit identified secp521r1), not X25519.

### Implications

- Treat this as a legacy handshake that must remain interoperable until a versioned migration is deployed.
- The concatenation + HKDF construction must not be presented as a formally reviewed hybrid combiner. A new handshake needs a reviewed combiner and explicit domain separation/context binding.
- Bind both parties' identity keys and the full canonical handshake transcript. Authenticate key confirmation in both directions.
- Reject malformed lengths, invalid public keys, invalid ciphertexts, unexpected state transitions, duplicate or stale handshake messages, suite downgrade and cross-session replay.
- Do not infer that RSA identity authentication alone proves the entire new transcript is authenticated.
- Keep legacy parsing separate from the new protocol parser; add fixed test vectors for each legacy version before changing serialization.

## 3. Signature and receive-path observations

- The StreamMessage checksum/signature covers the serialized checksum form, not an abstract application-level message object.
- For version > 0, verification can depend on the checksum captured from the encrypted wire message before decryption.
- The receive path verifies signatures for selected handshake message types, including the inspected `keys2` path, against the contact's stored public key.
- This does not by itself establish that every data-message variant is signed, nor that every security-relevant routing/header field is cryptographically bound in every mode. Each receive branch must be traced and tested independently.

### Required tests

- Tamper each header field independently and assert authentication failure where that field is security relevant.
- Tamper ciphertext, tag, signature and serialized lengths.
- Verify that a message cannot be reinterpreted under another protocol version, suite, contact, device or session.
- Test unknown contacts, changed identity keys, repeated handshake messages, stale timestamps and out-of-order delivery.
- Confirm the server/relay cannot alter authenticated content or silently force a weaker encryption mode.

## 4. Contact key persistence

Primary source: `Streaming/Friends/Friend.cs`.

The Friend binary serializer writes the AES and ChaCha contact keys into the serialized friend record. The same record also serializes ECDH and ML-KEM private-key fields when present, along with handshake and protocol state. The FriendList account directory is rooted under an `Acc` subdirectory of the configured base path.

This establishes that the application-level friend record contains secret key material. The inspected Android manifest sets \`android:allowBackup="true"\`. No explicit Android backup/data-extraction rules file was found in the repository tree during this inspection. The app data is rooted in the MAUI/.NET Personal special folder, but the exact Android filesystem mapping, backup inclusion/exclusion on supported OS versions, and device-transfer behavior still need to be verified from the built package and Android runtime. No evidence in these inspected files shows that Friend records are encrypted with Android Keystore. Do not conclude that data is definitely uploaded to cloud backup; the effective backup rules and device policy must be checked.

### Required storage work

1. Trace the actual account base path from Android startup through wallet/account initialization to FriendList initialization.
2. Identify every write, backup, export, restore, migration and crash-dump path for the account directory.
3. Inspect the merged Android manifest and effective backup/data-extraction rules in the built APK/AAB; the source manifest currently opts in with \`allowBackup=true\` and no explicit rules file was located.
4. Define a versioned encrypted-at-rest record format with authenticated metadata and atomic replace semantics.
5. Use Android Keystore to wrap a randomly generated storage key; do not use a hard-coded or user-reused key as the record encryption key.
6. Provide migration that preserves existing contacts and sessions, supports rollback, and never logs or exports plaintext keys.
7. Add tests for interrupted writes, corrupt records, restore to a new device, locked/unavailable Keystore and key rotation.

## 5. Dust Chat protocol boundary

The new Rust core must be a separately versioned protocol implementation. It must not silently replace legacy Ixian encryption or reinterpret old serialized Friend records.

Recommended boundaries:

- **Legacy adapter:** reads/writes current Ixian message and contact formats without changing their semantics.
- **Dust E2EE v1:** new, explicitly negotiated and authenticated framing; hybrid X25519 + ML-KEM-1024 handshake; transcript-bound key schedule; one selected AEAD; per-message ratchet state.
- **Storage adapter:** encrypted, versioned, atomic persistence for identity, signed prekeys, one-time prekeys, session state and skipped message keys.
- **FFI adapter:** narrow C ABI with opaque handles, explicit buffer ownership, stable error codes, no Rust panics across the ABI and zeroization where practical.
- **MAUI adapter:** P/Invoke wrapper that checks ABI availability and never falls back silently to legacy crypto after a Dust E2EE session has been established.

## 6. Implementation gates (must pass before rollout)

- [ ] Freeze legacy serialization and checksum vectors.
- [ ] Document current receive-path signature checks by message type.
- [ ] Trace Android account storage and backup behavior.
- [ ] Select and pin reviewed Rust implementations for ML-KEM-1024, X25519, HKDF and the selected AEAD; review crate maintenance, audits, feature flags and MSRV.
- [ ] Specify canonical handshake transcript, downgrade policy and key confirmation.
- [ ] Specify ratchet state transitions and transactional persistence.
- [ ] Add deterministic primitive and protocol vectors.
- [ ] Run two independent clients: Alice → Bob and Bob → Alice.
- [ ] Test offline delivery, out-of-order messages, skipped-key limits, replay, duplicate IDs, process death and recovery.
- [ ] Build and load the native library on every supported Android ABI on a real/emulated Android runtime.
- [ ] Verify legacy contacts/messages remain readable and no key material is lost during migration.

## 7. Explicit non-claims

This audit does not claim that Dust E2EE Rust code, a native Android library, an APK, a Double Ratchet, or a production-ready post-quantum messenger has been implemented. It does not claim that CI is green. Those require code, executable tests and observed GitHub Actions results.
