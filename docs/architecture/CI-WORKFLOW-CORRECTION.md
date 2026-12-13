# Dust Chat — CI workflow correction

**Date:** 2026-12-13  
**Branch:** `feature/dust-chat-foundation`  
**Scope:** static review and correction of `.github/workflows/dotnet.yml`.

## Problems found

1. The previous workflow set a global working directory of `Spixi`, then invoked `Spixi/Spixi.csproj` and `Spixi.sln`. Those paths are repository-root-relative, so they resolve incorrectly from that working directory.
2. The Ixian-Core checkout used `${{ github.ref_name }}`. Dust Chat feature branches are not guaranteed to exist in the separate `ProjectIxian/Ixian-Core` repository. A feature-branch run could therefore fail before restore/build.
3. The workflow only ran on pushes to `master` and `development`; it did not validate feature-branch pushes or pull requests.
4. The old workflow did not provide a manual `workflow_dispatch` trigger.

## Changes made

- Removed the global working-directory default and made repository-root paths explicit.
- Checked out Dust Chat into `Dust-Chat` and Ixian-Core into the sibling `Ixian-Core` directory required by the existing relative project import.
- Removed the Ixian-Core branch override so its default branch is used.
- Added push validation for `feature/**`, pull-request validation targeting `master`/ `development`, and manual dispatch.
- Added read-only repository permissions and a job timeout.
- Updated checkout and setup-dotnet actions to v5.
- Kept the existing Windows build/test target; this change does not claim Android build coverage.

## Workflow activation caveat

The repository default branch is still `master`, where `.github/workflows/dotnet.yml` contains the inherited Spixi workflow. The Dust Chat CI definition described here exists on `feature/dust-chat-foundation` only; it has not been copied to or merged into `master`.

Consequences:

- The new workflow is present in the feature branch and includes a `push` trigger for `feature/**`, but GitHub currently reports no workflow runs for this branch and no status checks for the latest commit.
- GitHub's manual `workflow_dispatch` trigger requires the workflow file to exist on the repository's default branch. Therefore, the manual trigger is not yet available while the new workflow remains feature-branch-only.
- Do not change `master` merely to make the workflow discoverable. Decide explicitly whether to change the repository default branch or merge the workflow through the project's normal review process.
- Also verify that GitHub Actions is enabled for this fork in repository Settings → Actions. The absence of runs alone does not establish whether Actions is disabled or whether an event was not accepted.

## Commands now executed by CI

From the Dust Chat repository root:

- `dotnet workload install maui`
- `dotnet restore SPIXI.sln`
- `dotnet build Spixi/Spixi.csproj --configuration Release --framework net10.0-windows10.0.19041.0 --no-restore -p:Platform=x64`
- `dotnet test SPIXI.sln --configuration Release --framework net10.0-windows10.0.19041.0 --no-restore -p:Platform=x64`

## Remaining CI work

- Add Android restore/build and APK packaging on a Linux or Windows runner with the required Android workload.
- Verify all required native ABIs in the packaged APK, including the future `libdust_e2ee.so`.
- Add Rust cross-compilation checks for the Android ABI matrix; the current `rust-core` job only runs host-side formatting, Clippy, and unit tests on Ubuntu.
- Add two-party E2EE integration tests (Alice to Bob and Bob to Alice), including offline, replay, out-of-order, restart, and recovery cases, after operational crypto and session state exist.
- Confirm whether the solution includes projects whose Windows-only targets require additional CI setup.
- Obtain and inspect a real GitHub Actions run for this branch before treating either CI job as verified.

## Verification

- Workflow file was committed and fetched back from GitHub to verify the saved content.
- GitHub Actions execution for this commit: **not yet confirmed**.
- Windows build/test: **not yet run/verified**.
- Android APK build/install: **not run**.
- E2EE and cryptographic security tests: **not implemented or run**.

A successful workflow run must be inspected before describing CI as green.
