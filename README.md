# Dust Chat

Dust Chat is an in-progress decentralized communications client based on the Ixian/Spixi codebase. The repository is being migrated incrementally; it is not yet a production-ready Dust E2EE messenger.

## Current implementation status

The `feature/dust-chat-foundation` branch currently contains:

- The inherited .NET 10 MAUI Spixi application and its existing Ixian transport/message stack.
- A Rust workspace with the `dust-e2ee` native crate.
- A provisional, bounded binary envelope codec with unit tests.
- Architecture and security design notes describing the migration boundary and open review gates.
- CI jobs for Rust formatting, Clippy, tests, and the existing Windows MAUI build/test path.

**Important security status:** the Rust crate currently provides framing and ABI version metadata only. It does not implement X25519, ML-KEM, signatures, HKDF, AEAD encryption/decryption, an authenticated handshake, Double Ratchet, replay protection, or protected session storage. The provisional wire format must not be used for production traffic. The legacy Ixian encryption path remains separate and must not be silently reinterpreted as Dust E2EE.

## Architecture and security documents

- [Repository baseline audit](docs/architecture/BASELINE-AUDIT.md)
- [Message and cryptographic data-flow audit](docs/architecture/MESSAGE-CRYPTO-DATA-FLOW.md)
- [Rust core status](docs/architecture/RUST-CORE-STATUS.md)
- [CI workflow correction](docs/architecture/CI-WORKFLOW-CORRECTION.md)
- [Dust E2EE v1 protocol design draft](docs/security/DUST-E2EE-V1-PROTOCOL-DRAFT.md)
- [Provisional v1 wire format](docs/security/DUST-E2EE-V1-WIRE-FORMAT-DRAFT.md)
- [Rust cryptography dependency review](docs/security/RUST-CRYPTO-DEPENDENCY-REVIEW.md)

These documents distinguish source-level observations and design proposals from implemented or independently verified security properties.

## Repository layout

- `Spixi/` — existing .NET MAUI client.
- `Spixi-UnitTests/` — existing MSTest project.
- `Spixi-PushService/` — platform push notification service.
- `rust/dust-e2ee/` — Rust native core boundary and provisional wire codec.
- `docs/architecture/` — migration and implementation audits.
- `docs/security/` — protocol and cryptographic design drafts.
- `.github/workflows/dotnet.yml` — Rust checks and existing Windows build/test workflow.

## Development prerequisites

- .NET 10 SDK and the .NET MAUI workload for the inherited client.
- A stable Rust toolchain with `rustfmt` and `clippy` for the native crate.
- A sibling checkout of Ixian-Core, because the MAUI project imports its project items by relative path.

## Rust checks

Run from the repository root:

```bash
cd rust
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

## Existing MAUI Windows checks

The CI workflow checks out Ixian-Core as a sibling directory and runs the existing Windows target:

```powershell
dotnet workload install maui
dotnet restore SPIXI.sln
dotnet build Spixi/Spixi.csproj --configuration Release --framework net10.0-windows10.0.19041.0 --no-restore -p:Platform=x64
dotnet test SPIXI.sln --configuration Release --framework net10.0-windows10.0.19041.0 --no-restore -p:Platform=x64
```

The current workflow does not establish Android APK/AAB build coverage, Android native-library loading, two-device E2EE interoperability, or production security. Check the GitHub Actions run results rather than inferring success from the workflow definition.

## Migration principles

1. Preserve existing account identity, contact data, message history, and legacy protocol compatibility.
2. Keep the new Dust E2EE protocol versioned and separate from legacy Ixian messages.
3. Do not expose operational cryptography through the C ABI until protocol review, dependency review, test vectors, and FFI safety gates are complete.
4. Add Android ABI packaging and device tests before claiming Android native integration.
5. Do not claim production-grade post-quantum security or independent audit status without evidence.

## License

This repository retains the upstream license and notices. See [LICENSE](LICENSE) and preserve attribution for inherited Ixian/Spixi components.
