use super::*;
use crate::{OpensslCoreCtxSt, OsslCoreBioSt, OsslCoreHandleSt, SslSt};
use crate::gen::core_h::{
    OsslAlgorithmSt, OsslDispatchSt, OsslItemSt, OsslParamSt,
};
use crate::gen::types_h::OSSLDISPATCH;

///Generic function pointer for provider method arrays, or other contexts where
///functions of various signatures must occupy a common slot in an array of
///structures.
pub(crate) type OSSLFUNC = unsafe extern "C" fn() -> ();

pub(crate) type OSSLFUNCCoreGettableParamsFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_core_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreGetParamsFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_get_params(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut OsslParamSt)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt,
                        *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreThreadStartFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt,
        unsafe extern "C" fn(*mut ()) -> (), *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_thread_start(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt,
            unsafe extern "C" fn(*mut ()) -> (), *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt,
                        unsafe extern "C" fn(*mut ()) -> (), *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreGetLibctxFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> *mut OpensslCoreCtxSt;

#[inline]
pub(crate) extern "C" fn ossl_func_core_get_libctx(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt)
            -> *mut OpensslCoreCtxSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            *mut OpensslCoreCtxSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreNewErrorFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_core_new_error(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreSetErrorDebugFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8, i32, *const i8)
        -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_core_set_error_debug(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8, i32,
            *const i8) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8,
                        i32, *const i8)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreVsetErrorFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, u32, *const i8, *mut i8)
        -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_core_vset_error(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, u32, *const i8, *mut i8)
            -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, u32,
                        *const i8, *mut i8)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreSetErrorMarkFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_set_error_mark(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreClearLastErrorMarkFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_clear_last_error_mark(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCorePopErrorToMarkFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_pop_error_to_mark(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreObjAddSigidFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8, *const i8,
        *const i8) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_obj_add_sigid(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8, *const i8,
            *const i8) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8,
                        *const i8, *const i8)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreObjCreateFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8, *const i8,
        *const i8) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_obj_create(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8, *const i8,
            *const i8) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *const i8,
                        *const i8, *const i8)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOMallocFn =
    unsafe extern "C" fn(u64, *const i8, i32) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_malloc(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(u64, *const i8, i32) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(u64, *const i8, i32)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOZallocFn =
    unsafe extern "C" fn(u64, *const i8, i32) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_zalloc(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(u64, *const i8, i32) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(u64, *const i8, i32)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOFreeFn =
    unsafe extern "C" fn(*mut (), *const i8, i32) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_free(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const i8, i32) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, i32)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOClearFreeFn =
    unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_clear_free(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u64, *const i8, i32)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOReallocFn =
    unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_realloc(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u64, *const i8, i32)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOClearReallocFn =
    unsafe extern "C" fn(*mut (), u64, u64, *const i8, i32) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_clear_realloc(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), u64, u64, *const i8, i32) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u64, u64, *const i8, i32)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOSecureMallocFn =
    unsafe extern "C" fn(u64, *const i8, i32) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_secure_malloc(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(u64, *const i8, i32) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(u64, *const i8, i32)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOSecureZallocFn =
    unsafe extern "C" fn(u64, *const i8, i32) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_secure_zalloc(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(u64, *const i8, i32) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(u64, *const i8, i32)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOSecureFreeFn =
    unsafe extern "C" fn(*mut (), *const i8, i32) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_secure_free(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const i8, i32) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, i32)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOSecureClearFreeFn =
    unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_secure_clear_free(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u64, *const i8, i32)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCRYPTOSecureAllocatedFn =
    unsafe extern "C" fn(*const ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_crypto_secure_allocated(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCOPENSSLCleanseFn =
    unsafe extern "C" fn(*mut (), u64) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_openssl_cleanse(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), u64) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u64)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIONewFileFn =
    unsafe extern "C" fn(*const i8, *const i8) -> *mut OsslCoreBioSt;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_new_file(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const i8, *const i8) -> *mut OsslCoreBioSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const i8, *const i8)
                        ->
                            *mut OsslCoreBioSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIONewMembufFn =
    unsafe extern "C" fn(*const (), i32) -> *mut OsslCoreBioSt;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_new_membuf(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const (), i32) -> *mut OsslCoreBioSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), i32)
                        ->
                            *mut OsslCoreBioSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOReadExFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt, *mut (), u64, *mut u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_read_ex(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut OsslCoreBioSt, *mut (), u64, *mut u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt, *mut (), u64,
                        *mut u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOWriteExFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt, *const (), u64, *mut u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_write_ex(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut OsslCoreBioSt, *const (), u64, *mut u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt, *const (), u64,
                        *mut u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOGetsFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt, *mut i8, i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_gets(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslCoreBioSt, *mut i8, i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt, *mut i8, i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOPutsFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt, *const i8) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_puts(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslCoreBioSt, *const i8) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt, *const i8)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOUpRefFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_up_ref(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslCoreBioSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOFreeFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_free(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslCoreBioSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOVprintfFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt, *const i8, *mut i8) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_vprintf(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslCoreBioSt, *const i8, *mut i8) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt, *const i8, *mut i8)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOVsnprintfFn =
    unsafe extern "C" fn(*mut i8, u64, *const i8, *mut i8) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_vsnprintf(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut i8, u64, *const i8, *mut i8) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut i8, u64, *const i8, *mut i8)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCBIOCtrlFn =
    unsafe extern "C" fn(*mut OsslCoreBioSt, i32, i64, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_bio_ctrl(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslCoreBioSt, i32, i64, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslCoreBioSt, i32, i64, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCIndicatorCbFn =
    unsafe extern "C" fn(*mut OpensslCoreCtxSt,
        *mut unsafe extern "C" fn(*const i8, *const i8, *const OsslParamSt)
                -> i32) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_indicator_cb(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut OpensslCoreCtxSt,
            *mut unsafe extern "C" fn(*const i8, *const i8,
                    *const OsslParamSt) -> i32) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OpensslCoreCtxSt,
                        *mut unsafe extern "C" fn(*const i8, *const i8,
                                *const OsslParamSt) -> i32)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSelfTestCbFn =
    unsafe extern "C" fn(*mut OpensslCoreCtxSt,
        *mut unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
        *mut *mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_self_test_cb(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut OpensslCoreCtxSt,
            *mut unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
            *mut *mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OpensslCoreCtxSt,
                        *mut unsafe extern "C" fn(*const OsslParamSt, *mut ())
                                -> i32, *mut *mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCGetEntropyFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, i32, u64, u64)
        -> u64;

#[inline]
pub(crate) extern "C" fn ossl_func_get_entropy(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, i32, u64,
            u64) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8,
                        i32, u64, u64)
                        ->
                            u64>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCGetUserEntropyFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, i32, u64, u64)
        -> u64;

#[inline]
pub(crate) extern "C" fn ossl_func_get_user_entropy(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, i32, u64,
            u64) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8,
                        i32, u64, u64)
                        ->
                            u64>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCleanupEntropyFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_cleanup_entropy(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCleanupUserEntropyFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_cleanup_user_entropy(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCGetNonceFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, u64, u64,
        *const (), u64) -> u64;

#[inline]
pub(crate) extern "C" fn ossl_func_get_nonce(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, u64, u64,
            *const (), u64) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8,
                        u64, u64, *const (), u64)
                        ->
                            u64>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCGetUserNonceFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, u64, u64,
        *const (), u64) -> u64;

#[inline]
pub(crate) extern "C" fn ossl_func_get_user_nonce(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8, u64, u64,
            *const (), u64) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut *mut u8,
                        u64, u64, *const (), u64)
                        ->
                            u64>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCleanupNonceFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_cleanup_nonce(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCleanupUserNonceFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_cleanup_user_nonce(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, *mut u8, u64)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderRegisterChildCbFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt,
        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut ()) -> i32,
        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut ()) -> i32,
        unsafe extern "C" fn(*const i8, *mut ()) -> i32, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_register_child_cb(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt,
            unsafe extern "C" fn(*const OsslCoreHandleSt, *mut ()) -> i32,
            unsafe extern "C" fn(*const OsslCoreHandleSt, *mut ()) -> i32,
            unsafe extern "C" fn(*const i8, *mut ()) -> i32, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt,
                        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut ())
                                -> i32,
                        unsafe extern "C" fn(*const OsslCoreHandleSt, *mut ())
                                -> i32, unsafe extern "C" fn(*const i8, *mut ()) -> i32,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderDeregisterChildCbFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_provider_deregister_child_cb(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderNameFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> *const i8;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_name(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> *const i8 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            *const i8>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderGet0ProviderCtxFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_provider_get0_provider_ctx(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderGet0DispatchFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> *const OsslDispatchSt;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_get0_dispatch(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*const OsslCoreHandleSt)
            -> *const OsslDispatchSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            *const OsslDispatchSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderUpRefFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_up_ref(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt, i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderFreeFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt, i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_free(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt, i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt, i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCoreCountToMarkFn =
    unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_core_count_to_mark(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const OsslCoreHandleSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const OsslCoreHandleSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderTeardownFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_provider_teardown(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_gettable_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderGetParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderQueryOperationFn =
    unsafe extern "C" fn(*mut (), i32, *mut i32) -> *const OsslAlgorithmSt;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_query_operation(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), i32, *mut i32)
            -> *const OsslAlgorithmSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *mut i32)
                        ->
                            *const OsslAlgorithmSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderUnqueryOperationFn =
    unsafe extern "C" fn(*mut (), i32, *const OsslAlgorithmSt) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_provider_unquery_operation(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32, *const OsslAlgorithmSt) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *const OsslAlgorithmSt)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderGetReasonStringsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslItemSt;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_get_reason_strings(opf:
        &OSSLDISPATCH) -> unsafe extern "C" fn(*mut ()) -> *const OsslItemSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslItemSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderGetCapabilitiesFn =
    unsafe extern "C" fn(*mut (), *const i8,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_get_capabilities(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const i8,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderSelfTestFn =
    unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_self_test(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCProviderRandomBytesFn =
    unsafe extern "C" fn(*mut (), i32, *mut (), u64, u32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_provider_random_bytes(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32, *mut (), u64, u32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *mut (), u64, u32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSSLQUICTLSCryptoSendFn =
    unsafe extern "C" fn(*mut SslSt, *const u8, u64, *mut u64, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_ssl_quic_tls_crypto_send(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut SslSt, *const u8, u64, *mut u64, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut SslSt, *const u8, u64, *mut u64,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSSLQUICTLSCryptoRecvRcdFn =
    unsafe extern "C" fn(*mut SslSt, *mut *const u8, *mut u64, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_ssl_quic_tls_crypto_recv_rcd(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut SslSt, *mut *const u8, *mut u64, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut SslSt, *mut *const u8, *mut u64,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSSLQUICTLSCryptoReleaseRcdFn =
    unsafe extern "C" fn(*mut SslSt, u64, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_ssl_quic_tls_crypto_release_rcd(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut SslSt, u64, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut SslSt, u64, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSSLQUICTLSYieldSecretFn =
    unsafe extern "C" fn(*mut SslSt, u32, i32, *const u8, u64, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_ssl_quic_tls_yield_secret(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut SslSt, u32, i32, *const u8, u64, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut SslSt, u32, i32, *const u8, u64,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSSLQUICTLSGotTransportParamsFn =
    unsafe extern "C" fn(*mut SslSt, *const u8, u64, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_ssl_quic_tls_got_transport_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut SslSt, *const u8, u64, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut SslSt, *const u8, u64, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSSLQUICTLSAlertFn =
    unsafe extern "C" fn(*mut SslSt, u8, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_ssl_quic_tls_alert(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut SslSt, u8, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut SslSt, u8, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_digest_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestInitFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_init(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestUpdateFn =
    unsafe extern "C" fn(*mut (), *const u8, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_update(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestFinalFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_final(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestSqueezeFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_squeeze(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestDigestFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, *mut u8, *mut u64, u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_digest(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const u8, u64, *mut u8, *mut u64, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64, *mut u8,
                        *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestFreectxFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_digest_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_digest_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestCopyctxFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_digest_copyctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestGetParamsFn =
    unsafe extern "C" fn(*mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_get_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDigestGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_digest_gettable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherEncryptInitFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64,
        *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_encrypt_init(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64,
            *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8,
                        u64, *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherDecryptInitFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64,
        *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_decrypt_init(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64,
            *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8,
                        u64, *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherUpdateFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_update(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherFinalFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_final(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherCipherFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_cipher(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherPipelineEncryptInitFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, u64, *mut *const u8, u64,
        *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_pipeline_encrypt_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const u8, u64, u64, *mut *const u8,
            u64, *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64, u64,
                        *mut *const u8, u64, *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherPipelineDecryptInitFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, u64, *mut *const u8, u64,
        *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_pipeline_decrypt_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const u8, u64, u64, *mut *const u8,
            u64, *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64, u64,
                        *mut *const u8, u64, *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherPipelineUpdateFn =
    unsafe extern "C" fn(*mut (), u64, *mut *mut u8, *mut u64, *const u64,
        *mut *const u8, *const u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_pipeline_update(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), u64, *mut *mut u8, *mut u64, *const u64,
            *mut *const u8, *const u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u64, *mut *mut u8, *mut u64,
                        *const u64, *mut *const u8, *const u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherPipelineFinalFn =
    unsafe extern "C" fn(*mut (), u64, *mut *mut u8, *mut u64, *const u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_pipeline_final(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), u64, *mut *mut u8, *mut u64, *const u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u64, *mut *mut u8, *mut u64,
                        *const u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherFreectxFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherGetParamsFn =
    unsafe extern "C" fn(*mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_get_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_gettable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherEncryptSkeyInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const u8, u64, *const OsslParamSt)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_encrypt_skey_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut (), *const u8, u64,
            *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const u8, u64,
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCCipherDecryptSkeyInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const u8, u64, *const OsslParamSt)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_cipher_decrypt_skey_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut (), *const u8, u64,
            *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const u8, u64,
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_mac_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_mac_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacFreectxFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_mac_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacInitFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_init(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const u8, u64, *const OsslParamSt)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64,
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacUpdateFn =
    unsafe extern "C" fn(*mut (), *const u8, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_update(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacFinalFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_final(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_gettable_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_settable_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacGetParamsFn =
    unsafe extern "C" fn(*mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_get_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCMacInitSkeyFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_mac_init_skey(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSkeymgmtFreeFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_skeymgmt_free(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSkeymgmtImpSettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_skeymgmt_imp_settable_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSkeymgmtImportFn =
    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_skeymgmt_import(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSkeymgmtExportFn =
    unsafe extern "C" fn(*mut (), i32,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_skeymgmt_export(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), i32,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSkeymgmtGenSettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_skeymgmt_gen_settable_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSkeymgmtGenerateFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_skeymgmt_generate(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSkeymgmtGetKeyIdFn =
    unsafe extern "C" fn(*mut ()) -> *const i8;

#[inline]
pub(crate) extern "C" fn ossl_func_skeymgmt_get_key_id(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const i8 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const i8>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfFreectxFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfResetFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_reset(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfDeriveFn =
    unsafe extern "C" fn(*mut (), *mut u8, u64, *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_derive(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, u64, *const OsslParamSt)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, u64,
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_gettable_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_settable_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfGetParamsFn =
    unsafe extern "C" fn(*mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_get_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfSetSkeyFn =
    unsafe extern "C" fn(*mut (), *mut (), *const i8) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_set_skey(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const i8) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const i8)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKdfDeriveSkeyFn =
    unsafe extern "C" fn(*mut (), *const i8, *mut (),
        unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut (),
        u64, *const OsslParamSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_kdf_derive_skey(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const i8, *mut (),
            unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut (),
            u64, *const OsslParamSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, *mut (),
                        unsafe extern "C" fn(*mut (), i32, *const OsslParamSt)
                                -> *mut (), u64, *const OsslParamSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandNewctxFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslDispatchSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_rand_newctx(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut (), *const OsslDispatchSt)
            -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (),
                        *const OsslDispatchSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandFreectxFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_rand_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandInstantiateFn =
    unsafe extern "C" fn(*mut (), u32, i32, *const u8, u64,
        *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_instantiate(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), u32, i32, *const u8, u64,
            *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), u32, i32, *const u8, u64,
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandUninstantiateFn =
    unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_uninstantiate(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandGenerateFn =
    unsafe extern "C" fn(*mut (), *mut u8, u64, u32, i32, *const u8, u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_generate(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, u64, u32, i32, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, u64, u32, i32,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandReseedFn =
    unsafe extern "C" fn(*mut (), i32, *const u8, u64, *const u8, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_reseed(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), i32, *const u8, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *const u8, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandNonceFn =
    unsafe extern "C" fn(*mut (), *mut u8, u32, u64, u64) -> u64;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_nonce(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, u32, u64, u64) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, u32, u64, u64)
                        ->
                            u64>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandEnableLockingFn =
    unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_enable_locking(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandLockFn = unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_lock(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandUnlockFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_rand_unlock(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_gettable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandGetParamsFn =
    unsafe extern "C" fn(*mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_get_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandSetCallbacksFn =
    unsafe extern "C" fn(*mut (),
        unsafe extern "C" fn(*const OsslParamSt, *mut OsslParamSt, *mut ())
                -> i32,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
        unsafe extern "C" fn(*const OsslParamSt, *mut OsslParamSt, *mut ())
                -> i32,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
        -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_rand_set_callbacks(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (),
            unsafe extern "C" fn(*const OsslParamSt, *mut OsslParamSt,
                    *mut ()) -> i32,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
            unsafe extern "C" fn(*const OsslParamSt, *mut OsslParamSt,
                    *mut ()) -> i32,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
            -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (),
                        unsafe extern "C" fn(*const OsslParamSt, *mut OsslParamSt,
                                *mut ()) -> i32,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        unsafe extern "C" fn(*const OsslParamSt, *mut OsslParamSt,
                                *mut ()) -> i32,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandVerifyZeroizationFn =
    unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_verify_zeroization(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandGetSeedFn =
    unsafe extern "C" fn(*mut (), *mut *mut u8, i32, u64, u64, i32, *const u8,
        u64) -> u64;

#[inline]
pub(crate) extern "C" fn ossl_func_rand_get_seed(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut *mut u8, i32, u64, u64, i32,
            *const u8, u64) -> u64 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut *mut u8, i32, u64, u64,
                        i32, *const u8, u64)
                        ->
                            u64>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCRandClearSeedFn =
    unsafe extern "C" fn(*mut (), *mut u8, u64) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_rand_clear_seed(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, u64) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, u64)
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtNewFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_new(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenInitFn =
    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen_init(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenSetTemplateFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen_set_template(opf:
        &OSSLDISPATCH) -> unsafe extern "C" fn(*mut (), *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenSetParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen_set_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenSettableParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen_settable_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenGetParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenGettableParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen_gettable_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenFn =
    unsafe extern "C" fn(*mut (),
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
        -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (),
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
            -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (),
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGenCleanupFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gen_cleanup(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtLoadFn =
    unsafe extern "C" fn(*const (), u64) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_load(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const (), u64) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), u64)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtFreeFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_free(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGetParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtSetParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_set_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtSettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_settable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtQueryOperationNameFn =
    unsafe extern "C" fn(i32) -> *const i8;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_query_operation_name(opf:
        &OSSLDISPATCH) -> unsafe extern "C" fn(i32) -> *const i8 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(i32)
                        ->
                            *const i8>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtHasFn =
    unsafe extern "C" fn(*const (), i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_has(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const (), i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtValidateFn =
    unsafe extern "C" fn(*const (), i32, i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_validate(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const (), i32, i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), i32, i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtMatchFn =
    unsafe extern "C" fn(*const (), *const (), i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_match(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const (), *const (), i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const (), i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtImportFn =
    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_import(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtImportTypesFn =
    unsafe extern "C" fn(i32) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_import_types(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(i32) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(i32)
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtExportFn =
    unsafe extern "C" fn(*mut (), i32,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_export(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), i32,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtExportTypesFn =
    unsafe extern "C" fn(i32) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_export_types(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(i32) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(i32)
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtDupFn =
    unsafe extern "C" fn(*const (), i32) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_dup(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*const (), i32) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), i32)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtImportTypesExFn =
    unsafe extern "C" fn(*mut (), i32) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_import_types_ex(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32)
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeymgmtExportTypesExFn =
    unsafe extern "C" fn(*mut (), i32) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keymgmt_export_types_ex(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32)
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_init(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchDeriveFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_derive(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchSetPeerFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_set_peer(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchFreectxFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_get_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_gettable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKeyexchDeriveSkeyFn =
    unsafe extern "C" fn(*mut (), *const i8, *mut (),
        unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut (),
        u64, *const OsslParamSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_keyexch_derive_skey(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const i8, *mut (),
            unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut (),
            u64, *const OsslParamSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, *mut (),
                        unsafe extern "C" fn(*mut (), i32, *const OsslParamSt)
                                -> *mut (), u64, *const OsslParamSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureNewctxFn =
    unsafe extern "C" fn(*mut (), *const i8) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_signature_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const i8) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureSignInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_sign_init(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureSignFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_sign(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureSignMessageInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_sign_message_init(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureSignMessageUpdateFn =
    unsafe extern "C" fn(*mut (), *const u8, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_sign_message_update(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureSignMessageFinalFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_sign_message_final(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureVerifyInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_verify_init(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureVerifyFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_verify(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8,
                        u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureVerifyMessageInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_verify_message_init(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCSignatureVerifyMessageUpdateFn =
    unsafe extern "C" fn(*mut (), *const u8, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_signature_verify_message_update(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureVerifyMessageFinalFn =
    unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_verify_message_final(opf:
        &OSSLDISPATCH) -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureVerifyRecoverInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_verify_recover_init(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureVerifyRecoverFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
        -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_verify_recover(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestSignInitFn =
    unsafe extern "C" fn(*mut (), *const i8, *mut (), *const OsslParamSt)
        -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_sign_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const i8, *mut (), *const OsslParamSt)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, *mut (),
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestSignUpdateFn =
    unsafe extern "C" fn(*mut (), *const u8, u64) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_sign_update(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestSignFinalFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_sign_final(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestSignFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
        -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_sign(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestVerifyInitFn =
    unsafe extern "C" fn(*mut (), *const i8, *mut (), *const OsslParamSt)
        -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_verify_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const i8, *mut (), *const OsslParamSt)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, *mut (),
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestVerifyUpdateFn =
    unsafe extern "C" fn(*mut (), *const u8, u64) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_verify_update(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestVerifyFinalFn =
    unsafe extern "C" fn(*mut (), *const u8, u64) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_verify_final(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDigestVerifyFn =
    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_digest_verify(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const u8, u64, *const u8, u64) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const u8, u64, *const u8,
                        u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureFreectxFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_get_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_gettable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_set_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureGetCtxMdParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_get_ctx_md_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureGettableCtxMdParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_gettable_ctx_md_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureSetCtxMdParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_set_ctx_md_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureSettableCtxMdParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_settable_ctx_md_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) type OSSLFUNCSignatureQueryKeyTypesFn =
    unsafe extern "C" fn() -> *mut *const i8;

#[inline]
///signature_verify_final requires that the signature to be verified against
///is specified via an OSSL_PARAM.
pub(crate) extern "C" fn ossl_func_signature_query_key_types(opf:
        &OSSLDISPATCH) -> unsafe extern "C" fn() -> *mut *const i8 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn()
                        ->
                            *mut *const i8>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherEncryptInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_encrypt_init(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherEncryptFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_encrypt(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherDecryptInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_decrypt_init(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherDecryptFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_decrypt(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, u64,
                        *const u8, u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherFreectxFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_get_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_gettable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_set_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCAsymCipherSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_asym_cipher_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_kem_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemEncapsulateInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_encapsulate_init(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemAuthEncapsulateInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *mut (), *const OsslParamSt)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_auth_encapsulate_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut (), *mut (), *const OsslParamSt)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *mut (),
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemEncapsulateFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, *mut u8, *mut u64)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_encapsulate(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, *mut u8, *mut u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, *mut u8,
                        *mut u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemDecapsulateInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_decapsulate_init(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemAuthDecapsulateInitFn =
    unsafe extern "C" fn(*mut (), *mut (), *mut (), *const OsslParamSt)
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_auth_decapsulate_init(opf:
        &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut (), *mut (), *const OsslParamSt)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut (), *mut (),
                        *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemDecapsulateFn =
    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, *const u8, u64) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_decapsulate(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut u8, *mut u64, *const u8, u64)
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut u8, *mut u64, *const u8,
                        u64)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemFreectxFn = unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_kem_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemDupctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_kem_dupctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemGetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_get_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemGettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_gettable_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCKemSettableCtxParamsFn =
    unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_kem_settable_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderFreectxFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderGetParamsFn =
    unsafe extern "C" fn(*mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderSettableCtxParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderDoesSelectionFn =
    unsafe extern "C" fn(*mut (), i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_does_selection(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderEncodeFn =
    unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt, *const (),
        *const OsslParamSt, i32,
        unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                *mut ()) -> i32, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_encode(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt, *const (),
            *const OsslParamSt, i32,
            unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                    *mut ()) -> i32, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt, *const (),
                        *const OsslParamSt, i32,
                        unsafe extern "C" fn(*mut i8, u64, *mut u64,
                                *const OsslParamSt, *mut ()) -> i32, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderImportObjectFn =
    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_import_object(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32, *const OsslParamSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32, *const OsslParamSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCEncoderFreeObjectFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_encoder_free_object(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderNewctxFn =
    unsafe extern "C" fn(*mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_newctx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderFreectxFn =
    unsafe extern "C" fn(*mut ()) -> ();

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_freectx(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderGetParamsFn =
    unsafe extern "C" fn(*mut OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_get_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderGettableParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_gettable_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderSettableCtxParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderDoesSelectionFn =
    unsafe extern "C" fn(*mut (), i32) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_does_selection(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), i32) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), i32)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderDecodeFn =
    unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt, i32,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut (),
        unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                *mut ()) -> i32, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_decode(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt, i32,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut (),
            unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                    *mut ()) -> i32, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt, i32,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut (),
                        unsafe extern "C" fn(*mut i8, u64, *mut u64,
                                *const OsslParamSt, *mut ()) -> i32, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCDecoderExportObjectFn =
    unsafe extern "C" fn(*mut (), *const (), u64,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_decoder_export_object(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const (), u64,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const (), u64,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreOpenFn =
    unsafe extern "C" fn(*mut (), *const i8) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_store_open(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const i8) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreAttachFn =
    unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_store_attach(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *mut OsslCoreBioSt)
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreSettableCtxParamsFn =
    unsafe extern "C" fn(*mut ()) -> *const OsslParamSt;

#[inline]
pub(crate) extern "C" fn ossl_func_store_settable_ctx_params(opf:
        &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> *const OsslParamSt {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            *const OsslParamSt>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreSetCtxParamsFn =
    unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_store_set_ctx_params(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut (), *const OsslParamSt) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const OsslParamSt)
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreLoadFn =
    unsafe extern "C" fn(*mut (),
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut (),
        unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                *mut ()) -> i32, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_store_load(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (),
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut (),
            unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                    *mut ()) -> i32, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (),
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut (),
                        unsafe extern "C" fn(*mut i8, u64, *mut u64,
                                *const OsslParamSt, *mut ()) -> i32, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreEofFn = unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_store_eof(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreCloseFn = unsafe extern "C" fn(*mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_store_close(opf: &OSSLDISPATCH)
    -> unsafe extern "C" fn(*mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreExportObjectFn =
    unsafe extern "C" fn(*mut (), *const (), u64,
        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
        -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_store_export_object(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const (), u64,
            unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32, *mut ())
            -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const (), u64,
                        unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32,
                        *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreDeleteFn =
    unsafe extern "C" fn(*mut (), *const i8, *const OsslParamSt,
        unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                *mut ()) -> i32, *mut ()) -> i32;

#[inline]
pub(crate) extern "C" fn ossl_func_store_delete(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const i8, *const OsslParamSt,
            unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                    *mut ()) -> i32, *mut ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, *const OsslParamSt,
                        unsafe extern "C" fn(*mut i8, u64, *mut u64,
                                *const OsslParamSt, *mut ()) -> i32, *mut ())
                        ->
                            i32>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}

pub(crate) type OSSLFUNCStoreOpenExFn =
    unsafe extern "C" fn(*mut (), *const i8, *const OsslParamSt,
        unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                *mut ()) -> i32, *mut ()) -> *mut ();

#[inline]
pub(crate) extern "C" fn ossl_func_store_open_ex(opf: &OSSLDISPATCH)
    ->
        unsafe extern "C" fn(*mut (), *const i8, *const OsslParamSt,
            unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt,
                    *mut ()) -> i32, *mut ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut (), *const i8, *const OsslParamSt,
                        unsafe extern "C" fn(*mut i8, u64, *mut u64,
                                *const OsslParamSt, *mut ()) -> i32, *mut ())
                        ->
                            *mut ()>((*opf).function.unwrap_or(unsafe {
                            core::mem::transmute::<*const (),
                                    unsafe extern "C" fn() -> ()>(0 as *const ())
                        }) as *const ())
        };
}
