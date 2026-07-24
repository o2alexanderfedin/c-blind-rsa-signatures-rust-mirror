use super::*;
use crate::{
    ECDSASIGSt, EcGroupSt, EcMethodSt, EcParametersSt, EcPointSt,
    EcpkParametersSt,
};

/// Enum for the point conversion form as defined in X9.62 (ECDSA)
/// for the encoding of a elliptic curve point (x,y)
pub(crate) const POINT_CONVERSION_COMPRESSED: u32 = 2;

pub(crate) const POINT_CONVERSION_UNCOMPRESSED: u32 = 4;

pub(crate) const POINT_CONVERSION_HYBRID: u32 = 6;

/// Enum for the point conversion form as defined in X9.62 (ECDSA)
/// for the encoding of a elliptic curve point (x,y)
pub(crate) type PointConversionFormT = u32;

pub(crate) type ECMETHOD = EcMethodSt;

pub(crate) type ECGROUP = EcGroupSt;

pub(crate) type ECPOINT = EcPointSt;

pub(crate) type ECPKPARAMETERS = EcpkParametersSt;

pub(crate) type ECPARAMETERS = EcParametersSt;

///*****************************************************************/
////*               handling of internal curves                        */
////*******************************************************************
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct ECBuiltinCurve {
    pub(crate) nid: i32,
    pub(crate) comment: *const i8,
}

pub(crate) type ECDSASIG = ECDSASIGSt;
