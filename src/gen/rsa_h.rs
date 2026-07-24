use super::*;
use crate::gen::types_h::{ASN1INTEGER, X509ALGOR};

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct RsaPssParamsSt {
    pub(crate) hash_algorithm: *mut X509ALGOR,
    pub(crate) mask_gen_algorithm: *mut X509ALGOR,
    pub(crate) salt_length: *mut ASN1INTEGER,
    pub(crate) trailer_field: *mut ASN1INTEGER,
    pub(crate) mask_hash: *mut X509ALGOR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct RsaOaepParamsSt {
    pub(crate) hash_func: *mut X509ALGOR,
    pub(crate) mask_gen_func: *mut X509ALGOR,
    pub(crate) p_source_func: *mut X509ALGOR,
    pub(crate) mask_hash: *mut X509ALGOR,
}
