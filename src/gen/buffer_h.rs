use super::*;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BufMemSt {
    pub(crate) length: u64,
    pub(crate) data: *mut i8,
    pub(crate) max: u64,
    pub(crate) flags: u64,
}
