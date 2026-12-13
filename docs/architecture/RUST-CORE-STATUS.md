# Rust E2EE core status

## Current state

The Cargo workspace contains the `dust-e2ee` native crate, built as `rlib`, `cdylib` and `staticlib`. The C ABI currently exports only ABI/core version metadata.

A provisional bounded envelope codec now exists in `rust/dust-e2ee/src/wire.rs`. It parses and serializes a fixed 181-byte header, enforces a 1 MiB ciphertext cap, checks exact framing lengths, rejects unsupported versions/suites and reserved flags, and includes unit tests for round trips and malformed inputs.

**The codec is not cryptography.** It does not authenticate, encrypt, decrypt, validate identity trust, validate ratchet public keys, detect replay, or advance session state. The format is provisional and must not be used for production traffic. No X25519, ML-KEM, signatures, HKDF, AEAD, handshake, Double Ratchet, PQ ratchet or protected storage is implemented.

## ABI contract

- C symbol prefix: `dust_e2ee_`
- ABI version: `1`
- Core version encoding: `0x00MMmmpp`
- Header: `rust/dust-e2ee/include/dust_e2ee.h`
- Native crate: `rust/dust-e2ee`
- No operational crypto functions are exposed through C ABI.

## Current framing draft

- Design: `docs/security/DUST-E2EE-V1-WIRE-FORMAT-DRAFT.md`
- Codec: `rust/dust-e2ee/src/wire.rs`
- Header size: 181 bytes; maximum ciphertext: 1,048,576 bytes; tag: 16 bytes.
- Candidate suite ID `0x0001` is only a reserved draft identifier, not approval of AES-GCM implementation or suite composition.
- The exact header bytes are intended to become AEAD associated data, but this codec does not verify a tag.

## Next gates

1. Run formatting, Clippy and Rust tests in CI. The workflow currently selects the Rust `stable` channel (it does not pin an exact toolchain release); the current environment did not provide Cargo/rustc, and GitHub Actions has not produced a run for this branch.
2. Review the field set, identifiers, registries, timestamp policy, nonce strategy and authenticated outer envelope independently before freezing wire compatibility.
3. Select exact audited/maintained crates for X25519, FIPS 203 ML-KEM-1024, HKDF-SHA-256, Ed25519 compatibility and one AEAD. Record audit status, MSRV, features, licenses and transitive dependencies.
4. Independently review the hybrid KEM combiner, transcript construction and PQ-ratchet design.
5. Publish deterministic primitive and protocol vectors; fuzz the parser and FFI boundaries.
6. Design opaque handles, explicit buffer ownership, bounded inputs, stable error codes and panic containment before operational C ABI methods.
7. Integrate Android ABI builds and load tests only after the API and protocol are stable.

No production cryptographic capability, protocol security, successful build/test run, Android native integration or CI-green status should be inferred from the current code.
