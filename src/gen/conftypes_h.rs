use super::*;
use crate::BioSt;
use crate::gen::conf_h::{CONFMETHOD, LhashStCONFVALUE};
use crate::gen::types_h::OSSLLIBCTX;

/// clang-format on
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct ConfSt {
    pub(crate) meth: *mut CONFMETHOD,
    pub(crate) meth_data: *mut (),
    pub(crate) data: *mut LhashStCONFVALUE,
    pub(crate) flag_dollarid: i32,
    pub(crate) flag_abspath: i32,
    pub(crate) includedir: *mut i8,
    pub(crate) libctx: *mut OSSLLIBCTX,
}

///The contents of this file are deprecated and will be made opaque
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct ConfMethodSt {
    pub(crate) name: *const i8,
    pub(crate) create: Option<unsafe extern "C" fn(*mut ConfMethodSt)
        -> *mut ConfSt>,
    pub(crate) init: Option<unsafe extern "C" fn(*mut ConfSt) -> i32>,
    pub(crate) destroy: Option<unsafe extern "C" fn(*mut ConfSt) -> i32>,
    pub(crate) destroy_data: Option<unsafe extern "C" fn(*mut ConfSt) -> i32>,
    pub(crate) load_bio: Option<unsafe extern "C" fn(*mut ConfSt, *mut BioSt,
        *mut i64) -> i32>,
    pub(crate) dump: Option<unsafe extern "C" fn(*const ConfSt, *mut BioSt)
        -> i32>,
    pub(crate) is_number: Option<unsafe extern "C" fn(*const ConfSt, i8)
        -> i32>,
    pub(crate) to_int: Option<unsafe extern "C" fn(*const ConfSt, i8) -> i32>,
    pub(crate) load: Option<unsafe extern "C" fn(*mut ConfSt, *const i8,
        *mut i64) -> i32>,
}
