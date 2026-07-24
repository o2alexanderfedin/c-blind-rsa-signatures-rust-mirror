use super::*;
use crate::{ConfImoduleSt, ConfModuleSt, StackStCONFVALUE};
use crate::gen::conftypes_h::{ConfMethodSt, ConfSt};
use crate::gen::lhash_h::OPENSSLLHASH;
use crate::gen::stack_h::OPENSSLSTACK;

pub(crate) type CONFMETHOD = ConfMethodSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct LhashStCONFVALUE {
    pub(crate) dummy: LhCONFVALUEDummy,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union LhCONFVALUEDummy {
    pub(crate) d1: *mut (),
    pub(crate) d2: u64,
    pub(crate) d3: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct CONFVALUE {
    pub(crate) section: *mut i8,
    pub(crate) name: *mut i8,
    pub(crate) value: *mut i8,
}

/// clang-format off
pub(crate) type SkCONFVALUECompfunc =
    unsafe extern "C" fn(*const *const CONFVALUE, *const *const CONFVALUE)
        -> i32;

/// clang-format off
pub(crate) type SkCONFVALUEFreefunc =
    unsafe extern "C" fn(*mut CONFVALUE) -> ();

/// clang-format off
pub(crate) type SkCONFVALUECopyfunc =
    unsafe extern "C" fn(*const CONFVALUE) -> *mut CONFVALUE;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_conf_value_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut CONFVALUE) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut CONFVALUE)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut CONFVALUE) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_conf_value_type(ptr: *mut CONFVALUE)
    -> *mut CONFVALUE {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_conf_value_sk_type(sk:
        *const StackStCONFVALUE) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_conf_value_sk_type(sk:
        *mut StackStCONFVALUE) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_conf_value_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const CONFVALUE, *const *const CONFVALUE)
            -> i32) -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_conf_value_copyfunc_type(cpy:
        unsafe extern "C" fn(*const CONFVALUE) -> *mut CONFVALUE)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_conf_value_freefunc_type(fr:
        unsafe extern "C" fn(*mut CONFVALUE) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type LhCONFVALUECompfunc =
    unsafe extern "C" fn(*const CONFVALUE, *const CONFVALUE) -> i32;

pub(crate) type LhCONFVALUEHashfunc =
    unsafe extern "C" fn(*const CONFVALUE) -> u64;

pub(crate) type LhCONFVALUEDoallfunc =
    unsafe extern "C" fn(*mut CONFVALUE) -> ();

#[inline]
pub(crate) extern "C" fn lh_conf_value_hash_thunk(data: *const (),
    hfn: unsafe extern "C" fn(*const ()) -> u64) -> u64 {
    let hfn_conv: Option<unsafe extern "C" fn(*const CONFVALUE) -> u64> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*const CONFVALUE)
                            -> u64>(hfn as *const ())
            });
    return unsafe { hfn_conv.unwrap()(data as *const CONFVALUE) };
}

#[inline]
pub(crate) extern "C" fn lh_conf_value_comp_thunk(da: *const (),
    db: *const (), cfn: unsafe extern "C" fn(*const (), *const ()) -> i32)
    -> i32 {
    let cfn_conv:
            Option<unsafe extern "C" fn(*const CONFVALUE, *const CONFVALUE)
                -> i32> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*const CONFVALUE, *const CONFVALUE)
                            -> i32>(cfn as *const ())
            });
    return unsafe {
            cfn_conv.unwrap()(da as *const CONFVALUE, db as *const CONFVALUE)
        };
}

#[inline]
pub(crate) extern "C" fn lh_conf_value_doall_thunk(node: *mut (),
    doall: unsafe extern "C" fn(*mut ()) -> ()) -> () {
    let doall_conv: Option<unsafe extern "C" fn(*mut CONFVALUE) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut CONFVALUE)
                            -> ()>(doall as *const ())
            });
    unsafe { doall_conv.unwrap()(node as *mut CONFVALUE) };
}

#[inline]
pub(crate) extern "C" fn lh_conf_value_doall_arg_thunk(node: *mut (),
    arg: *mut (), doall: unsafe extern "C" fn(*mut (), *mut ()) -> ()) -> () {
    let doall_conv:
            Option<unsafe extern "C" fn(*mut CONFVALUE, *mut ()) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut CONFVALUE, *mut ())
                            -> ()>(doall as *const ())
            });
    unsafe { doall_conv.unwrap()(node as *mut CONFVALUE, arg) };
}

#[inline]
pub(crate) extern "C" fn ossl_check_conf_value_lh_plain_type(ptr:
        *mut CONFVALUE) -> *mut CONFVALUE {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_conf_value_lh_plain_type(ptr:
        *const CONFVALUE) -> *const CONFVALUE {
    return ptr;
}

#[inline]
pub(crate) extern "C" fn ossl_check_const_conf_value_lh_type(lh:
        *const LhashStCONFVALUE) -> *const OPENSSLLHASH {
    return lh as *const OPENSSLLHASH;
}

#[inline]
pub(crate) extern "C" fn ossl_check_conf_value_lh_type(lh:
        *mut LhashStCONFVALUE) -> *mut OPENSSLLHASH {
    return lh as *mut OPENSSLLHASH;
}

#[inline]
pub(crate) extern "C" fn ossl_check_conf_value_lh_compfunc_type(cmp:
        unsafe extern "C" fn(*const CONFVALUE, *const CONFVALUE) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_conf_value_lh_hashfunc_type(hfn:
        unsafe extern "C" fn(*const CONFVALUE) -> u64)
    -> unsafe extern "C" fn(*const ()) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ()) -> u64>(hfn as *const ())
        };
}

#[inline]
pub(crate) extern "C" fn ossl_check_conf_value_lh_doallfunc_type(dfn:
        unsafe extern "C" fn(*mut CONFVALUE) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(dfn as *const ())
        };
}

/// Module definitions
pub(crate) type CONFIMODULE = ConfImoduleSt;

pub(crate) type CONFMODULE = ConfModuleSt;

/// DSO module function typedefs
pub(crate) type ConfInitFunc =
    unsafe extern "C" fn(*mut ConfImoduleSt, *const ConfSt) -> i32;

pub(crate) type ConfFinishFunc =
    unsafe extern "C" fn(*mut ConfImoduleSt) -> ();
