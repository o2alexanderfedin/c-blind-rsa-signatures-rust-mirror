use super::*;
use crate::{LhashNodeSt, LhashSt};
use crate::gen::safestack_h::{OPENSSLCSTRING, OPENSSLSTRING};

pub(crate) type OPENSSLLHNODE = LhashNodeSt;

pub(crate) type OPENSSLLHCOMPFUNC =
    unsafe extern "C" fn(*const (), *const ()) -> i32;

pub(crate) type OPENSSLLHCOMPFUNCTHUNK =
    unsafe extern "C" fn(*const (), *const (),
        unsafe extern "C" fn(*const (), *const ()) -> i32) -> i32;

pub(crate) type OPENSSLLHHASHFUNC = unsafe extern "C" fn(*const ()) -> u64;

pub(crate) type OPENSSLLHHASHFUNCTHUNK =
    unsafe extern "C" fn(*const (), unsafe extern "C" fn(*const ()) -> u64)
        -> u64;

pub(crate) type OPENSSLLHDOALLFUNC = unsafe extern "C" fn(*mut ()) -> ();

pub(crate) type OPENSSLLHDOALLFUNCTHUNK =
    unsafe extern "C" fn(*mut (), unsafe extern "C" fn(*mut ()) -> ()) -> ();

pub(crate) type OPENSSLLHDOALLFUNCARG =
    unsafe extern "C" fn(*mut (), *mut ()) -> ();

pub(crate) type OPENSSLLHDOALLFUNCARGTHUNK =
    unsafe extern "C" fn(*mut (), *mut (),
        unsafe extern "C" fn(*mut (), *mut ()) -> ()) -> ();

pub(crate) type OPENSSLLHASH = LhashSt;

/// clang-format off
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct LhashStOPENSSLSTRING {
    pub(crate) dummy: LhOPENSSLSTRINGDummy,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union LhOPENSSLSTRINGDummy {
    pub(crate) d1: *mut (),
    pub(crate) d2: u64,
    pub(crate) d3: i32,
}

/// clang-format off
pub(crate) type LhOPENSSLSTRINGCompfunc =
    unsafe extern "C" fn(*const *mut i8, *const *mut i8) -> i32;

/// clang-format off
pub(crate) type LhOPENSSLSTRINGHashfunc =
    unsafe extern "C" fn(*const *mut i8) -> u64;

/// clang-format off
pub(crate) type LhOPENSSLSTRINGDoallfunc =
    unsafe extern "C" fn(*mut *mut i8) -> ();

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_openssl_string_hash_thunk(data: *const (),
    hfn: unsafe extern "C" fn(*const ()) -> u64) -> u64 {
    let hfn_conv: Option<unsafe extern "C" fn(*const *mut i8) -> u64> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*const *mut i8)
                            -> u64>(hfn as *const ())
            });
    return unsafe {
            hfn_conv.unwrap()(data as *const OPENSSLSTRING as *const *mut i8)
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_openssl_string_comp_thunk(da: *const (),
    db: *const (), cfn: unsafe extern "C" fn(*const (), *const ()) -> i32)
    -> i32 {
    let cfn_conv:
            Option<unsafe extern "C" fn(*const *mut i8, *const *mut i8)
                -> i32> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*const *mut i8, *const *mut i8)
                            -> i32>(cfn as *const ())
            });
    return unsafe {
            cfn_conv.unwrap()(da as *const OPENSSLSTRING as *const *mut i8,
                db as *const OPENSSLSTRING as *const *mut i8)
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_openssl_string_doall_thunk(node: *mut (),
    doall: unsafe extern "C" fn(*mut ()) -> ()) -> () {
    let doall_conv: Option<unsafe extern "C" fn(*mut *mut i8) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut *mut i8)
                            -> ()>(doall as *const ())
            });
    unsafe {
        doall_conv.unwrap()(node as *mut OPENSSLSTRING as *mut *mut i8)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_openssl_string_doall_arg_thunk(node: *mut (),
    arg: *mut (), doall: unsafe extern "C" fn(*mut (), *mut ()) -> ()) -> () {
    let doall_conv:
            Option<unsafe extern "C" fn(*mut *mut i8, *mut ()) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut *mut i8, *mut ())
                            -> ()>(doall as *const ())
            });
    unsafe {
        doall_conv.unwrap()(node as *mut OPENSSLSTRING as *mut *mut i8, arg)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_openssl_string_lh_plain_type(ptr:
        *mut OPENSSLSTRING) -> *mut OPENSSLSTRING {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_openssl_string_lh_plain_type(ptr:
        *const OPENSSLSTRING) -> *const OPENSSLSTRING {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_openssl_string_lh_type(lh:
        *const LhashStOPENSSLSTRING) -> *const OPENSSLLHASH {
    return lh as *const OPENSSLLHASH;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_openssl_string_lh_type(lh:
        *mut LhashStOPENSSLSTRING) -> *mut OPENSSLLHASH {
    return lh as *mut OPENSSLLHASH;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_openssl_string_lh_compfunc_type(cmp:
        unsafe extern "C" fn(*const *mut i8, *const *mut i8) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_openssl_string_lh_hashfunc_type(hfn:
        unsafe extern "C" fn(*const *mut i8) -> u64)
    -> unsafe extern "C" fn(*const ()) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ()) -> u64>(hfn as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_openssl_string_lh_doallfunc_type(dfn:
        unsafe extern "C" fn(*mut *mut i8) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(dfn as *const ())
        };
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct LhashStOPENSSLCSTRING {
    pub(crate) dummy: LhOPENSSLCSTRINGDummy,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union LhOPENSSLCSTRINGDummy {
    pub(crate) d1: *mut (),
    pub(crate) d2: u64,
    pub(crate) d3: i32,
}

pub(crate) type LhOPENSSLCSTRINGCompfunc =
    unsafe extern "C" fn(*const *const i8, *const *const i8) -> i32;

pub(crate) type LhOPENSSLCSTRINGHashfunc =
    unsafe extern "C" fn(*const *const i8) -> u64;

pub(crate) type LhOPENSSLCSTRINGDoallfunc =
    unsafe extern "C" fn(*mut *const i8) -> ();

#[inline]
pub(crate) extern "C" fn lh_openssl_cstring_hash_thunk(data: *const (),
    hfn: unsafe extern "C" fn(*const ()) -> u64) -> u64 {
    let hfn_conv: Option<unsafe extern "C" fn(*const *const i8) -> u64> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*const *const i8)
                            -> u64>(hfn as *const ())
            });
    return unsafe {
            hfn_conv.unwrap()(data as *const OPENSSLCSTRING as
                    *const *const i8)
        };
}

#[inline]
pub(crate) extern "C" fn lh_openssl_cstring_comp_thunk(da: *const (),
    db: *const (), cfn: unsafe extern "C" fn(*const (), *const ()) -> i32)
    -> i32 {
    let cfn_conv:
            Option<unsafe extern "C" fn(*const *const i8, *const *const i8)
                -> i32> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*const *const i8, *const *const i8)
                            -> i32>(cfn as *const ())
            });
    return unsafe {
            cfn_conv.unwrap()(da as *const OPENSSLCSTRING as *const *const i8,
                db as *const OPENSSLCSTRING as *const *const i8)
        };
}

#[inline]
pub(crate) extern "C" fn lh_openssl_cstring_doall_thunk(node: *mut (),
    doall: unsafe extern "C" fn(*mut ()) -> ()) -> () {
    let doall_conv: Option<unsafe extern "C" fn(*mut *const i8) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut *const i8)
                            -> ()>(doall as *const ())
            });
    unsafe {
        doall_conv.unwrap()(node as *mut OPENSSLCSTRING as *mut *const i8)
    };
}

#[inline]
pub(crate) extern "C" fn lh_openssl_cstring_doall_arg_thunk(node: *mut (),
    arg: *mut (), doall: unsafe extern "C" fn(*mut (), *mut ()) -> ()) -> () {
    let doall_conv:
            Option<unsafe extern "C" fn(*mut *const i8, *mut ()) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut *const i8, *mut ())
                            -> ()>(doall as *const ())
            });
    unsafe {
        doall_conv.unwrap()(node as *mut OPENSSLCSTRING as *mut *const i8,
            arg)
    };
}

#[inline]
pub(crate) extern "C" fn ossl_check_openssl_cstring_lh_plain_type(ptr:
        *mut OPENSSLCSTRING) -> *mut OPENSSLCSTRING {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_openssl_cstring_lh_plain_type(ptr:
        *const OPENSSLCSTRING) -> *const OPENSSLCSTRING {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_openssl_cstring_lh_type(lh:
        *const LhashStOPENSSLCSTRING) -> *const OPENSSLLHASH {
    return lh as *const OPENSSLLHASH;
}

#[inline]
pub(crate) extern "C" fn ossl_check_openssl_cstring_lh_type(lh:
        *mut LhashStOPENSSLCSTRING) -> *mut OPENSSLLHASH {
    return lh as *mut OPENSSLLHASH;
}

#[inline]
pub(crate) extern "C" fn ossl_check_openssl_cstring_lh_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const i8, *const *const i8) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_openssl_cstring_lh_hashfunc_type(hfn:
        unsafe extern "C" fn(*const *const i8) -> u64)
    -> unsafe extern "C" fn(*const ()) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ()) -> u64>(hfn as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_openssl_cstring_lh_doallfunc_type(dfn:
        unsafe extern "C" fn(*mut *const i8) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(dfn as *const ())
        };
}
