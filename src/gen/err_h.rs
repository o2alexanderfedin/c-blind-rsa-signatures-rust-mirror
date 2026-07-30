use super::*;
use crate::gen::lhash_h::OPENSSLLHASH;

pub const ERR_LIB_NONE: i32 = 1;

pub const ERR_LIB_SYS: i32 = 2;

pub const ERR_SYSTEM_MASK: u32 = 2147483647;

pub const ERR_LIB_OFFSET: i64 = 23;

pub const ERR_LIB_MASK: i32 = 0xFF;

pub const ERR_RFLAGS_OFFSET: i64 = 18;

pub const ERR_RFLAGS_MASK: i32 = 0x1F;

pub const ERR_REASON_MASK: i32 = 0X7FFFFF;

pub const ERR_RFLAG_FATAL: i32 = (1 << ERR_RFLAGS_OFFSET) as i32;

pub const ERR_RFLAG_COMMON: i32 = (2 << ERR_RFLAGS_OFFSET) as i32;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ErrStateSt {
    pub(crate) err_flags: [i32; 16],
    pub(crate) err_marks: [i32; 16],
    pub(crate) err_buffer: [u64; 16],
    pub(crate) err_data: [*mut i8; 16],
    pub(crate) err_data_size: [u64; 16],
    pub(crate) err_data_flags: [i32; 16],
    pub(crate) err_file: [*mut i8; 16],
    pub(crate) err_line: [i32; 16],
    pub(crate) err_func: [*mut i8; 16],
    pub(crate) top: i32,
    pub(crate) bottom: i32,
}

#[inline]
pub(crate) extern "C" fn err_get_lib(errcode: u64) -> i32 {
    if errcode & (2147483647 as u32).wrapping_add(1 as u32) as u64 != 0 as u64 {
        return ERR_LIB_SYS as i32;
    }
    return (errcode >> ERR_LIB_OFFSET & ERR_LIB_MASK as u64) as i32;
}

#[inline]
pub(crate) extern "C" fn err_get_rflags(errcode: u64) -> i32 {
    if errcode & (2147483647 as u32).wrapping_add(1 as u32) as u64 != 0 as u64 {
        return 0;
    }
    return (errcode & (ERR_RFLAGS_MASK << ERR_RFLAGS_OFFSET) as u64) as i32;
}

#[inline]
pub(crate) extern "C" fn err_get_reason(errcode: u64) -> i32 {
    if errcode & (2147483647 as u32).wrapping_add(1 as u32) as u64 != 0 as u64 {
        return (errcode & ERR_SYSTEM_MASK as u64) as i32;
    }
    return (errcode & ERR_REASON_MASK as u64) as i32;
}

#[inline]
pub(crate) extern "C" fn err_fatal_error(errcode: u64) -> i32 {
    return (err_get_rflags(errcode) & ERR_RFLAG_FATAL as i32 != 0) as i32;
}

#[inline]
pub(crate) extern "C" fn err_common_error(errcode: u64) -> i32 {
    return (err_get_rflags(errcode) & ERR_RFLAG_COMMON as i32 != 0) as i32;
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ERRStringDataSt {
    pub(crate) error: u64,
    pub(crate) string: *const i8,
}

pub(crate) type ERRSTRINGDATA = ERRStringDataSt;

/// clang-format off
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct LhashStERRSTRINGDATA {
    pub(crate) dummy: LhERRSTRINGDATADummy,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union LhERRSTRINGDATADummy {
    pub(crate) d1: *mut (),
    pub(crate) d2: u64,
    pub(crate) d3: i32,
}

/// clang-format off
pub(crate) type LhERRSTRINGDATACompfunc =
    unsafe extern "C" fn(*const ERRStringDataSt, *const ERRStringDataSt) -> i32;

/// clang-format off
pub(crate) type LhERRSTRINGDATAHashfunc = unsafe extern "C" fn(*const ERRStringDataSt) -> u64;

/// clang-format off
pub(crate) type LhERRSTRINGDATADoallfunc = unsafe extern "C" fn(*mut ERRStringDataSt) -> ();

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_err_string_data_hash_thunk(
    data: *const (),
    hfn: unsafe extern "C" fn(*const ()) -> u64,
) -> u64 {
    let hfn_conv: Option<unsafe extern "C" fn(*const ERRStringDataSt) -> u64> = Some(unsafe {
        core::mem::transmute::<*const (), unsafe extern "C" fn(*const ERRStringDataSt) -> u64>(
            hfn as *const (),
        )
    });
    return unsafe { hfn_conv.unwrap()(data as *const ERRSTRINGDATA as *const ERRStringDataSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_err_string_data_comp_thunk(
    da: *const (),
    db: *const (),
    cfn: unsafe extern "C" fn(*const (), *const ()) -> i32,
) -> i32 {
    let cfn_conv: Option<
        unsafe extern "C" fn(*const ERRStringDataSt, *const ERRStringDataSt) -> i32,
    > = Some(unsafe {
        core::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ERRStringDataSt, *const ERRStringDataSt) -> i32,
        >(cfn as *const ())
    });
    return unsafe {
        cfn_conv.unwrap()(
            da as *const ERRSTRINGDATA as *const ERRStringDataSt,
            db as *const ERRSTRINGDATA as *const ERRStringDataSt,
        )
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_err_string_data_doall_thunk(
    node: *mut (),
    doall: unsafe extern "C" fn(*mut ()) -> (),
) -> () {
    let doall_conv: Option<unsafe extern "C" fn(*mut ERRStringDataSt) -> ()> = Some(unsafe {
        core::mem::transmute::<*const (), unsafe extern "C" fn(*mut ERRStringDataSt) -> ()>(
            doall as *const (),
        )
    });
    unsafe { doall_conv.unwrap()(node as *mut ERRSTRINGDATA as *mut ERRStringDataSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn lh_err_string_data_doall_arg_thunk(
    node: *mut (),
    arg: *mut (),
    doall: unsafe extern "C" fn(*mut (), *mut ()) -> (),
) -> () {
    let doall_conv: Option<unsafe extern "C" fn(*mut ERRStringDataSt, *mut ()) -> ()> =
        Some(unsafe {
            core::mem::transmute::<
                *const (),
                unsafe extern "C" fn(*mut ERRStringDataSt, *mut ()) -> (),
            >(doall as *const ())
        });
    unsafe { doall_conv.unwrap()(node as *mut ERRSTRINGDATA as *mut ERRStringDataSt, arg) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_err_string_data_lh_plain_type(
    ptr: *mut ERRSTRINGDATA,
) -> *mut ERRSTRINGDATA {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_err_string_data_lh_plain_type(
    ptr: *const ERRSTRINGDATA,
) -> *const ERRSTRINGDATA {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_err_string_data_lh_type(
    lh: *const LhashStERRSTRINGDATA,
) -> *const OPENSSLLHASH {
    return lh as *const OPENSSLLHASH;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_err_string_data_lh_type(
    lh: *mut LhashStERRSTRINGDATA,
) -> *mut OPENSSLLHASH {
    return lh as *mut OPENSSLLHASH;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_err_string_data_lh_compfunc_type(
    cmp: unsafe extern "C" fn(*const ERRStringDataSt, *const ERRStringDataSt) -> i32,
) -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
        core::mem::transmute::<*const (), unsafe extern "C" fn(*const (), *const ()) -> i32>(
            cmp as *const (),
        )
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_err_string_data_lh_hashfunc_type(
    hfn: unsafe extern "C" fn(*const ERRStringDataSt) -> u64,
) -> unsafe extern "C" fn(*const ()) -> u64 {
    return unsafe {
        core::mem::transmute::<*const (), unsafe extern "C" fn(*const ()) -> u64>(hfn as *const ())
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_err_string_data_lh_doallfunc_type(
    dfn: unsafe extern "C" fn(*mut ERRStringDataSt) -> (),
) -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
        core::mem::transmute::<*const (), unsafe extern "C" fn(*mut ()) -> ()>(dfn as *const ())
    };
}
