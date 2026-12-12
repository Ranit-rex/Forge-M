#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code)]

//! Rust-only CastDoo rewrite foundation.
//!
//! Platform adapters are deliberately kept behind Rust traits so UI, session state,
//! transport and capture implementations can be tested without Android hardware.

pub mod motion;
pub mod navigation;
pub mod session;

pub const TEMP_APP_NAME: &str = "Forge M";
pub const TEMP_APPLICATION_ID: &str = "com.forgem.native";

#[cfg(test)]
mod tests {
    #[test]
    fn temporary_identity_is_not_castdoo_package() {
        assert_ne!(super::TEMP_APPLICATION_ID, "com.castdoo.app");
    }
}
