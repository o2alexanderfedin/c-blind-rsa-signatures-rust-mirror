use super::*;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct RandMethSt {
    pub(crate) seed: Option<unsafe extern "C" fn(*const (), i32) -> i32>,
    pub(crate) bytes: Option<unsafe extern "C" fn(*mut u8, i32) -> i32>,
    pub(crate) cleanup: Option<unsafe extern "C" fn() -> ()>,
    pub(crate) add: Option<unsafe extern "C" fn(*const (), i32, f64) -> i32>,
    pub(crate) pseudorand: Option<unsafe extern "C" fn(*mut u8, i32) -> i32>,
    pub(crate) status: Option<unsafe extern "C" fn() -> i32>,
}
