# Dust Chat — repository baseline audit

**Audit date:** 2026-12-13  
**Audited branch:** `master`  
**Working branch:** `feature/dust-chat-foundation`  
**Scope:** repository structure, MAUI project configuration, Android packaging declarations, and current GitHub Actions workflow. This is a source/configuration review, not a security audit or a successful build report.

## 1. Starting point

Dust Chat currently contains a fork/copy of the Spixi .NET MAUI application. The repository includes:

- `Spixi/` — MAUI application source and platform-specific code.
- `Spixi-UnitTests/` — MSTest project.
- `Spixi-PushService/` — push-service project.
- `SPIXI.sln` — solution.
- `.github/workflows/dotnet.yml` — current CI workflow.

The current README still describes the product as Spixi and gives upstream Spixi/Ixian clone/build instructions. Product branding and build documentation therefore have not yet been migrated to Dust Chat.

## 2. Confirmed project configuration

From `Spixi/Spixi.csproj`:

- Targets .NET 10 MAUI for Android, iOS, Mac Catalyst, and Windows.
- Android minimum supported API is 23; target SDK is 35.
- Android runtime identifiers are currently `android-arm64;android-arm`.
- RocksDB native assets are declared for `arm64-v8a`, `armeabi-v7a`, and `x86_64`.
- Application title remains `Spixi`.
- Application ID remains `com.ixilabs.spixi`.
- Root namespace remains `Spixi`.
- The project imports Ixian-Core from a sibling checkout using `..\\..\\Ixian-Core\\IXICore.projitems`.

**Migration caution:** do not change the application ID or identity/storage formats as a cosmetic rename. Existing installs, identity files, encrypted data, and protocol compatibility require an explicit migration/compatibility plan. Keep third-party Ixian/Spixi identifiers and license notices where they describe upstream components.

## 3. CI and test baseline

The current workflow:

- Runs on `windows-latest`.
- Checks out Spixi and Ixian-Core.
- Installs .NET 10 and the MAUI workload.
- Builds only `net10.0-windows10.0.19041.0`.
- Runs the existing unit-test project against the Windows target.

The current unit-test project itself targets only `net10.0-windows10.0.19041.0`.

Consequences:

- The workflow does not currently build the Android target.
- It does not package or inspect an Android APK/AAB.
- It does not test Android native library loading or ABI coverage.
- It does not perform two-device Alice/Bob encrypted-message integration tests.
- A green run of this workflow is not evidence that an Android release or the planned Dust E2EE implementation works.

The workflow uses `actions/checkout@v4` and `actions/setup-dotnet@v3`. Update action versions only as part of a deliberate CI change, then validate the resulting workflow.

## 4. Android ABI considerations

The project currently declares `android-arm64` and `android-arm` as runtime identifiers, while its RocksDB native libraries also include `x86_64`. This needs to be reconciled with the supported emulator/device matrix before introducing `libdust_e2ee.so`.

The Rust core should be built and packaged per explicitly supported Android ABI. CI should inspect the final APK contents and verify that the expected native library is present for each ABI; compilation alone is insufficient.

## 5. Security and protocol work still required

No Dust Rust cryptographic core or C ABI integration has been established by this baseline review. Before implementing the proposed protocol, the team must map the existing identity, handshake, message encryption, persistence, and transport paths in both Spixi and Ixian-Core.

The planned hybrid exchange (X25519 + ML-KEM-1024), transcript authentication, HKDF combiner, signature strategy, AEAD choice, and ratchet must be specified and independently reviewed as a coherent protocol. Do not treat a KEM implementation or successful compilation as proof of end-to-end security.

Required acceptance tests include at minimum:

- Alice sends to Bob and Bob sends to Alice on separate app instances/devices.
- Offline delivery and reconnect.
- Out-of-order messages and skipped message keys.
- Replay rejection and duplicate handling.
- Session restart, persistence, and recovery.
- Device/key replacement and downgrade/session-mix-up rejection.
- Android native loading and supported ABI packaging.

## 6. Next implementation sequence

1. Map the existing cryptographic and message lifecycle, including all Ixian-Core dependencies and persisted key material.
2. Establish Android CI and reproducible native build/package checks without breaking existing targets.
3. Define and test the Rust `dust-e2ee` API independently before connecting it to MAUI.
4. Add the C ABI and Android P/Invoke/native-library integration.
5. Add Alice/Bob integration tests and security regression tests.
6. Migrate product branding/UI in a compatibility-preserving sequence.

## 7. Verification status

- Repository metadata and source files: inspected through GitHub.
- Branch `feature/dust-chat-foundation`: created.
- Local .NET/Rust build: **not run** in this environment.
- Android APK installation/device tests: **not run**.
- Two-user E2EE integration tests: **not run**.
- Independent cryptographic security audit: **not performed**.

Do not mark any of these verification items as passed until there is a reproducible CI/device result.
