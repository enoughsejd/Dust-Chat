//! Dust E2EE native core boundary.
//!
//! This crate intentionally exposes only ABI metadata at this stage. No
//! cryptographic operation is implemented until its protocol and vetted
//! dependency set have been reviewed and pinned.

/// Stable C ABI version. Increment only for incompatible ABI changes.
pub const ABI_VERSION: u32 = 1;

/// Dust E2EE core semantic version encoded as 0x00MMmmpp.
pub const CORE_VERSION: u32 = 0x0001_0000;

/// Returns the C ABI version supported by this native library.
#[no_mangle]
pub extern "C" fn dust_e2ee_abi_version() -> u32 {
    ABI_VERSION
}

/// Returns the core version encoded as 0x00MMmmpp.
#[no_mangle]
pub extern "C" fn dust_e2ee_core_version() -> u32 {
    CORE_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_stable_version_metadata() {
        assert_eq!(dust_e2ee_abi_version(), 1);
        assert_eq!(dust_e2ee_core_version(), 0x0001_0000);
    }
}
