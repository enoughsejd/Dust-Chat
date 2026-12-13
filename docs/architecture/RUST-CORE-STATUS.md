# Rust E2EE core status

## Current state

The repository now contains an initial Cargo workspace at `rust/` and a native library crate named `dust-e2ee`. It builds as Rust library, C dynamic library and static library. Its only exported C ABI functions report ABI/core versions.

This is deliberately a non-cryptographic scaffold. It does not implement X25519, ML-KEM, signatures, HKDF, AEAD, a handshake, a ratchet, storage, or message encryption. The absence of those APIs prevents callers from mistaking placeholder code for security functionality.

## ABI contract

- C symbol prefix: `dust_e2ee_`
- ABI version: `1`
- Core version encoding: `0x00MMmmpp`
- Header: `rust/dust-e2ee/include/dust_e2ee.h`
- Native crate: `rust/dust-e2ee`

## Next gates

1. Add Rust toolchain pinning and CI that runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test --workspace`.
2. Select exact audited/maintained crates and versions for X25519, FIPS 203 ML-KEM-1024, HKDF-SHA-256, Ed25519 compatibility and one AEAD. Record audit status, MSRV, features and licenses before adding dependencies.
3. Write the protocol specification and test vectors before exposing cryptographic functions through FFI.
4. Design opaque handles, explicit buffer ownership, bounded input sizes, stable error codes and panic containment before adding operational C ABI methods.
5. Integrate Android ABI builds and load tests only after the crate's API is stable.

No production cryptographic capability should be inferred from the current crate scaffold.
