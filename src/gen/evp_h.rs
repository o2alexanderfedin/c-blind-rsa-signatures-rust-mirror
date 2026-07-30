use super::*;
use crate::gen::asn1_h::Asn1TypeSt;
use crate::gen::obj_mac_h::NID_rsaEncryption;
use crate::gen::types_h::EVPCIPHER;
use crate::{EvpCipherCtxSt, EvpCipherSt, EvpMdSt, EvpPkeyCtxSt, OsslLibCtxSt};

pub const EVP_PKEY_RSA: i32 = NID_rsaEncryption as i32;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EVPCTRLTLS11MULTIBLOCKPARAM {
    pub(crate) out: *mut u8,
    pub(crate) inp: *const u8,
    pub(crate) len: u64,
    pub(crate) interleave: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpCipherInfoSt {
    pub(crate) cipher: *const EVPCIPHER,
    pub(crate) iv: [u8; 16],
}

pub(crate) type EVPCIPHERINFO = EvpCipherInfoSt;

/// Password based encryption function
pub(crate) type EVPPBEKEYGEN = unsafe extern "C" fn(
    *mut EvpCipherCtxSt,
    *const i8,
    i32,
    *mut Asn1TypeSt,
    *const EvpCipherSt,
    *const EvpMdSt,
    i32,
) -> i32;

pub(crate) type EVPPBEKEYGENEX = unsafe extern "C" fn(
    *mut EvpCipherCtxSt,
    *const i8,
    i32,
    *mut Asn1TypeSt,
    *const EvpCipherSt,
    *const EvpMdSt,
    i32,
    *mut OsslLibCtxSt,
    *const i8,
) -> i32;

pub(crate) type EVPPKEYGenCb = unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32;
