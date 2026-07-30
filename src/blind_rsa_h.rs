use super::*;
use crate::gen::types_h::{BNMONTCTX, EVPMD, EVPPKEY};

pub const BRSA_DEFAULT_SALT_LENGTH: u64 = -1i32 as u64 as u64;

/// Hash functions
pub(crate) const BRSA_SHA256: u32 = 0;

pub(crate) const BRSA_SHA384: u32 = 1;

pub(crate) const BRSA_SHA512: u32 = 2;

/// Context
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSAContext {
    pub(crate) evp_md: *const EVPMD,
    pub(crate) salt_len: u64,
}

/// Blind message to be signed
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSABlindMessage {
    pub(crate) blind_message: *mut u8,
    pub(crate) blind_message_len: u64,
}

/// Secret blinding factor
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSABlindingSecret {
    pub(crate) secret: *mut u8,
    pub(crate) secret_len: u64,
}

/// RSA blind signature
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSABlindSignature {
    pub(crate) blind_sig: *mut u8,
    pub(crate) blind_sig_len: u64,
}

/// RSA signature of an unblinded message
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSASignature {
    pub(crate) sig: *mut u8,
    pub(crate) sig_len: u64,
}

/// An RSA public key
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSAPublicKey {
    pub(crate) evp_pkey: *mut EVPPKEY,
    pub(crate) mont_ctx: *mut BNMONTCTX,
}

/// An RSA secret key
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSASecretKey {
    pub(crate) evp_pkey: *mut EVPPKEY,
}

/// A serialized representation of a key
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSASerializedKey {
    pub(crate) bytes: *mut u8,
    pub(crate) bytes_len: u64,
}

/// A message randomizer ("noise" added before the message to be signed)
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSAMessageRandomizer {
    pub(crate) noise: [u8; 32],
}
