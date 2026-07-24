use super::*;
use crate::BioSt;

/// High-level HTTP API
pub(crate) type OSSLHTTPBioCbT =
    unsafe extern "C" fn(*mut BioSt, *mut (), i32, i32) -> *mut BioSt;
