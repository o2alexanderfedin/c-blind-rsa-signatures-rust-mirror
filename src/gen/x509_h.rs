use super::*;
use crate::{
    StackStX509, StackStX509ALGOR, StackStX509ATTRIBUTE, StackStX509CRL,
    StackStX509EXTENSION, StackStX509INFO, StackStX509NAME,
    StackStX509NAMEENTRY, StackStX509REVOKED, X509AttributesSt, X509CertAuxSt,
    X509CinfSt, X509CrlInfoSt, X509CrlSt, X509ExtensionSt, X509NameEntrySt,
    X509NameSt, X509ReqInfoSt, X509ReqSt, X509RevokedSt, X509SigSt, X509St,
};
use crate::gen::evp_h::EVPCIPHERINFO;
use crate::gen::stack_h::OPENSSLSTACK;
use crate::gen::types_h::{
    ASN1BITSTRING, ASN1IA5STRING, ASN1INTEGER, ASN1OBJECT, ASN1OCTETSTRING,
    ASN1TIME, ASN1TYPE, EVPPKEY, X509, X509ALGOR, X509CRL, X509NAME,
    X509PUBKEY, X509REVOKED,
};

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct X509AlgorSt {
    pub(crate) algorithm: *mut ASN1OBJECT,
    pub(crate) parameter: *mut ASN1TYPE,
}

/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) type SkX509NAMECompfunc =
    unsafe extern "C" fn(*const *const X509NameSt, *const *const X509NameSt)
        -> i32;

/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) type SkX509NAMEFreefunc =
    unsafe extern "C" fn(*mut X509NameSt) -> ();

/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) type SkX509NAMECopyfunc =
    unsafe extern "C" fn(*const X509NameSt) -> *mut X509NameSt;

#[inline]
/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) extern "C" fn sk_x509_name_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509NameSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509NameSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509NAME as *mut X509NameSt) };
}

#[inline]
/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_type(ptr: *mut X509NAME)
    -> *mut X509NAME {
    return ptr;
}

#[inline]
/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_name_sk_type(sk:
        *const StackStX509NAME) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_sk_type(sk:
        *mut StackStX509NAME) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509NameSt,
            *const *const X509NameSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509NameSt) -> *mut X509NameSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// Needed stacks for types defined in other headers */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509NameSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type SkX509Compfunc =
    unsafe extern "C" fn(*const *const X509St, *const *const X509St) -> i32;

pub(crate) type SkX509Freefunc = unsafe extern "C" fn(*mut X509St) -> ();

pub(crate) type SkX509Copyfunc =
    unsafe extern "C" fn(*const X509St) -> *mut X509St;

#[inline]
pub(crate) extern "C" fn sk_x509_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509St) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509St)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509 as *mut X509St) };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_type(ptr: *mut X509) -> *mut X509 {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_x509_sk_type(sk: *const StackStX509)
    -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_sk_type(sk: *mut StackStX509)
    -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509St, *const *const X509St)
            -> i32) -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509St) -> *mut X509St)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509St) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type SkX509REVOKEDCompfunc =
    unsafe extern "C" fn(*const *const X509RevokedSt,
        *const *const X509RevokedSt) -> i32;

pub(crate) type SkX509REVOKEDFreefunc =
    unsafe extern "C" fn(*mut X509RevokedSt) -> ();

pub(crate) type SkX509REVOKEDCopyfunc =
    unsafe extern "C" fn(*const X509RevokedSt) -> *mut X509RevokedSt;

#[inline]
pub(crate) extern "C" fn sk_x509_revoked_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509RevokedSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509RevokedSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut X509REVOKED as *mut X509RevokedSt)
    };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_revoked_type(ptr: *mut X509REVOKED)
    -> *mut X509REVOKED {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_x509_revoked_sk_type(sk:
        *const StackStX509REVOKED) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_revoked_sk_type(sk:
        *mut StackStX509REVOKED) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_revoked_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509RevokedSt,
            *const *const X509RevokedSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_revoked_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509RevokedSt) -> *mut X509RevokedSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_revoked_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509RevokedSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type SkX509CRLCompfunc =
    unsafe extern "C" fn(*const *const X509CrlSt, *const *const X509CrlSt)
        -> i32;

pub(crate) type SkX509CRLFreefunc =
    unsafe extern "C" fn(*mut X509CrlSt) -> ();

pub(crate) type SkX509CRLCopyfunc =
    unsafe extern "C" fn(*const X509CrlSt) -> *mut X509CrlSt;

#[inline]
pub(crate) extern "C" fn sk_x509_crl_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509CrlSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509CrlSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509CRL as *mut X509CrlSt) };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_crl_type(ptr: *mut X509CRL)
    -> *mut X509CRL {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_x509_crl_sk_type(sk:
        *const StackStX509CRL) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_crl_sk_type(sk: *mut StackStX509CRL)
    -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_crl_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509CrlSt, *const *const X509CrlSt)
            -> i32) -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_crl_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509CrlSt) -> *mut X509CrlSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_crl_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509CrlSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type X509ALGORS = StackStX509ALGOR;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct X509ValSt {
    pub(crate) not_before: *mut ASN1TIME,
    pub(crate) not_after: *mut ASN1TIME,
}

pub(crate) type X509VAL = X509ValSt;

pub(crate) type X509SIG = X509SigSt;

pub(crate) type X509NAMEENTRY = X509NameEntrySt;

/// clang-format off
pub(crate) type SkX509NAMEENTRYCompfunc =
    unsafe extern "C" fn(*const *const X509NameEntrySt,
        *const *const X509NameEntrySt) -> i32;

/// clang-format off
pub(crate) type SkX509NAMEENTRYFreefunc =
    unsafe extern "C" fn(*mut X509NameEntrySt) -> ();

/// clang-format off
pub(crate) type SkX509NAMEENTRYCopyfunc =
    unsafe extern "C" fn(*const X509NameEntrySt) -> *mut X509NameEntrySt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_x509_name_entry_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509NameEntrySt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509NameEntrySt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut X509NAMEENTRY as *mut X509NameEntrySt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_entry_type(ptr:
        *mut X509NAMEENTRY) -> *mut X509NAMEENTRY {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_name_entry_sk_type(sk:
        *const StackStX509NAMEENTRY) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_entry_sk_type(sk:
        *mut StackStX509NAMEENTRY) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_entry_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509NameEntrySt,
            *const *const X509NameEntrySt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_entry_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509NameEntrySt) -> *mut X509NameEntrySt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_name_entry_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509NameEntrySt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type X509EXTENSION = X509ExtensionSt;

/// clang-format off
pub(crate) type SkX509EXTENSIONCompfunc =
    unsafe extern "C" fn(*const *const X509ExtensionSt,
        *const *const X509ExtensionSt) -> i32;

/// clang-format off
pub(crate) type SkX509EXTENSIONFreefunc =
    unsafe extern "C" fn(*mut X509ExtensionSt) -> ();

/// clang-format off
pub(crate) type SkX509EXTENSIONCopyfunc =
    unsafe extern "C" fn(*const X509ExtensionSt) -> *mut X509ExtensionSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_x509_extension_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509ExtensionSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509ExtensionSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut X509EXTENSION as *mut X509ExtensionSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_extension_type(ptr:
        *mut X509EXTENSION) -> *mut X509EXTENSION {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_extension_sk_type(sk:
        *const StackStX509EXTENSION) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_extension_sk_type(sk:
        *mut StackStX509EXTENSION) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_extension_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509ExtensionSt,
            *const *const X509ExtensionSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_extension_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509ExtensionSt) -> *mut X509ExtensionSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_extension_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509ExtensionSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format on
pub(crate) type X509EXTENSIONS = StackStX509EXTENSION;

pub(crate) type X509ATTRIBUTE = X509AttributesSt;

/// clang-format off
pub(crate) type SkX509ATTRIBUTECompfunc =
    unsafe extern "C" fn(*const *const X509AttributesSt,
        *const *const X509AttributesSt) -> i32;

/// clang-format off
pub(crate) type SkX509ATTRIBUTEFreefunc =
    unsafe extern "C" fn(*mut X509AttributesSt) -> ();

/// clang-format off
pub(crate) type SkX509ATTRIBUTECopyfunc =
    unsafe extern "C" fn(*const X509AttributesSt) -> *mut X509AttributesSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_x509_attribute_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509AttributesSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509AttributesSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut X509ATTRIBUTE as *mut X509AttributesSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_attribute_type(ptr:
        *mut X509ATTRIBUTE) -> *mut X509ATTRIBUTE {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_attribute_sk_type(sk:
        *const StackStX509ATTRIBUTE) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_attribute_sk_type(sk:
        *mut StackStX509ATTRIBUTE) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_attribute_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509AttributesSt,
            *const *const X509AttributesSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_attribute_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509AttributesSt)
            -> *mut X509AttributesSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_attribute_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509AttributesSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format on
pub(crate) type X509REQINFO = X509ReqInfoSt;

pub(crate) type X509REQ = X509ReqSt;

pub(crate) type X509CERTAUX = X509CertAuxSt;

pub(crate) type X509CINF = X509CinfSt;

pub(crate) type X509CRLINFO = X509CrlInfoSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct PrivateKeySt {
    pub(crate) version: i32,
    pub(crate) enc_algor: *mut X509ALGOR,
    pub(crate) enc_pkey: *mut ASN1OCTETSTRING,
    pub(crate) dec_pkey: *mut EVPPKEY,
    pub(crate) key_length: i32,
    pub(crate) key_data: *mut i8,
    pub(crate) key_free: i32,
    pub(crate) cipher: EVPCIPHERINFO,
}

pub(crate) type X509PKEY = PrivateKeySt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct X509InfoSt {
    pub(crate) x509: *mut X509,
    pub(crate) crl: *mut X509CRL,
    pub(crate) x_pkey: *mut X509PKEY,
    pub(crate) enc_cipher: EVPCIPHERINFO,
    pub(crate) enc_len: i32,
    pub(crate) enc_data: *mut i8,
}

pub(crate) type X509INFO = X509InfoSt;

/// clang-format off
pub(crate) type SkX509INFOCompfunc =
    unsafe extern "C" fn(*const *const X509InfoSt, *const *const X509InfoSt)
        -> i32;

/// clang-format off
pub(crate) type SkX509INFOFreefunc =
    unsafe extern "C" fn(*mut X509InfoSt) -> ();

/// clang-format off
pub(crate) type SkX509INFOCopyfunc =
    unsafe extern "C" fn(*const X509InfoSt) -> *mut X509InfoSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_x509_info_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509InfoSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509InfoSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509INFO as *mut X509InfoSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_info_type(ptr: *mut X509INFO)
    -> *mut X509INFO {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_info_sk_type(sk:
        *const StackStX509INFO) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_info_sk_type(sk:
        *mut StackStX509INFO) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_info_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509InfoSt,
            *const *const X509InfoSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_info_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509InfoSt) -> *mut X509InfoSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_info_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509InfoSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

///The next 2 structures and their 8 routines are used to manipulate Netscape's
///spki structures - useful if you are writing a CA web page
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct NetscapeSpkacSt {
    pub(crate) pubkey: *mut X509PUBKEY,
    pub(crate) challenge: *mut ASN1IA5STRING,
}

///The next 2 structures and their 8 routines are used to manipulate Netscape's
///spki structures - useful if you are writing a CA web page
pub(crate) type NETSCAPESPKAC = NetscapeSpkacSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct NetscapeSpkiSt {
    pub(crate) spkac: *mut NETSCAPESPKAC,
    pub(crate) sig_algor: X509ALGOR,
    pub(crate) signature: *mut ASN1BITSTRING,
}

pub(crate) type NETSCAPESPKI = NetscapeSpkiSt;

/// Netscape certificate sequence structure
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct NetscapeCertificateSequence {
    pub(crate) type_: *mut ASN1OBJECT,
    pub(crate) certs: *mut StackStX509,
}

/// Netscape certificate sequence structure
pub(crate) type NETSCAPECERTSEQUENCE = NetscapeCertificateSequence;

/// Password based encryption structure
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct PBEPARAMSt {
    pub(crate) salt: *mut ASN1OCTETSTRING,
    pub(crate) iter: *mut ASN1INTEGER,
}

/// Password based encryption structure
pub(crate) type PBEPARAM = PBEPARAMSt;

/// Password based encryption V2 structures
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct PBE2PARAMSt {
    pub(crate) keyfunc: *mut X509ALGOR,
    pub(crate) encryption: *mut X509ALGOR,
}

/// Password based encryption V2 structures
pub(crate) type PBE2PARAM = PBE2PARAMSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct PBKDF2PARAMSt {
    pub(crate) salt: *mut ASN1TYPE,
    pub(crate) iter: *mut ASN1INTEGER,
    pub(crate) keylength: *mut ASN1INTEGER,
    pub(crate) prf: *mut X509ALGOR,
}

pub(crate) type PBKDF2PARAM = PBKDF2PARAMSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct PBMAC1PARAM {
    pub(crate) key_derivation_func: *mut X509ALGOR,
    pub(crate) message_auth_scheme: *mut X509ALGOR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct SCRYPTPARAMSSt {
    pub(crate) salt: *mut ASN1OCTETSTRING,
    pub(crate) cost_parameter: *mut ASN1INTEGER,
    pub(crate) block_size: *mut ASN1INTEGER,
    pub(crate) parallelization_parameter: *mut ASN1INTEGER,
    pub(crate) key_length: *mut ASN1INTEGER,
}

pub(crate) type SCRYPTPARAMS = SCRYPTPARAMSSt;
