use super::*;
use crate::{BioAddrSt, BioAddrinfoSt, BioMethodSt, BioSt, StackStBIO};
use crate::gen::stack_h::OPENSSLSTACK;
use crate::gen::types_h::{BIO, SSL};

/// the BIO FLAGS values 0x1000 to 0x8000 are reserved for internal KTLS flags
pub(crate) type BIOADDR = BioAddrSt;

pub(crate) type BIOADDRINFO = BioAddrinfoSt;

pub(crate) type BIOCallbackFn =
    unsafe extern "C" fn(*mut BioSt, i32, *const i8, i32, i64, i64) -> i64;

pub(crate) type BIOCallbackFnEx =
    unsafe extern "C" fn(*mut BioSt, i32, *const i8, u64, i32, i64, i32,
        *mut u64) -> i64;

pub(crate) type BIOMETHOD = BioMethodSt;

pub(crate) type BIOInfoCb = unsafe extern "C" fn(*mut BioSt, i32, i32) -> i32;

pub(crate) type BioInfoCb = unsafe extern "C" fn(*mut BioSt, i32, i32) -> i32;

/// clang-format off
pub(crate) type SkBIOCompfunc =
    unsafe extern "C" fn(*const *const BioSt, *const *const BioSt) -> i32;

/// clang-format off
pub(crate) type SkBIOFreefunc = unsafe extern "C" fn(*mut BioSt) -> ();

/// clang-format off
pub(crate) type SkBIOCopyfunc =
    unsafe extern "C" fn(*const BioSt) -> *mut BioSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_bio_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut BioSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut BioSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut BIO as *mut BioSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_bio_type(ptr: *mut BIO) -> *mut BIO {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_bio_sk_type(sk: *const StackStBIO)
    -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_bio_sk_type(sk: *mut StackStBIO)
    -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_bio_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const BioSt, *const *const BioSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_bio_copyfunc_type(cpy:
        unsafe extern "C" fn(*const BioSt) -> *mut BioSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_bio_freefunc_type(fr:
        unsafe extern "C" fn(*mut BioSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// Prefix and suffix callback in ASN1 BIO
pub(crate) type Asn1PsFunc =
    unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32;

pub(crate) type BIODgramSctpNotificationHandlerFn =
    unsafe extern "C" fn(*mut BioSt, *mut (), *mut ()) -> ();

/// BIO_sendmmsg/BIO_recvmmsg-related definitions
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct BioMsgSt {
    pub(crate) data: *mut (),
    pub(crate) data_len: u64,
    pub(crate) peer: *mut BIOADDR,
    pub(crate) local: *mut BIOADDR,
    pub(crate) flags: u64,
}

/// BIO_sendmmsg/BIO_recvmmsg-related definitions
pub(crate) type BIOMSG = BioMsgSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct BioMmsgCbArgsSt {
    pub(crate) msg: *mut BIOMSG,
    pub(crate) stride: u64,
    pub(crate) num_msg: u64,
    pub(crate) flags: u64,
    pub(crate) msgs_processed: *mut u64,
}

pub(crate) type BIOMMSGCBARGS = BioMmsgCbArgsSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct BioPollDescriptorSt {
    pub(crate) type_: u32,
    pub(crate) value: BioPollDescriptorStU0,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union BioPollDescriptorStU0 {
    pub(crate) fd: i32,
    pub(crate) custom: *mut (),
    pub(crate) custom_ui: u64,
    pub(crate) ssl: *mut SSL,
}

pub(crate) type BIOPOLLDESCRIPTOR = BioPollDescriptorSt;

pub(crate) const BIO_PARSE_PRIO_HOST: u32 = 0;

pub(crate) const BIO_PARSE_PRIO_SERV: u32 = 1;

pub(crate) const BIO_LOOKUP_CLIENT: u32 = 0;

pub(crate) const BIO_LOOKUP_SERVER: u32 = 1;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union BIOSockInfoU {
    pub(crate) addr: *mut BIOADDR,
}

pub(crate) const BIO_SOCK_INFO_ADDRESS: u32 = 0;
