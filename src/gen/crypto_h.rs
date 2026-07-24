use super::*;
use crate::{PthreadKeyT, PthreadOnceT, PthreadT, StackStVoid};
use crate::gen::stack_h::OPENSSLSTACK;
use crate::gen::types_h::OSSLLIBCTX;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct CryptoExDataSt {
    pub(crate) ctx: *mut OSSLLIBCTX,
    pub(crate) sk: *mut StackStVoid,
}

///Old type for allocating dynamic locks. No longer used. Use the new thread
///API instead.
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct CRYPTODynlock {
    pub(crate) dummy: i32,
}

pub(crate) type CRYPTORWLOCK = ();

/// clang-format off
pub(crate) type SkVoidCompfunc =
    unsafe extern "C" fn(*const *const (), *const *const ()) -> i32;

/// clang-format off
pub(crate) type SkVoidFreefunc = unsafe extern "C" fn(*mut ()) -> ();

/// clang-format off
pub(crate) type SkVoidCopyfunc = unsafe extern "C" fn(*const ()) -> *mut ();

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_void_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut ()) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut ())
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut ()) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_void_type(ptr: *mut ()) -> *mut () {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_void_sk_type(sk: *const StackStVoid)
    -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_void_sk_type(sk: *mut StackStVoid)
    -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_void_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const (), *const *const ()) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_void_copyfunc_type(cpy:
        unsafe extern "C" fn(*const ()) -> *mut ())
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_void_freefunc_type(fr:
        unsafe extern "C" fn(*mut ()) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

pub(crate) type CRYPTOEXNew =
    unsafe extern "C" fn(*mut (), *mut (), *mut CryptoExDataSt, i32, i64,
        *mut ()) -> ();

pub(crate) type CRYPTOEXFree =
    unsafe extern "C" fn(*mut (), *mut (), *mut CryptoExDataSt, i32, i64,
        *mut ()) -> ();

pub(crate) type CRYPTOEXDup =
    unsafe extern "C" fn(*mut CryptoExDataSt, *const CryptoExDataSt,
        *mut *mut (), i32, i64, *mut ()) -> i32;

/// This structure is no longer used
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct CryptoThreadidSt {
    pub(crate) dummy: i32,
}

/// This structure is no longer used
pub(crate) type CRYPTOTHREADID = CryptoThreadidSt;

pub(crate) type CRYPTOMallocFn =
    unsafe extern "C" fn(u64, *const i8, i32) -> *mut ();

pub(crate) type CRYPTOReallocFn =
    unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> *mut ();

pub(crate) type CRYPTOFreeFn =
    unsafe extern "C" fn(*mut (), *const i8, i32) -> ();

pub(crate) type CRYPTOONCE = PthreadOnceT;

pub(crate) type CRYPTOTHREADLOCAL = PthreadKeyT;

pub(crate) type CRYPTO_THREAD_ID = PthreadT;
