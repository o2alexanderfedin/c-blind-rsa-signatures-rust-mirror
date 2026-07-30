use super::*;
use crate::gen::types_h::OSSLDISPATCH;
use crate::{OpensslCoreCtxSt, OsslCoreBioSt, OsslCoreHandleSt};

///Dispatch table element.  function_id numbers and the functions are defined
///in core_dispatch.h, see macros with 'OSSL_CORE_MAKE_FUNC' in their names.
///
///An array of these is always terminated by function_id == 0
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct OsslDispatchSt {
    pub(crate) function_id: i32,
    pub(crate) function: Option<unsafe extern "C" fn() -> ()>,
}

///Other items, essentially an int<->pointer map element.
///
///We make this type distinct from OSSL_DISPATCH to ensure that dispatch
///tables remain tables with function pointers only.
///
///This is used whenever we need to pass things like a table of error reason
///codes <-> reason string maps, ...
///
///Usage determines which field works as key if any, rather than field order.
///
///An array of these is always terminated by id == 0 && ptr == NULL
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslItemSt {
    pub(crate) id: u32,
    pub(crate) ptr: *mut (),
}

///Type to tie together algorithm names, property definition string and
///the algorithm implementation in the form of a dispatch table.
///
///An array of these is always terminated by algorithm_names == NULL
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslAlgorithmSt {
    pub(crate) algorithm_names: *const i8,
    pub(crate) property_definition: *const i8,
    pub(crate) implementation: *const OSSLDISPATCH,
    pub(crate) algorithm_description: *const i8,
}

///Type to pass object data in a uniform way, without exposing the object
///structure.
///
///An array of these is always terminated by key == NULL
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslParamSt {
    pub(crate) key: *const i8,
    pub(crate) data_type: u32,
    pub(crate) data: *mut (),
    pub(crate) data_size: u64,
    pub(crate) return_size: u64,
}

/// Opaque handles to be used with core upcall functions from providers
pub(crate) type OSSLCOREHANDLE = OsslCoreHandleSt;

pub(crate) type OPENSSLCORECTX = OpensslCoreCtxSt;

pub(crate) type OSSLCOREBIO = OsslCoreBioSt;

///Typedef for the thread stop handling callback. Used both internally and by
///providers.
///
///Providers may register for notifications about threads stopping by
///registering a callback to hear about such events. Providers register the
///callback using the OSSL_FUNC_CORE_THREAD_START function in the |in| dispatch
///table passed to OSSL_provider_init(). The arg passed back to a provider will
///be the provider side context object.
pub(crate) type OSSLThreadStopHandlerFn = unsafe extern "C" fn(*mut ()) -> ();

///-
///Provider entry point
///--------------------
///
///This function is expected to be present in any dynamically loadable
///provider module.  By definition, if this function doesn't exist in a
///module, that module is not an OpenSSL provider module.
////
////*-
///|handle|     pointer to opaque type OSSL_CORE_HANDLE.  This can be used
///             together with some functions passed via |in| to query data.
///|in|         is the array of functions that the Core passes to the provider.
///|out|        will be the array of base functions that the provider passes
///             back to the Core.
///|provctx|    a provider side context object, optionally created if the
///             provider needs it.  This value is passed to other provider
///             functions, notably other context constructors.
pub(crate) type OSSLProviderInitFn = unsafe extern "C" fn(
    *const OsslCoreHandleSt,
    *const OsslDispatchSt,
    *mut *const OsslDispatchSt,
    *mut *mut (),
) -> i32;

///Generic callback function signature.
///
///The expectation is that any provider function that wants to offer
///a callback / hook can do so by taking an argument with this type,
///as well as a pointer to caller-specific data.  When calling the
///callback, the provider function can populate an OSSL_PARAM array
///with data of its choice and pass that in the callback call, along
///with the caller data argument.
///
///libcrypto may use the OSSL_PARAM array to create arguments for an
///application callback it knows about.
pub(crate) type OSSLCALLBACK = unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32;

pub(crate) type OSSLINOUTCALLBACK =
    unsafe extern "C" fn(*const OsslParamSt, *mut OsslParamSt, *mut ()) -> i32;

///Passphrase callback function signature
///
///This is similar to the generic callback function above, but adds a
///result parameter.
pub(crate) type OSSLPASSPHRASECALLBACK =
    unsafe extern "C" fn(*mut i8, u64, *mut u64, *const OsslParamSt, *mut ()) -> i32;
