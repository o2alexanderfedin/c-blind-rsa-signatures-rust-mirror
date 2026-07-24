use super::*;
use crate::{
    OcspResponseSt, OsslLibCtxSt, StackStOCSPRESPONSE, StackStX509,
    StackStX509CRL, StackStX509LOOKUP, StackStX509OBJECT, StackStX509TRUST,
    StackStX509VERIFYPARAM, X509CrlSt, X509LookupSt, X509NameSt, X509ObjectSt,
    X509St, X509StoreCtxSt, X509VERIFYPARAMSt, openssl_sk_deep_copy,
    openssl_sk_delete, openssl_sk_delete_ptr, openssl_sk_dup, openssl_sk_find,
    openssl_sk_find_all, openssl_sk_find_ex, openssl_sk_free,
    openssl_sk_insert, openssl_sk_is_sorted, openssl_sk_new,
    openssl_sk_new_null, openssl_sk_new_reserve, openssl_sk_num,
    openssl_sk_pop, openssl_sk_pop_free, openssl_sk_push, openssl_sk_reserve,
    openssl_sk_set, openssl_sk_set_cmp_func, openssl_sk_set_thunks,
    openssl_sk_shift, openssl_sk_sort, openssl_sk_unshift, openssl_sk_value,
    openssl_sk_zero,
};
use crate::gen::asn1_h::Asn1StringSt;
use crate::gen::stack_h::OPENSSLSTACK;
use crate::gen::types_h::{
    OCSPRESPONSE, X509LOOKUP, X509OBJECT, X509VERIFYPARAM,
};

pub(crate) type SkOCSPRESPONSECompfunc =
    unsafe extern "C" fn(*const *const OcspResponseSt,
        *const *const OcspResponseSt) -> i32;

pub(crate) type SkOCSPRESPONSEFreefunc =
    unsafe extern "C" fn(*mut OcspResponseSt) -> ();

pub(crate) type SkOCSPRESPONSECopyfunc =
    unsafe extern "C" fn(*const OcspResponseSt) -> *mut OcspResponseSt;

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut OcspResponseSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut OcspResponseSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut OCSPRESPONSE as *mut OcspResponseSt)
    };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_num(sk: *const StackStOCSPRESPONSE)
    -> i32 {
    return unsafe { openssl_sk_num(sk as *const OPENSSLSTACK) };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_value(sk:
        *const StackStOCSPRESPONSE, idx: i32) -> *mut OCSPRESPONSE {
    return unsafe { openssl_sk_value(sk as *const OPENSSLSTACK, idx) } as
            *mut OCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_new(compare:
        unsafe extern "C" fn(*const *const OcspResponseSt,
            *const *const OcspResponseSt) -> i32)
    -> *mut StackStOCSPRESPONSE {
    let ret: *mut OPENSSLSTACK =
        unsafe {
            openssl_sk_new(Some(unsafe {
                        core::mem::transmute::<*const (),
                                unsafe extern "C" fn(*const (), *const ())
                                    -> i32>(compare as *const ())
                    }))
        };
    let mut f_thunk:
            Option<unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (),
                *mut ()) -> ()> = None;
    f_thunk =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (),
                            *mut ())
                            -> ()>(sk_ocsp_response_freefunc_thunk as *const ())
            });
    return unsafe { openssl_sk_set_thunks(ret, f_thunk) } as
            *mut StackStOCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_new_null()
    -> *mut StackStOCSPRESPONSE {
    return unsafe { openssl_sk_new_null() } as *mut StackStOCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_new_reserve(compare:
        unsafe extern "C" fn(*const *const OcspResponseSt,
            *const *const OcspResponseSt) -> i32, n: i32)
    -> *mut StackStOCSPRESPONSE {
    let ret: *mut OPENSSLSTACK =
        unsafe {
            openssl_sk_new_reserve(Some(unsafe {
                        core::mem::transmute::<*const (),
                                unsafe extern "C" fn(*const (), *const ())
                                    -> i32>(compare as *const ())
                    }), n)
        };
    let mut f_thunk:
            Option<unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (),
                *mut ()) -> ()> = None;
    f_thunk =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (),
                            *mut ())
                            -> ()>(sk_ocsp_response_freefunc_thunk as *const ())
            });
    return unsafe { openssl_sk_set_thunks(ret, f_thunk) } as
            *mut StackStOCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_reserve(sk:
        *mut StackStOCSPRESPONSE, n: i32) -> i32 {
    return unsafe { openssl_sk_reserve(sk as *mut OPENSSLSTACK, n) };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_free(sk: *mut StackStOCSPRESPONSE)
    -> () {
    unsafe { openssl_sk_free(sk as *mut OPENSSLSTACK) };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_zero(sk: *mut StackStOCSPRESPONSE)
    -> () {
    unsafe { openssl_sk_zero(sk as *mut OPENSSLSTACK) };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_delete(sk: *mut StackStOCSPRESPONSE,
    i: i32) -> *mut OCSPRESPONSE {
    return unsafe { openssl_sk_delete(sk as *mut OPENSSLSTACK, i) } as
            *mut OCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_delete_ptr(sk:
        *mut StackStOCSPRESPONSE, ptr: *const OCSPRESPONSE)
    -> *mut OCSPRESPONSE {
    return unsafe {
                openssl_sk_delete_ptr(sk as *mut OPENSSLSTACK,
                    ptr as *const ())
            } as *mut OCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_push(sk: *mut StackStOCSPRESPONSE,
    ptr: *const OCSPRESPONSE) -> i32 {
    return unsafe {
            openssl_sk_push(sk as *mut OPENSSLSTACK, ptr as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_unshift(sk:
        *mut StackStOCSPRESPONSE, ptr: *const OCSPRESPONSE) -> i32 {
    return unsafe {
            openssl_sk_unshift(sk as *mut OPENSSLSTACK, ptr as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_pop(sk: *mut StackStOCSPRESPONSE)
    -> *mut OCSPRESPONSE {
    return unsafe { openssl_sk_pop(sk as *mut OPENSSLSTACK) } as
            *mut OCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_shift(sk: *mut StackStOCSPRESPONSE)
    -> *mut OCSPRESPONSE {
    return unsafe { openssl_sk_shift(sk as *mut OPENSSLSTACK) } as
            *mut OCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_pop_free(mut sk:
        *mut StackStOCSPRESPONSE,
    freefunc: unsafe extern "C" fn(*mut OcspResponseSt) -> ()) -> () {
    let mut f_thunk:
            Option<unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (),
                *mut ()) -> ()> = None;
    f_thunk =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (),
                            *mut ())
                            -> ()>(sk_ocsp_response_freefunc_thunk as *const ())
            });
    sk =
        unsafe { openssl_sk_set_thunks(sk as *mut OPENSSLSTACK, f_thunk) } as
            *mut StackStOCSPRESPONSE;
    unsafe {
        openssl_sk_pop_free(sk as *mut OPENSSLSTACK,
            Some(unsafe {
                    core::mem::transmute::<*const (),
                            unsafe extern "C" fn(*mut ()) -> ()>(freefunc as *const ())
                }))
    };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_insert(sk: *mut StackStOCSPRESPONSE,
    ptr: *const OCSPRESPONSE, idx: i32) -> i32 {
    return unsafe {
            openssl_sk_insert(sk as *mut OPENSSLSTACK, ptr as *const (), idx)
        };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_set(sk: *mut StackStOCSPRESPONSE,
    idx: i32, ptr: *const OCSPRESPONSE) -> *mut OCSPRESPONSE {
    return unsafe {
                openssl_sk_set(sk as *mut OPENSSLSTACK, idx, ptr as *const ())
            } as *mut OCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_find(sk: *mut StackStOCSPRESPONSE,
    ptr: *const OCSPRESPONSE) -> i32 {
    return unsafe {
            openssl_sk_find(sk as *mut OPENSSLSTACK, ptr as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_find_ex(sk:
        *mut StackStOCSPRESPONSE, ptr: *const OCSPRESPONSE) -> i32 {
    return unsafe {
            openssl_sk_find_ex(sk as *mut OPENSSLSTACK, ptr as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_find_all(sk:
        *mut StackStOCSPRESPONSE, ptr: *const OCSPRESPONSE, pnum: *mut i32)
    -> i32 {
    return unsafe {
            openssl_sk_find_all(sk as *mut OPENSSLSTACK, ptr as *const (),
                pnum)
        };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_sort(sk: *mut StackStOCSPRESPONSE)
    -> () {
    unsafe { openssl_sk_sort(sk as *mut OPENSSLSTACK) };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_is_sorted(sk:
        *const StackStOCSPRESPONSE) -> i32 {
    return unsafe { openssl_sk_is_sorted(sk as *const OPENSSLSTACK) };
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_dup(sk: *const StackStOCSPRESPONSE)
    -> *mut StackStOCSPRESPONSE {
    return unsafe { openssl_sk_dup(sk as *const OPENSSLSTACK) } as
            *mut StackStOCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_deep_copy(sk:
        *const StackStOCSPRESPONSE,
    copyfunc:
        unsafe extern "C" fn(*const OcspResponseSt) -> *mut OcspResponseSt,
    freefunc: unsafe extern "C" fn(*mut OcspResponseSt) -> ())
    -> *mut StackStOCSPRESPONSE {
    return unsafe {
                openssl_sk_deep_copy(sk as *const OPENSSLSTACK,
                    Some(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn(*const ())
                                        -> *mut ()>(copyfunc as *const ())
                        }),
                    Some(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn(*mut ()) -> ()>(freefunc as *const ())
                        }))
            } as *mut StackStOCSPRESPONSE;
}

#[inline]
pub(crate) extern "C" fn sk_ocsp_response_set_cmp_func(sk:
        *mut StackStOCSPRESPONSE,
    compare:
        unsafe extern "C" fn(*const *const OcspResponseSt,
            *const *const OcspResponseSt) -> i32)
    ->
        unsafe extern "C" fn(*const *const OcspResponseSt,
            *const *const OcspResponseSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const *const OcspResponseSt,
                        *const *const OcspResponseSt)
                        ->
                            i32>(unsafe {
                        openssl_sk_set_cmp_func(sk as *mut OPENSSLSTACK,
                            Some(unsafe {
                                    core::mem::transmute::<*const (),
                                            unsafe extern "C" fn(*const (), *const ())
                                                -> i32>(compare as *const ())
                                }))
                    } as *const ())
        };
}

///-
///SSL_CTX -> X509_STORE
///                -> X509_LOOKUP
///                        ->X509_LOOKUP_METHOD
///                -> X509_LOOKUP
///                        ->X509_LOOKUP_METHOD
///
///SSL     -> X509_STORE_CTX
///                ->X509_STORE
///
///The X509_STORE holds the tables etc for verification stuff.
///A X509_STORE_CTX is used while validating a single certificate.
///The X509_STORE has X509_LOOKUPs for looking up certs.
///The X509_STORE then calls a function to actually verify the
///certificate chain.
pub(crate) const X509_LU_NONE: u32 = 0;

pub(crate) const X509_LU_X509: u32 = 1;

pub(crate) const X509_LU_CRL: u32 = 2;

///-
///SSL_CTX -> X509_STORE
///                -> X509_LOOKUP
///                        ->X509_LOOKUP_METHOD
///                -> X509_LOOKUP
///                        ->X509_LOOKUP_METHOD
///
///SSL     -> X509_STORE_CTX
///                ->X509_STORE
///
///The X509_STORE holds the tables etc for verification stuff.
///A X509_STORE_CTX is used while validating a single certificate.
///The X509_STORE has X509_LOOKUPs for looking up certs.
///The X509_STORE then calls a function to actually verify the
///certificate chain.
pub(crate) type X509LOOKUPTYPE = u32;

/// clang-format off
pub(crate) type SkX509LOOKUPCompfunc =
    unsafe extern "C" fn(*const *const X509LookupSt,
        *const *const X509LookupSt) -> i32;

/// clang-format off
pub(crate) type SkX509LOOKUPFreefunc =
    unsafe extern "C" fn(*mut X509LookupSt) -> ();

/// clang-format off
pub(crate) type SkX509LOOKUPCopyfunc =
    unsafe extern "C" fn(*const X509LookupSt) -> *mut X509LookupSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_x509_lookup_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509LookupSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509LookupSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509LOOKUP as *mut X509LookupSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_lookup_type(ptr: *mut X509LOOKUP)
    -> *mut X509LOOKUP {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_lookup_sk_type(sk:
        *const StackStX509LOOKUP) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_lookup_sk_type(sk:
        *mut StackStX509LOOKUP) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_lookup_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509LookupSt,
            *const *const X509LookupSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_lookup_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509LookupSt) -> *mut X509LookupSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_lookup_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509LookupSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type SkX509OBJECTCompfunc =
    unsafe extern "C" fn(*const *const X509ObjectSt,
        *const *const X509ObjectSt) -> i32;

pub(crate) type SkX509OBJECTFreefunc =
    unsafe extern "C" fn(*mut X509ObjectSt) -> ();

pub(crate) type SkX509OBJECTCopyfunc =
    unsafe extern "C" fn(*const X509ObjectSt) -> *mut X509ObjectSt;

#[inline]
pub(crate) extern "C" fn sk_x509_object_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509ObjectSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509ObjectSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509OBJECT as *mut X509ObjectSt) };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_object_type(ptr: *mut X509OBJECT)
    -> *mut X509OBJECT {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_x509_object_sk_type(sk:
        *const StackStX509OBJECT) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_object_sk_type(sk:
        *mut StackStX509OBJECT) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_object_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509ObjectSt,
            *const *const X509ObjectSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_object_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509ObjectSt) -> *mut X509ObjectSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_object_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509ObjectSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type SkX509VERIFYPARAMCompfunc =
    unsafe extern "C" fn(*const *const X509VERIFYPARAMSt,
        *const *const X509VERIFYPARAMSt) -> i32;

pub(crate) type SkX509VERIFYPARAMFreefunc =
    unsafe extern "C" fn(*mut X509VERIFYPARAMSt) -> ();

pub(crate) type SkX509VERIFYPARAMCopyfunc =
    unsafe extern "C" fn(*const X509VERIFYPARAMSt) -> *mut X509VERIFYPARAMSt;

#[inline]
pub(crate) extern "C" fn sk_x509_verify_param_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509VERIFYPARAMSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509VERIFYPARAMSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut X509VERIFYPARAM as
                *mut X509VERIFYPARAMSt)
    };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_verify_param_type(ptr:
        *mut X509VERIFYPARAM) -> *mut X509VERIFYPARAM {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_x509_verify_param_sk_type(sk:
        *const StackStX509VERIFYPARAM) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_verify_param_sk_type(sk:
        *mut StackStX509VERIFYPARAM) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_verify_param_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509VERIFYPARAMSt,
            *const *const X509VERIFYPARAMSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_verify_param_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509VERIFYPARAMSt)
            -> *mut X509VERIFYPARAMSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_x509_verify_param_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509VERIFYPARAMSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// This is used for a table of trust checking functions
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct X509TrustSt {
    pub(crate) trust: i32,
    pub(crate) flags: i32,
    pub(crate) check_trust: Option<unsafe extern "C" fn(*mut X509TrustSt,
        *mut X509St, i32) -> i32>,
    pub(crate) name: *mut i8,
    pub(crate) arg1: i32,
    pub(crate) arg2: *mut (),
}

/// This is used for a table of trust checking functions
pub(crate) type X509TRUST = X509TrustSt;

/// clang-format off
pub(crate) type SkX509TRUSTCompfunc =
    unsafe extern "C" fn(*const *const X509TrustSt, *const *const X509TrustSt)
        -> i32;

/// clang-format off
pub(crate) type SkX509TRUSTFreefunc =
    unsafe extern "C" fn(*mut X509TrustSt) -> ();

/// clang-format off
pub(crate) type SkX509TRUSTCopyfunc =
    unsafe extern "C" fn(*const X509TrustSt) -> *mut X509TrustSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_x509_trust_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509TrustSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509TrustSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509TRUST as *mut X509TrustSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_trust_type(ptr: *mut X509TRUST)
    -> *mut X509TRUST {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_trust_sk_type(sk:
        *const StackStX509TRUST) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_trust_sk_type(sk:
        *mut StackStX509TRUST) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_trust_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509TrustSt,
            *const *const X509TrustSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_trust_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509TrustSt) -> *mut X509TrustSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_x509_trust_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509TrustSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type X509STORECTXVerifyCb =
    unsafe extern "C" fn(i32, *mut X509StoreCtxSt) -> i32;

pub(crate) type X509STORECTXVerifyFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;

pub(crate) type X509STORECTXGetIssuerFn =
    unsafe extern "C" fn(*mut *mut X509St, *mut X509StoreCtxSt, *mut X509St)
        -> i32;

pub(crate) type X509STORECTXCheckIssuedFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509St, *mut X509St)
        -> i32;

pub(crate) type X509STORECTXCheckRevocationFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;

pub(crate) type X509STORECTXGetCrlFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt, *mut *mut X509CrlSt,
        *mut X509St) -> i32;

pub(crate) type X509STORECTXCheckCrlFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt) -> i32;

pub(crate) type X509STORECTXCertCrlFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt, *mut X509St)
        -> i32;

pub(crate) type X509STORECTXCheckPolicyFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;

pub(crate) type X509STORECTXLookupCertsFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt, *const X509NameSt)
        -> *mut StackStX509;

pub(crate) type X509STORECTXLookupCrlsFn =
    unsafe extern "C" fn(*const X509StoreCtxSt, *const X509NameSt)
        -> *mut StackStX509CRL;

pub(crate) type X509STORECTXCleanupFn =
    unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;

pub(crate) type X509LOOKUPCtrlFn =
    unsafe extern "C" fn(*mut X509LookupSt, i32, *const i8, i64, *mut *mut i8)
        -> i32;

pub(crate) type X509LOOKUPCtrlExFn =
    unsafe extern "C" fn(*mut X509LookupSt, i32, *const i8, i64, *mut *mut i8,
        *mut OsslLibCtxSt, *const i8) -> i32;

pub(crate) type X509LOOKUPGetBySubjectFn =
    unsafe extern "C" fn(*mut X509LookupSt, u32, *const X509NameSt,
        *mut X509ObjectSt) -> i32;

pub(crate) type X509LOOKUPGetBySubjectExFn =
    unsafe extern "C" fn(*mut X509LookupSt, u32, *const X509NameSt,
        *mut X509ObjectSt, *mut OsslLibCtxSt, *const i8) -> i32;

pub(crate) type X509LOOKUPGetByIssuerSerialFn =
    unsafe extern "C" fn(*mut X509LookupSt, u32, *const X509NameSt,
        *const Asn1StringSt, *mut X509ObjectSt) -> i32;

pub(crate) type X509LOOKUPGetByFingerprintFn =
    unsafe extern "C" fn(*mut X509LookupSt, u32, *const u8, i32,
        *mut X509ObjectSt) -> i32;

pub(crate) type X509LOOKUPGetByAliasFn =
    unsafe extern "C" fn(*mut X509LookupSt, u32, *const i8, i32,
        *mut X509ObjectSt) -> i32;
