# Rust cryptography dependency review (initial)

**Review date:** 2026-12-13  
**Purpose:** shortlist candidate Rust crates for Dust E2EE. This is a dependency-screening note, not a security audit, formal approval, or protocol design.

## Executive decision

Do **not** add cryptographic dependencies to the production crate yet. The current Cargo workspace remains dependency-free until the protocol, Android target matrix, randomness source, FFI boundaries and crate versions are reviewed together.

A candidate's popularity, FIPS-standard algorithm implementation or NCC Group audit of a different crate does not certify the complete Dust Chat protocol.

## Candidate shortlist

| Primitive | Candidate | Current docs version observed | Findings / caveats |
|---|---|---:|---|
| ML-KEM-1024 | RustCrypto `ml-kem` | 0.3.8 | Implements final NIST FIPS 203; Apache-2.0 OR MIT. Docs explicitly state the implementation has **never been independently audited**. Optional `zeroize` feature. Must validate Android ARMv7/ARM64/x86_64 support and exact feature graph. |
| X25519 | RustCrypto `x25519-dalek` | 3.0.0 | Pure Rust over curve25519-dalek; RFC 7748 vectors; MSRV 1.85; edition 2024. Default features include zeroize and precomputed tables; table option adds about 400 KB. Review Android Rust toolchain/edition support and zeroization semantics. |
| Ed25519 | RustCrypto `ed25519-dalek` | 3.0.0 | Pure Rust signing/verification; review compatibility with existing Ixian identity keys and serialization before using it as a replacement. |
| HKDF | RustCrypto `hkdf` | 0.13.0 | Generic HKDF implementation. Pair with SHA-256 and a written, transcript-bound context schedule; library use alone does not make a hybrid combiner correct. |
| AEAD option A | RustCrypto `aes-gcm` | 0.11.1 | NCC Group audit reported no significant findings. Constant-time caveat applies to targets without constant-time multiplication; confirm Android CPU/backend behavior. |
| AEAD option B | RustCrypto `chacha20poly1305` | 0.11.0 | NCC Group audit reported no significant findings. Constant-time caveat applies to targets without constant-time multiplication; pure software implementation may suit devices without AES acceleration. |

## Important ML-KEM finding

The current RustCrypto `ml-kem` docs identify the implementation as FIPS 203 and disclose that it has never been independently audited. Recent changelog entries include timing-hardening changes for particular targets. This is a reason to keep it as a candidate for evaluation, not a reason to assume it is production-ready. We must compare available implementations, review their provenance and side-channel posture, and consider an external audit before production rollout.

## AEAD decision remains open

The user's original target includes AES-256-GCM. Both AES-GCM and ChaCha20-Poly1305 have documented NCC Group audits in the current RustCrypto crate docs. Selection should be based on:
- Android ARMv7, ARM64 and x86_64 correctness and performance;
- whether the selected backend is constant-time on each supported CPU;
- nonce construction, uniqueness guarantees and per-key message limits;
- existing protocol interoperability and migration requirements;
- reproducible builds and dependency/license policy.

Only one AEAD suite should be negotiated for a session. Do not chain AES-GCM and ChaCha20-Poly1305 as a substitute for protocol design.

## Required pre-merge checks

1. Pin exact versions in Cargo.toml and commit Cargo.lock for application builds.
2. Review transitive dependencies, features, licenses, MSRV, maintenance and security advisories.
3. Run upstream known-answer tests and independent test vectors, including malformed inputs.
4. Test each crate on Android ARMv7, ARM64 and x86_64; confirm entropy comes from the OS CSPRNG.
5. Confirm secret types zeroize on drop where possible; document copies, serialization and panic/debug exposure.
6. Review cryptographic APIs and protocol composition independently. No custom KDF combiner or custom ratchet is accepted without expert review.
7. Obtain an external review/audit before claiming production-grade post-quantum security.

## Source references

- ML-KEM: https://docs.rs/crate/ml-kem/latest and https://docs.rs/crate/ml-kem/latest/source/CHANGELOG.md
- X25519: https://docs.rs/crate/x25519-dalek/latest
- Ed25519: https://docs.rs/crate/ed25519-dalek/latest
- HKDF: https://docs.rs/crate/hkdf/latest
- AES-GCM: https://docs.rs/crate/aes-gcm/latest
- ChaCha20-Poly1305: https://docs.rs/crate/chacha20poly1305/latest

**Status:** shortlist only. No cryptographic dependency has been added to `rust/dust-e2ee`; no cryptographic operation is implemented.
