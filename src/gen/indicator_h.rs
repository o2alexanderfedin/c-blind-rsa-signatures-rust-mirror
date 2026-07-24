use super::*;
use crate::gen::core_h::OsslParamSt;

pub(crate) type OSSLINDICATORCALLBACK =
    unsafe extern "C" fn(*const i8, *const i8, *const OsslParamSt) -> i32;
