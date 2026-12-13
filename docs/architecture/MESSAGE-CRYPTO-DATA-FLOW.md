# Dust Chat — message and cryptographic data-flow audit

**Date:** 2026-12-13  
**Audited branch:** `feature/dust-chat-foundation`  
**Upstream dependency:** `ixian-platform/Ixian-Core@master`  
**Purpose:** identify the safe integration seam for `dust-e2ee` without breaking existing contacts, messages, or account data.

## 1. Message send path (verified source inspection)

1. UI entry: `Spixi/Pages/Chat/SingleChatPage.xaml.cs`, `onSend(string)`.
2. UI serializes plaintext chat content into `SpixiMessage(SpixiMessageCode.chat, UTF8(...), selectedChannel)`.
3. It stores a local `FriendMessage` through `Node.addMessageWithType(...)`.
4. It calls `CoreStreamProcessor.sendChatMessage(friend, friend_message, selectedChannel)`.
5. Upstream `Streaming/CoreStreamProcessor.cs` builds a `StreamMessage`, sets recipient/sender and payload, and calls the send path.
6. `sendMessage(RemoteEndpoint, Friend, StreamMessage)` calls `msg.encrypt(friend.publicKey, friend.aesKey, friend.chachaKey)`, signs selected message variants, then sends `ProtocolMessageCode.s2data`.

The UI currently creates and persists the local plaintext message before network encryption/sending. The migration must preserve message IDs, local history, pending-send/confirmation semantics, and retry behavior.

## 2. Message receive path (verified source inspection)

1. `Spixi/Network/NetworkProtocol.cs` routes `ProtocolMessageCode.s2data` to `Node.streamProcessor.receiveData(...)`.
2. Upstream `Streaming/CoreStreamProcessor.cs`, `receiveData(...)`, parses the outer `StreamMessage`, resolves sender/contact and key material, and decrypts if `encryptionType != none`.
3. It then parses `SpixiMessage`, validates message type/group context, and dispatches to the application stream processor.
4. `Spixi/Network/StreamProcessor.cs` handles application-level chat, files, groups, and other Spixi message types.
5. `Streaming/Friends/FriendList.cs`, `addMessageWithType(...)`, handles duplicate IDs, sequence checks, updates history, metadata, unread state, and persistence.

Critical source comment in `CoreStreamProcessor.receiveData`: `TODO TODO TODO prevent encryption type downgrades`. There is also a TODO noting additional validation is needed for spoofable S2 error messages. These are concrete protocol-hardening items, not proof of an exploitable attack by themselves.

## 3. Existing handshake and hybrid key agreement

Upstream `Streaming/CoreStreamProcessor.cs` contains:
- `prepareSharedSecret(Friend)`
- `finalizeSharedSecret(Friend, AcceptAdd2Message)`
- `finalizeSharedSecret(Friend, Keys2Message)`
- `handleAcceptAdd2(...)`
- `sendKeys2(...)`

The inspected implementation generates an ECDH key pair and an ML-KEM-1024 key pair, stores the ephemeral private components temporarily on the `Friend`, and combines the resulting ECDH shared secret and ML-KEM shared secret by byte concatenation. It derives separate 32-byte AES and ChaCha keys using separate salts and info strings (`IXI AES Key`, `IXI ChaCha Key`). The temporary ECDH and ML-KEM private keys are then set to null.

**Important distinction:** this is already a hybrid ECDH + ML-KEM-1024 exchange in the current upstream code. It is not yet the requested X25519 + ML-KEM-1024 design. The inspected code does not show an explicit transcript hash/context binding passed into the hybrid KDF. Do not describe concatenation plus key derivation as a formally reviewed hybrid combiner or authenticated transcript until the complete handshake and key-derivation implementation have been audited.

The exact primitive was confirmed in `Crypto/CryptoLibs/BouncyCastle.cs`: the current ECDH implementation uses `secp521r1` (compressed public point encoding), not X25519. Peer public bytes are decoded as a curve point and used for ECDH; validation behavior should be tested against malformed/off-curve inputs before protocol reuse. The handshake also relies on the surrounding identity/signature and transport behavior; those need a complete end-to-end authentication/downgrade review.

## 4. Existing message encryption

Upstream `Streaming/MessageCrypto.cs` exposes legacy `spixi1` and `spixi2` modes:
- `spixi1`: AES-GCM encryption followed by ChaCha encryption.
- `spixi2`: derives AES and ChaCha keys/IVs from a 64-byte random nonce using SHA3-512 over `base_key || nonce`; applies AES-GCM and then ChaCha20-Poly1305 with AAD.
- `rsa2`: generates temporary AES/ChaCha keys, encrypts payload with Spixi2, and encrypts those temporary keys to the recipient public key.

This dual-AEAD construction is existing wire compatibility behavior. It must not be casually replaced or partially reimplemented in Rust. The Rust core needs explicit versioned message framing and golden compatibility tests before any cutover. A new protocol version should use one reviewed AEAD (for example ChaCha20-Poly1305 or AES-256-GCM) rather than assume that chaining two AEADs automatically improves security.

## 5. Contact key persistence and lifecycle

Upstream `Streaming/Friends/Friend.cs` serializes contact state in a versioned binary format. The inspected deserializer reads:
- RSA public key
- `aesKey`
- `chachaKey`
- handshake status and protocol version
- ephemeral ECDH private key
- ML-KEM private key
- AES salt
- stream capabilities and supported protocols

The same class contains comments explicitly warning that AES and ChaCha keys are kept in plaintext in memory. The serialized friend record includes these key fields. This establishes a high-priority key-at-rest review: determine exact filesystem location, OS sandbox/file protection, backup behavior, and whether any additional encryption wraps the record. Do not change the binary format in place; introduce a versioned migration with rollback and corruption recovery.

The legacy key exchange (`Friend.sendKeys/receiveKeys`) distributes long-lived AES/ChaCha keys encrypted with RSA. The newer handshake has distinct `keys2` flow. Existing contacts may therefore be on different protocol versions and need a compatibility matrix.

## 6. Safe Rust integration boundary

Do not put cryptographic operations in MAUI page code. Introduce a narrow adapter behind the existing stream send/receive boundary:
- C# adapter owns message serialization and calls a versioned native API.
- Rust owns cryptographic key material, session state, nonce/counter handling, ratchet state, and authenticated encryption.
- FFI accepts explicit byte buffers and lengths; no implicit string encoding, pointer ownership ambiguity, or panic crossing the ABI.
- Persistent session updates must be atomic with message acceptance/send state; duplicate and replay handling must be deterministic.
- Existing Spixi/Ixian wire format remains the legacy path until a negotiated versioned protocol is deployed.
- Keep wallet identity/address signing distinct from per-device E2EE identity and device/session keys.

## 7. Required next implementation gates

1. Confirm ECDH curve and key validation in `Crypto/CryptoLibs/BouncyCastle.cs`; inspect the full `deriveSymmetricKey` implementation and all `AcceptAdd2Message` / `Keys2Message` serialization.
2. Trace `StreamMessage.encrypt/decrypt/sign` and exact AAD construction, message IDs, and signature verification.
3. Define a versioned authenticated handshake transcript including protocol/version negotiation, identities, ephemeral public keys, KEM public key/ciphertext, roles, and selected algorithms.
4. Use a reviewed hybrid combiner/KDF construction; do not invent a bespoke combiner.
5. Design Double Ratchet session state and skipped-key limits with atomic storage and replay protection.
6. Build Rust unit/property/fuzz tests, then C ABI tests, then Android ABI/package tests.
7. Add Alice→Bob and Bob→Alice tests across online/offline, out-of-order, replay, app restart, and recovery.
8. Only after golden vectors and migration tests pass, route a negotiated new protocol through `dust-e2ee`.

## 8. Verification status

- Source files were fetched from the Dust Chat feature branch and upstream Ixian-Core master for static inspection.
- This document records source-level observations, not a cryptographic audit or penetration test.
- No Rust implementation, APK, two-device run, or security certification is claimed.
