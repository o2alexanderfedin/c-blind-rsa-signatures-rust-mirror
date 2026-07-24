use super::*;
use crate::StackSt;

pub(crate) type OPENSSLSTACK = StackSt;

pub(crate) type OPENSSLSkCompfunc =
    unsafe extern "C" fn(*const (), *const ()) -> i32;

pub(crate) type OPENSSLSkFreefunc = unsafe extern "C" fn(*mut ()) -> ();

pub(crate) type OPENSSLSkFreefuncThunk =
    unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (), *mut ()) -> ();

pub(crate) type OPENSSLSkCopyfunc =
    unsafe extern "C" fn(*const ()) -> *mut ();
