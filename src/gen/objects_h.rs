use super::*;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ObjNameSt {
    pub(crate) type_: i32,
    pub(crate) alias: i32,
    pub(crate) name: *const i8,
    pub(crate) data: *const i8,
}

pub(crate) type OBJNAME = ObjNameSt;
