use super::*;
use crate::{
    StackStPKCS7, StackStPKCS7RECIPINFO, StackStPKCS7SIGNERINFO, StackStX509,
    StackStX509ALGOR, StackStX509ATTRIBUTE, StackStX509CRL,
};
use crate::gen::stack_h::OPENSSLSTACK;
use crate::gen::types_h::{
    ASN1INTEGER, ASN1OBJECT, ASN1OCTETSTRING, ASN1TYPE, EVPCIPHER, EVPPKEY,
    OSSLLIBCTX, X509, X509ALGOR, X509NAME,
};

///-
///Encryption_ID           DES-CBC
///Digest_ID               MD5
///Digest_Encryption_ID    rsaEncryption
///Key_Encryption_ID       rsaEncryption
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct PKCS7CTXSt {
    pub(crate) libctx: *mut OSSLLIBCTX,
    pub(crate) propq: *mut i8,
}

///-
///Encryption_ID           DES-CBC
///Digest_ID               MD5
///Digest_Encryption_ID    rsaEncryption
///Key_Encryption_ID       rsaEncryption
pub(crate) type PKCS7CTX = PKCS7CTXSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7IssuerAndSerialSt {
    pub(crate) issuer: *mut X509NAME,
    pub(crate) serial: *mut ASN1INTEGER,
}

pub(crate) type PKCS7ISSUERANDSERIAL = Pkcs7IssuerAndSerialSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7SignerInfoSt {
    pub(crate) version: *mut ASN1INTEGER,
    pub(crate) issuer_and_serial: *mut PKCS7ISSUERANDSERIAL,
    pub(crate) digest_alg: *mut X509ALGOR,
    pub(crate) auth_attr: *mut StackStX509ATTRIBUTE,
    pub(crate) digest_enc_alg: *mut X509ALGOR,
    pub(crate) enc_digest: *mut ASN1OCTETSTRING,
    pub(crate) unauth_attr: *mut StackStX509ATTRIBUTE,
    pub(crate) pkey: *mut EVPPKEY,
    pub(crate) ctx: *const PKCS7CTX,
}

pub(crate) type PKCS7SIGNERINFO = Pkcs7SignerInfoSt;

/// clang-format off
pub(crate) type SkPKCS7SIGNERINFOCompfunc =
    unsafe extern "C" fn(*const *const Pkcs7SignerInfoSt,
        *const *const Pkcs7SignerInfoSt) -> i32;

/// clang-format off
pub(crate) type SkPKCS7SIGNERINFOFreefunc =
    unsafe extern "C" fn(*mut Pkcs7SignerInfoSt) -> ();

/// clang-format off
pub(crate) type SkPKCS7SIGNERINFOCopyfunc =
    unsafe extern "C" fn(*const Pkcs7SignerInfoSt) -> *mut Pkcs7SignerInfoSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_pkcs7_signer_info_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Pkcs7SignerInfoSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Pkcs7SignerInfoSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut PKCS7SIGNERINFO as
                *mut Pkcs7SignerInfoSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_signer_info_type(ptr:
        *mut PKCS7SIGNERINFO) -> *mut PKCS7SIGNERINFO {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_pkcs7_signer_info_sk_type(sk:
        *const StackStPKCS7SIGNERINFO) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_signer_info_sk_type(sk:
        *mut StackStPKCS7SIGNERINFO) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_signer_info_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Pkcs7SignerInfoSt,
            *const *const Pkcs7SignerInfoSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_signer_info_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Pkcs7SignerInfoSt)
            -> *mut Pkcs7SignerInfoSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_signer_info_freefunc_type(fr:
        unsafe extern "C" fn(*mut Pkcs7SignerInfoSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format on
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7RecipInfoSt {
    pub(crate) version: *mut ASN1INTEGER,
    pub(crate) issuer_and_serial: *mut PKCS7ISSUERANDSERIAL,
    pub(crate) key_enc_algor: *mut X509ALGOR,
    pub(crate) enc_key: *mut ASN1OCTETSTRING,
    pub(crate) cert: *mut X509,
    pub(crate) ctx: *const PKCS7CTX,
}

/// clang-format on
pub(crate) type PKCS7RECIPINFO = Pkcs7RecipInfoSt;

/// clang-format off
pub(crate) type SkPKCS7RECIPINFOCompfunc =
    unsafe extern "C" fn(*const *const Pkcs7RecipInfoSt,
        *const *const Pkcs7RecipInfoSt) -> i32;

/// clang-format off
pub(crate) type SkPKCS7RECIPINFOFreefunc =
    unsafe extern "C" fn(*mut Pkcs7RecipInfoSt) -> ();

/// clang-format off
pub(crate) type SkPKCS7RECIPINFOCopyfunc =
    unsafe extern "C" fn(*const Pkcs7RecipInfoSt) -> *mut Pkcs7RecipInfoSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_pkcs7_recip_info_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Pkcs7RecipInfoSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Pkcs7RecipInfoSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut PKCS7RECIPINFO as *mut Pkcs7RecipInfoSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_recip_info_type(ptr:
        *mut PKCS7RECIPINFO) -> *mut PKCS7RECIPINFO {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_pkcs7_recip_info_sk_type(sk:
        *const StackStPKCS7RECIPINFO) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_recip_info_sk_type(sk:
        *mut StackStPKCS7RECIPINFO) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_recip_info_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Pkcs7RecipInfoSt,
            *const *const Pkcs7RecipInfoSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_recip_info_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Pkcs7RecipInfoSt)
            -> *mut Pkcs7RecipInfoSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_recip_info_freefunc_type(fr:
        unsafe extern "C" fn(*mut Pkcs7RecipInfoSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format on
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7SignedSt {
    pub(crate) version: *mut ASN1INTEGER,
    pub(crate) md_algs: *mut StackStX509ALGOR,
    pub(crate) cert: *mut StackStX509,
    pub(crate) crl: *mut StackStX509CRL,
    pub(crate) signer_info: *mut StackStPKCS7SIGNERINFO,
    pub(crate) contents: *mut Pkcs7St,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7St {
    pub(crate) asn1: *mut u8,
    pub(crate) length: i64,
    pub(crate) state: i32,
    pub(crate) detached: i32,
    pub(crate) type_: *mut ASN1OBJECT,
    pub(crate) d: Pkcs7StU0,
    pub(crate) ctx: PKCS7CTX,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union Pkcs7StU0 {
    pub(crate) ptr: *mut i8,
    pub(crate) data: *mut ASN1OCTETSTRING,
    pub(crate) sign: *mut PKCS7SIGNED,
    pub(crate) enveloped: *mut PKCS7ENVELOPE,
    pub(crate) signed_and_enveloped: *mut PKCS7SIGNENVELOPE,
    pub(crate) digest: *mut PKCS7DIGEST,
    pub(crate) encrypted: *mut PKCS7ENCRYPT,
    pub(crate) other: *mut ASN1TYPE,
}

/// clang-format on
pub(crate) type PKCS7SIGNED = Pkcs7SignedSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7EnvelopedSt {
    pub(crate) version: *mut ASN1INTEGER,
    pub(crate) recipientinfo: *mut StackStPKCS7RECIPINFO,
    pub(crate) enc_data: *mut PKCS7ENCCONTENT,
}

///The above structure is very very similar to PKCS7_SIGN_ENVELOPE. How about
///merging the two
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7EncContentSt {
    pub(crate) content_type: *mut ASN1OBJECT,
    pub(crate) algorithm: *mut X509ALGOR,
    pub(crate) enc_data: *mut ASN1OCTETSTRING,
    pub(crate) cipher: *const EVPCIPHER,
    pub(crate) ctx: *const PKCS7CTX,
}

///The above structure is very very similar to PKCS7_SIGN_ENVELOPE. How about
///merging the two
pub(crate) type PKCS7ENCCONTENT = Pkcs7EncContentSt;

pub(crate) type PKCS7ENVELOPE = Pkcs7EnvelopedSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7SignedandenvelopedSt {
    pub(crate) version: *mut ASN1INTEGER,
    pub(crate) md_algs: *mut StackStX509ALGOR,
    pub(crate) cert: *mut StackStX509,
    pub(crate) crl: *mut StackStX509CRL,
    pub(crate) signer_info: *mut StackStPKCS7SIGNERINFO,
    pub(crate) enc_data: *mut PKCS7ENCCONTENT,
    pub(crate) recipientinfo: *mut StackStPKCS7RECIPINFO,
}

pub(crate) type PKCS7SIGNENVELOPE = Pkcs7SignedandenvelopedSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7DigestSt {
    pub(crate) version: *mut ASN1INTEGER,
    pub(crate) md: *mut X509ALGOR,
    pub(crate) contents: *mut Pkcs7St,
    pub(crate) digest: *mut ASN1OCTETSTRING,
}

pub(crate) type PKCS7DIGEST = Pkcs7DigestSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Pkcs7EncryptedSt {
    pub(crate) version: *mut ASN1INTEGER,
    pub(crate) enc_data: *mut PKCS7ENCCONTENT,
}

pub(crate) type PKCS7ENCRYPT = Pkcs7EncryptedSt;

pub(crate) type PKCS7 = Pkcs7St;

/// clang-format off
pub(crate) type SkPKCS7Compfunc =
    unsafe extern "C" fn(*const *const Pkcs7St, *const *const Pkcs7St) -> i32;

/// clang-format off
pub(crate) type SkPKCS7Freefunc = unsafe extern "C" fn(*mut Pkcs7St) -> ();

/// clang-format off
pub(crate) type SkPKCS7Copyfunc =
    unsafe extern "C" fn(*const Pkcs7St) -> *mut Pkcs7St;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_pkcs7_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Pkcs7St) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Pkcs7St)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut PKCS7 as *mut Pkcs7St) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_type(ptr: *mut PKCS7)
    -> *mut PKCS7 {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_pkcs7_sk_type(sk:
        *const StackStPKCS7) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_sk_type(sk: *mut StackStPKCS7)
    -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Pkcs7St, *const *const Pkcs7St)
            -> i32) -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Pkcs7St) -> *mut Pkcs7St)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_pkcs7_freefunc_type(fr:
        unsafe extern "C" fn(*mut Pkcs7St) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}
