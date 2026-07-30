use super::*;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SHAstateSt {
    pub(crate) h0: u32,
    pub(crate) h1: u32,
    pub(crate) h2: u32,
    pub(crate) h3: u32,
    pub(crate) h4: u32,
    pub(crate) nl: u32,
    pub(crate) nh: u32,
    pub(crate) data: [u32; 16],
    pub(crate) num: u32,
}

pub(crate) type SHACTX = SHAstateSt;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SHA256stateSt {
    pub(crate) h: [u32; 8],
    pub(crate) nl: u32,
    pub(crate) nh: u32,
    pub(crate) data: [u32; 16],
    pub(crate) num: u32,
    pub(crate) md_len: u32,
}

pub(crate) type SHA256CTX = SHA256stateSt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct SHA512stateSt {
    pub(crate) h: [u64; 8],
    pub(crate) nl: u64,
    pub(crate) nh: u64,
    pub(crate) u: SHA512stateStU0,
    pub(crate) num: u32,
    pub(crate) md_len: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union SHA512stateStU0 {
    pub(crate) d: [u64; 16],
    pub(crate) p: [u8; 128],
}

pub(crate) type SHA512CTX = SHA512stateSt;
