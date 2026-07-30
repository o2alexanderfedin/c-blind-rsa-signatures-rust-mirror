#![allow(unused_imports, dead_code)]

mod blind_rsa;
mod blind_rsa_h;
mod gen;
mod test_blind_rsa;
use crate::gen::asn1_h::{
    Asn1StringSt, Asn1TypeSt, ASN1SEQUENCEANY, ASN1TEMPLATE, ASN1VALUE, BITSTRINGBITNAME,
};
use crate::gen::bio_h::{
    BIOSockInfoU, BioMsgSt, BIOADDR, BIOADDRINFO, BIOMETHOD, BIOMSG, BIOPOLLDESCRIPTOR,
};
use crate::gen::conf_h::{LhashStCONFVALUE, CONFIMODULE, CONFMETHOD, CONFMODULE};
use crate::gen::conftypes_h::ConfSt;
use crate::gen::core_h::{OsslParamSt, OSSLCOREBIO, OSSLCOREHANDLE};
use crate::gen::crypto_h::{
    CryptoExDataSt, CRYPTOONCE, CRYPTORWLOCK, CRYPTOTHREADLOCAL, CRYPTO_THREAD_ID,
};
use crate::gen::dsa_h::DSASIG;
use crate::gen::ec_h::{
    ECBuiltinCurve, PointConversionFormT, ECDSASIG, ECGROUP, ECMETHOD, ECPARAMETERS,
    ECPKPARAMETERS, ECPOINT,
};
use crate::gen::err_h::ERRSTRINGDATA;
use crate::gen::lhash_h::OPENSSLLHASH;
use crate::gen::objects_h::ObjNameSt;
use crate::gen::pkcs7_h::{
    PKCS7, PKCS7DIGEST, PKCS7ENCCONTENT, PKCS7ENCRYPT, PKCS7ENVELOPE, PKCS7ISSUERANDSERIAL,
    PKCS7RECIPINFO, PKCS7SIGNED, PKCS7SIGNENVELOPE, PKCS7SIGNERINFO,
};
use crate::gen::sha_h::{SHA256CTX, SHA512CTX, SHACTX};
use crate::gen::stack_h::OPENSSLSTACK;
use crate::gen::types_h::{
    ASN1BITSTRING, ASN1BMPSTRING, ASN1ENUMERATED, ASN1GENERALIZEDTIME, ASN1GENERALSTRING,
    ASN1IA5STRING, ASN1INTEGER, ASN1ITEM, ASN1NULL, ASN1OBJECT, ASN1OCTETSTRING, ASN1PCTX,
    ASN1PRINTABLESTRING, ASN1SCTX, ASN1STRING, ASN1STRINGTABLE, ASN1T61STRING, ASN1TIME, ASN1TYPE,
    ASN1UNIVERSALSTRING, ASN1UTCTIME, ASN1UTF8STRING, ASN1VISIBLESTRING, BIGNUM, BIO, BNBLINDING,
    BNCTX, BNGENCB, BNMONTCTX, BNRECPCTX, BUFMEM, CONF, CRYPTOEXDATA, DH, DHMETHOD, DSA, DSAMETHOD,
    ECKEY, ECKEYMETHOD, ENGINE, ERRSTATE, EVPASYMCIPHER, EVPCIPHER, EVPCIPHERCTX, EVPENCODECTX,
    EVPKEM, EVPKEYEXCH, EVPKEYMGMT, EVPMAC, EVPMACCTX, EVPMD, EVPMDCTX, EVPPKEY, EVPPKEYASN1METHOD,
    EVPPKEYCTX, EVPPKEYMETHOD, EVPRAND, EVPRANDCTX, EVPSIGNATURE, EVPSKEY, EVPSKEYMGMT,
    OPENSSLINITSETTINGS, OSSLDISPATCH, OSSLHTTPREQCTX, OSSLLIBCTX, OSSLPARAM, OSSLPROVIDER,
    PKCS8PRIVKEYINFO, RANDMETHOD, RSA, RSAMETHOD, RSAOAEPPARAMS, RSAPSSPARAMS, SSLDANE, X509,
    X509ALGOR, X509CRL, X509CRLMETHOD, X509LOOKUP, X509LOOKUPMETHOD, X509NAME, X509OBJECT,
    X509POLICYLEVEL, X509POLICYNODE, X509POLICYTREE, X509PUBKEY, X509REVOKED, X509SIGINFO,
    X509STORE, X509STORECTX, X509V3CTX, X509VERIFYPARAM,
};
use crate::gen::x509_h::{
    X509AlgorSt, NETSCAPECERTSEQUENCE, NETSCAPESPKAC, NETSCAPESPKI, PBE2PARAM, PBEPARAM,
    PBKDF2PARAM, PBMAC1PARAM, SCRYPTPARAMS, X509ALGORS, X509ATTRIBUTE, X509CERTAUX, X509CINF,
    X509CRLINFO, X509EXTENSION, X509EXTENSIONS, X509INFO, X509NAMEENTRY, X509PKEY, X509REQ,
    X509REQINFO, X509SIG, X509VAL,
};
use crate::gen::x509_vfy_h::{X509TrustSt, X509LOOKUPTYPE, X509TRUST};
use crate::test_blind_rsa::__main_inner;

pub(crate) type DarwinSizeT = u64;

pub(crate) type DarwinTimeT = i64;

pub(crate) type TimeT = DarwinTimeT;

pub(crate) type DarwinPthreadKeyT = u64;

pub(crate) type PthreadKeyT = DarwinPthreadKeyT;

pub(crate) type DarwinPthreadT = *mut OpaquePthreadT;

pub(crate) type PthreadT = DarwinPthreadT;

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    let __r: Result<(), i32> = __main_inner();
    if __r.is_ok() {
        return 0;
    }
    return __r.unwrap_err();
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ASN1ITEMSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ASN1TEMPLATESt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ASN1TLCSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ASN1VALUESt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct AUTHORITYKEYIDSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BRSAHashFunction {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct DISTPOINTSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct DSASIGSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ECDSASIGSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SFILE {
    pub(crate) _opaque: [u8; 0],
}

pub(crate) type FILE = SFILE;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ISSUINGDISTPOINTSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct NAMECONSTRAINTSSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509POLICYCACHESt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509POLICYLEVELSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509POLICYNODESt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509POLICYTREESt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509VERIFYPARAMSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509CrlInfoSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509CrlSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509ExtensionSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509NameEntrySt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509NameSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509PubkeySt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509ReqInfoSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509ReqSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509SigSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OpaquePthreadT {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Asn1ObjectSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Asn1PctxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Asn1SctxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BignumCtx {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BignumSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BioAddrSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BioAddrinfoSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BioMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BioSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BnBlindingSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BnGencbSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BnMontCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct BnRecpCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct CompCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct CompMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ConfImoduleSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct ConfModuleSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct CtPolicyEvalCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct CtlogSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct CtlogStoreSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct DhMethod {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct DhSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct DsaMethod {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct DsaSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcGroupSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcKeyMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcKeySt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcParametersSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcPointSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EcpkParametersSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EngineSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpEncodeCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpAsymCipherSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpCipherCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpCipherSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpKdfCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpKdfSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpKemSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpKeyexchSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpKeymgmtSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpMacCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpMacSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpMdCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpMdSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpPkeyAsn1MethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpPkeyCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpPkeyMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpPkeySt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpRandCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpRandSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpSignatureSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpSkeySt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct EvpSkeymgmtSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct HmacCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Hostent {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct IntmaxT {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct LhashNodeSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct LhashSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OcspResponderIdSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OcspResponseSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OpensslCoreCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslCoreBioSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslCoreHandleSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslDecoderCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslDecoderSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslEncoderCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslEncoderSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslHttpReqCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslInitSettingsSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslLibCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslParamBldSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslProviderSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslSelfTestSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslStoreInfoSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OsslStoreSearchSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Pkcs8PrivKeyInfoSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct OpaquePthreadOnceT {
    pub(crate) _opaque: [u8; 0],
}

pub(crate) type PthreadOnceT = OpaquePthreadOnceT;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct RandDrbgSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct RsaMethSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct RsaSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SctCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SctSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SslCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SslDaneSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct SslSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStASN1GENERALSTRING {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStASN1INTEGER {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStASN1OBJECT {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStASN1STRINGTABLE {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStASN1TYPE {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStASN1UTF8STRING {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStBIO {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStCONFVALUE {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStOCSPRESPONSE {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStOPENSSLBLOCK {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStOPENSSLCSTRING {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStOPENSSLSTRING {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStPKCS7 {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStPKCS7RECIPINFO {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStPKCS7SIGNERINFO {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStPOLICYQUALINFO {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509 {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509ALGOR {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509ATTRIBUTE {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509CRL {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509EXTENSION {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509INFO {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509LOOKUP {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509NAME {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509NAMEENTRY {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509OBJECT {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509POLICYNODE {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509REVOKED {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509TRUST {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStX509VERIFYPARAM {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct StackStVoid {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Tm {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct UiMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct UiSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct UintmaxT {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct V3ExtCtx {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509AttributesSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509CertAuxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509CinfSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509CrlMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509LookupMethodSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509LookupSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509ObjectSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509RevokedSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509SigInfoSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509St {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509StoreCtxSt {
    pub(crate) _opaque: [u8; 0],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct X509StoreSt {
    pub(crate) _opaque: [u8; 0],
}

extern "C" {
    fn __transpiler_isa(child: i32, ancestor: i32) -> bool;
    fn openssl_sk_num(_: *const OPENSSLSTACK) -> i32;
    fn openssl_sk_value(_: *const OPENSSLSTACK, _: i32) -> *mut ();
    fn openssl_sk_set(st: *mut OPENSSLSTACK, i: i32, data: *const ()) -> *mut ();
    fn openssl_sk_new(
        cmp: Option<unsafe extern "C" fn(*const (), *const ()) -> i32>,
    ) -> *mut OPENSSLSTACK;
    fn openssl_sk_new_null() -> *mut OPENSSLSTACK;
    fn openssl_sk_new_reserve(
        c: Option<unsafe extern "C" fn(*const (), *const ()) -> i32>,
        n: i32,
    ) -> *mut OPENSSLSTACK;
    fn openssl_sk_set_thunks(
        st: *mut OPENSSLSTACK,
        f_thunk: Option<unsafe extern "C" fn(unsafe extern "C" fn(*mut ()) -> (), *mut ()) -> ()>,
    ) -> *mut OPENSSLSTACK;
    fn openssl_sk_reserve(st: *mut OPENSSLSTACK, n: i32) -> i32;
    fn openssl_sk_free(_: *mut OPENSSLSTACK) -> ();
    fn openssl_sk_pop_free(
        st: *mut OPENSSLSTACK,
        func: Option<unsafe extern "C" fn(*mut ()) -> ()>,
    ) -> ();
    fn openssl_sk_deep_copy(
        _: *const OPENSSLSTACK,
        c: Option<unsafe extern "C" fn(*const ()) -> *mut ()>,
        f: Option<unsafe extern "C" fn(*mut ()) -> ()>,
    ) -> *mut OPENSSLSTACK;
    fn openssl_sk_insert(sk: *mut OPENSSLSTACK, data: *const (), where__1: i32) -> i32;
    fn openssl_sk_delete(st: *mut OPENSSLSTACK, loc: i32) -> *mut ();
    fn openssl_sk_delete_ptr(st: *mut OPENSSLSTACK, p: *const ()) -> *mut ();
    fn openssl_sk_find(st: *mut OPENSSLSTACK, data: *const ()) -> i32;
    fn openssl_sk_find_ex(st: *mut OPENSSLSTACK, data: *const ()) -> i32;
    fn openssl_sk_find_all(st: *mut OPENSSLSTACK, data: *const (), pnum: *mut i32) -> i32;
    fn openssl_sk_push(st: *mut OPENSSLSTACK, data: *const ()) -> i32;
    fn openssl_sk_unshift(st: *mut OPENSSLSTACK, data: *const ()) -> i32;
    fn openssl_sk_shift(st: *mut OPENSSLSTACK) -> *mut ();
    fn openssl_sk_pop(st: *mut OPENSSLSTACK) -> *mut ();
    fn openssl_sk_zero(st: *mut OPENSSLSTACK) -> ();
    fn openssl_sk_set_cmp_func(
        sk: *mut OPENSSLSTACK,
        cmp: Option<unsafe extern "C" fn(*const (), *const ()) -> i32>,
    ) -> unsafe extern "C" fn(*const (), *const ()) -> i32;
    fn openssl_sk_dup(st: *const OPENSSLSTACK) -> *mut OPENSSLSTACK;
    fn openssl_sk_sort(st: *mut OPENSSLSTACK) -> ();
    fn openssl_sk_is_sorted(st: *const OPENSSLSTACK) -> i32;
    fn err_load_asn1_strings() -> i32;
    fn err_load_async_strings() -> i32;
    fn err_load_bio_strings() -> i32;
    fn err_load_bn_strings() -> i32;
    fn err_load_buf_strings() -> i32;
    fn err_load_cms_strings() -> i32;
    fn err_load_comp_strings() -> i32;
    fn err_load_conf_strings() -> i32;
    fn err_load_crypto_strings() -> i32;
    fn err_load_ct_strings() -> i32;
    fn err_load_dh_strings() -> i32;
    fn err_load_dsa_strings() -> i32;
    fn err_load_ec_strings() -> i32;
    fn err_load_engine_strings() -> i32;
    fn err_load_err_strings() -> i32;
    fn err_load_evp_strings() -> i32;
    fn err_load_kdf_strings() -> i32;
    fn err_load_obj_strings() -> i32;
    fn err_load_ocsp_strings() -> i32;
    fn err_load_pem_strings() -> i32;
    fn err_load_pkcs12_strings() -> i32;
    fn err_load_pkcs7_strings() -> i32;
    fn err_load_rand_strings() -> i32;
    fn err_load_rsa_strings() -> i32;
    fn err_load_ossl_store_strings() -> i32;
    fn err_load_ts_strings() -> i32;
    fn err_load_ui_strings() -> i32;
    fn err_load_x509_strings() -> i32;
    fn err_load_x509_v3_strings() -> i32;
    fn ossl_provider_init(
        _: *const OSSLCOREHANDLE,
        _: *const OSSLDISPATCH,
        _: *mut *const OSSLDISPATCH,
        _: *mut *mut (),
    ) -> i32;
    fn crypto_thread_lock_new() -> *mut CRYPTORWLOCK;
    fn crypto_thread_read_lock(lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_thread_write_lock(lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_thread_unlock(lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_thread_lock_free(lock: *mut CRYPTORWLOCK) -> ();
    fn crypto_atomic_add(val: *mut i32, amount: i32, ret: *mut i32, lock: *mut CRYPTORWLOCK)
        -> i32;
    fn crypto_atomic_add64(val: *mut u64, op: u64, ret: *mut u64, lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_atomic_and(val: *mut u64, op: u64, ret: *mut u64, lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_atomic_or(val: *mut u64, op: u64, ret: *mut u64, lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_atomic_load(val: *mut u64, ret: *mut u64, lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_atomic_load_int(val: *mut i32, ret: *mut i32, lock: *mut CRYPTORWLOCK) -> i32;
    fn crypto_atomic_store(dst: *mut u64, val: u64, lock: *mut CRYPTORWLOCK) -> i32;
    fn openssl_strlcpy(dst: *mut i8, src: *const i8, siz: u64) -> u64;
    fn openssl_strlcat(dst: *mut i8, src: *const i8, siz: u64) -> u64;
    fn openssl_strnlen(str: *const i8, maxlen: u64) -> u64;
    fn openssl_strtoul(str: *const i8, endptr: *mut *mut i8, base: i32, num: *mut u64) -> i32;
    fn openssl_buf2hexstr_ex(
        str: *mut i8,
        str_n: u64,
        strlength: *mut u64,
        buf: *const u8,
        buflen: u64,
        sep: i8,
    ) -> i32;
    fn openssl_buf2hexstr(buf: *const u8, buflen: i64) -> *mut i8;
    fn openssl_hexstr2buf_ex(
        buf: *mut u8,
        buf_n: u64,
        buflen: *mut u64,
        str: *const i8,
        sep: i8,
    ) -> i32;
    fn openssl_hexstr2buf(str: *const i8, buflen: *mut i64) -> *mut u8;
    fn openssl_hexchar2int(c: u8) -> i32;
    fn openssl_strcasecmp(s1: *const i8, s2: *const i8) -> i32;
    fn openssl_strncasecmp(s1: *const i8, s2: *const i8, n: u64) -> i32;
    fn openssl_version_major() -> u32;
    fn openssl_version_minor() -> u32;
    fn openssl_version_patch() -> u32;
    fn openssl_version_pre_release() -> *const i8;
    fn openssl_version_build_metadata() -> *const i8;
    fn open_ssl_version_num() -> u64;
    fn open_ssl_version(type__1: i32) -> *const i8;
    fn openssl_info(type__1: i32) -> *const i8;
    fn openssl_issetugid() -> i32;
    fn crypto_get_ex_new_index(
        class_index: i32,
        argl: i64,
        argp: *mut (),
        new_func: Option<
            unsafe extern "C" fn(*mut (), *mut (), *mut CryptoExDataSt, i32, i64, *mut ()) -> (),
        >,
        dup_func: Option<
            unsafe extern "C" fn(
                *mut CryptoExDataSt,
                *const CryptoExDataSt,
                *mut *mut (),
                i32,
                i64,
                *mut (),
            ) -> i32,
        >,
        free_func: Option<
            unsafe extern "C" fn(*mut (), *mut (), *mut CryptoExDataSt, i32, i64, *mut ()) -> (),
        >,
    ) -> i32;
    fn crypto_free_ex_index(class_index: i32, idx: i32) -> i32;
    fn crypto_new_ex_data(class_index: i32, obj: *mut (), ad: *mut CRYPTOEXDATA) -> i32;
    fn crypto_dup_ex_data(
        class_index: i32,
        to: *mut CRYPTOEXDATA,
        from: *const CRYPTOEXDATA,
    ) -> i32;
    fn crypto_free_ex_data(class_index: i32, obj: *mut (), ad: *mut CRYPTOEXDATA) -> ();
    fn crypto_alloc_ex_data(class_index: i32, obj: *mut (), ad: *mut CRYPTOEXDATA, idx: i32)
        -> i32;
    fn crypto_set_ex_data(ad: *mut CRYPTOEXDATA, idx: i32, val: *mut ()) -> i32;
    fn crypto_get_ex_data(ad: *const CRYPTOEXDATA, idx: i32) -> *mut ();
    fn crypto_set_mem_functions(
        malloc_fn: Option<unsafe extern "C" fn(u64, *const i8, i32) -> *mut ()>,
        realloc_fn: Option<unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> *mut ()>,
        free_fn: Option<unsafe extern "C" fn(*mut (), *const i8, i32) -> ()>,
    ) -> i32;
    fn crypto_get_mem_functions(
        malloc_fn: *mut unsafe extern "C" fn(u64, *const i8, i32) -> *mut (),
        realloc_fn: *mut unsafe extern "C" fn(*mut (), u64, *const i8, i32) -> *mut (),
        free_fn: *mut unsafe extern "C" fn(*mut (), *const i8, i32) -> (),
    ) -> ();
    fn crypto_malloc(num: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_zalloc(num: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_malloc_array(num: u64, size: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_calloc(num: u64, size: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_aligned_alloc(
        num: u64,
        align: u64,
        freeptr: *mut *mut (),
        file: *const i8,
        line: i32,
    ) -> *mut ();
    fn crypto_aligned_alloc_array(
        num: u64,
        size: u64,
        align: u64,
        freeptr: *mut *mut (),
        file: *const i8,
        line: i32,
    ) -> *mut ();
    fn crypto_memdup(str: *const (), siz: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_strdup(str: *const i8, file: *const i8, line: i32) -> *mut i8;
    fn crypto_strndup(str: *const i8, s: u64, file: *const i8, line: i32) -> *mut i8;
    fn crypto_free(ptr: *mut (), file: *const i8, line: i32) -> ();
    fn crypto_clear_free(ptr: *mut (), num: u64, file: *const i8, line: i32) -> ();
    fn crypto_realloc(addr: *mut (), num: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_clear_realloc(
        addr: *mut (),
        old_num: u64,
        num: u64,
        file: *const i8,
        line: i32,
    ) -> *mut ();
    fn crypto_realloc_array(
        addr: *mut (),
        num: u64,
        size: u64,
        file: *const i8,
        line: i32,
    ) -> *mut ();
    fn crypto_clear_realloc_array(
        addr: *mut (),
        old_num: u64,
        num: u64,
        size: u64,
        file: *const i8,
        line: i32,
    ) -> *mut ();
    fn crypto_secure_malloc_init(sz: u64, minsize: u64) -> i32;
    fn crypto_secure_malloc_done() -> i32;
    fn crypto_secure_malloc(num: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_secure_zalloc(num: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_secure_malloc_array(num: u64, size: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_secure_calloc(num: u64, size: u64, file: *const i8, line: i32) -> *mut ();
    fn crypto_secure_free(ptr: *mut (), file: *const i8, line: i32) -> ();
    fn crypto_secure_clear_free(ptr: *mut (), num: u64, file: *const i8, line: i32) -> ();
    fn crypto_secure_allocated(ptr: *const ()) -> i32;
    fn crypto_secure_malloc_initialized() -> i32;
    fn crypto_secure_actual_size(ptr: *mut ()) -> u64;
    fn crypto_secure_used() -> u64;
    fn openssl_cleanse(ptr: *mut (), len: u64) -> ();
    fn openssl_die(assertion: *const i8, file: *const i8, line: i32) -> ();
    fn openssl_isservice() -> i32;
    fn openssl_init() -> ();
    fn openssl_fork_prepare() -> ();
    fn openssl_fork_parent() -> ();
    fn openssl_fork_child() -> ();
    fn openssl_gmtime(timer: *const TimeT, result: *mut Tm) -> *mut Tm;
    fn openssl_gmtime_adj(tm: *mut Tm, offset_day: i32, offset_sec: i64) -> i32;
    fn openssl_gmtime_diff(pday: *mut i32, psec: *mut i32, from: *const Tm, to: *const Tm) -> i32;
    fn crypto_memcmp(in_a: *const (), in_b: *const (), len: u64) -> i32;
    fn openssl_cleanup() -> ();
    fn openssl_init_crypto(opts: u64, settings: *const OPENSSLINITSETTINGS) -> i32;
    fn openssl_atexit(handler: Option<unsafe extern "C" fn() -> ()>) -> i32;
    fn openssl_thread_stop() -> ();
    fn openssl_thread_stop_ex(ctx: *mut OSSLLIBCTX) -> ();
    fn openssl_init_new() -> *mut OPENSSLINITSETTINGS;
    fn openssl_init_set_config_filename(
        settings: *mut OPENSSLINITSETTINGS,
        config_filename: *const i8,
    ) -> i32;
    fn openssl_init_set_config_file_flags(settings: *mut OPENSSLINITSETTINGS, flags: u64) -> ();
    fn openssl_init_set_config_appname(
        settings: *mut OPENSSLINITSETTINGS,
        config_appname: *const i8,
    ) -> i32;
    fn openssl_init_free(settings: *mut OPENSSLINITSETTINGS) -> ();
    fn crypto_thread_run_once(
        once: *mut CRYPTOONCE,
        init: Option<unsafe extern "C" fn() -> ()>,
    ) -> i32;
    fn crypto_thread_init_local(
        key: *mut CRYPTOTHREADLOCAL,
        cleanup: Option<unsafe extern "C" fn(*mut ()) -> ()>,
    ) -> i32;
    fn crypto_thread_get_local(key: *mut CRYPTOTHREADLOCAL) -> *mut ();
    fn crypto_thread_set_local(key: *mut CRYPTOTHREADLOCAL, val: *mut ()) -> i32;
    fn crypto_thread_cleanup_local(key: *mut CRYPTOTHREADLOCAL) -> i32;
    fn crypto_thread_get_current_id() -> CRYPTO_THREAD_ID;
    fn crypto_thread_compare_id(a: CRYPTO_THREAD_ID, b: CRYPTO_THREAD_ID) -> i32;
    fn ossl_lib_ctx_new() -> *mut OSSLLIBCTX;
    fn ossl_lib_ctx_new_from_dispatch(
        handle: *const OSSLCOREHANDLE,
        in__1: *const OSSLDISPATCH,
    ) -> *mut OSSLLIBCTX;
    fn ossl_lib_ctx_new_child(
        handle: *const OSSLCOREHANDLE,
        in__1: *const OSSLDISPATCH,
    ) -> *mut OSSLLIBCTX;
    fn ossl_lib_ctx_load_config(ctx: *mut OSSLLIBCTX, config_file: *const i8) -> i32;
    fn ossl_lib_ctx_free(_: *mut OSSLLIBCTX) -> ();
    fn ossl_lib_ctx_get0_global_default() -> *mut OSSLLIBCTX;
    fn ossl_lib_ctx_set0_default(libctx: *mut OSSLLIBCTX) -> *mut OSSLLIBCTX;
    fn ossl_lib_ctx_get_conf_diagnostics(ctx: *mut OSSLLIBCTX) -> i32;
    fn ossl_lib_ctx_set_conf_diagnostics(ctx: *mut OSSLLIBCTX, value: i32) -> ();
    fn ossl_sleep(millis: u64) -> ();
    fn ossl_lib_ctx_get_data(ctx: *mut OSSLLIBCTX, index: i32) -> *mut ();
    fn bn_set_flags(b: *mut BIGNUM, n: i32) -> ();
    fn bn_get_flags(b: *const BIGNUM, n: i32) -> i32;
    fn bn_with_flags(dest: *mut BIGNUM, b: *const BIGNUM, flags: i32) -> ();
    fn bn_gencb_call(cb: *mut BNGENCB, a: i32, b: i32) -> i32;
    fn bn_gencb_new() -> *mut BNGENCB;
    fn bn_gencb_free(cb: *mut BNGENCB) -> ();
    fn bn_gencb_set_old(
        gencb: *mut BNGENCB,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut ()) -> ()>,
        cb_arg: *mut (),
    ) -> ();
    fn bn_gencb_set(
        gencb: *mut BNGENCB,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut BnGencbSt) -> i32>,
        cb_arg: *mut (),
    ) -> ();
    fn bn_gencb_get_arg(cb: *mut BNGENCB) -> *mut ();
    fn bn_abs_is_word(a: *const BIGNUM, w: u64) -> i32;
    fn bn_is_zero(a: *const BIGNUM) -> i32;
    fn bn_is_one(a: *const BIGNUM) -> i32;
    fn bn_is_word(a: *const BIGNUM, w: u64) -> i32;
    fn bn_is_odd(a: *const BIGNUM) -> i32;
    fn bn_zero_ex(a: *mut BIGNUM) -> ();
    fn bn_value_one() -> *const BIGNUM;
    fn bn_options() -> *mut i8;
    fn bn_ctx_new_ex(ctx: *mut OSSLLIBCTX) -> *mut BNCTX;
    fn bn_ctx_new() -> *mut BNCTX;
    fn bn_ctx_secure_new_ex(ctx: *mut OSSLLIBCTX) -> *mut BNCTX;
    fn bn_ctx_secure_new() -> *mut BNCTX;
    fn bn_ctx_free(c: *mut BNCTX) -> ();
    fn bn_ctx_start(ctx: *mut BNCTX) -> ();
    fn bn_ctx_get(ctx: *mut BNCTX) -> *mut BIGNUM;
    fn bn_ctx_end(ctx: *mut BNCTX) -> ();
    fn bn_rand_ex(
        rnd: *mut BIGNUM,
        bits: i32,
        top: i32,
        bottom: i32,
        strength: u32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_rand(rnd: *mut BIGNUM, bits: i32, top: i32, bottom: i32) -> i32;
    fn bn_priv_rand_ex(
        rnd: *mut BIGNUM,
        bits: i32,
        top: i32,
        bottom: i32,
        strength: u32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_priv_rand(rnd: *mut BIGNUM, bits: i32, top: i32, bottom: i32) -> i32;
    fn bn_rand_range_ex(
        r: *mut BIGNUM,
        range: *const BIGNUM,
        strength: u32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_rand_range(rnd: *mut BIGNUM, range: *const BIGNUM) -> i32;
    fn bn_priv_rand_range_ex(
        r: *mut BIGNUM,
        range: *const BIGNUM,
        strength: u32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_priv_rand_range(rnd: *mut BIGNUM, range: *const BIGNUM) -> i32;
    fn bn_pseudo_rand(rnd: *mut BIGNUM, bits: i32, top: i32, bottom: i32) -> i32;
    fn bn_pseudo_rand_range(rnd: *mut BIGNUM, range: *const BIGNUM) -> i32;
    fn bn_num_bits(a: *const BIGNUM) -> i32;
    fn bn_num_bits_word(l: u64) -> i32;
    fn bn_security_bits(l_1: i32, n_1: i32) -> i32;
    fn bn_new() -> *mut BIGNUM;
    fn bn_secure_new() -> *mut BIGNUM;
    fn bn_clear_free(a: *mut BIGNUM) -> ();
    fn bn_copy(a: *mut BIGNUM, b: *const BIGNUM) -> *mut BIGNUM;
    fn bn_swap(a: *mut BIGNUM, b: *mut BIGNUM) -> ();
    fn bn_bin2bn(s: *const u8, len: i32, ret: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_signed_bin2bn(s: *const u8, len: i32, ret: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_bn2bin(a: *const BIGNUM, to: *mut u8) -> i32;
    fn bn_bn2binpad(a: *const BIGNUM, to: *mut u8, tolen: i32) -> i32;
    fn bn_signed_bn2bin(a: *const BIGNUM, to: *mut u8, tolen: i32) -> i32;
    fn bn_lebin2bn(s: *const u8, len: i32, ret: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_signed_lebin2bn(s: *const u8, len: i32, ret: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_bn2lebinpad(a: *const BIGNUM, to: *mut u8, tolen: i32) -> i32;
    fn bn_signed_bn2lebin(a: *const BIGNUM, to: *mut u8, tolen: i32) -> i32;
    fn bn_native2bn(s: *const u8, len: i32, ret: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_signed_native2bn(s: *const u8, len: i32, ret: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_bn2nativepad(a: *const BIGNUM, to: *mut u8, tolen: i32) -> i32;
    fn bn_signed_bn2native(a: *const BIGNUM, to: *mut u8, tolen: i32) -> i32;
    fn bn_mpi2bn(s: *const u8, len: i32, ret: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_bn2mpi(a: *const BIGNUM, to: *mut u8) -> i32;
    fn bn_sub(r: *mut BIGNUM, a: *const BIGNUM, b: *const BIGNUM) -> i32;
    fn bn_usub(r: *mut BIGNUM, a: *const BIGNUM, b: *const BIGNUM) -> i32;
    fn bn_uadd(r: *mut BIGNUM, a: *const BIGNUM, b: *const BIGNUM) -> i32;
    fn bn_add(r: *mut BIGNUM, a: *const BIGNUM, b: *const BIGNUM) -> i32;
    fn bn_mul(r: *mut BIGNUM, a: *const BIGNUM, b: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_sqr(r: *mut BIGNUM, a: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_set_negative(b: *mut BIGNUM, n: i32) -> ();
    fn bn_is_negative(b: *const BIGNUM) -> i32;
    fn bn_div(
        dv: *mut BIGNUM,
        rem: *mut BIGNUM,
        m: *const BIGNUM,
        d: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_nnmod(r: *mut BIGNUM, m: *const BIGNUM, d: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_mod_add(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mod_add_quick(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        m: *const BIGNUM,
    ) -> i32;
    fn bn_mod_sub(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mod_sub_quick(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        m: *const BIGNUM,
    ) -> i32;
    fn bn_mod_mul(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mod_sqr(r: *mut BIGNUM, a: *const BIGNUM, m: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_mod_lshift1(r: *mut BIGNUM, a: *const BIGNUM, m: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_mod_lshift1_quick(r: *mut BIGNUM, a: *const BIGNUM, m: *const BIGNUM) -> i32;
    fn bn_mod_lshift(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        n: i32,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mod_lshift_quick(r: *mut BIGNUM, a: *const BIGNUM, n: i32, m: *const BIGNUM) -> i32;
    fn bn_mod_word(a: *const BIGNUM, w: u64) -> u64;
    fn bn_div_word(a: *mut BIGNUM, w: u64) -> u64;
    fn bn_mul_word(a: *mut BIGNUM, w: u64) -> i32;
    fn bn_add_word(a: *mut BIGNUM, w: u64) -> i32;
    fn bn_sub_word(a: *mut BIGNUM, w: u64) -> i32;
    fn bn_set_word(a: *mut BIGNUM, w: u64) -> i32;
    fn bn_get_word(a: *const BIGNUM) -> u64;
    fn bn_cmp(a: *const BIGNUM, b: *const BIGNUM) -> i32;
    fn bn_free(a: *mut BIGNUM) -> ();
    fn bn_is_bit_set(a: *const BIGNUM, n: i32) -> i32;
    fn bn_lshift(r: *mut BIGNUM, a: *const BIGNUM, n: i32) -> i32;
    fn bn_lshift1(r: *mut BIGNUM, a: *const BIGNUM) -> i32;
    fn bn_exp(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_mod_exp(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mod_exp_mont(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
        m_ctx: *mut BNMONTCTX,
    ) -> i32;
    fn bn_mod_exp_mont_consttime(
        rr: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
        in_mont: *mut BNMONTCTX,
    ) -> i32;
    fn bn_mod_exp_mont_word(
        r: *mut BIGNUM,
        a: u64,
        p: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
        m_ctx: *mut BNMONTCTX,
    ) -> i32;
    fn bn_mod_exp2_mont(
        r: *mut BIGNUM,
        a1: *const BIGNUM,
        p1: *const BIGNUM,
        a2: *const BIGNUM,
        p2: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
        m_ctx: *mut BNMONTCTX,
    ) -> i32;
    fn bn_mod_exp_simple(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mod_exp_mont_consttime_x2(
        rr1: *mut BIGNUM,
        a1: *const BIGNUM,
        p1: *const BIGNUM,
        m1: *const BIGNUM,
        in_mont1: *mut BNMONTCTX,
        rr2: *mut BIGNUM,
        a2: *const BIGNUM,
        p2: *const BIGNUM,
        m2: *const BIGNUM,
        in_mont2: *mut BNMONTCTX,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mask_bits(a: *mut BIGNUM, n: i32) -> i32;
    fn bn_print_fp(fp: *mut FILE, a: *const BIGNUM) -> i32;
    fn bn_print(bio: *mut BIO, a: *const BIGNUM) -> i32;
    fn bn_reciprocal(r: *mut BIGNUM, m: *const BIGNUM, len: i32, ctx: *mut BNCTX) -> i32;
    fn bn_rshift(r: *mut BIGNUM, a: *const BIGNUM, n: i32) -> i32;
    fn bn_rshift1(r: *mut BIGNUM, a: *const BIGNUM) -> i32;
    fn bn_clear(a: *mut BIGNUM) -> ();
    fn bn_dup(a: *const BIGNUM) -> *mut BIGNUM;
    fn bn_ucmp(a: *const BIGNUM, b: *const BIGNUM) -> i32;
    fn bn_set_bit(a: *mut BIGNUM, n: i32) -> i32;
    fn bn_clear_bit(a: *mut BIGNUM, n: i32) -> i32;
    fn bn_bn2hex(a: *const BIGNUM) -> *mut i8;
    fn bn_bn2dec(a: *const BIGNUM) -> *mut i8;
    fn bn_hex2bn(a: *mut *mut BIGNUM, str: *const i8) -> i32;
    fn bn_dec2bn(a: *mut *mut BIGNUM, str: *const i8) -> i32;
    fn bn_asc2bn(a: *mut *mut BIGNUM, str: *const i8) -> i32;
    fn bn_gcd(r: *mut BIGNUM, a: *const BIGNUM, b: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_kronecker(a: *const BIGNUM, b: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_are_coprime(a: *mut BIGNUM, b: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_mod_inverse(
        ret: *mut BIGNUM,
        a: *const BIGNUM,
        n: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> *mut BIGNUM;
    fn bn_mod_sqrt(
        ret: *mut BIGNUM,
        a: *const BIGNUM,
        n: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> *mut BIGNUM;
    fn bn_consttime_swap(swap: u64, a: *mut BIGNUM, b: *mut BIGNUM, nwords: i32) -> ();
    fn bn_generate_prime(
        ret: *mut BIGNUM,
        bits: i32,
        safe: i32,
        add: *const BIGNUM,
        rem: *const BIGNUM,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut ()) -> ()>,
        cb_arg: *mut (),
    ) -> *mut BIGNUM;
    fn bn_is_prime(
        p: *const BIGNUM,
        nchecks: i32,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut ()) -> ()>,
        ctx: *mut BNCTX,
        cb_arg: *mut (),
    ) -> i32;
    fn bn_is_prime_fasttest(
        p: *const BIGNUM,
        nchecks: i32,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut ()) -> ()>,
        ctx: *mut BNCTX,
        cb_arg: *mut (),
        do_trial_division: i32,
    ) -> i32;
    fn bn_is_prime_ex(p: *const BIGNUM, nchecks: i32, ctx: *mut BNCTX, cb: *mut BNGENCB) -> i32;
    fn bn_is_prime_fasttest_ex(
        p: *const BIGNUM,
        nchecks: i32,
        ctx: *mut BNCTX,
        do_trial_division: i32,
        cb: *mut BNGENCB,
    ) -> i32;
    fn bn_generate_prime_ex2(
        ret: *mut BIGNUM,
        bits: i32,
        safe: i32,
        add: *const BIGNUM,
        rem: *const BIGNUM,
        cb: *mut BNGENCB,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_generate_prime_ex(
        ret: *mut BIGNUM,
        bits: i32,
        safe: i32,
        add: *const BIGNUM,
        rem: *const BIGNUM,
        cb: *mut BNGENCB,
    ) -> i32;
    fn bn_check_prime(p: *const BIGNUM, ctx: *mut BNCTX, cb: *mut BNGENCB) -> i32;
    fn bn_x931_generate_xpq(
        xp_1: *mut BIGNUM,
        xq_1: *mut BIGNUM,
        nbits: i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_x931_derive_prime_ex(
        p: *mut BIGNUM,
        p1: *mut BIGNUM,
        p2: *mut BIGNUM,
        xp_1: *const BIGNUM,
        xp1_1: *const BIGNUM,
        xp2_1: *const BIGNUM,
        e: *const BIGNUM,
        ctx: *mut BNCTX,
        cb: *mut BNGENCB,
    ) -> i32;
    fn bn_x931_generate_prime_ex(
        p: *mut BIGNUM,
        p1: *mut BIGNUM,
        p2: *mut BIGNUM,
        xp1_1: *mut BIGNUM,
        xp2_1: *mut BIGNUM,
        xp_1: *const BIGNUM,
        e: *const BIGNUM,
        ctx: *mut BNCTX,
        cb: *mut BNGENCB,
    ) -> i32;
    fn bn_mont_ctx_new() -> *mut BNMONTCTX;
    fn bn_mod_mul_montgomery(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        mont: *mut BNMONTCTX,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_to_montgomery(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        mont: *mut BNMONTCTX,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_from_montgomery(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        mont: *mut BNMONTCTX,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mont_ctx_free(mont: *mut BNMONTCTX) -> ();
    fn bn_mont_ctx_set(mont: *mut BNMONTCTX, mod__1: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_mont_ctx_copy(to: *mut BNMONTCTX, from: *mut BNMONTCTX) -> *mut BNMONTCTX;
    fn bn_mont_ctx_set_locked(
        pmont: *mut *mut BNMONTCTX,
        lock: *mut CRYPTORWLOCK,
        mod__1: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> *mut BNMONTCTX;
    fn bn_blinding_new(
        a_1: *const BIGNUM,
        ai_1: *const BIGNUM,
        mod__1: *mut BIGNUM,
    ) -> *mut BNBLINDING;
    fn bn_blinding_free(b: *mut BNBLINDING) -> ();
    fn bn_blinding_update(b: *mut BNBLINDING, ctx: *mut BNCTX) -> i32;
    fn bn_blinding_convert(n: *mut BIGNUM, b: *mut BNBLINDING, ctx: *mut BNCTX) -> i32;
    fn bn_blinding_invert(n: *mut BIGNUM, b: *mut BNBLINDING, ctx: *mut BNCTX) -> i32;
    fn bn_blinding_convert_ex(
        n: *mut BIGNUM,
        r: *mut BIGNUM,
        b: *mut BNBLINDING,
        _: *mut BNCTX,
    ) -> i32;
    fn bn_blinding_invert_ex(
        n: *mut BIGNUM,
        r: *const BIGNUM,
        b: *mut BNBLINDING,
        _: *mut BNCTX,
    ) -> i32;
    fn bn_blinding_is_current_thread(b: *mut BNBLINDING) -> i32;
    fn bn_blinding_set_current_thread(b: *mut BNBLINDING) -> ();
    fn bn_blinding_lock(b: *mut BNBLINDING) -> i32;
    fn bn_blinding_unlock(b: *mut BNBLINDING) -> i32;
    fn bn_blinding_get_flags(_: *const BNBLINDING) -> u64;
    fn bn_blinding_set_flags(_: *mut BNBLINDING, _: u64) -> ();
    fn bn_blinding_create_param(
        b: *mut BNBLINDING,
        e: *const BIGNUM,
        m: *mut BIGNUM,
        ctx: *mut BNCTX,
        bn_mod_exp: Option<
            unsafe extern "C" fn(
                *mut BignumSt,
                *const BignumSt,
                *const BignumSt,
                *const BignumSt,
                *mut BignumCtx,
                *mut BnMontCtxSt,
            ) -> i32,
        >,
        m_ctx: *mut BNMONTCTX,
    ) -> *mut BNBLINDING;
    fn bn_set_params(mul: i32, high: i32, low: i32, mont: i32) -> ();
    fn bn_get_params(which: i32) -> i32;
    fn bn_recp_ctx_new() -> *mut BNRECPCTX;
    fn bn_recp_ctx_free(recp: *mut BNRECPCTX) -> ();
    fn bn_recp_ctx_set(recp: *mut BNRECPCTX, rdiv: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_mod_mul_reciprocal(
        r: *mut BIGNUM,
        x: *const BIGNUM,
        y: *const BIGNUM,
        recp: *mut BNRECPCTX,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_mod_exp_recp(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const BIGNUM,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_div_recp(
        dv: *mut BIGNUM,
        rem: *mut BIGNUM,
        m: *const BIGNUM,
        recp: *mut BNRECPCTX,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_add(r: *mut BIGNUM, a: *const BIGNUM, b: *const BIGNUM) -> i32;
    fn bn_gf2m_mod(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM) -> i32;
    fn bn_gf2m_mod_mul(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        p: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_sqr(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_gf2m_mod_inv(r: *mut BIGNUM, b: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_gf2m_mod_div(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        p: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_exp(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        p: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_sqrt(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX)
        -> i32;
    fn bn_gf2m_mod_solve_quad(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_arr(r: *mut BIGNUM, a: *const BIGNUM, p: *const i32) -> i32;
    fn bn_gf2m_mod_mul_arr(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        p: *const i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_sqr_arr(r: *mut BIGNUM, a: *const BIGNUM, p: *const i32, ctx: *mut BNCTX)
        -> i32;
    fn bn_gf2m_mod_inv_arr(r: *mut BIGNUM, b: *const BIGNUM, p: *const i32, ctx: *mut BNCTX)
        -> i32;
    fn bn_gf2m_mod_div_arr(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        p: *const i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_exp_arr(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        p: *const i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_sqrt_arr(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_mod_solve_quad_arr(
        r: *mut BIGNUM,
        a: *const BIGNUM,
        p: *const i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_gf2m_poly2arr(a: *const BIGNUM, p: *mut i32, max: i32) -> i32;
    fn bn_gf2m_arr2poly(p: *const i32, a: *mut BIGNUM) -> i32;
    fn bn_nist_mod_192(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_nist_mod_224(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_nist_mod_256(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_nist_mod_384(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_nist_mod_521(r: *mut BIGNUM, a: *const BIGNUM, p: *const BIGNUM, ctx: *mut BNCTX) -> i32;
    fn bn_get0_nist_prime_192() -> *const BIGNUM;
    fn bn_get0_nist_prime_224() -> *const BIGNUM;
    fn bn_get0_nist_prime_256() -> *const BIGNUM;
    fn bn_get0_nist_prime_384() -> *const BIGNUM;
    fn bn_get0_nist_prime_521() -> *const BIGNUM;
    fn bn_nist_mod_func(
        p: *const BIGNUM,
    ) -> unsafe extern "C" fn(*mut BignumSt, *const BignumSt, *const BignumSt, *mut BignumCtx) -> i32;
    fn bn_generate_dsa_nonce(
        out: *mut BIGNUM,
        range: *const BIGNUM,
        priv__1: *const BIGNUM,
        message: *const u8,
        message_len: u64,
        ctx: *mut BNCTX,
    ) -> i32;
    fn bn_get_rfc2409_prime_768(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_get_rfc2409_prime_1024(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_get_rfc3526_prime_1536(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_get_rfc3526_prime_2048(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_get_rfc3526_prime_3072(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_get_rfc3526_prime_4096(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_get_rfc3526_prime_6144(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_get_rfc3526_prime_8192(bn: *mut BIGNUM) -> *mut BIGNUM;
    fn bn_bntest_rand(rnd: *mut BIGNUM, bits: i32, top: i32, bottom: i32) -> i32;
    fn bio_get_new_index() -> i32;
    fn bio_set_flags(b: *mut BIO, flags: i32) -> ();
    fn bio_test_flags(b: *const BIO, flags: i32) -> i32;
    fn bio_clear_flags(b: *mut BIO, flags: i32) -> ();
    fn bio_get_callback(
        b: *const BIO,
    ) -> unsafe extern "C" fn(*mut BioSt, i32, *const i8, i32, i64, i64) -> i64;
    fn bio_set_callback(
        b: *mut BIO,
        callback: Option<unsafe extern "C" fn(*mut BioSt, i32, *const i8, i32, i64, i64) -> i64>,
    ) -> ();
    fn bio_debug_callback(
        bio: *mut BIO,
        cmd: i32,
        argp: *const i8,
        argi: i32,
        argl: i64,
        ret: i64,
    ) -> i64;
    fn bio_get_callback_ex(
        b: *const BIO,
    ) -> unsafe extern "C" fn(*mut BioSt, i32, *const i8, u64, i32, i64, i32, *mut u64) -> i64;
    fn bio_set_callback_ex(
        b: *mut BIO,
        callback: Option<
            unsafe extern "C" fn(*mut BioSt, i32, *const i8, u64, i32, i64, i32, *mut u64) -> i64,
        >,
    ) -> ();
    fn bio_debug_callback_ex(
        bio: *mut BIO,
        oper: i32,
        argp: *const i8,
        len: u64,
        argi: i32,
        argl: i64,
        ret: i32,
        processed: *mut u64,
    ) -> i64;
    fn bio_get_callback_arg(b: *const BIO) -> *mut i8;
    fn bio_set_callback_arg(b: *mut BIO, arg: *mut i8) -> ();
    fn bio_method_name(b: *const BIO) -> *const i8;
    fn bio_method_type(b: *const BIO) -> i32;
    fn bio_ctrl_pending(b: *mut BIO) -> u64;
    fn bio_ctrl_wpending(b: *mut BIO) -> u64;
    fn bio_ctrl_get_write_guarantee(b: *mut BIO) -> u64;
    fn bio_ctrl_get_read_request(b: *mut BIO) -> u64;
    fn bio_ctrl_reset_read_request(b: *mut BIO) -> i32;
    fn bio_set_ex_data(bio: *mut BIO, idx: i32, data: *mut ()) -> i32;
    fn bio_get_ex_data(bio: *const BIO, idx: i32) -> *mut ();
    fn bio_number_read(bio: *mut BIO) -> u64;
    fn bio_number_written(bio: *mut BIO) -> u64;
    fn bio_asn1_set_prefix(
        b: *mut BIO,
        prefix: Option<unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32>,
        prefix_free: Option<
            unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32,
        >,
    ) -> i32;
    fn bio_asn1_get_prefix(
        b: *mut BIO,
        pprefix: *mut unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32,
        pprefix_free: *mut unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32,
    ) -> i32;
    fn bio_asn1_set_suffix(
        b: *mut BIO,
        suffix: Option<unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32>,
        suffix_free: Option<
            unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32,
        >,
    ) -> i32;
    fn bio_asn1_get_suffix(
        b: *mut BIO,
        psuffix: *mut unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32,
        psuffix_free: *mut unsafe extern "C" fn(*mut BioSt, *mut *mut u8, *mut i32, *mut ()) -> i32,
    ) -> i32;
    fn bio_s_file() -> *const BIOMETHOD;
    fn bio_new_file(filename: *const i8, mode: *const i8) -> *mut BIO;
    fn bio_new_from_core_bio(libctx: *mut OSSLLIBCTX, corebio: *mut OSSLCOREBIO) -> *mut BIO;
    fn bio_new_fp(stream: *mut FILE, close_flag: i32) -> *mut BIO;
    fn bio_new_ex(libctx: *mut OSSLLIBCTX, method: *const BIOMETHOD) -> *mut BIO;
    fn bio_new(type__1: *const BIOMETHOD) -> *mut BIO;
    fn bio_free(a: *mut BIO) -> i32;
    fn bio_set_data(a: *mut BIO, ptr: *mut ()) -> ();
    fn bio_get_data(a: *mut BIO) -> *mut ();
    fn bio_set_init(a: *mut BIO, init: i32) -> ();
    fn bio_get_init(a: *mut BIO) -> i32;
    fn bio_set_shutdown(a: *mut BIO, shut: i32) -> ();
    fn bio_get_shutdown(a: *mut BIO) -> i32;
    fn bio_vfree(a: *mut BIO) -> ();
    fn bio_up_ref(a: *mut BIO) -> i32;
    fn bio_read(b: *mut BIO, data: *mut (), dlen: i32) -> i32;
    fn bio_read_ex(b: *mut BIO, data: *mut (), dlen: u64, readbytes: *mut u64) -> i32;
    fn bio_recvmmsg(
        b: *mut BIO,
        msg: *mut BIOMSG,
        stride: u64,
        num_msg: u64,
        flags: u64,
        msgs_processed: *mut u64,
    ) -> i32;
    fn bio_gets(bp: *mut BIO, buf: *mut i8, size: i32) -> i32;
    fn bio_get_line(bio: *mut BIO, buf: *mut i8, size: i32) -> i32;
    fn bio_write(b: *mut BIO, data: *const (), dlen: i32) -> i32;
    fn bio_write_ex(b: *mut BIO, data: *const (), dlen: u64, written: *mut u64) -> i32;
    fn bio_sendmmsg(
        b: *mut BIO,
        msg: *mut BIOMSG,
        stride: u64,
        num_msg: u64,
        flags: u64,
        msgs_processed: *mut u64,
    ) -> i32;
    fn bio_get_rpoll_descriptor(b: *mut BIO, desc: *mut BIOPOLLDESCRIPTOR) -> i32;
    fn bio_get_wpoll_descriptor(b: *mut BIO, desc: *mut BIOPOLLDESCRIPTOR) -> i32;
    fn bio_puts(bp: *mut BIO, buf: *const i8) -> i32;
    fn bio_indent(b: *mut BIO, indent: i32, max: i32) -> i32;
    fn bio_ctrl(bp: *mut BIO, cmd: i32, larg: i64, parg: *mut ()) -> i64;
    fn bio_callback_ctrl(
        b: *mut BIO,
        cmd: i32,
        fp: Option<unsafe extern "C" fn(*mut BioSt, i32, i32) -> i32>,
    ) -> i64;
    fn bio_ptr_ctrl(bp: *mut BIO, cmd: i32, larg: i64) -> *mut ();
    fn bio_int_ctrl(bp: *mut BIO, cmd: i32, larg: i64, iarg: i32) -> i64;
    fn bio_push(b: *mut BIO, append: *mut BIO) -> *mut BIO;
    fn bio_pop(b: *mut BIO) -> *mut BIO;
    fn bio_free_all(a: *mut BIO) -> ();
    fn bio_find_type(b: *mut BIO, bio_type: i32) -> *mut BIO;
    fn bio_next(b: *mut BIO) -> *mut BIO;
    fn bio_set_next(b: *mut BIO, next: *mut BIO) -> ();
    fn bio_get_retry_bio(bio: *mut BIO, reason: *mut i32) -> *mut BIO;
    fn bio_get_retry_reason(bio: *mut BIO) -> i32;
    fn bio_set_retry_reason(bio: *mut BIO, reason: i32) -> ();
    fn bio_dup_chain(in__1: *mut BIO) -> *mut BIO;
    fn bio_nread0(bio: *mut BIO, buf: *mut *mut i8) -> i32;
    fn bio_nread(bio: *mut BIO, buf: *mut *mut i8, num: i32) -> i32;
    fn bio_nwrite0(bio: *mut BIO, buf: *mut *mut i8) -> i32;
    fn bio_nwrite(bio: *mut BIO, buf: *mut *mut i8, num: i32) -> i32;
    fn bio_s_mem() -> *const BIOMETHOD;
    fn bio_s_dgram_mem() -> *const BIOMETHOD;
    fn bio_s_secmem() -> *const BIOMETHOD;
    fn bio_new_mem_buf(buf: *const (), len: i32) -> *mut BIO;
    fn bio_s_socket() -> *const BIOMETHOD;
    fn bio_s_connect() -> *const BIOMETHOD;
    fn bio_s_accept() -> *const BIOMETHOD;
    fn bio_s_fd() -> *const BIOMETHOD;
    fn bio_s_log() -> *const BIOMETHOD;
    fn bio_s_bio() -> *const BIOMETHOD;
    fn bio_s_null() -> *const BIOMETHOD;
    fn bio_f_null() -> *const BIOMETHOD;
    fn bio_f_buffer() -> *const BIOMETHOD;
    fn bio_f_readbuffer() -> *const BIOMETHOD;
    fn bio_f_linebuffer() -> *const BIOMETHOD;
    fn bio_f_nbio_test() -> *const BIOMETHOD;
    fn bio_f_prefix() -> *const BIOMETHOD;
    fn bio_s_core() -> *const BIOMETHOD;
    fn bio_s_dgram_pair() -> *const BIOMETHOD;
    fn bio_s_datagram() -> *const BIOMETHOD;
    fn bio_dgram_non_fatal_error(error: i32) -> i32;
    fn bio_new_dgram(fd: i32, close_flag: i32) -> *mut BIO;
    fn bio_sock_should_retry(i: i32) -> i32;
    fn bio_sock_non_fatal_error(error: i32) -> i32;
    fn bio_err_is_non_fatal(errcode: u32) -> i32;
    fn bio_socket_wait(fd: i32, for_read: i32, max_time: TimeT) -> i32;
    fn bio_wait(bio: *mut BIO, max_time: TimeT, nap_milliseconds: u32) -> i32;
    fn bio_do_connect_retry(bio: *mut BIO, timeout: i32, nap_milliseconds: i32) -> i32;
    fn bio_fd_should_retry(i: i32) -> i32;
    fn bio_fd_non_fatal_error(error: i32) -> i32;
    fn bio_dump_cb(
        cb: Option<unsafe extern "C" fn(*const (), u64, *mut ()) -> i32>,
        u: *mut (),
        s: *const (),
        len: i32,
    ) -> i32;
    fn bio_dump_indent_cb(
        cb: Option<unsafe extern "C" fn(*const (), u64, *mut ()) -> i32>,
        u: *mut (),
        s: *const (),
        len: i32,
        indent: i32,
    ) -> i32;
    fn bio_dump(b: *mut BIO, bytes: *const (), len: i32) -> i32;
    fn bio_dump_indent(b: *mut BIO, bytes: *const (), len: i32, indent: i32) -> i32;
    fn bio_dump_fp(fp: *mut FILE, s: *const (), len: i32) -> i32;
    fn bio_dump_indent_fp(fp: *mut FILE, s: *const (), len: i32, indent: i32) -> i32;
    fn bio_hex_string(out: *mut BIO, indent: i32, width: i32, data: *const (), datalen: i32)
        -> i32;
    fn bio_addr_new() -> *mut BIOADDR;
    fn bio_addr_copy(dst: *mut BIOADDR, src: *const BIOADDR) -> i32;
    fn bio_addr_dup(ap: *const BIOADDR) -> *mut BIOADDR;
    fn bio_addr_rawmake(
        ap: *mut BIOADDR,
        family: i32,
        where__1: *const (),
        wherelen: u64,
        port: u16,
    ) -> i32;
    fn bio_addr_free(_: *mut BIOADDR) -> ();
    fn bio_addr_clear(ap: *mut BIOADDR) -> ();
    fn bio_addr_family(ap: *const BIOADDR) -> i32;
    fn bio_addr_rawaddress(ap: *const BIOADDR, p: *mut (), l: *mut u64) -> i32;
    fn bio_addr_rawport(ap: *const BIOADDR) -> u16;
    fn bio_addr_hostname_string(ap: *const BIOADDR, numeric: i32) -> *mut i8;
    fn bio_addr_service_string(ap: *const BIOADDR, numeric: i32) -> *mut i8;
    fn bio_addr_path_string(ap: *const BIOADDR) -> *mut i8;
    fn bio_addrinfo_next(bai: *const BIOADDRINFO) -> *const BIOADDRINFO;
    fn bio_addrinfo_family(bai: *const BIOADDRINFO) -> i32;
    fn bio_addrinfo_socktype(bai: *const BIOADDRINFO) -> i32;
    fn bio_addrinfo_protocol(bai: *const BIOADDRINFO) -> i32;
    fn bio_addrinfo_address(bai: *const BIOADDRINFO) -> *const BIOADDR;
    fn bio_addrinfo_free(bai: *mut BIOADDRINFO) -> ();
    fn bio_parse_hostserv(
        hostserv: *const i8,
        host: *mut *mut i8,
        service: *mut *mut i8,
        hostserv_prio: u32,
    ) -> i32;
    fn bio_lookup(
        host: *const i8,
        service: *const i8,
        lookup_type: u32,
        family: i32,
        socktype: i32,
        res: *mut *mut BIOADDRINFO,
    ) -> i32;
    fn bio_lookup_ex(
        host: *const i8,
        service: *const i8,
        lookup_type: i32,
        family: i32,
        socktype: i32,
        protocol: i32,
        res: *mut *mut BIOADDRINFO,
    ) -> i32;
    fn bio_sock_error(sock: i32) -> i32;
    fn bio_socket_ioctl(fd: i32, type__1: i64, arg: *mut ()) -> i32;
    fn bio_socket_nbio(fd: i32, mode: i32) -> i32;
    fn bio_sock_init() -> i32;
    fn bio_set_tcp_ndelay(sock: i32, turn_on: i32) -> i32;
    fn bio_gethostbyname(name: *const i8) -> *mut Hostent;
    fn bio_get_port(str: *const i8, port_ptr: *mut u16) -> i32;
    fn bio_get_host_ip(str: *const i8, ip: *mut u8) -> i32;
    fn bio_get_accept_socket(host_port: *mut i8, mode: i32) -> i32;
    fn bio_accept(sock: i32, ip_port: *mut *mut i8) -> i32;
    fn bio_sock_info(sock: i32, type__1: u32, info: *mut BIOSockInfoU) -> i32;
    fn bio_socket(domain: i32, socktype: i32, protocol: i32, options: i32) -> i32;
    fn bio_connect(sock: i32, addr: *const BIOADDR, options: i32) -> i32;
    fn bio_bind(sock: i32, addr: *const BIOADDR, options: i32) -> i32;
    fn bio_listen(sock: i32, addr: *const BIOADDR, options: i32) -> i32;
    fn bio_accept_ex(accept_sock: i32, addr: *mut BIOADDR, options: i32) -> i32;
    fn bio_closesocket(sock: i32) -> i32;
    fn bio_new_socket(sock: i32, close_flag: i32) -> *mut BIO;
    fn bio_new_connect(host_port: *const i8) -> *mut BIO;
    fn bio_new_accept(host_port: *const i8) -> *mut BIO;
    fn bio_new_fd(fd: i32, close_flag: i32) -> *mut BIO;
    fn bio_new_bio_pair(
        bio1: *mut *mut BIO,
        writebuf1: u64,
        bio2: *mut *mut BIO,
        writebuf2: u64,
    ) -> i32;
    fn bio_new_bio_dgram_pair(
        bio1: *mut *mut BIO,
        writebuf1: u64,
        bio2: *mut *mut BIO,
        writebuf2: u64,
    ) -> i32;
    fn bio_copy_next_retry(b: *mut BIO) -> ();
    fn bio_printf(bio: *mut BIO, format: *const i8, ...) -> i32;
    fn bio_vprintf(bio: *mut BIO, format: *const i8, args: *mut i8) -> i32;
    fn bio_snprintf(buf: *mut i8, n: u64, format: *const i8, ...) -> i32;
    fn bio_vsnprintf(buf: *mut i8, n: u64, format: *const i8, args: *mut i8) -> i32;
    fn bio_meth_new(type__1: i32, name: *const i8) -> *mut BIOMETHOD;
    fn bio_meth_free(biom: *mut BIOMETHOD) -> ();
    fn bio_meth_set_write(
        biom: *mut BIOMETHOD,
        write: Option<unsafe extern "C" fn(*mut BioSt, *const i8, i32) -> i32>,
    ) -> i32;
    fn bio_meth_set_write_ex(
        biom: *mut BIOMETHOD,
        bwrite: Option<unsafe extern "C" fn(*mut BioSt, *const i8, u64, *mut u64) -> i32>,
    ) -> i32;
    fn bio_meth_set_sendmmsg(
        biom: *mut BIOMETHOD,
        f: Option<unsafe extern "C" fn(*mut BioSt, *mut BioMsgSt, u64, u64, u64, *mut u64) -> i32>,
    ) -> i32;
    fn bio_meth_set_read(
        biom: *mut BIOMETHOD,
        read: Option<unsafe extern "C" fn(*mut BioSt, *mut i8, i32) -> i32>,
    ) -> i32;
    fn bio_meth_set_read_ex(
        biom: *mut BIOMETHOD,
        bread: Option<unsafe extern "C" fn(*mut BioSt, *mut i8, u64, *mut u64) -> i32>,
    ) -> i32;
    fn bio_meth_set_recvmmsg(
        biom: *mut BIOMETHOD,
        f: Option<unsafe extern "C" fn(*mut BioSt, *mut BioMsgSt, u64, u64, u64, *mut u64) -> i32>,
    ) -> i32;
    fn bio_meth_set_puts(
        biom: *mut BIOMETHOD,
        puts: Option<unsafe extern "C" fn(*mut BioSt, *const i8) -> i32>,
    ) -> i32;
    fn bio_meth_set_gets(
        biom: *mut BIOMETHOD,
        ossl_gets: Option<unsafe extern "C" fn(*mut BioSt, *mut i8, i32) -> i32>,
    ) -> i32;
    fn bio_meth_set_ctrl(
        biom: *mut BIOMETHOD,
        ctrl: Option<unsafe extern "C" fn(*mut BioSt, i32, i64, *mut ()) -> i64>,
    ) -> i32;
    fn bio_meth_set_create(
        biom: *mut BIOMETHOD,
        create: Option<unsafe extern "C" fn(*mut BioSt) -> i32>,
    ) -> i32;
    fn bio_meth_set_destroy(
        biom: *mut BIOMETHOD,
        destroy: Option<unsafe extern "C" fn(*mut BioSt) -> i32>,
    ) -> i32;
    fn bio_meth_set_callback_ctrl(
        biom: *mut BIOMETHOD,
        callback_ctrl: Option<
            unsafe extern "C" fn(
                *mut BioSt,
                i32,
                unsafe extern "C" fn(*mut BioSt, i32, i32) -> i32,
            ) -> i64,
        >,
    ) -> i32;
    fn bio_meth_get_write(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *const i8, i32) -> i32;
    fn bio_meth_get_write_ex(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *const i8, u64, *mut u64) -> i32;
    fn bio_meth_get_sendmmsg(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *mut BioMsgSt, u64, u64, u64, *mut u64) -> i32;
    fn bio_meth_get_read(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *mut i8, i32) -> i32;
    fn bio_meth_get_read_ex(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *mut i8, u64, *mut u64) -> i32;
    fn bio_meth_get_recvmmsg(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *mut BioMsgSt, u64, u64, u64, *mut u64) -> i32;
    fn bio_meth_get_puts(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *const i8) -> i32;
    fn bio_meth_get_gets(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, *mut i8, i32) -> i32;
    fn bio_meth_get_ctrl(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(*mut BioSt, i32, i64, *mut ()) -> i64;
    fn bio_meth_get_create(bion: *const BIOMETHOD) -> unsafe extern "C" fn(*mut BioSt) -> i32;
    fn bio_meth_get_destroy(biom: *const BIOMETHOD) -> unsafe extern "C" fn(*mut BioSt) -> i32;
    fn bio_meth_get_callback_ctrl(
        biom: *const BIOMETHOD,
    ) -> unsafe extern "C" fn(
        *mut BioSt,
        i32,
        unsafe extern "C" fn(*mut BioSt, i32, i32) -> i32,
    ) -> i64;
    fn openssl_lh_error(lh: *mut OPENSSLLHASH) -> i32;
    fn openssl_lh_new(
        h: Option<unsafe extern "C" fn(*const ()) -> u64>,
        c: Option<unsafe extern "C" fn(*const (), *const ()) -> i32>,
    ) -> *mut OPENSSLLHASH;
    fn openssl_lh_set_thunks(
        lh: *mut OPENSSLLHASH,
        hw: Option<unsafe extern "C" fn(*const (), unsafe extern "C" fn(*const ()) -> u64) -> u64>,
        cw: Option<
            unsafe extern "C" fn(
                *const (),
                *const (),
                unsafe extern "C" fn(*const (), *const ()) -> i32,
            ) -> i32,
        >,
        daw: Option<unsafe extern "C" fn(*mut (), unsafe extern "C" fn(*mut ()) -> ()) -> ()>,
        daaw: Option<
            unsafe extern "C" fn(
                *mut (),
                *mut (),
                unsafe extern "C" fn(*mut (), *mut ()) -> (),
            ) -> (),
        >,
    ) -> *mut OPENSSLLHASH;
    fn openssl_lh_free(lh: *mut OPENSSLLHASH) -> ();
    fn openssl_lh_flush(lh: *mut OPENSSLLHASH) -> ();
    fn openssl_lh_insert(lh: *mut OPENSSLLHASH, data: *mut ()) -> *mut ();
    fn openssl_lh_delete(lh: *mut OPENSSLLHASH, data: *const ()) -> *mut ();
    fn openssl_lh_retrieve(lh: *mut OPENSSLLHASH, data: *const ()) -> *mut ();
    fn openssl_lh_doall(
        lh: *mut OPENSSLLHASH,
        func: Option<unsafe extern "C" fn(*mut ()) -> ()>,
    ) -> ();
    fn openssl_lh_doall_arg(
        lh: *mut OPENSSLLHASH,
        func: Option<unsafe extern "C" fn(*mut (), *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn openssl_lh_doall_arg_thunk(
        lh: *mut OPENSSLLHASH,
        daaw: Option<
            unsafe extern "C" fn(
                *mut (),
                *mut (),
                unsafe extern "C" fn(*mut (), *mut ()) -> (),
            ) -> (),
        >,
        fn__1: Option<unsafe extern "C" fn(*mut (), *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn openssl_lh_strhash(c: *const i8) -> u64;
    fn openssl_lh_num_items(lh: *const OPENSSLLHASH) -> u64;
    fn openssl_lh_get_down_load(lh: *const OPENSSLLHASH) -> u64;
    fn openssl_lh_set_down_load(lh: *mut OPENSSLLHASH, down_load: u64) -> ();
    fn openssl_lh_stats(lh: *const OPENSSLLHASH, fp: *mut FILE) -> ();
    fn openssl_lh_node_stats(lh: *const OPENSSLLHASH, fp: *mut FILE) -> ();
    fn openssl_lh_node_usage_stats(lh: *const OPENSSLLHASH, fp: *mut FILE) -> ();
    fn openssl_lh_stats_bio(lh: *const OPENSSLLHASH, out: *mut BIO) -> ();
    fn openssl_lh_node_stats_bio(lh: *const OPENSSLLHASH, out: *mut BIO) -> ();
    fn openssl_lh_node_usage_stats_bio(lh: *const OPENSSLLHASH, out: *mut BIO) -> ();
    fn err_new() -> ();
    fn err_set_debug(file: *const i8, line: i32, func: *const i8) -> ();
    fn err_set_error(lib: i32, reason: i32, fmt: *const i8, ...) -> ();
    fn err_vset_error(lib: i32, reason: i32, fmt: *const i8, args: *mut i8) -> ();
    fn err_set_error_data(data: *mut i8, flags: i32) -> ();
    fn err_get_error() -> u64;
    fn err_get_error_all(
        file: *mut *const i8,
        line: *mut i32,
        func: *mut *const i8,
        data: *mut *const i8,
        flags: *mut i32,
    ) -> u64;
    fn err_get_error_line(file: *mut *const i8, line: *mut i32) -> u64;
    fn err_get_error_line_data(
        file: *mut *const i8,
        line: *mut i32,
        data: *mut *const i8,
        flags: *mut i32,
    ) -> u64;
    fn err_peek_error() -> u64;
    fn err_peek_error_line(file: *mut *const i8, line: *mut i32) -> u64;
    fn err_peek_error_func(func: *mut *const i8) -> u64;
    fn err_peek_error_data(data: *mut *const i8, flags: *mut i32) -> u64;
    fn err_peek_error_all(
        file: *mut *const i8,
        line: *mut i32,
        func: *mut *const i8,
        data: *mut *const i8,
        flags: *mut i32,
    ) -> u64;
    fn err_peek_error_line_data(
        file: *mut *const i8,
        line: *mut i32,
        data: *mut *const i8,
        flags: *mut i32,
    ) -> u64;
    fn err_peek_last_error() -> u64;
    fn err_peek_last_error_line(file: *mut *const i8, line: *mut i32) -> u64;
    fn err_peek_last_error_func(func: *mut *const i8) -> u64;
    fn err_peek_last_error_data(data: *mut *const i8, flags: *mut i32) -> u64;
    fn err_peek_last_error_all(
        file: *mut *const i8,
        line: *mut i32,
        func: *mut *const i8,
        data: *mut *const i8,
        flags: *mut i32,
    ) -> u64;
    fn err_peek_last_error_line_data(
        file: *mut *const i8,
        line: *mut i32,
        data: *mut *const i8,
        flags: *mut i32,
    ) -> u64;
    fn err_clear_error() -> ();
    fn err_error_string(e: u64, buf: *mut i8) -> *mut i8;
    fn err_error_string_n(e: u64, buf: *mut i8, len: u64) -> ();
    fn err_lib_error_string(e: u64) -> *const i8;
    fn err_func_error_string(e: u64) -> *const i8;
    fn err_reason_error_string(e: u64) -> *const i8;
    fn err_print_errors_cb(
        cb: Option<unsafe extern "C" fn(*const i8, u64, *mut ()) -> i32>,
        u: *mut (),
    ) -> ();
    fn err_print_errors_fp(fp: *mut FILE) -> ();
    fn err_print_errors(bp: *mut BIO) -> ();
    fn err_add_error_data(num: i32, ...) -> ();
    fn err_add_error_vdata(num: i32, args: *mut i8) -> ();
    fn err_add_error_txt(sepr: *const i8, txt: *const i8) -> ();
    fn err_add_error_mem_bio(sep: *const i8, bio: *mut BIO) -> ();
    fn err_load_strings(lib: i32, str: *mut ERRSTRINGDATA) -> i32;
    fn err_load_strings_const(str: *const ERRSTRINGDATA) -> i32;
    fn err_unload_strings(lib: i32, str: *mut ERRSTRINGDATA) -> i32;
    fn err_remove_thread_state(_: *mut ()) -> ();
    fn err_remove_state(pid: u64) -> ();
    fn err_get_state() -> *mut ERRSTATE;
    fn err_get_next_error_library() -> i32;
    fn err_set_mark() -> i32;
    fn err_pop_to_mark() -> i32;
    fn err_clear_last_mark() -> i32;
    fn err_count_to_mark() -> i32;
    fn err_pop() -> i32;
    fn ossl_err_state_new() -> *mut ERRSTATE;
    fn ossl_err_state_save(es: *mut ERRSTATE) -> ();
    fn ossl_err_state_save_to_mark(es: *mut ERRSTATE) -> ();
    fn ossl_err_state_restore(es: *const ERRSTATE) -> ();
    fn ossl_err_state_free(es: *mut ERRSTATE) -> ();
    fn ossl_param_locate(p: *mut OSSLPARAM, key: *const i8) -> *mut OSSLPARAM;
    fn ossl_param_locate_const(p: *const OSSLPARAM, key: *const i8) -> *const OSSLPARAM;
    fn ossl_param_construct_int(key: *const i8, buf: *mut i32) -> OSSLPARAM;
    fn ossl_param_construct_uint(key: *const i8, buf: *mut u32) -> OSSLPARAM;
    fn ossl_param_construct_long(key: *const i8, buf: *mut i64) -> OSSLPARAM;
    fn ossl_param_construct_ulong(key: *const i8, buf: *mut u64) -> OSSLPARAM;
    fn ossl_param_construct_int32(key: *const i8, buf: *mut i32) -> OSSLPARAM;
    fn ossl_param_construct_uint32(key: *const i8, buf: *mut u32) -> OSSLPARAM;
    fn ossl_param_construct_int64(key: *const i8, buf: *mut i64) -> OSSLPARAM;
    fn ossl_param_construct_uint64(key: *const i8, buf: *mut u64) -> OSSLPARAM;
    fn ossl_param_construct_size_t(key: *const i8, buf: *mut u64) -> OSSLPARAM;
    fn ossl_param_construct_time_t(key: *const i8, buf: *mut TimeT) -> OSSLPARAM;
    fn ossl_param_construct_bn(key: *const i8, buf: *mut u8, bsize: u64) -> OSSLPARAM;
    fn ossl_param_construct_double(key: *const i8, buf: *mut f64) -> OSSLPARAM;
    fn ossl_param_construct_utf8_string(key: *const i8, buf: *mut i8, bsize: u64) -> OSSLPARAM;
    fn ossl_param_construct_utf8_ptr(key: *const i8, buf: *mut *mut i8, bsize: u64) -> OSSLPARAM;
    fn ossl_param_construct_octet_string(key: *const i8, buf: *mut (), bsize: u64) -> OSSLPARAM;
    fn ossl_param_construct_octet_ptr(key: *const i8, buf: *mut *mut (), bsize: u64) -> OSSLPARAM;
    fn ossl_param_construct_end() -> OSSLPARAM;
    fn ossl_param_allocate_from_text(
        to: *mut OSSLPARAM,
        paramdefs: *const OSSLPARAM,
        key: *const i8,
        value: *const i8,
        value_n: u64,
        found: *mut i32,
    ) -> i32;
    fn ossl_param_print_to_bio(params: *const OSSLPARAM, bio: *mut BIO, print_values: i32) -> i32;
    fn ossl_param_get_int(p: *const OSSLPARAM, val: *mut i32) -> i32;
    fn ossl_param_get_uint(p: *const OSSLPARAM, val: *mut u32) -> i32;
    fn ossl_param_get_long(p: *const OSSLPARAM, val: *mut i64) -> i32;
    fn ossl_param_get_ulong(p: *const OSSLPARAM, val: *mut u64) -> i32;
    fn ossl_param_get_int32(p: *const OSSLPARAM, val: *mut i32) -> i32;
    fn ossl_param_get_uint32(p: *const OSSLPARAM, val: *mut u32) -> i32;
    fn ossl_param_get_int64(p: *const OSSLPARAM, val: *mut i64) -> i32;
    fn ossl_param_get_uint64(p: *const OSSLPARAM, val: *mut u64) -> i32;
    fn ossl_param_get_size_t(p: *const OSSLPARAM, val: *mut u64) -> i32;
    fn ossl_param_get_time_t(p: *const OSSLPARAM, val: *mut TimeT) -> i32;
    fn ossl_param_set_int(p: *mut OSSLPARAM, val: i32) -> i32;
    fn ossl_param_set_uint(p: *mut OSSLPARAM, val: u32) -> i32;
    fn ossl_param_set_long(p: *mut OSSLPARAM, val: i64) -> i32;
    fn ossl_param_set_ulong(p: *mut OSSLPARAM, val: u64) -> i32;
    fn ossl_param_set_int32(p: *mut OSSLPARAM, val: i32) -> i32;
    fn ossl_param_set_uint32(p: *mut OSSLPARAM, val: u32) -> i32;
    fn ossl_param_set_int64(p: *mut OSSLPARAM, val: i64) -> i32;
    fn ossl_param_set_uint64(p: *mut OSSLPARAM, val: u64) -> i32;
    fn ossl_param_set_size_t(p: *mut OSSLPARAM, val: u64) -> i32;
    fn ossl_param_set_time_t(p: *mut OSSLPARAM, val: TimeT) -> i32;
    fn ossl_param_get_double(p: *const OSSLPARAM, val: *mut f64) -> i32;
    fn ossl_param_set_double(p: *mut OSSLPARAM, val: f64) -> i32;
    fn ossl_param_get_bn(p: *const OSSLPARAM, val: *mut *mut BIGNUM) -> i32;
    fn ossl_param_set_bn(p: *mut OSSLPARAM, val: *const BIGNUM) -> i32;
    fn ossl_param_get_utf8_string(p: *const OSSLPARAM, val: *mut *mut i8, max_len: u64) -> i32;
    fn ossl_param_set_utf8_string(p: *mut OSSLPARAM, val: *const i8) -> i32;
    fn ossl_param_get_octet_string(
        p: *const OSSLPARAM,
        val: *mut *mut (),
        max_len: u64,
        used_len: *mut u64,
    ) -> i32;
    fn ossl_param_set_octet_string(p: *mut OSSLPARAM, val: *const (), len: u64) -> i32;
    fn ossl_param_get_utf8_ptr(p: *const OSSLPARAM, val: *mut *const i8) -> i32;
    fn ossl_param_set_utf8_ptr(p: *mut OSSLPARAM, val: *const i8) -> i32;
    fn ossl_param_get_octet_ptr(
        p: *const OSSLPARAM,
        val: *mut *const (),
        used_len: *mut u64,
    ) -> i32;
    fn ossl_param_set_octet_ptr(p: *mut OSSLPARAM, val: *const (), used_len: u64) -> i32;
    fn ossl_param_get_utf8_string_ptr(p: *const OSSLPARAM, val: *mut *const i8) -> i32;
    fn ossl_param_get_octet_string_ptr(
        p: *const OSSLPARAM,
        val: *mut *const (),
        used_len: *mut u64,
    ) -> i32;
    fn ossl_param_modified(p: *const OSSLPARAM) -> i32;
    fn ossl_param_set_all_unmodified(p: *mut OSSLPARAM) -> ();
    fn ossl_param_dup(p: *const OSSLPARAM) -> *mut OSSLPARAM;
    fn ossl_param_merge(p1: *const OSSLPARAM, p2: *const OSSLPARAM) -> *mut OSSLPARAM;
    fn ossl_param_free(p: *mut OSSLPARAM) -> ();
    fn ossl_param_set_octet_string_or_ptr(p: *mut OSSLPARAM, val: *const (), len: u64) -> i32;
    fn ossl_indicator_set_callback(
        libctx: *mut OSSLLIBCTX,
        cb: Option<unsafe extern "C" fn(*const i8, *const i8, *const OsslParamSt) -> i32>,
    ) -> ();
    fn ossl_indicator_get_callback(
        libctx: *mut OSSLLIBCTX,
        cb: *mut unsafe extern "C" fn(*const i8, *const i8, *const OsslParamSt) -> i32,
    ) -> ();
    fn d2i_asn1_sequence_any(
        a: *mut *mut ASN1SEQUENCEANY,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1SEQUENCEANY;
    fn i2d_asn1_sequence_any(a: *const ASN1SEQUENCEANY, out: *mut *mut u8) -> i32;
    fn asn1_sequence_any_it() -> *const ASN1ITEM;
    fn d2i_asn1_set_any(
        a: *mut *mut ASN1SEQUENCEANY,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1SEQUENCEANY;
    fn i2d_asn1_set_any(a: *const ASN1SEQUENCEANY, out: *mut *mut u8) -> i32;
    fn asn1_set_any_it() -> *const ASN1ITEM;
    fn asn1_type_new() -> *mut ASN1TYPE;
    fn asn1_type_free(a: *mut ASN1TYPE) -> ();
    fn d2i_asn1_type(a: *mut *mut ASN1TYPE, in__1: *mut *const u8, len: i64) -> *mut ASN1TYPE;
    fn i2d_asn1_type(a: *const ASN1TYPE, out: *mut *mut u8) -> i32;
    fn asn1_any_it() -> *const ASN1ITEM;
    fn asn1_type_get(a: *const ASN1TYPE) -> i32;
    fn asn1_type_set(a: *mut ASN1TYPE, type__1: i32, value: *mut ()) -> ();
    fn asn1_type_set1(a: *mut ASN1TYPE, type__1: i32, value: *const ()) -> i32;
    fn asn1_type_cmp(a: *const ASN1TYPE, b: *const ASN1TYPE) -> i32;
    fn asn1_type_pack_sequence(
        it: *const ASN1ITEM,
        s: *mut (),
        t: *mut *mut ASN1TYPE,
    ) -> *mut ASN1TYPE;
    fn asn1_type_unpack_sequence(it: *const ASN1ITEM, t: *const ASN1TYPE) -> *mut ();
    fn asn1_object_new() -> *mut ASN1OBJECT;
    fn asn1_object_free(a: *mut ASN1OBJECT) -> ();
    fn d2i_asn1_object(a: *mut *mut ASN1OBJECT, in__1: *mut *const u8, len: i64)
        -> *mut ASN1OBJECT;
    fn i2d_asn1_object(a: *const ASN1OBJECT, out: *mut *mut u8) -> i32;
    fn asn1_object_it() -> *const ASN1ITEM;
    fn asn1_string_new() -> *mut ASN1STRING;
    fn asn1_string_free(a: *mut ASN1STRING) -> ();
    fn asn1_string_clear_free(a: *mut ASN1STRING) -> ();
    fn asn1_string_copy(dst: *mut ASN1STRING, str: *const ASN1STRING) -> i32;
    fn asn1_string_dup(a: *const ASN1STRING) -> *mut ASN1STRING;
    fn asn1_string_type_new(type__1: i32) -> *mut ASN1STRING;
    fn asn1_string_cmp(a: *const ASN1STRING, b: *const ASN1STRING) -> i32;
    fn asn1_string_set(str: *mut ASN1STRING, data: *const (), len: i32) -> i32;
    fn asn1_string_set0(str: *mut ASN1STRING, data: *mut (), len: i32) -> ();
    fn asn1_string_length(x: *const ASN1STRING) -> i32;
    fn asn1_string_length_set(x: *mut ASN1STRING, n: i32) -> ();
    fn asn1_string_type(x: *const ASN1STRING) -> i32;
    fn asn1_string_data(x: *mut ASN1STRING) -> *mut u8;
    fn asn1_string_get0_data(x: *const ASN1STRING) -> *const u8;
    fn asn1_bit_string_new() -> *mut ASN1BITSTRING;
    fn asn1_bit_string_free(a: *mut ASN1BITSTRING) -> ();
    fn d2i_asn1_bit_string(
        a: *mut *mut ASN1BITSTRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1BITSTRING;
    fn i2d_asn1_bit_string(a: *const ASN1BITSTRING, out: *mut *mut u8) -> i32;
    fn asn1_bit_string_it() -> *const ASN1ITEM;
    fn asn1_bit_string_set(a: *mut ASN1BITSTRING, d: *mut u8, length: i32) -> i32;
    fn asn1_bit_string_set_bit(a: *mut ASN1BITSTRING, n: i32, value: i32) -> i32;
    fn asn1_bit_string_get_bit(a: *const ASN1BITSTRING, n: i32) -> i32;
    fn asn1_bit_string_check(a: *const ASN1BITSTRING, flags: *const u8, flags_len: i32) -> i32;
    fn asn1_bit_string_name_print(
        out: *mut BIO,
        bs: *mut ASN1BITSTRING,
        tbl: *mut BITSTRINGBITNAME,
        indent: i32,
    ) -> i32;
    fn asn1_bit_string_num_asc(name: *const i8, tbl: *mut BITSTRINGBITNAME) -> i32;
    fn asn1_bit_string_set_asc(
        bs: *mut ASN1BITSTRING,
        name: *const i8,
        value: i32,
        tbl: *mut BITSTRINGBITNAME,
    ) -> i32;
    fn asn1_integer_new() -> *mut ASN1INTEGER;
    fn asn1_integer_free(a: *mut ASN1INTEGER) -> ();
    fn d2i_asn1_integer(
        a: *mut *mut ASN1INTEGER,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1INTEGER;
    fn i2d_asn1_integer(a: *const ASN1INTEGER, out: *mut *mut u8) -> i32;
    fn asn1_integer_it() -> *const ASN1ITEM;
    fn d2i_asn1_uinteger(
        a: *mut *mut ASN1INTEGER,
        pp: *mut *const u8,
        length: i64,
    ) -> *mut ASN1INTEGER;
    fn asn1_integer_dup(a: *const ASN1INTEGER) -> *mut ASN1INTEGER;
    fn asn1_integer_cmp(x: *const ASN1INTEGER, y: *const ASN1INTEGER) -> i32;
    fn asn1_enumerated_new() -> *mut ASN1ENUMERATED;
    fn asn1_enumerated_free(a: *mut ASN1ENUMERATED) -> ();
    fn d2i_asn1_enumerated(
        a: *mut *mut ASN1ENUMERATED,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1ENUMERATED;
    fn i2d_asn1_enumerated(a: *const ASN1ENUMERATED, out: *mut *mut u8) -> i32;
    fn asn1_enumerated_it() -> *const ASN1ITEM;
    fn asn1_utctime_check(a: *const ASN1UTCTIME) -> i32;
    fn asn1_utctime_set(s: *mut ASN1UTCTIME, t: TimeT) -> *mut ASN1UTCTIME;
    fn asn1_utctime_adj(
        s: *mut ASN1UTCTIME,
        t: TimeT,
        offset_day: i32,
        offset_sec: i64,
    ) -> *mut ASN1UTCTIME;
    fn asn1_utctime_set_string(s: *mut ASN1UTCTIME, str: *const i8) -> i32;
    fn asn1_utctime_cmp_time_t(s: *const ASN1UTCTIME, t: TimeT) -> i32;
    fn asn1_generalizedtime_check(a: *const ASN1GENERALIZEDTIME) -> i32;
    fn asn1_generalizedtime_set(s: *mut ASN1GENERALIZEDTIME, t: TimeT) -> *mut ASN1GENERALIZEDTIME;
    fn asn1_generalizedtime_adj(
        s: *mut ASN1GENERALIZEDTIME,
        t: TimeT,
        offset_day: i32,
        offset_sec: i64,
    ) -> *mut ASN1GENERALIZEDTIME;
    fn asn1_generalizedtime_set_string(s: *mut ASN1GENERALIZEDTIME, str: *const i8) -> i32;
    fn asn1_time_diff(
        pday: *mut i32,
        psec: *mut i32,
        from: *const ASN1TIME,
        to: *const ASN1TIME,
    ) -> i32;
    fn asn1_octet_string_new() -> *mut ASN1OCTETSTRING;
    fn asn1_octet_string_free(a: *mut ASN1OCTETSTRING) -> ();
    fn d2i_asn1_octet_string(
        a: *mut *mut ASN1OCTETSTRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1OCTETSTRING;
    fn i2d_asn1_octet_string(a: *const ASN1OCTETSTRING, out: *mut *mut u8) -> i32;
    fn asn1_octet_string_it() -> *const ASN1ITEM;
    fn asn1_octet_string_dup(a: *const ASN1OCTETSTRING) -> *mut ASN1OCTETSTRING;
    fn asn1_octet_string_cmp(a: *const ASN1OCTETSTRING, b: *const ASN1OCTETSTRING) -> i32;
    fn asn1_octet_string_set(str: *mut ASN1OCTETSTRING, data: *const u8, len: i32) -> i32;
    fn asn1_visiblestring_new() -> *mut ASN1VISIBLESTRING;
    fn asn1_visiblestring_free(a: *mut ASN1VISIBLESTRING) -> ();
    fn d2i_asn1_visiblestring(
        a: *mut *mut ASN1VISIBLESTRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1VISIBLESTRING;
    fn i2d_asn1_visiblestring(a: *const ASN1VISIBLESTRING, out: *mut *mut u8) -> i32;
    fn asn1_visiblestring_it() -> *const ASN1ITEM;
    fn asn1_universalstring_new() -> *mut ASN1UNIVERSALSTRING;
    fn asn1_universalstring_free(a: *mut ASN1UNIVERSALSTRING) -> ();
    fn d2i_asn1_universalstring(
        a: *mut *mut ASN1UNIVERSALSTRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1UNIVERSALSTRING;
    fn i2d_asn1_universalstring(a: *const ASN1UNIVERSALSTRING, out: *mut *mut u8) -> i32;
    fn asn1_universalstring_it() -> *const ASN1ITEM;
    fn asn1_utf8_string_new() -> *mut ASN1UTF8STRING;
    fn asn1_utf8_string_free(a: *mut ASN1UTF8STRING) -> ();
    fn d2i_asn1_utf8_string(
        a: *mut *mut ASN1UTF8STRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1UTF8STRING;
    fn i2d_asn1_utf8_string(a: *const ASN1UTF8STRING, out: *mut *mut u8) -> i32;
    fn asn1_utf8_string_it() -> *const ASN1ITEM;
    fn asn1_null_new() -> *mut ASN1NULL;
    fn asn1_null_free(a: *mut ASN1NULL) -> ();
    fn d2i_asn1_null(a: *mut *mut ASN1NULL, in__1: *mut *const u8, len: i64) -> *mut ASN1NULL;
    fn i2d_asn1_null(a: *const ASN1NULL, out: *mut *mut u8) -> i32;
    fn asn1_null_it() -> *const ASN1ITEM;
    fn asn1_bmpstring_new() -> *mut ASN1BMPSTRING;
    fn asn1_bmpstring_free(a: *mut ASN1BMPSTRING) -> ();
    fn d2i_asn1_bmpstring(
        a: *mut *mut ASN1BMPSTRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1BMPSTRING;
    fn i2d_asn1_bmpstring(a: *const ASN1BMPSTRING, out: *mut *mut u8) -> i32;
    fn asn1_bmpstring_it() -> *const ASN1ITEM;
    fn utf8_getc(str: *const u8, len: i32, val: *mut u64) -> i32;
    fn utf8_putc(str: *mut u8, len: i32, value: u64) -> i32;
    fn asn1_printable_new() -> *mut ASN1STRING;
    fn asn1_printable_free(a: *mut ASN1STRING) -> ();
    fn d2i_asn1_printable(
        a: *mut *mut ASN1STRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1STRING;
    fn i2d_asn1_printable(a: *const ASN1STRING, out: *mut *mut u8) -> i32;
    fn asn1_printable_it() -> *const ASN1ITEM;
    fn directorystring_new() -> *mut ASN1STRING;
    fn directorystring_free(a: *mut ASN1STRING) -> ();
    fn d2i_directorystring(
        a: *mut *mut ASN1STRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1STRING;
    fn i2d_directorystring(a: *const ASN1STRING, out: *mut *mut u8) -> i32;
    fn directorystring_it() -> *const ASN1ITEM;
    fn displaytext_new() -> *mut ASN1STRING;
    fn displaytext_free(a: *mut ASN1STRING) -> ();
    fn d2i_displaytext(a: *mut *mut ASN1STRING, in__1: *mut *const u8, len: i64)
        -> *mut ASN1STRING;
    fn i2d_displaytext(a: *const ASN1STRING, out: *mut *mut u8) -> i32;
    fn displaytext_it() -> *const ASN1ITEM;
    fn asn1_printablestring_new() -> *mut ASN1PRINTABLESTRING;
    fn asn1_printablestring_free(a: *mut ASN1PRINTABLESTRING) -> ();
    fn d2i_asn1_printablestring(
        a: *mut *mut ASN1PRINTABLESTRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1PRINTABLESTRING;
    fn i2d_asn1_printablestring(a: *const ASN1PRINTABLESTRING, out: *mut *mut u8) -> i32;
    fn asn1_printablestring_it() -> *const ASN1ITEM;
    fn asn1_t61_string_new() -> *mut ASN1T61STRING;
    fn asn1_t61_string_free(a: *mut ASN1T61STRING) -> ();
    fn d2i_asn1_t61_string(
        a: *mut *mut ASN1T61STRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1T61STRING;
    fn i2d_asn1_t61_string(a: *const ASN1T61STRING, out: *mut *mut u8) -> i32;
    fn asn1_t61_string_it() -> *const ASN1ITEM;
    fn asn1_ia5_string_new() -> *mut ASN1IA5STRING;
    fn asn1_ia5_string_free(a: *mut ASN1IA5STRING) -> ();
    fn d2i_asn1_ia5_string(
        a: *mut *mut ASN1IA5STRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1IA5STRING;
    fn i2d_asn1_ia5_string(a: *const ASN1IA5STRING, out: *mut *mut u8) -> i32;
    fn asn1_ia5_string_it() -> *const ASN1ITEM;
    fn asn1_generalstring_new() -> *mut ASN1GENERALSTRING;
    fn asn1_generalstring_free(a: *mut ASN1GENERALSTRING) -> ();
    fn d2i_asn1_generalstring(
        a: *mut *mut ASN1GENERALSTRING,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1GENERALSTRING;
    fn i2d_asn1_generalstring(a: *const ASN1GENERALSTRING, out: *mut *mut u8) -> i32;
    fn asn1_generalstring_it() -> *const ASN1ITEM;
    fn asn1_utctime_new() -> *mut ASN1UTCTIME;
    fn asn1_utctime_free(a: *mut ASN1UTCTIME) -> ();
    fn d2i_asn1_utctime(
        a: *mut *mut ASN1UTCTIME,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1UTCTIME;
    fn i2d_asn1_utctime(a: *const ASN1UTCTIME, out: *mut *mut u8) -> i32;
    fn asn1_utctime_it() -> *const ASN1ITEM;
    fn asn1_generalizedtime_new() -> *mut ASN1GENERALIZEDTIME;
    fn asn1_generalizedtime_free(a: *mut ASN1GENERALIZEDTIME) -> ();
    fn d2i_asn1_generalizedtime(
        a: *mut *mut ASN1GENERALIZEDTIME,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut ASN1GENERALIZEDTIME;
    fn i2d_asn1_generalizedtime(a: *const ASN1GENERALIZEDTIME, out: *mut *mut u8) -> i32;
    fn asn1_generalizedtime_it() -> *const ASN1ITEM;
    fn asn1_time_new() -> *mut ASN1TIME;
    fn asn1_time_free(a: *mut ASN1TIME) -> ();
    fn d2i_asn1_time(a: *mut *mut ASN1TIME, in__1: *mut *const u8, len: i64) -> *mut ASN1TIME;
    fn i2d_asn1_time(a: *const ASN1TIME, out: *mut *mut u8) -> i32;
    fn asn1_time_it() -> *const ASN1ITEM;
    fn asn1_time_dup(a: *const ASN1TIME) -> *mut ASN1TIME;
    fn asn1_utctime_dup(a: *const ASN1UTCTIME) -> *mut ASN1UTCTIME;
    fn asn1_generalizedtime_dup(a: *const ASN1GENERALIZEDTIME) -> *mut ASN1GENERALIZEDTIME;
    fn asn1_octet_string_ndef_it() -> *const ASN1ITEM;
    fn asn1_time_set(s: *mut ASN1TIME, t: TimeT) -> *mut ASN1TIME;
    fn asn1_time_adj(s: *mut ASN1TIME, t: TimeT, offset_day: i32, offset_sec: i64)
        -> *mut ASN1TIME;
    fn asn1_time_check(t: *const ASN1TIME) -> i32;
    fn asn1_time_to_generalizedtime(
        t: *const ASN1TIME,
        out: *mut *mut ASN1GENERALIZEDTIME,
    ) -> *mut ASN1GENERALIZEDTIME;
    fn asn1_time_set_string(s: *mut ASN1TIME, str: *const i8) -> i32;
    fn asn1_time_set_string_x509(s: *mut ASN1TIME, str: *const i8) -> i32;
    fn asn1_time_to_tm(s: *const ASN1TIME, tm: *mut Tm) -> i32;
    fn asn1_time_normalize(s: *mut ASN1TIME) -> i32;
    fn asn1_time_cmp_time_t(s: *const ASN1TIME, t: TimeT) -> i32;
    fn asn1_time_compare(a: *const ASN1TIME, b: *const ASN1TIME) -> i32;
    fn i2a_asn1_integer(bp: *mut BIO, a: *const ASN1INTEGER) -> i32;
    fn a2i_asn1_integer(bp: *mut BIO, bs: *mut ASN1INTEGER, buf: *mut i8, size: i32) -> i32;
    fn i2a_asn1_enumerated(bp: *mut BIO, a: *const ASN1ENUMERATED) -> i32;
    fn a2i_asn1_enumerated(bp: *mut BIO, bs: *mut ASN1ENUMERATED, buf: *mut i8, size: i32) -> i32;
    fn i2a_asn1_object(bp: *mut BIO, a: *const ASN1OBJECT) -> i32;
    fn a2i_asn1_string(bp: *mut BIO, bs: *mut ASN1STRING, buf: *mut i8, size: i32) -> i32;
    fn i2a_asn1_string(bp: *mut BIO, a: *const ASN1STRING, type__1: i32) -> i32;
    fn i2t_asn1_object(buf: *mut i8, buf_len: i32, a: *const ASN1OBJECT) -> i32;
    fn a2d_asn1_object(out: *mut u8, olen: i32, buf: *const i8, num: i32) -> i32;
    fn asn1_object_create(
        nid: i32,
        data: *mut u8,
        len: i32,
        sn: *const i8,
        ln: *const i8,
    ) -> *mut ASN1OBJECT;
    fn asn1_integer_get_int64(pr: *mut i64, a: *const ASN1INTEGER) -> i32;
    fn asn1_integer_set_int64(a: *mut ASN1INTEGER, r: i64) -> i32;
    fn asn1_integer_get_uint64(pr: *mut u64, a: *const ASN1INTEGER) -> i32;
    fn asn1_integer_set_uint64(a: *mut ASN1INTEGER, r: u64) -> i32;
    fn asn1_integer_set(a: *mut ASN1INTEGER, v: i64) -> i32;
    fn asn1_integer_get(a: *const ASN1INTEGER) -> i64;
    fn bn_to_asn1_integer(bn: *const BIGNUM, ai: *mut ASN1INTEGER) -> *mut ASN1INTEGER;
    fn asn1_integer_to_bn(ai: *const ASN1INTEGER, bn: *mut BIGNUM) -> *mut BIGNUM;
    fn asn1_enumerated_get_int64(pr: *mut i64, a: *const ASN1ENUMERATED) -> i32;
    fn asn1_enumerated_set_int64(a: *mut ASN1ENUMERATED, r: i64) -> i32;
    fn asn1_enumerated_set(a: *mut ASN1ENUMERATED, v: i64) -> i32;
    fn asn1_enumerated_get(a: *const ASN1ENUMERATED) -> i64;
    fn bn_to_asn1_enumerated(bn: *const BIGNUM, ai: *mut ASN1ENUMERATED) -> *mut ASN1ENUMERATED;
    fn asn1_enumerated_to_bn(ai: *const ASN1ENUMERATED, bn: *mut BIGNUM) -> *mut BIGNUM;
    fn asn1_printable_type(s: *const u8, max: i32) -> i32;
    fn asn1_tag2bit(tag: i32) -> u64;
    fn asn1_get_object(
        pp: *mut *const u8,
        plength: *mut i64,
        ptag: *mut i32,
        pclass: *mut i32,
        omax: i64,
    ) -> i32;
    fn asn1_check_infinite_end(p: *mut *mut u8, len: i64) -> i32;
    fn asn1_const_check_infinite_end(p: *mut *const u8, len: i64) -> i32;
    fn asn1_put_object(
        pp: *mut *mut u8,
        constructed: i32,
        length: i32,
        tag: i32,
        xclass: i32,
    ) -> ();
    fn asn1_put_eoc(pp: *mut *mut u8) -> i32;
    fn asn1_object_size(constructed: i32, length: i32, tag: i32) -> i32;
    fn asn1_dup(
        i2d: Option<unsafe extern "C" fn(*const (), *mut *mut u8) -> i32>,
        d2i: Option<unsafe extern "C" fn(*mut *mut (), *mut *const u8, i64) -> *mut ()>,
        x: *const (),
    ) -> *mut ();
    fn asn1_item_dup(it: *const ASN1ITEM, x: *const ()) -> *mut ();
    fn asn1_item_sign_ex(
        it: *const ASN1ITEM,
        algor1: *mut X509ALGOR,
        algor2: *mut X509ALGOR,
        signature: *mut ASN1BITSTRING,
        data: *const (),
        id: *const ASN1OCTETSTRING,
        pkey: *mut EVPPKEY,
        md: *const EVPMD,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn asn1_item_verify_ex(
        it: *const ASN1ITEM,
        alg: *const X509ALGOR,
        signature: *const ASN1BITSTRING,
        data: *const (),
        id: *const ASN1OCTETSTRING,
        pkey: *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn asn1_d2i_fp(
        xnew: Option<unsafe extern "C" fn() -> *mut ()>,
        d2i: Option<unsafe extern "C" fn(*mut *mut (), *mut *const u8, i64) -> *mut ()>,
        in__1: *mut FILE,
        x: *mut *mut (),
    ) -> *mut ();
    fn asn1_item_d2i_fp_ex(
        it: *const ASN1ITEM,
        in__1: *mut FILE,
        x: *mut (),
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut ();
    fn asn1_item_d2i_fp(it: *const ASN1ITEM, in__1: *mut FILE, x: *mut ()) -> *mut ();
    fn asn1_i2d_fp(
        i2d: Option<unsafe extern "C" fn(*const (), *mut *mut u8) -> i32>,
        out: *mut FILE,
        x: *const (),
    ) -> i32;
    fn asn1_item_i2d_fp(it: *const ASN1ITEM, out: *mut FILE, x: *const ()) -> i32;
    fn asn1_string_print_ex_fp(fp: *mut FILE, str: *const ASN1STRING, flags: u64) -> i32;
    fn asn1_string_to_utf8(out: *mut *mut u8, in__1: *const ASN1STRING) -> i32;
    fn asn1_d2i_bio(
        xnew: Option<unsafe extern "C" fn() -> *mut ()>,
        d2i: Option<unsafe extern "C" fn(*mut *mut (), *mut *const u8, i64) -> *mut ()>,
        in__1: *mut BIO,
        x: *mut *mut (),
    ) -> *mut ();
    fn asn1_item_d2i_bio_ex(
        it: *const ASN1ITEM,
        in__1: *mut BIO,
        pval: *mut (),
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut ();
    fn asn1_item_d2i_bio(it: *const ASN1ITEM, in__1: *mut BIO, pval: *mut ()) -> *mut ();
    fn asn1_i2d_bio(
        i2d: Option<unsafe extern "C" fn(*const (), *mut *mut u8) -> i32>,
        out: *mut BIO,
        x: *const (),
    ) -> i32;
    fn asn1_item_i2d_bio(it: *const ASN1ITEM, out: *mut BIO, x: *const ()) -> i32;
    fn asn1_item_i2d_mem_bio(it: *const ASN1ITEM, val: *const ASN1VALUE) -> *mut BIO;
    fn asn1_utctime_print(fp: *mut BIO, a: *const ASN1UTCTIME) -> i32;
    fn asn1_generalizedtime_print(fp: *mut BIO, a: *const ASN1GENERALIZEDTIME) -> i32;
    fn asn1_time_print(bp: *mut BIO, tm: *const ASN1TIME) -> i32;
    fn asn1_time_print_ex(bp: *mut BIO, tm: *const ASN1TIME, flags: u64) -> i32;
    fn asn1_string_print(bp: *mut BIO, v: *const ASN1STRING) -> i32;
    fn asn1_string_print_ex(out: *mut BIO, str: *const ASN1STRING, flags: u64) -> i32;
    fn asn1_buf_print(bp: *mut BIO, buf: *const u8, buflen: u64, off: i32) -> i32;
    fn asn1_bn_print(
        bp: *mut BIO,
        number: *const i8,
        num: *const BIGNUM,
        buf: *mut u8,
        off: i32,
    ) -> i32;
    fn asn1_parse(bp: *mut BIO, pp: *const u8, len: i64, indent: i32) -> i32;
    fn asn1_parse_dump(bp: *mut BIO, pp: *const u8, len: i64, indent: i32, dump: i32) -> i32;
    fn asn1_tag2str(tag: i32) -> *const i8;
    fn asn1_universalstring_to_string(s: *mut ASN1UNIVERSALSTRING) -> i32;
    fn asn1_type_set_octetstring(a: *mut ASN1TYPE, data: *mut u8, len: i32) -> i32;
    fn asn1_type_get_octetstring(a: *const ASN1TYPE, data: *mut u8, max_len: i32) -> i32;
    fn asn1_type_set_int_octetstring(a: *mut ASN1TYPE, num: i64, data: *mut u8, len: i32) -> i32;
    fn asn1_type_get_int_octetstring(
        a: *const ASN1TYPE,
        num: *mut i64,
        data: *mut u8,
        max_len: i32,
    ) -> i32;
    fn asn1_item_unpack(oct: *const ASN1STRING, it: *const ASN1ITEM) -> *mut ();
    fn asn1_item_unpack_ex(
        oct: *const ASN1STRING,
        it: *const ASN1ITEM,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut ();
    fn asn1_item_pack(
        obj: *mut (),
        it: *const ASN1ITEM,
        oct: *mut *mut ASN1OCTETSTRING,
    ) -> *mut ASN1STRING;
    fn asn1_string_set_default_mask(mask: u64) -> ();
    fn asn1_string_set_default_mask_asc(p: *const i8) -> i32;
    fn asn1_string_get_default_mask() -> u64;
    fn asn1_mbstring_copy(
        out: *mut *mut ASN1STRING,
        in__1: *const u8,
        len: i32,
        inform: i32,
        mask: u64,
    ) -> i32;
    fn asn1_mbstring_ncopy(
        out: *mut *mut ASN1STRING,
        in__1: *const u8,
        len: i32,
        inform: i32,
        mask: u64,
        minsize: i64,
        maxsize: i64,
    ) -> i32;
    fn asn1_string_set_by_nid(
        out: *mut *mut ASN1STRING,
        in__1: *const u8,
        inlen: i32,
        inform: i32,
        nid: i32,
    ) -> *mut ASN1STRING;
    fn asn1_string_table_get(nid: i32) -> *mut ASN1STRINGTABLE;
    fn asn1_string_table_add(_: i32, _: i64, _: i64, _: u64, _: u64) -> i32;
    fn asn1_string_table_cleanup() -> ();
    fn asn1_item_new(it: *const ASN1ITEM) -> *mut ASN1VALUE;
    fn asn1_item_new_ex(
        it: *const ASN1ITEM,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut ASN1VALUE;
    fn asn1_item_free(val: *mut ASN1VALUE, it: *const ASN1ITEM) -> ();
    fn asn1_item_d2i_ex(
        val: *mut *mut ASN1VALUE,
        in__1: *mut *const u8,
        len: i64,
        it: *const ASN1ITEM,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut ASN1VALUE;
    fn asn1_item_d2i(
        val: *mut *mut ASN1VALUE,
        in__1: *mut *const u8,
        len: i64,
        it: *const ASN1ITEM,
    ) -> *mut ASN1VALUE;
    fn asn1_item_i2d(val: *const ASN1VALUE, out: *mut *mut u8, it: *const ASN1ITEM) -> i32;
    fn asn1_item_ndef_i2d(val: *const ASN1VALUE, out: *mut *mut u8, it: *const ASN1ITEM) -> i32;
    fn asn1_add_oid_module() -> ();
    fn asn1_add_stable_module() -> ();
    fn asn1_generate_nconf(str: *const i8, nconf: *mut CONF) -> *mut ASN1TYPE;
    fn asn1_generate_v3(str: *const i8, cnf: *mut X509V3CTX) -> *mut ASN1TYPE;
    fn asn1_str2mask(str: *const i8, pmask: *mut u64) -> i32;
    fn asn1_item_print(
        out: *mut BIO,
        ifld: *const ASN1VALUE,
        indent: i32,
        it: *const ASN1ITEM,
        pctx: *const ASN1PCTX,
    ) -> i32;
    fn asn1_pctx_new() -> *mut ASN1PCTX;
    fn asn1_pctx_free(p: *mut ASN1PCTX) -> ();
    fn asn1_pctx_get_flags(p: *const ASN1PCTX) -> u64;
    fn asn1_pctx_set_flags(p: *mut ASN1PCTX, flags: u64) -> ();
    fn asn1_pctx_get_nm_flags(p: *const ASN1PCTX) -> u64;
    fn asn1_pctx_set_nm_flags(p: *mut ASN1PCTX, flags: u64) -> ();
    fn asn1_pctx_get_cert_flags(p: *const ASN1PCTX) -> u64;
    fn asn1_pctx_set_cert_flags(p: *mut ASN1PCTX, flags: u64) -> ();
    fn asn1_pctx_get_oid_flags(p: *const ASN1PCTX) -> u64;
    fn asn1_pctx_set_oid_flags(p: *mut ASN1PCTX, flags: u64) -> ();
    fn asn1_pctx_get_str_flags(p: *const ASN1PCTX) -> u64;
    fn asn1_pctx_set_str_flags(p: *mut ASN1PCTX, flags: u64) -> ();
    fn asn1_sctx_new(
        scan_cb: Option<unsafe extern "C" fn(*mut Asn1SctxSt) -> i32>,
    ) -> *mut ASN1SCTX;
    fn asn1_sctx_free(p: *mut ASN1SCTX) -> ();
    fn asn1_sctx_get_item(p: *mut ASN1SCTX) -> *const ASN1ITEM;
    fn asn1_sctx_get_template(p: *mut ASN1SCTX) -> *const ASN1TEMPLATE;
    fn asn1_sctx_get_flags(p: *mut ASN1SCTX) -> u64;
    fn asn1_sctx_set_app_data(p: *mut ASN1SCTX, data: *mut ()) -> ();
    fn asn1_sctx_get_app_data(p: *mut ASN1SCTX) -> *mut ();
    fn bio_f_asn1() -> *const BIOMETHOD;
    fn bio_new_ndef(out: *mut BIO, val: *mut ASN1VALUE, it: *const ASN1ITEM) -> *mut BIO;
    fn i2d_asn1_bio_stream(
        out: *mut BIO,
        val: *mut ASN1VALUE,
        in__1: *mut BIO,
        flags: i32,
        it: *const ASN1ITEM,
    ) -> i32;
    fn pem_write_bio_asn1_stream(
        out: *mut BIO,
        val: *mut ASN1VALUE,
        in__1: *mut BIO,
        flags: i32,
        hdr: *const i8,
        it: *const ASN1ITEM,
    ) -> i32;
    fn smime_write_asn1(
        bio: *mut BIO,
        val: *mut ASN1VALUE,
        data: *mut BIO,
        flags: i32,
        ctype_nid: i32,
        econt_nid: i32,
        mdalgs: *mut StackStX509ALGOR,
        it: *const ASN1ITEM,
    ) -> i32;
    fn smime_write_asn1_ex(
        bio: *mut BIO,
        val: *mut ASN1VALUE,
        data: *mut BIO,
        flags: i32,
        ctype_nid: i32,
        econt_nid: i32,
        mdalgs: *mut StackStX509ALGOR,
        it: *const ASN1ITEM,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn smime_read_asn1(bio: *mut BIO, bcont: *mut *mut BIO, it: *const ASN1ITEM) -> *mut ASN1VALUE;
    fn smime_read_asn1_ex(
        bio: *mut BIO,
        flags: i32,
        bcont: *mut *mut BIO,
        it: *const ASN1ITEM,
        x: *mut *mut ASN1VALUE,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut ASN1VALUE;
    fn smime_crlf_copy(in__1: *mut BIO, out: *mut BIO, flags: i32) -> i32;
    fn smime_text(in__1: *mut BIO, out: *mut BIO) -> i32;
    fn asn1_item_lookup(name: *const i8) -> *const ASN1ITEM;
    fn asn1_item_get(i: u64) -> *const ASN1ITEM;
    fn obj_name_init() -> i32;
    fn obj_name_new_index(
        hash_func: Option<unsafe extern "C" fn(*const i8) -> u64>,
        cmp_func: Option<unsafe extern "C" fn(*const i8, *const i8) -> i32>,
        free_func: Option<unsafe extern "C" fn(*const i8, i32, *const i8) -> ()>,
    ) -> i32;
    fn obj_name_get(name: *const i8, type__1: i32) -> *const i8;
    fn obj_name_add(name: *const i8, type__1: i32, data: *const i8) -> i32;
    fn obj_name_remove(name: *const i8, type__1: i32) -> i32;
    fn obj_name_cleanup(type__1: i32) -> ();
    fn obj_name_do_all(
        type__1: i32,
        fn__1: Option<unsafe extern "C" fn(*const ObjNameSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn obj_name_do_all_sorted(
        type__1: i32,
        fn__1: Option<unsafe extern "C" fn(*const ObjNameSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn obj_dup(a: *const ASN1OBJECT) -> *mut ASN1OBJECT;
    fn obj_nid2obj(n: i32) -> *mut ASN1OBJECT;
    fn obj_nid2ln(n: i32) -> *const i8;
    fn obj_nid2sn(n: i32) -> *const i8;
    fn obj_obj2nid(o: *const ASN1OBJECT) -> i32;
    fn obj_txt2obj(s: *const i8, no_name: i32) -> *mut ASN1OBJECT;
    fn obj_obj2txt(buf: *mut i8, buf_len: i32, a: *const ASN1OBJECT, no_name: i32) -> i32;
    fn obj_txt2nid(s: *const i8) -> i32;
    fn obj_ln2nid(s: *const i8) -> i32;
    fn obj_sn2nid(s: *const i8) -> i32;
    fn obj_cmp(a: *const ASN1OBJECT, b: *const ASN1OBJECT) -> i32;
    fn obj_bsearch_(
        key: *const (),
        base: *const (),
        num: i32,
        size: i32,
        cmp: Option<unsafe extern "C" fn(*const (), *const ()) -> i32>,
    ) -> *const ();
    fn obj_bsearch_ex_(
        key: *const (),
        base: *const (),
        num: i32,
        size: i32,
        cmp: Option<unsafe extern "C" fn(*const (), *const ()) -> i32>,
        flags: i32,
    ) -> *const ();
    fn obj_new_nid(num: i32) -> i32;
    fn obj_add_object(obj: *const ASN1OBJECT) -> i32;
    fn obj_create(oid: *const i8, sn: *const i8, ln: *const i8) -> i32;
    fn obj_create_objects(in__1: *mut BIO) -> i32;
    fn obj_length(obj: *const ASN1OBJECT) -> u64;
    fn obj_get0_data(obj: *const ASN1OBJECT) -> *const u8;
    fn obj_find_sigid_algs(signid: i32, pdig_nid: *mut i32, ppkey_nid: *mut i32) -> i32;
    fn obj_find_sigid_by_algs(psignid: *mut i32, dig_nid: i32, pkey_nid: i32) -> i32;
    fn obj_add_sigid(signid: i32, dig_id: i32, pkey_id: i32) -> i32;
    fn obj_sigid_free() -> ();
    fn evp_set_default_properties(libctx: *mut OSSLLIBCTX, propq: *const i8) -> i32;
    fn evp_get1_default_properties(libctx: *mut OSSLLIBCTX) -> *mut i8;
    fn evp_default_properties_is_fips_enabled(libctx: *mut OSSLLIBCTX) -> i32;
    fn evp_default_properties_enable_fips(libctx: *mut OSSLLIBCTX, enable: i32) -> i32;
    fn evp_md_meth_new(md_type: i32, pkey_type: i32) -> *mut EVPMD;
    fn evp_md_meth_dup(md: *const EVPMD) -> *mut EVPMD;
    fn evp_md_meth_free(md: *mut EVPMD) -> ();
    fn evp_md_meth_set_input_blocksize(md: *mut EVPMD, blocksize: i32) -> i32;
    fn evp_md_meth_set_result_size(md: *mut EVPMD, resultsize: i32) -> i32;
    fn evp_md_meth_set_app_datasize(md: *mut EVPMD, datasize: i32) -> i32;
    fn evp_md_meth_set_flags(md: *mut EVPMD, flags: u64) -> i32;
    fn evp_md_meth_set_init(
        md: *mut EVPMD,
        init: Option<unsafe extern "C" fn(*mut EvpMdCtxSt) -> i32>,
    ) -> i32;
    fn evp_md_meth_set_update(
        md: *mut EVPMD,
        update: Option<unsafe extern "C" fn(*mut EvpMdCtxSt, *const (), u64) -> i32>,
    ) -> i32;
    fn evp_md_meth_set_final(
        md: *mut EVPMD,
        final__1: Option<unsafe extern "C" fn(*mut EvpMdCtxSt, *mut u8) -> i32>,
    ) -> i32;
    fn evp_md_meth_set_copy(
        md: *mut EVPMD,
        copy: Option<unsafe extern "C" fn(*mut EvpMdCtxSt, *const EvpMdCtxSt) -> i32>,
    ) -> i32;
    fn evp_md_meth_set_cleanup(
        md: *mut EVPMD,
        cleanup: Option<unsafe extern "C" fn(*mut EvpMdCtxSt) -> i32>,
    ) -> i32;
    fn evp_md_meth_set_ctrl(
        md: *mut EVPMD,
        ctrl: Option<unsafe extern "C" fn(*mut EvpMdCtxSt, i32, i32, *mut ()) -> i32>,
    ) -> i32;
    fn evp_md_meth_get_input_blocksize(md: *const EVPMD) -> i32;
    fn evp_md_meth_get_result_size(md: *const EVPMD) -> i32;
    fn evp_md_meth_get_app_datasize(md: *const EVPMD) -> i32;
    fn evp_md_meth_get_flags(md: *const EVPMD) -> u64;
    fn evp_md_meth_get_init(md: *const EVPMD) -> unsafe extern "C" fn(*mut EvpMdCtxSt) -> i32;
    fn evp_md_meth_get_update(
        md: *const EVPMD,
    ) -> unsafe extern "C" fn(*mut EvpMdCtxSt, *const (), u64) -> i32;
    fn evp_md_meth_get_final(
        md: *const EVPMD,
    ) -> unsafe extern "C" fn(*mut EvpMdCtxSt, *mut u8) -> i32;
    fn evp_md_meth_get_copy(
        md: *const EVPMD,
    ) -> unsafe extern "C" fn(*mut EvpMdCtxSt, *const EvpMdCtxSt) -> i32;
    fn evp_md_meth_get_cleanup(md: *const EVPMD) -> unsafe extern "C" fn(*mut EvpMdCtxSt) -> i32;
    fn evp_md_meth_get_ctrl(
        md: *const EVPMD,
    ) -> unsafe extern "C" fn(*mut EvpMdCtxSt, i32, i32, *mut ()) -> i32;
    fn evp_cipher_meth_new(cipher_type: i32, block_size: i32, key_len: i32) -> *mut EVPCIPHER;
    fn evp_cipher_meth_dup(cipher: *const EVPCIPHER) -> *mut EVPCIPHER;
    fn evp_cipher_meth_free(cipher: *mut EVPCIPHER) -> ();
    fn evp_cipher_meth_set_iv_length(cipher: *mut EVPCIPHER, iv_len: i32) -> i32;
    fn evp_cipher_meth_set_flags(cipher: *mut EVPCIPHER, flags: u64) -> i32;
    fn evp_cipher_meth_set_impl_ctx_size(cipher: *mut EVPCIPHER, ctx_size: i32) -> i32;
    fn evp_cipher_meth_set_init(
        cipher: *mut EVPCIPHER,
        init: Option<unsafe extern "C" fn(*mut EvpCipherCtxSt, *const u8, *const u8, i32) -> i32>,
    ) -> i32;
    fn evp_cipher_meth_set_do_cipher(
        cipher: *mut EVPCIPHER,
        do_cipher: Option<
            unsafe extern "C" fn(*mut EvpCipherCtxSt, *mut u8, *const u8, u64) -> i32,
        >,
    ) -> i32;
    fn evp_cipher_meth_set_cleanup(
        cipher: *mut EVPCIPHER,
        cleanup: Option<unsafe extern "C" fn(*mut EvpCipherCtxSt) -> i32>,
    ) -> i32;
    fn evp_cipher_meth_set_set_asn1_params(
        cipher: *mut EVPCIPHER,
        set_asn1_parameters: Option<
            unsafe extern "C" fn(*mut EvpCipherCtxSt, *mut Asn1TypeSt) -> i32,
        >,
    ) -> i32;
    fn evp_cipher_meth_set_get_asn1_params(
        cipher: *mut EVPCIPHER,
        get_asn1_parameters: Option<
            unsafe extern "C" fn(*mut EvpCipherCtxSt, *mut Asn1TypeSt) -> i32,
        >,
    ) -> i32;
    fn evp_cipher_meth_set_ctrl(
        cipher: *mut EVPCIPHER,
        ctrl: Option<unsafe extern "C" fn(*mut EvpCipherCtxSt, i32, i32, *mut ()) -> i32>,
    ) -> i32;
    fn evp_cipher_meth_get_init(
        cipher: *const EVPCIPHER,
    ) -> unsafe extern "C" fn(*mut EvpCipherCtxSt, *const u8, *const u8, i32) -> i32;
    fn evp_cipher_meth_get_do_cipher(
        cipher: *const EVPCIPHER,
    ) -> unsafe extern "C" fn(*mut EvpCipherCtxSt, *mut u8, *const u8, u64) -> i32;
    fn evp_cipher_meth_get_cleanup(
        cipher: *const EVPCIPHER,
    ) -> unsafe extern "C" fn(*mut EvpCipherCtxSt) -> i32;
    fn evp_cipher_meth_get_set_asn1_params(
        cipher: *const EVPCIPHER,
    ) -> unsafe extern "C" fn(*mut EvpCipherCtxSt, *mut Asn1TypeSt) -> i32;
    fn evp_cipher_meth_get_get_asn1_params(
        cipher: *const EVPCIPHER,
    ) -> unsafe extern "C" fn(*mut EvpCipherCtxSt, *mut Asn1TypeSt) -> i32;
    fn evp_cipher_meth_get_ctrl(
        cipher: *const EVPCIPHER,
    ) -> unsafe extern "C" fn(*mut EvpCipherCtxSt, i32, i32, *mut ()) -> i32;
    fn evp_md_get_type(md: *const EVPMD) -> i32;
    fn evp_md_get0_name(md: *const EVPMD) -> *const i8;
    fn evp_md_get0_description(md: *const EVPMD) -> *const i8;
    fn evp_md_is_a(md: *const EVPMD, name: *const i8) -> i32;
    fn evp_md_names_do_all(
        md: *const EVPMD,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_md_get0_provider(md: *const EVPMD) -> *const OSSLPROVIDER;
    fn evp_md_get_pkey_type(md: *const EVPMD) -> i32;
    fn evp_md_get_size(md: *const EVPMD) -> i32;
    fn evp_md_get_block_size(md: *const EVPMD) -> i32;
    fn evp_md_get_flags(md: *const EVPMD) -> u64;
    fn evp_md_xof(md: *const EVPMD) -> i32;
    fn evp_md_ctx_get0_md(ctx: *const EVPMDCTX) -> *const EVPMD;
    fn evp_md_ctx_get1_md(ctx: *mut EVPMDCTX) -> *mut EVPMD;
    fn evp_md_ctx_md(ctx: *const EVPMDCTX) -> *const EVPMD;
    fn evp_md_ctx_update_fn(
        ctx: *mut EVPMDCTX,
    ) -> unsafe extern "C" fn(*mut EvpMdCtxSt, *const (), u64) -> i32;
    fn evp_md_ctx_set_update_fn(
        ctx: *mut EVPMDCTX,
        update: Option<unsafe extern "C" fn(*mut EvpMdCtxSt, *const (), u64) -> i32>,
    ) -> ();
    fn evp_md_ctx_get_size_ex(ctx: *const EVPMDCTX) -> i32;
    fn evp_md_ctx_get_pkey_ctx(ctx: *const EVPMDCTX) -> *mut EVPPKEYCTX;
    fn evp_md_ctx_set_pkey_ctx(ctx: *mut EVPMDCTX, pctx: *mut EVPPKEYCTX) -> ();
    fn evp_md_ctx_get0_md_data(ctx: *const EVPMDCTX) -> *mut ();
    fn evp_cipher_get_nid(cipher: *const EVPCIPHER) -> i32;
    fn evp_cipher_get0_name(cipher: *const EVPCIPHER) -> *const i8;
    fn evp_cipher_get0_description(cipher: *const EVPCIPHER) -> *const i8;
    fn evp_cipher_is_a(cipher: *const EVPCIPHER, name: *const i8) -> i32;
    fn evp_cipher_names_do_all(
        cipher: *const EVPCIPHER,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_cipher_get0_provider(cipher: *const EVPCIPHER) -> *const OSSLPROVIDER;
    fn evp_cipher_get_block_size(cipher: *const EVPCIPHER) -> i32;
    fn evp_cipher_impl_ctx_size(cipher: *const EVPCIPHER) -> i32;
    fn evp_cipher_get_key_length(cipher: *const EVPCIPHER) -> i32;
    fn evp_cipher_get_iv_length(cipher: *const EVPCIPHER) -> i32;
    fn evp_cipher_get_flags(cipher: *const EVPCIPHER) -> u64;
    fn evp_cipher_get_mode(cipher: *const EVPCIPHER) -> i32;
    fn evp_cipher_get_type(cipher: *const EVPCIPHER) -> i32;
    fn evp_cipher_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPCIPHER;
    fn evp_cipher_can_pipeline(cipher: *const EVPCIPHER, enc: i32) -> i32;
    fn evp_cipher_up_ref(cipher: *mut EVPCIPHER) -> i32;
    fn evp_cipher_free(cipher: *mut EVPCIPHER) -> ();
    fn evp_cipher_ctx_get0_cipher(ctx: *const EVPCIPHERCTX) -> *const EVPCIPHER;
    fn evp_cipher_ctx_get1_cipher(ctx: *mut EVPCIPHERCTX) -> *mut EVPCIPHER;
    fn evp_cipher_ctx_is_encrypting(ctx: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_get_nid(ctx: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_get_block_size(ctx: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_get_key_length(ctx: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_get_iv_length(ctx: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_get_tag_length(ctx: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_cipher(ctx: *const EVPCIPHERCTX) -> *const EVPCIPHER;
    fn evp_cipher_ctx_iv(ctx: *const EVPCIPHERCTX) -> *const u8;
    fn evp_cipher_ctx_original_iv(ctx: *const EVPCIPHERCTX) -> *const u8;
    fn evp_cipher_ctx_iv_noconst(ctx: *mut EVPCIPHERCTX) -> *mut u8;
    fn evp_cipher_ctx_get_updated_iv(ctx: *mut EVPCIPHERCTX, buf: *mut (), len: u64) -> i32;
    fn evp_cipher_ctx_get_original_iv(ctx: *mut EVPCIPHERCTX, buf: *mut (), len: u64) -> i32;
    fn evp_cipher_ctx_buf_noconst(ctx: *mut EVPCIPHERCTX) -> *mut u8;
    fn evp_cipher_ctx_get_num(ctx: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_set_num(ctx: *mut EVPCIPHERCTX, num: i32) -> i32;
    fn evp_cipher_ctx_dup(in__1: *const EVPCIPHERCTX) -> *mut EVPCIPHERCTX;
    fn evp_cipher_ctx_copy(out: *mut EVPCIPHERCTX, in__1: *const EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_get_app_data(ctx: *const EVPCIPHERCTX) -> *mut ();
    fn evp_cipher_ctx_set_app_data(ctx: *mut EVPCIPHERCTX, data: *mut ()) -> ();
    fn evp_cipher_ctx_get_cipher_data(ctx: *const EVPCIPHERCTX) -> *mut ();
    fn evp_cipher_ctx_set_cipher_data(ctx: *mut EVPCIPHERCTX, cipher_data: *mut ()) -> *mut ();
    fn evp_cipher(c: *mut EVPCIPHERCTX, out: *mut u8, in__1: *const u8, inl: u32) -> i32;
    fn evp_md_get_params(digest: *const EVPMD, params: *mut OSSLPARAM) -> i32;
    fn evp_md_ctx_set_params(ctx: *mut EVPMDCTX, params: *const OSSLPARAM) -> i32;
    fn evp_md_ctx_get_params(ctx: *mut EVPMDCTX, params: *mut OSSLPARAM) -> i32;
    fn evp_md_gettable_params(digest: *const EVPMD) -> *const OSSLPARAM;
    fn evp_md_settable_ctx_params(md: *const EVPMD) -> *const OSSLPARAM;
    fn evp_md_gettable_ctx_params(md: *const EVPMD) -> *const OSSLPARAM;
    fn evp_md_ctx_settable_params(ctx: *mut EVPMDCTX) -> *const OSSLPARAM;
    fn evp_md_ctx_gettable_params(ctx: *mut EVPMDCTX) -> *const OSSLPARAM;
    fn evp_md_ctx_ctrl(ctx: *mut EVPMDCTX, cmd: i32, p1: i32, p2: *mut ()) -> i32;
    fn evp_md_ctx_new() -> *mut EVPMDCTX;
    fn evp_md_ctx_reset(ctx: *mut EVPMDCTX) -> i32;
    fn evp_md_ctx_free(ctx: *mut EVPMDCTX) -> ();
    fn evp_md_ctx_dup(in__1: *const EVPMDCTX) -> *mut EVPMDCTX;
    fn evp_md_ctx_copy_ex(out: *mut EVPMDCTX, in__1: *const EVPMDCTX) -> i32;
    fn evp_md_ctx_set_flags(ctx: *mut EVPMDCTX, flags: i32) -> ();
    fn evp_md_ctx_clear_flags(ctx: *mut EVPMDCTX, flags: i32) -> ();
    fn evp_md_ctx_test_flags(ctx: *const EVPMDCTX, flags: i32) -> i32;
    fn evp_digest_init_ex2(
        ctx: *mut EVPMDCTX,
        type__1: *const EVPMD,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_digest_init_ex(ctx: *mut EVPMDCTX, type__1: *const EVPMD, impl__1: *mut ENGINE) -> i32;
    fn evp_digest_update(ctx: *mut EVPMDCTX, d: *const (), cnt: u64) -> i32;
    fn evp_digest_final_ex(ctx: *mut EVPMDCTX, md: *mut u8, s: *mut u32) -> i32;
    fn evp_digest(
        data: *const (),
        count: u64,
        md: *mut u8,
        size: *mut u32,
        type__1: *const EVPMD,
        impl__1: *mut ENGINE,
    ) -> i32;
    fn evp_q_digest(
        libctx: *mut OSSLLIBCTX,
        name: *const i8,
        propq: *const i8,
        data: *const (),
        datalen: u64,
        md: *mut u8,
        mdlen: *mut u64,
    ) -> i32;
    fn evp_md_ctx_copy(out: *mut EVPMDCTX, in__1: *const EVPMDCTX) -> i32;
    fn evp_digest_init(ctx: *mut EVPMDCTX, type__1: *const EVPMD) -> i32;
    fn evp_digest_final(ctx: *mut EVPMDCTX, md: *mut u8, s: *mut u32) -> i32;
    fn evp_digest_final_xof(ctx: *mut EVPMDCTX, out: *mut u8, outlen: u64) -> i32;
    fn evp_digest_squeeze(ctx: *mut EVPMDCTX, out: *mut u8, outlen: u64) -> i32;
    fn evp_md_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPMD;
    fn evp_md_up_ref(md: *mut EVPMD) -> i32;
    fn evp_md_free(md: *mut EVPMD) -> ();
    fn evp_read_pw_string(buf: *mut i8, length: i32, prompt: *const i8, verify: i32) -> i32;
    fn evp_read_pw_string_min(
        buf: *mut i8,
        minlen: i32,
        maxlen: i32,
        prompt: *const i8,
        verify: i32,
    ) -> i32;
    fn evp_set_pw_prompt(prompt: *const i8) -> ();
    fn evp_get_pw_prompt() -> *mut i8;
    fn evp_bytes_to_key(
        type__1: *const EVPCIPHER,
        md: *const EVPMD,
        salt: *const u8,
        data: *const u8,
        datal: i32,
        count: i32,
        key: *mut u8,
        iv: *mut u8,
    ) -> i32;
    fn evp_cipher_ctx_set_flags(ctx: *mut EVPCIPHERCTX, flags: i32) -> ();
    fn evp_cipher_ctx_clear_flags(ctx: *mut EVPCIPHERCTX, flags: i32) -> ();
    fn evp_cipher_ctx_test_flags(ctx: *const EVPCIPHERCTX, flags: i32) -> i32;
    fn evp_encrypt_init(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        iv: *const u8,
    ) -> i32;
    fn evp_encrypt_init_ex(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        impl__1: *mut ENGINE,
        key: *const u8,
        iv: *const u8,
    ) -> i32;
    fn evp_encrypt_init_ex2(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        iv: *const u8,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_encrypt_update(
        ctx: *mut EVPCIPHERCTX,
        out: *mut u8,
        outl: *mut i32,
        in__1: *const u8,
        inl: i32,
    ) -> i32;
    fn evp_encrypt_final_ex(ctx: *mut EVPCIPHERCTX, out: *mut u8, outl: *mut i32) -> i32;
    fn evp_encrypt_final(ctx: *mut EVPCIPHERCTX, out: *mut u8, outl: *mut i32) -> i32;
    fn evp_decrypt_init(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        iv: *const u8,
    ) -> i32;
    fn evp_decrypt_init_ex(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        impl__1: *mut ENGINE,
        key: *const u8,
        iv: *const u8,
    ) -> i32;
    fn evp_decrypt_init_ex2(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        iv: *const u8,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_decrypt_update(
        ctx: *mut EVPCIPHERCTX,
        out: *mut u8,
        outl: *mut i32,
        in__1: *const u8,
        inl: i32,
    ) -> i32;
    fn evp_decrypt_final(ctx: *mut EVPCIPHERCTX, outm: *mut u8, outl: *mut i32) -> i32;
    fn evp_decrypt_final_ex(ctx: *mut EVPCIPHERCTX, outm: *mut u8, outl: *mut i32) -> i32;
    fn evp_cipher_init(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        iv: *const u8,
        enc: i32,
    ) -> i32;
    fn evp_cipher_init_ex(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        impl__1: *mut ENGINE,
        key: *const u8,
        iv: *const u8,
        enc: i32,
    ) -> i32;
    fn evp_cipher_init_skey(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        skey: *mut EVPSKEY,
        iv: *const u8,
        iv_len: u64,
        enc: i32,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_cipher_init_ex2(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        iv: *const u8,
        enc: i32,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_cipher_update(
        ctx: *mut EVPCIPHERCTX,
        out: *mut u8,
        outl: *mut i32,
        in__1: *const u8,
        inl: i32,
    ) -> i32;
    fn evp_cipher_final(ctx: *mut EVPCIPHERCTX, outm: *mut u8, outl: *mut i32) -> i32;
    fn evp_cipher_pipeline_encrypt_init(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        keylen: u64,
        numpipes: u64,
        iv: *mut *const u8,
        ivlen: u64,
    ) -> i32;
    fn evp_cipher_pipeline_decrypt_init(
        ctx: *mut EVPCIPHERCTX,
        cipher: *const EVPCIPHER,
        key: *const u8,
        keylen: u64,
        numpipes: u64,
        iv: *mut *const u8,
        ivlen: u64,
    ) -> i32;
    fn evp_cipher_pipeline_update(
        ctx: *mut EVPCIPHERCTX,
        out: *mut *mut u8,
        outl: *mut u64,
        outsize: *const u64,
        in__1: *mut *const u8,
        inl: *const u64,
    ) -> i32;
    fn evp_cipher_pipeline_final(
        ctx: *mut EVPCIPHERCTX,
        outm: *mut *mut u8,
        outl: *mut u64,
        outsize: *const u64,
    ) -> i32;
    fn evp_cipher_final_ex(ctx: *mut EVPCIPHERCTX, outm: *mut u8, outl: *mut i32) -> i32;
    fn evp_sign_final(ctx: *mut EVPMDCTX, md: *mut u8, s: *mut u32, pkey: *mut EVPPKEY) -> i32;
    fn evp_sign_final_ex(
        ctx: *mut EVPMDCTX,
        md: *mut u8,
        s: *mut u32,
        pkey: *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn evp_digest_sign(
        ctx: *mut EVPMDCTX,
        sigret: *mut u8,
        siglen: *mut u64,
        tbs: *const u8,
        tbslen: u64,
    ) -> i32;
    fn evp_verify_final(
        ctx: *mut EVPMDCTX,
        sigbuf: *const u8,
        siglen: u32,
        pkey: *mut EVPPKEY,
    ) -> i32;
    fn evp_verify_final_ex(
        ctx: *mut EVPMDCTX,
        sigbuf: *const u8,
        siglen: u32,
        pkey: *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn evp_digest_verify(
        ctx: *mut EVPMDCTX,
        sigret: *const u8,
        siglen: u64,
        tbs: *const u8,
        tbslen: u64,
    ) -> i32;
    fn evp_digest_sign_init_ex(
        ctx: *mut EVPMDCTX,
        pctx: *mut *mut EVPPKEYCTX,
        mdname: *const i8,
        libctx: *mut OSSLLIBCTX,
        props: *const i8,
        pkey: *mut EVPPKEY,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_digest_sign_init(
        ctx: *mut EVPMDCTX,
        pctx: *mut *mut EVPPKEYCTX,
        type__1: *const EVPMD,
        e: *mut ENGINE,
        pkey: *mut EVPPKEY,
    ) -> i32;
    fn evp_digest_sign_update(ctx: *mut EVPMDCTX, data: *const (), dsize: u64) -> i32;
    fn evp_digest_sign_final(ctx: *mut EVPMDCTX, sigret: *mut u8, siglen: *mut u64) -> i32;
    fn evp_digest_verify_init_ex(
        ctx: *mut EVPMDCTX,
        pctx: *mut *mut EVPPKEYCTX,
        mdname: *const i8,
        libctx: *mut OSSLLIBCTX,
        props: *const i8,
        pkey: *mut EVPPKEY,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_digest_verify_init(
        ctx: *mut EVPMDCTX,
        pctx: *mut *mut EVPPKEYCTX,
        type__1: *const EVPMD,
        e: *mut ENGINE,
        pkey: *mut EVPPKEY,
    ) -> i32;
    fn evp_digest_verify_update(ctx: *mut EVPMDCTX, data: *const (), dsize: u64) -> i32;
    fn evp_digest_verify_final(ctx: *mut EVPMDCTX, sig: *const u8, siglen: u64) -> i32;
    fn evp_open_init(
        ctx: *mut EVPCIPHERCTX,
        type__1: *const EVPCIPHER,
        ek: *const u8,
        ekl: i32,
        iv: *const u8,
        priv__1: *mut EVPPKEY,
    ) -> i32;
    fn evp_open_final(ctx: *mut EVPCIPHERCTX, out: *mut u8, outl: *mut i32) -> i32;
    fn evp_seal_init(
        ctx: *mut EVPCIPHERCTX,
        type__1: *const EVPCIPHER,
        ek: *mut *mut u8,
        ekl: *mut i32,
        iv: *mut u8,
        pubk: *mut *mut EVPPKEY,
        npubk: i32,
    ) -> i32;
    fn evp_seal_final(ctx: *mut EVPCIPHERCTX, out: *mut u8, outl: *mut i32) -> i32;
    fn evp_encode_ctx_new() -> *mut EVPENCODECTX;
    fn evp_encode_ctx_free(ctx: *mut EVPENCODECTX) -> ();
    fn evp_encode_ctx_copy(dctx: *mut EVPENCODECTX, sctx: *const EVPENCODECTX) -> i32;
    fn evp_encode_ctx_num(ctx: *mut EVPENCODECTX) -> i32;
    fn evp_encode_init(ctx: *mut EVPENCODECTX) -> ();
    fn evp_encode_update(
        ctx: *mut EVPENCODECTX,
        out: *mut u8,
        outl: *mut i32,
        in__1: *const u8,
        inl: i32,
    ) -> i32;
    fn evp_encode_final(ctx: *mut EVPENCODECTX, out: *mut u8, outl: *mut i32) -> ();
    fn evp_encode_block(t: *mut u8, f: *const u8, n: i32) -> i32;
    fn evp_decode_init(ctx: *mut EVPENCODECTX) -> ();
    fn evp_decode_update(
        ctx: *mut EVPENCODECTX,
        out: *mut u8,
        outl: *mut i32,
        in__1: *const u8,
        inl: i32,
    ) -> i32;
    fn evp_decode_final(ctx: *mut EVPENCODECTX, out: *mut u8, outl: *mut i32) -> i32;
    fn evp_decode_block(t: *mut u8, f: *const u8, n: i32) -> i32;
    fn evp_cipher_ctx_new() -> *mut EVPCIPHERCTX;
    fn evp_cipher_ctx_reset(c: *mut EVPCIPHERCTX) -> i32;
    fn evp_cipher_ctx_free(c: *mut EVPCIPHERCTX) -> ();
    fn evp_cipher_ctx_set_key_length(x: *mut EVPCIPHERCTX, keylen: i32) -> i32;
    fn evp_cipher_ctx_set_padding(c: *mut EVPCIPHERCTX, pad: i32) -> i32;
    fn evp_cipher_ctx_ctrl(ctx: *mut EVPCIPHERCTX, type__1: i32, arg: i32, ptr: *mut ()) -> i32;
    fn evp_cipher_ctx_rand_key(ctx: *mut EVPCIPHERCTX, key: *mut u8) -> i32;
    fn evp_cipher_get_params(cipher: *mut EVPCIPHER, params: *mut OSSLPARAM) -> i32;
    fn evp_cipher_ctx_set_params(ctx: *mut EVPCIPHERCTX, params: *const OSSLPARAM) -> i32;
    fn evp_cipher_ctx_get_params(ctx: *mut EVPCIPHERCTX, params: *mut OSSLPARAM) -> i32;
    fn evp_cipher_gettable_params(cipher: *const EVPCIPHER) -> *const OSSLPARAM;
    fn evp_cipher_settable_ctx_params(cipher: *const EVPCIPHER) -> *const OSSLPARAM;
    fn evp_cipher_gettable_ctx_params(cipher: *const EVPCIPHER) -> *const OSSLPARAM;
    fn evp_cipher_ctx_settable_params(ctx: *mut EVPCIPHERCTX) -> *const OSSLPARAM;
    fn evp_cipher_ctx_gettable_params(ctx: *mut EVPCIPHERCTX) -> *const OSSLPARAM;
    fn evp_cipher_ctx_set_algor_params(ctx: *mut EVPCIPHERCTX, alg: *const X509ALGOR) -> i32;
    fn evp_cipher_ctx_get_algor_params(ctx: *mut EVPCIPHERCTX, alg: *mut X509ALGOR) -> i32;
    fn evp_cipher_ctx_get_algor(ctx: *mut EVPCIPHERCTX, alg: *mut *mut X509ALGOR) -> i32;
    fn bio_f_md() -> *const BIOMETHOD;
    fn bio_f_base64() -> *const BIOMETHOD;
    fn bio_f_cipher() -> *const BIOMETHOD;
    fn bio_f_reliable() -> *const BIOMETHOD;
    fn bio_set_cipher(
        b: *mut BIO,
        c: *const EVPCIPHER,
        k: *const u8,
        i: *const u8,
        enc: i32,
    ) -> i32;
    fn evp_md_null() -> *const EVPMD;
    fn evp_md4() -> *const EVPMD;
    fn evp_md5() -> *const EVPMD;
    fn evp_md5_sha1() -> *const EVPMD;
    fn evp_blake2b512() -> *const EVPMD;
    fn evp_blake2s256() -> *const EVPMD;
    fn evp_sha1() -> *const EVPMD;
    fn evp_sha224() -> *const EVPMD;
    fn evp_sha256() -> *const EVPMD;
    fn evp_sha384() -> *const EVPMD;
    fn evp_sha512() -> *const EVPMD;
    fn evp_sha512_224() -> *const EVPMD;
    fn evp_sha512_256() -> *const EVPMD;
    fn evp_sha3_224() -> *const EVPMD;
    fn evp_sha3_256() -> *const EVPMD;
    fn evp_sha3_384() -> *const EVPMD;
    fn evp_sha3_512() -> *const EVPMD;
    fn evp_shake128() -> *const EVPMD;
    fn evp_shake256() -> *const EVPMD;
    fn evp_mdc2() -> *const EVPMD;
    fn evp_ripemd160() -> *const EVPMD;
    fn evp_whirlpool() -> *const EVPMD;
    fn evp_sm3() -> *const EVPMD;
    fn evp_enc_null() -> *const EVPCIPHER;
    fn evp_des_ecb() -> *const EVPCIPHER;
    fn evp_des_ede() -> *const EVPCIPHER;
    fn evp_des_ede3() -> *const EVPCIPHER;
    fn evp_des_ede_ecb() -> *const EVPCIPHER;
    fn evp_des_ede3_ecb() -> *const EVPCIPHER;
    fn evp_des_cfb64() -> *const EVPCIPHER;
    fn evp_des_cfb1() -> *const EVPCIPHER;
    fn evp_des_cfb8() -> *const EVPCIPHER;
    fn evp_des_ede_cfb64() -> *const EVPCIPHER;
    fn evp_des_ede3_cfb64() -> *const EVPCIPHER;
    fn evp_des_ede3_cfb1() -> *const EVPCIPHER;
    fn evp_des_ede3_cfb8() -> *const EVPCIPHER;
    fn evp_des_ofb() -> *const EVPCIPHER;
    fn evp_des_ede_ofb() -> *const EVPCIPHER;
    fn evp_des_ede3_ofb() -> *const EVPCIPHER;
    fn evp_des_cbc() -> *const EVPCIPHER;
    fn evp_des_ede_cbc() -> *const EVPCIPHER;
    fn evp_des_ede3_cbc() -> *const EVPCIPHER;
    fn evp_desx_cbc() -> *const EVPCIPHER;
    fn evp_des_ede3_wrap() -> *const EVPCIPHER;
    fn evp_rc4() -> *const EVPCIPHER;
    fn evp_rc4_40() -> *const EVPCIPHER;
    fn evp_rc4_hmac_md5() -> *const EVPCIPHER;
    fn evp_idea_ecb() -> *const EVPCIPHER;
    fn evp_idea_cfb64() -> *const EVPCIPHER;
    fn evp_idea_ofb() -> *const EVPCIPHER;
    fn evp_idea_cbc() -> *const EVPCIPHER;
    fn evp_rc2_ecb() -> *const EVPCIPHER;
    fn evp_rc2_cbc() -> *const EVPCIPHER;
    fn evp_rc2_40_cbc() -> *const EVPCIPHER;
    fn evp_rc2_64_cbc() -> *const EVPCIPHER;
    fn evp_rc2_cfb64() -> *const EVPCIPHER;
    fn evp_rc2_ofb() -> *const EVPCIPHER;
    fn evp_bf_ecb() -> *const EVPCIPHER;
    fn evp_bf_cbc() -> *const EVPCIPHER;
    fn evp_bf_cfb64() -> *const EVPCIPHER;
    fn evp_bf_ofb() -> *const EVPCIPHER;
    fn evp_cast5_ecb() -> *const EVPCIPHER;
    fn evp_cast5_cbc() -> *const EVPCIPHER;
    fn evp_cast5_cfb64() -> *const EVPCIPHER;
    fn evp_cast5_ofb() -> *const EVPCIPHER;
    fn evp_aes_128_ecb() -> *const EVPCIPHER;
    fn evp_aes_128_cbc() -> *const EVPCIPHER;
    fn evp_aes_128_cfb1() -> *const EVPCIPHER;
    fn evp_aes_128_cfb8() -> *const EVPCIPHER;
    fn evp_aes_128_cfb128() -> *const EVPCIPHER;
    fn evp_aes_128_ofb() -> *const EVPCIPHER;
    fn evp_aes_128_ctr() -> *const EVPCIPHER;
    fn evp_aes_128_ccm() -> *const EVPCIPHER;
    fn evp_aes_128_gcm() -> *const EVPCIPHER;
    fn evp_aes_128_xts() -> *const EVPCIPHER;
    fn evp_aes_128_wrap() -> *const EVPCIPHER;
    fn evp_aes_128_wrap_pad() -> *const EVPCIPHER;
    fn evp_aes_128_ocb() -> *const EVPCIPHER;
    fn evp_aes_192_ecb() -> *const EVPCIPHER;
    fn evp_aes_192_cbc() -> *const EVPCIPHER;
    fn evp_aes_192_cfb1() -> *const EVPCIPHER;
    fn evp_aes_192_cfb8() -> *const EVPCIPHER;
    fn evp_aes_192_cfb128() -> *const EVPCIPHER;
    fn evp_aes_192_ofb() -> *const EVPCIPHER;
    fn evp_aes_192_ctr() -> *const EVPCIPHER;
    fn evp_aes_192_ccm() -> *const EVPCIPHER;
    fn evp_aes_192_gcm() -> *const EVPCIPHER;
    fn evp_aes_192_wrap() -> *const EVPCIPHER;
    fn evp_aes_192_wrap_pad() -> *const EVPCIPHER;
    fn evp_aes_192_ocb() -> *const EVPCIPHER;
    fn evp_aes_256_ecb() -> *const EVPCIPHER;
    fn evp_aes_256_cbc() -> *const EVPCIPHER;
    fn evp_aes_256_cfb1() -> *const EVPCIPHER;
    fn evp_aes_256_cfb8() -> *const EVPCIPHER;
    fn evp_aes_256_cfb128() -> *const EVPCIPHER;
    fn evp_aes_256_ofb() -> *const EVPCIPHER;
    fn evp_aes_256_ctr() -> *const EVPCIPHER;
    fn evp_aes_256_ccm() -> *const EVPCIPHER;
    fn evp_aes_256_gcm() -> *const EVPCIPHER;
    fn evp_aes_256_xts() -> *const EVPCIPHER;
    fn evp_aes_256_wrap() -> *const EVPCIPHER;
    fn evp_aes_256_wrap_pad() -> *const EVPCIPHER;
    fn evp_aes_256_ocb() -> *const EVPCIPHER;
    fn evp_aes_128_cbc_hmac_sha1() -> *const EVPCIPHER;
    fn evp_aes_256_cbc_hmac_sha1() -> *const EVPCIPHER;
    fn evp_aes_128_cbc_hmac_sha256() -> *const EVPCIPHER;
    fn evp_aes_256_cbc_hmac_sha256() -> *const EVPCIPHER;
    fn evp_aria_128_ecb() -> *const EVPCIPHER;
    fn evp_aria_128_cbc() -> *const EVPCIPHER;
    fn evp_aria_128_cfb1() -> *const EVPCIPHER;
    fn evp_aria_128_cfb8() -> *const EVPCIPHER;
    fn evp_aria_128_cfb128() -> *const EVPCIPHER;
    fn evp_aria_128_ctr() -> *const EVPCIPHER;
    fn evp_aria_128_ofb() -> *const EVPCIPHER;
    fn evp_aria_128_gcm() -> *const EVPCIPHER;
    fn evp_aria_128_ccm() -> *const EVPCIPHER;
    fn evp_aria_192_ecb() -> *const EVPCIPHER;
    fn evp_aria_192_cbc() -> *const EVPCIPHER;
    fn evp_aria_192_cfb1() -> *const EVPCIPHER;
    fn evp_aria_192_cfb8() -> *const EVPCIPHER;
    fn evp_aria_192_cfb128() -> *const EVPCIPHER;
    fn evp_aria_192_ctr() -> *const EVPCIPHER;
    fn evp_aria_192_ofb() -> *const EVPCIPHER;
    fn evp_aria_192_gcm() -> *const EVPCIPHER;
    fn evp_aria_192_ccm() -> *const EVPCIPHER;
    fn evp_aria_256_ecb() -> *const EVPCIPHER;
    fn evp_aria_256_cbc() -> *const EVPCIPHER;
    fn evp_aria_256_cfb1() -> *const EVPCIPHER;
    fn evp_aria_256_cfb8() -> *const EVPCIPHER;
    fn evp_aria_256_cfb128() -> *const EVPCIPHER;
    fn evp_aria_256_ctr() -> *const EVPCIPHER;
    fn evp_aria_256_ofb() -> *const EVPCIPHER;
    fn evp_aria_256_gcm() -> *const EVPCIPHER;
    fn evp_aria_256_ccm() -> *const EVPCIPHER;
    fn evp_camellia_128_ecb() -> *const EVPCIPHER;
    fn evp_camellia_128_cbc() -> *const EVPCIPHER;
    fn evp_camellia_128_cfb1() -> *const EVPCIPHER;
    fn evp_camellia_128_cfb8() -> *const EVPCIPHER;
    fn evp_camellia_128_cfb128() -> *const EVPCIPHER;
    fn evp_camellia_128_ofb() -> *const EVPCIPHER;
    fn evp_camellia_128_ctr() -> *const EVPCIPHER;
    fn evp_camellia_192_ecb() -> *const EVPCIPHER;
    fn evp_camellia_192_cbc() -> *const EVPCIPHER;
    fn evp_camellia_192_cfb1() -> *const EVPCIPHER;
    fn evp_camellia_192_cfb8() -> *const EVPCIPHER;
    fn evp_camellia_192_cfb128() -> *const EVPCIPHER;
    fn evp_camellia_192_ofb() -> *const EVPCIPHER;
    fn evp_camellia_192_ctr() -> *const EVPCIPHER;
    fn evp_camellia_256_ecb() -> *const EVPCIPHER;
    fn evp_camellia_256_cbc() -> *const EVPCIPHER;
    fn evp_camellia_256_cfb1() -> *const EVPCIPHER;
    fn evp_camellia_256_cfb8() -> *const EVPCIPHER;
    fn evp_camellia_256_cfb128() -> *const EVPCIPHER;
    fn evp_camellia_256_ofb() -> *const EVPCIPHER;
    fn evp_camellia_256_ctr() -> *const EVPCIPHER;
    fn evp_chacha20() -> *const EVPCIPHER;
    fn evp_chacha20_poly1305() -> *const EVPCIPHER;
    fn evp_seed_ecb() -> *const EVPCIPHER;
    fn evp_seed_cbc() -> *const EVPCIPHER;
    fn evp_seed_cfb128() -> *const EVPCIPHER;
    fn evp_seed_ofb() -> *const EVPCIPHER;
    fn evp_sm4_ecb() -> *const EVPCIPHER;
    fn evp_sm4_cbc() -> *const EVPCIPHER;
    fn evp_sm4_cfb128() -> *const EVPCIPHER;
    fn evp_sm4_ofb() -> *const EVPCIPHER;
    fn evp_sm4_ctr() -> *const EVPCIPHER;
    fn evp_add_cipher(cipher: *const EVPCIPHER) -> i32;
    fn evp_add_digest(digest: *const EVPMD) -> i32;
    fn evp_get_cipherbyname(name: *const i8) -> *const EVPCIPHER;
    fn evp_get_digestbyname(name: *const i8) -> *const EVPMD;
    fn evp_cipher_do_all(
        fn__1: Option<
            unsafe extern "C" fn(*const EvpCipherSt, *const i8, *const i8, *mut ()) -> (),
        >,
        arg: *mut (),
    ) -> ();
    fn evp_cipher_do_all_sorted(
        fn__1: Option<
            unsafe extern "C" fn(*const EvpCipherSt, *const i8, *const i8, *mut ()) -> (),
        >,
        arg: *mut (),
    ) -> ();
    fn evp_cipher_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpCipherSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_md_do_all(
        fn__1: Option<unsafe extern "C" fn(*const EvpMdSt, *const i8, *const i8, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_md_do_all_sorted(
        fn__1: Option<unsafe extern "C" fn(*const EvpMdSt, *const i8, *const i8, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_md_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpMdSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_mac_fetch(
        libctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPMAC;
    fn evp_mac_up_ref(mac: *mut EVPMAC) -> i32;
    fn evp_mac_free(mac: *mut EVPMAC) -> ();
    fn evp_mac_get0_name(mac: *const EVPMAC) -> *const i8;
    fn evp_mac_get0_description(mac: *const EVPMAC) -> *const i8;
    fn evp_mac_is_a(mac: *const EVPMAC, name: *const i8) -> i32;
    fn evp_mac_get0_provider(mac: *const EVPMAC) -> *const OSSLPROVIDER;
    fn evp_mac_get_params(mac: *mut EVPMAC, params: *mut OSSLPARAM) -> i32;
    fn evp_mac_ctx_new(mac: *mut EVPMAC) -> *mut EVPMACCTX;
    fn evp_mac_ctx_free(ctx: *mut EVPMACCTX) -> ();
    fn evp_mac_ctx_dup(src: *const EVPMACCTX) -> *mut EVPMACCTX;
    fn evp_mac_ctx_get0_mac(ctx: *mut EVPMACCTX) -> *mut EVPMAC;
    fn evp_mac_ctx_get_params(ctx: *mut EVPMACCTX, params: *mut OSSLPARAM) -> i32;
    fn evp_mac_ctx_set_params(ctx: *mut EVPMACCTX, params: *const OSSLPARAM) -> i32;
    fn evp_mac_ctx_get_mac_size(ctx: *mut EVPMACCTX) -> u64;
    fn evp_mac_ctx_get_block_size(ctx: *mut EVPMACCTX) -> u64;
    fn evp_q_mac(
        libctx: *mut OSSLLIBCTX,
        name: *const i8,
        propq: *const i8,
        subalg: *const i8,
        params: *const OSSLPARAM,
        key: *const (),
        keylen: u64,
        data: *const u8,
        datalen: u64,
        out: *mut u8,
        outsize: u64,
        outlen: *mut u64,
    ) -> *mut u8;
    fn evp_mac_init(
        ctx: *mut EVPMACCTX,
        key: *const u8,
        keylen: u64,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_mac_init_skey(ctx: *mut EVPMACCTX, skey: *mut EVPSKEY, params: *const OSSLPARAM) -> i32;
    fn evp_mac_update(ctx: *mut EVPMACCTX, data: *const u8, datalen: u64) -> i32;
    fn evp_mac_final(ctx: *mut EVPMACCTX, out: *mut u8, outl: *mut u64, outsize: u64) -> i32;
    fn evp_mac_final_xof(ctx: *mut EVPMACCTX, out: *mut u8, outsize: u64) -> i32;
    fn evp_mac_gettable_params(mac: *const EVPMAC) -> *const OSSLPARAM;
    fn evp_mac_gettable_ctx_params(mac: *const EVPMAC) -> *const OSSLPARAM;
    fn evp_mac_settable_ctx_params(mac: *const EVPMAC) -> *const OSSLPARAM;
    fn evp_mac_ctx_gettable_params(ctx: *mut EVPMACCTX) -> *const OSSLPARAM;
    fn evp_mac_ctx_settable_params(ctx: *mut EVPMACCTX) -> *const OSSLPARAM;
    fn evp_mac_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpMacSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_mac_names_do_all(
        mac: *const EVPMAC,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_rand_fetch(
        libctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPRAND;
    fn evp_rand_up_ref(rand: *mut EVPRAND) -> i32;
    fn evp_rand_free(rand: *mut EVPRAND) -> ();
    fn evp_rand_get0_name(rand: *const EVPRAND) -> *const i8;
    fn evp_rand_get0_description(md: *const EVPRAND) -> *const i8;
    fn evp_rand_is_a(rand: *const EVPRAND, name: *const i8) -> i32;
    fn evp_rand_get0_provider(rand: *const EVPRAND) -> *const OSSLPROVIDER;
    fn evp_rand_get_params(rand: *mut EVPRAND, params: *mut OSSLPARAM) -> i32;
    fn evp_rand_ctx_new(rand: *mut EVPRAND, parent: *mut EVPRANDCTX) -> *mut EVPRANDCTX;
    fn evp_rand_ctx_up_ref(ctx: *mut EVPRANDCTX) -> i32;
    fn evp_rand_ctx_free(ctx: *mut EVPRANDCTX) -> ();
    fn evp_rand_ctx_get0_rand(ctx: *mut EVPRANDCTX) -> *mut EVPRAND;
    fn evp_rand_ctx_get_params(ctx: *mut EVPRANDCTX, params: *mut OSSLPARAM) -> i32;
    fn evp_rand_ctx_set_params(ctx: *mut EVPRANDCTX, params: *const OSSLPARAM) -> i32;
    fn evp_rand_gettable_params(rand: *const EVPRAND) -> *const OSSLPARAM;
    fn evp_rand_gettable_ctx_params(rand: *const EVPRAND) -> *const OSSLPARAM;
    fn evp_rand_settable_ctx_params(rand: *const EVPRAND) -> *const OSSLPARAM;
    fn evp_rand_ctx_gettable_params(ctx: *mut EVPRANDCTX) -> *const OSSLPARAM;
    fn evp_rand_ctx_settable_params(ctx: *mut EVPRANDCTX) -> *const OSSLPARAM;
    fn evp_rand_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpRandSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_rand_names_do_all(
        rand: *const EVPRAND,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_rand_instantiate(
        ctx: *mut EVPRANDCTX,
        strength: u32,
        prediction_resistance: i32,
        pstr: *const u8,
        pstr_len: u64,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_rand_uninstantiate(ctx: *mut EVPRANDCTX) -> i32;
    fn evp_rand_generate(
        ctx: *mut EVPRANDCTX,
        out: *mut u8,
        outlen: u64,
        strength: u32,
        prediction_resistance: i32,
        addin: *const u8,
        addin_len: u64,
    ) -> i32;
    fn evp_rand_reseed(
        ctx: *mut EVPRANDCTX,
        prediction_resistance: i32,
        ent: *const u8,
        ent_len: u64,
        addin: *const u8,
        addin_len: u64,
    ) -> i32;
    fn evp_rand_nonce(ctx: *mut EVPRANDCTX, out: *mut u8, outlen: u64) -> i32;
    fn evp_rand_enable_locking(ctx: *mut EVPRANDCTX) -> i32;
    fn evp_rand_verify_zeroization(ctx: *mut EVPRANDCTX) -> i32;
    fn evp_rand_get_strength(ctx: *mut EVPRANDCTX) -> u32;
    fn evp_rand_get_state(ctx: *mut EVPRANDCTX) -> i32;
    fn evp_pkey_decrypt_old(
        dec_key: *mut u8,
        enc_key: *const u8,
        enc_key_len: i32,
        private_key: *mut EVPPKEY,
    ) -> i32;
    fn evp_pkey_encrypt_old(
        enc_key: *mut u8,
        key: *const u8,
        key_len: i32,
        pub_key: *mut EVPPKEY,
    ) -> i32;
    fn evp_pkey_is_a(pkey: *const EVPPKEY, name: *const i8) -> i32;
    fn evp_pkey_type_names_do_all(
        pkey: *const EVPPKEY,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_pkey_type(type__1: i32) -> i32;
    fn evp_pkey_get_id(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_get_base_id(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_get_bits(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_get_security_bits(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_get_security_category(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_get_size(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_can_sign(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_set_type(pkey: *mut EVPPKEY, type__1: i32) -> i32;
    fn evp_pkey_set_type_str(pkey: *mut EVPPKEY, str: *const i8, len: i32) -> i32;
    fn evp_pkey_set_type_by_keymgmt(pkey: *mut EVPPKEY, keymgmt: *mut EVPKEYMGMT) -> i32;
    fn evp_pkey_set1_engine(pkey: *mut EVPPKEY, e: *mut ENGINE) -> i32;
    fn evp_pkey_get0_engine(pkey: *const EVPPKEY) -> *mut ENGINE;
    fn evp_pkey_assign(pkey: *mut EVPPKEY, type__1: i32, key: *mut ()) -> i32;
    fn evp_pkey_get0(pkey: *const EVPPKEY) -> *mut ();
    fn evp_pkey_get0_hmac(pkey: *const EVPPKEY, len: *mut u64) -> *const u8;
    fn evp_pkey_get0_poly1305(pkey: *const EVPPKEY, len: *mut u64) -> *const u8;
    fn evp_pkey_get0_siphash(pkey: *const EVPPKEY, len: *mut u64) -> *const u8;
    fn evp_pkey_set1_rsa(pkey: *mut EVPPKEY, key: *mut RsaSt) -> i32;
    fn evp_pkey_get0_rsa(pkey: *const EVPPKEY) -> *const RsaSt;
    fn evp_pkey_get1_rsa(pkey: *mut EVPPKEY) -> *mut RsaSt;
    fn evp_pkey_set1_dsa(pkey: *mut EVPPKEY, key: *mut DsaSt) -> i32;
    fn evp_pkey_get0_dsa(pkey: *const EVPPKEY) -> *const DsaSt;
    fn evp_pkey_get1_dsa(pkey: *mut EVPPKEY) -> *mut DsaSt;
    fn evp_pkey_set1_dh(pkey: *mut EVPPKEY, key: *mut DhSt) -> i32;
    fn evp_pkey_get0_dh(pkey: *const EVPPKEY) -> *const DhSt;
    fn evp_pkey_get1_dh(pkey: *mut EVPPKEY) -> *mut DhSt;
    fn evp_pkey_set1_ec_key(pkey: *mut EVPPKEY, key: *mut EcKeySt) -> i32;
    fn evp_pkey_get0_ec_key(pkey: *const EVPPKEY) -> *const EcKeySt;
    fn evp_pkey_get1_ec_key(pkey: *mut EVPPKEY) -> *mut EcKeySt;
    fn evp_pkey_new() -> *mut EVPPKEY;
    fn evp_pkey_up_ref(pkey: *mut EVPPKEY) -> i32;
    fn evp_pkey_dup(pkey: *mut EVPPKEY) -> *mut EVPPKEY;
    fn evp_pkey_free(pkey: *mut EVPPKEY) -> ();
    fn evp_pkey_get0_description(pkey: *const EVPPKEY) -> *const i8;
    fn evp_pkey_get0_provider(key: *const EVPPKEY) -> *const OSSLPROVIDER;
    fn d2i_public_key(
        type__1: i32,
        a: *mut *mut EVPPKEY,
        pp: *mut *const u8,
        length: i64,
    ) -> *mut EVPPKEY;
    fn i2d_public_key(a: *const EVPPKEY, pp: *mut *mut u8) -> i32;
    fn d2i_private_key_ex(
        type__1: i32,
        a: *mut *mut EVPPKEY,
        pp: *mut *const u8,
        length: i64,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn d2i_private_key(
        type__1: i32,
        a: *mut *mut EVPPKEY,
        pp: *mut *const u8,
        length: i64,
    ) -> *mut EVPPKEY;
    fn d2i_auto_private_key_ex(
        a: *mut *mut EVPPKEY,
        pp: *mut *const u8,
        length: i64,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn d2i_auto_private_key(a: *mut *mut EVPPKEY, pp: *mut *const u8, length: i64) -> *mut EVPPKEY;
    fn i2d_private_key(a: *const EVPPKEY, pp: *mut *mut u8) -> i32;
    fn i2d_pkcs8_private_key(a: *const EVPPKEY, pp: *mut *mut u8) -> i32;
    fn i2d_key_params(a: *const EVPPKEY, pp: *mut *mut u8) -> i32;
    fn d2i_key_params(
        type__1: i32,
        a: *mut *mut EVPPKEY,
        pp: *mut *const u8,
        length: i64,
    ) -> *mut EVPPKEY;
    fn i2d_key_params_bio(bp: *mut BIO, pkey: *const EVPPKEY) -> i32;
    fn d2i_key_params_bio(type__1: i32, a: *mut *mut EVPPKEY, in__1: *mut BIO) -> *mut EVPPKEY;
    fn evp_pkey_copy_parameters(to: *mut EVPPKEY, from: *const EVPPKEY) -> i32;
    fn evp_pkey_missing_parameters(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_save_parameters(pkey: *mut EVPPKEY, mode: i32) -> i32;
    fn evp_pkey_parameters_eq(a: *const EVPPKEY, b: *const EVPPKEY) -> i32;
    fn evp_pkey_eq(a: *const EVPPKEY, b: *const EVPPKEY) -> i32;
    fn evp_pkey_cmp_parameters(a: *const EVPPKEY, b: *const EVPPKEY) -> i32;
    fn evp_pkey_cmp(a: *const EVPPKEY, b: *const EVPPKEY) -> i32;
    fn evp_pkey_print_public(
        out: *mut BIO,
        pkey: *const EVPPKEY,
        indent: i32,
        pctx: *mut ASN1PCTX,
    ) -> i32;
    fn evp_pkey_print_private(
        out: *mut BIO,
        pkey: *const EVPPKEY,
        indent: i32,
        pctx: *mut ASN1PCTX,
    ) -> i32;
    fn evp_pkey_print_params(
        out: *mut BIO,
        pkey: *const EVPPKEY,
        indent: i32,
        pctx: *mut ASN1PCTX,
    ) -> i32;
    fn evp_pkey_print_public_fp(
        fp: *mut FILE,
        pkey: *const EVPPKEY,
        indent: i32,
        pctx: *mut ASN1PCTX,
    ) -> i32;
    fn evp_pkey_print_private_fp(
        fp: *mut FILE,
        pkey: *const EVPPKEY,
        indent: i32,
        pctx: *mut ASN1PCTX,
    ) -> i32;
    fn evp_pkey_print_params_fp(
        fp: *mut FILE,
        pkey: *const EVPPKEY,
        indent: i32,
        pctx: *mut ASN1PCTX,
    ) -> i32;
    fn evp_pkey_get_default_digest_nid(pkey: *mut EVPPKEY, pnid: *mut i32) -> i32;
    fn evp_pkey_get_default_digest_name(pkey: *mut EVPPKEY, mdname: *mut i8, mdname_sz: u64)
        -> i32;
    fn evp_pkey_digestsign_supports_digest(
        pkey: *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        name: *const i8,
        propq: *const i8,
    ) -> i32;
    fn evp_pkey_set1_encoded_public_key(pkey: *mut EVPPKEY, pub__1: *const u8, publen: u64) -> i32;
    fn evp_pkey_get1_encoded_public_key(pkey: *mut EVPPKEY, ppub: *mut *mut u8) -> u64;
    fn evp_cipher_param_to_asn1(c: *mut EVPCIPHERCTX, type__1: *mut ASN1TYPE) -> i32;
    fn evp_cipher_asn1_to_param(c: *mut EVPCIPHERCTX, type__1: *mut ASN1TYPE) -> i32;
    fn evp_cipher_set_asn1_iv(c: *mut EVPCIPHERCTX, type__1: *mut ASN1TYPE) -> i32;
    fn evp_cipher_get_asn1_iv(c: *mut EVPCIPHERCTX, type__1: *mut ASN1TYPE) -> i32;
    fn pkcs5_pbe_keyivgen(
        ctx: *mut EVPCIPHERCTX,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        cipher: *const EVPCIPHER,
        md: *const EVPMD,
        en_de: i32,
    ) -> i32;
    fn pkcs5_pbe_keyivgen_ex(
        cctx: *mut EVPCIPHERCTX,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        cipher: *const EVPCIPHER,
        md: *const EVPMD,
        en_de: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn pkcs5_pbkdf2_hmac_sha1(
        pass: *const i8,
        passlen: i32,
        salt: *const u8,
        saltlen: i32,
        iter: i32,
        keylen: i32,
        out: *mut u8,
    ) -> i32;
    fn pkcs5_pbkdf2_hmac(
        pass: *const i8,
        passlen: i32,
        salt: *const u8,
        saltlen: i32,
        iter: i32,
        digest: *const EVPMD,
        keylen: i32,
        out: *mut u8,
    ) -> i32;
    fn pkcs5_v2_pbe_keyivgen(
        ctx: *mut EVPCIPHERCTX,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        cipher: *const EVPCIPHER,
        md: *const EVPMD,
        en_de: i32,
    ) -> i32;
    fn pkcs5_v2_pbe_keyivgen_ex(
        ctx: *mut EVPCIPHERCTX,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        cipher: *const EVPCIPHER,
        md: *const EVPMD,
        en_de: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn evp_pbe_scrypt(
        pass: *const i8,
        passlen: u64,
        salt: *const u8,
        saltlen: u64,
        n_1: u64,
        r: u64,
        p: u64,
        maxmem: u64,
        key: *mut u8,
        keylen: u64,
    ) -> i32;
    fn evp_pbe_scrypt_ex(
        pass: *const i8,
        passlen: u64,
        salt: *const u8,
        saltlen: u64,
        n_1: u64,
        r: u64,
        p: u64,
        maxmem: u64,
        key: *mut u8,
        keylen: u64,
        ctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn pkcs5_v2_scrypt_keyivgen(
        ctx: *mut EVPCIPHERCTX,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        c: *const EVPCIPHER,
        md: *const EVPMD,
        en_de: i32,
    ) -> i32;
    fn pkcs5_v2_scrypt_keyivgen_ex(
        ctx: *mut EVPCIPHERCTX,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        c: *const EVPCIPHER,
        md: *const EVPMD,
        en_de: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn pkcs5_pbe_add() -> ();
    fn evp_pbe_cipher_init(
        pbe_obj: *mut ASN1OBJECT,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        ctx: *mut EVPCIPHERCTX,
        en_de: i32,
    ) -> i32;
    fn evp_pbe_cipher_init_ex(
        pbe_obj: *mut ASN1OBJECT,
        pass: *const i8,
        passlen: i32,
        param: *mut ASN1TYPE,
        ctx: *mut EVPCIPHERCTX,
        en_de: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn evp_pbe_alg_add_type(
        pbe_type: i32,
        pbe_nid: i32,
        cipher_nid: i32,
        md_nid: i32,
        keygen: Option<
            unsafe extern "C" fn(
                *mut EvpCipherCtxSt,
                *const i8,
                i32,
                *mut Asn1TypeSt,
                *const EvpCipherSt,
                *const EvpMdSt,
                i32,
            ) -> i32,
        >,
    ) -> i32;
    fn evp_pbe_alg_add(
        nid: i32,
        cipher: *const EVPCIPHER,
        md: *const EVPMD,
        keygen: Option<
            unsafe extern "C" fn(
                *mut EvpCipherCtxSt,
                *const i8,
                i32,
                *mut Asn1TypeSt,
                *const EvpCipherSt,
                *const EvpMdSt,
                i32,
            ) -> i32,
        >,
    ) -> i32;
    fn evp_pbe_find(
        type__1: i32,
        pbe_nid: i32,
        pcnid: *mut i32,
        pmnid: *mut i32,
        pkeygen: *mut unsafe extern "C" fn(
            *mut EvpCipherCtxSt,
            *const i8,
            i32,
            *mut Asn1TypeSt,
            *const EvpCipherSt,
            *const EvpMdSt,
            i32,
        ) -> i32,
    ) -> i32;
    fn evp_pbe_find_ex(
        type__1: i32,
        pbe_nid: i32,
        pcnid: *mut i32,
        pmnid: *mut i32,
        pkeygen: *mut unsafe extern "C" fn(
            *mut EvpCipherCtxSt,
            *const i8,
            i32,
            *mut Asn1TypeSt,
            *const EvpCipherSt,
            *const EvpMdSt,
            i32,
        ) -> i32,
        pkeygen_ex: *mut unsafe extern "C" fn(
            *mut EvpCipherCtxSt,
            *const i8,
            i32,
            *mut Asn1TypeSt,
            *const EvpCipherSt,
            *const EvpMdSt,
            i32,
            *mut OsslLibCtxSt,
            *const i8,
        ) -> i32,
    ) -> i32;
    fn evp_pbe_cleanup() -> ();
    fn evp_pbe_get(ptype: *mut i32, ppbe_nid: *mut i32, num: u64) -> i32;
    fn evp_pkey_asn1_get_count() -> i32;
    fn evp_pkey_asn1_get0(idx: i32) -> *const EVPPKEYASN1METHOD;
    fn evp_pkey_asn1_find(pe: *mut *mut ENGINE, type__1: i32) -> *const EVPPKEYASN1METHOD;
    fn evp_pkey_asn1_find_str(
        pe: *mut *mut ENGINE,
        str: *const i8,
        len: i32,
    ) -> *const EVPPKEYASN1METHOD;
    fn evp_pkey_asn1_add0(ameth: *const EVPPKEYASN1METHOD) -> i32;
    fn evp_pkey_asn1_add_alias(to: i32, from: i32) -> i32;
    fn evp_pkey_asn1_get0_info(
        ppkey_id: *mut i32,
        pkey_base_id: *mut i32,
        ppkey_flags: *mut i32,
        pinfo: *mut *const i8,
        ppem_str: *mut *const i8,
        ameth: *const EVPPKEYASN1METHOD,
    ) -> i32;
    fn evp_pkey_get0_asn1(pkey: *const EVPPKEY) -> *const EVPPKEYASN1METHOD;
    fn evp_pkey_asn1_new(
        id: i32,
        flags: i32,
        pem_str: *const i8,
        info: *const i8,
    ) -> *mut EVPPKEYASN1METHOD;
    fn evp_pkey_asn1_copy(dst: *mut EVPPKEYASN1METHOD, src: *const EVPPKEYASN1METHOD) -> ();
    fn evp_pkey_asn1_free(ameth: *mut EVPPKEYASN1METHOD) -> ();
    fn evp_pkey_asn1_set_public(
        ameth: *mut EVPPKEYASN1METHOD,
        pub_decode: Option<unsafe extern "C" fn(*mut EvpPkeySt, *const X509PubkeySt) -> i32>,
        pub_encode: Option<unsafe extern "C" fn(*mut X509PubkeySt, *const EvpPkeySt) -> i32>,
        pub_cmp: Option<unsafe extern "C" fn(*const EvpPkeySt, *const EvpPkeySt) -> i32>,
        pub_print: Option<
            unsafe extern "C" fn(*mut BioSt, *const EvpPkeySt, i32, *mut Asn1PctxSt) -> i32,
        >,
        pkey_size: Option<unsafe extern "C" fn(*const EvpPkeySt) -> i32>,
        pkey_bits: Option<unsafe extern "C" fn(*const EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_private(
        ameth: *mut EVPPKEYASN1METHOD,
        priv_decode: Option<unsafe extern "C" fn(*mut EvpPkeySt, *const Pkcs8PrivKeyInfoSt) -> i32>,
        priv_encode: Option<unsafe extern "C" fn(*mut Pkcs8PrivKeyInfoSt, *const EvpPkeySt) -> i32>,
        priv_print: Option<
            unsafe extern "C" fn(*mut BioSt, *const EvpPkeySt, i32, *mut Asn1PctxSt) -> i32,
        >,
    ) -> ();
    fn evp_pkey_asn1_set_param(
        ameth: *mut EVPPKEYASN1METHOD,
        param_decode: Option<unsafe extern "C" fn(*mut EvpPkeySt, *mut *const u8, i32) -> i32>,
        param_encode: Option<unsafe extern "C" fn(*const EvpPkeySt, *mut *mut u8) -> i32>,
        param_missing: Option<unsafe extern "C" fn(*const EvpPkeySt) -> i32>,
        param_copy: Option<unsafe extern "C" fn(*mut EvpPkeySt, *const EvpPkeySt) -> i32>,
        param_cmp: Option<unsafe extern "C" fn(*const EvpPkeySt, *const EvpPkeySt) -> i32>,
        param_print: Option<
            unsafe extern "C" fn(*mut BioSt, *const EvpPkeySt, i32, *mut Asn1PctxSt) -> i32,
        >,
    ) -> ();
    fn evp_pkey_asn1_set_free(
        ameth: *mut EVPPKEYASN1METHOD,
        pkey_free: Option<unsafe extern "C" fn(*mut EvpPkeySt) -> ()>,
    ) -> ();
    fn evp_pkey_asn1_set_ctrl(
        ameth: *mut EVPPKEYASN1METHOD,
        pkey_ctrl: Option<unsafe extern "C" fn(*mut EvpPkeySt, i32, i64, *mut ()) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_item(
        ameth: *mut EVPPKEYASN1METHOD,
        item_verify: Option<
            unsafe extern "C" fn(
                *mut EvpMdCtxSt,
                *const ASN1ITEMSt,
                *const (),
                *const X509AlgorSt,
                *const Asn1StringSt,
                *mut EvpPkeySt,
            ) -> i32,
        >,
        item_sign: Option<
            unsafe extern "C" fn(
                *mut EvpMdCtxSt,
                *const ASN1ITEMSt,
                *const (),
                *mut X509AlgorSt,
                *mut X509AlgorSt,
                *mut Asn1StringSt,
            ) -> i32,
        >,
    ) -> ();
    fn evp_pkey_asn1_set_siginf(
        ameth: *mut EVPPKEYASN1METHOD,
        siginf_set: Option<
            unsafe extern "C" fn(
                *mut X509SigInfoSt,
                *const X509AlgorSt,
                *const Asn1StringSt,
            ) -> i32,
        >,
    ) -> ();
    fn evp_pkey_asn1_set_check(
        ameth: *mut EVPPKEYASN1METHOD,
        pkey_check: Option<unsafe extern "C" fn(*const EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_public_check(
        ameth: *mut EVPPKEYASN1METHOD,
        pkey_pub_check: Option<unsafe extern "C" fn(*const EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_param_check(
        ameth: *mut EVPPKEYASN1METHOD,
        pkey_param_check: Option<unsafe extern "C" fn(*const EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_set_priv_key(
        ameth: *mut EVPPKEYASN1METHOD,
        set_priv_key: Option<unsafe extern "C" fn(*mut EvpPkeySt, *const u8, u64) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_set_pub_key(
        ameth: *mut EVPPKEYASN1METHOD,
        set_pub_key: Option<unsafe extern "C" fn(*mut EvpPkeySt, *const u8, u64) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_get_priv_key(
        ameth: *mut EVPPKEYASN1METHOD,
        get_priv_key: Option<unsafe extern "C" fn(*const EvpPkeySt, *mut u8, *mut u64) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_get_pub_key(
        ameth: *mut EVPPKEYASN1METHOD,
        get_pub_key: Option<unsafe extern "C" fn(*const EvpPkeySt, *mut u8, *mut u64) -> i32>,
    ) -> ();
    fn evp_pkey_asn1_set_security_bits(
        ameth: *mut EVPPKEYASN1METHOD,
        pkey_security_bits: Option<unsafe extern "C" fn(*const EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_ctx_get_signature_md(ctx: *mut EVPPKEYCTX, md: *mut *const EVPMD) -> i32;
    fn evp_pkey_ctx_set_signature_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn evp_pkey_ctx_set1_id(ctx: *mut EVPPKEYCTX, id: *const (), len: i32) -> i32;
    fn evp_pkey_ctx_get1_id(ctx: *mut EVPPKEYCTX, id: *mut ()) -> i32;
    fn evp_pkey_ctx_get1_id_len(ctx: *mut EVPPKEYCTX, id_len: *mut u64) -> i32;
    fn evp_pkey_ctx_set_kem_op(ctx: *mut EVPPKEYCTX, op: *const i8) -> i32;
    fn evp_pkey_get0_type_name(key: *const EVPPKEY) -> *const i8;
    fn evp_pkey_ctx_set_mac_key(ctx: *mut EVPPKEYCTX, key: *const u8, keylen: i32) -> i32;
    fn evp_pkey_meth_find(type__1: i32) -> *const EVPPKEYMETHOD;
    fn evp_pkey_meth_new(id: i32, flags: i32) -> *mut EVPPKEYMETHOD;
    fn evp_pkey_meth_get0_info(
        ppkey_id: *mut i32,
        pflags: *mut i32,
        meth: *const EVPPKEYMETHOD,
    ) -> ();
    fn evp_pkey_meth_copy(dst: *mut EVPPKEYMETHOD, src: *const EVPPKEYMETHOD) -> ();
    fn evp_pkey_meth_free(pmeth: *mut EVPPKEYMETHOD) -> ();
    fn evp_pkey_meth_add0(pmeth: *const EVPPKEYMETHOD) -> i32;
    fn evp_pkey_meth_remove(pmeth: *const EVPPKEYMETHOD) -> i32;
    fn evp_pkey_meth_get_count() -> u64;
    fn evp_pkey_meth_get0(idx: u64) -> *const EVPPKEYMETHOD;
    fn evp_keymgmt_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPKEYMGMT;
    fn evp_keymgmt_up_ref(keymgmt: *mut EVPKEYMGMT) -> i32;
    fn evp_keymgmt_free(keymgmt: *mut EVPKEYMGMT) -> ();
    fn evp_keymgmt_get0_provider(keymgmt: *const EVPKEYMGMT) -> *const OSSLPROVIDER;
    fn evp_keymgmt_get0_name(keymgmt: *const EVPKEYMGMT) -> *const i8;
    fn evp_keymgmt_get0_description(keymgmt: *const EVPKEYMGMT) -> *const i8;
    fn evp_keymgmt_is_a(keymgmt: *const EVPKEYMGMT, name: *const i8) -> i32;
    fn evp_keymgmt_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpKeymgmtSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_keymgmt_names_do_all(
        keymgmt: *const EVPKEYMGMT,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_keymgmt_gettable_params(keymgmt: *const EVPKEYMGMT) -> *const OSSLPARAM;
    fn evp_keymgmt_settable_params(keymgmt: *const EVPKEYMGMT) -> *const OSSLPARAM;
    fn evp_keymgmt_gen_settable_params(keymgmt: *const EVPKEYMGMT) -> *const OSSLPARAM;
    fn evp_keymgmt_gen_gettable_params(keymgmt: *const EVPKEYMGMT) -> *const OSSLPARAM;
    fn evp_skeymgmt_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPSKEYMGMT;
    fn evp_skeymgmt_up_ref(keymgmt: *mut EVPSKEYMGMT) -> i32;
    fn evp_skeymgmt_free(keymgmt: *mut EVPSKEYMGMT) -> ();
    fn evp_skeymgmt_get0_provider(keymgmt: *const EVPSKEYMGMT) -> *const OSSLPROVIDER;
    fn evp_skeymgmt_get0_name(keymgmt: *const EVPSKEYMGMT) -> *const i8;
    fn evp_skeymgmt_get0_description(keymgmt: *const EVPSKEYMGMT) -> *const i8;
    fn evp_skeymgmt_is_a(keymgmt: *const EVPSKEYMGMT, name: *const i8) -> i32;
    fn evp_skeymgmt_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpSkeymgmtSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_skeymgmt_names_do_all(
        keymgmt: *const EVPSKEYMGMT,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_skeymgmt_get0_gen_settable_params(skeymgmt: *const EVPSKEYMGMT) -> *const OSSLPARAM;
    fn evp_skeymgmt_get0_imp_settable_params(skeymgmt: *const EVPSKEYMGMT) -> *const OSSLPARAM;
    fn evp_pkey_ctx_new(pkey: *mut EVPPKEY, e: *mut ENGINE) -> *mut EVPPKEYCTX;
    fn evp_pkey_ctx_new_id(id: i32, e: *mut ENGINE) -> *mut EVPPKEYCTX;
    fn evp_pkey_ctx_new_from_name(
        libctx: *mut OSSLLIBCTX,
        name: *const i8,
        propquery: *const i8,
    ) -> *mut EVPPKEYCTX;
    fn evp_pkey_ctx_new_from_pkey(
        libctx: *mut OSSLLIBCTX,
        pkey: *mut EVPPKEY,
        propquery: *const i8,
    ) -> *mut EVPPKEYCTX;
    fn evp_pkey_ctx_dup(ctx: *const EVPPKEYCTX) -> *mut EVPPKEYCTX;
    fn evp_pkey_ctx_free(ctx: *mut EVPPKEYCTX) -> ();
    fn evp_pkey_ctx_is_a(ctx: *mut EVPPKEYCTX, keytype: *const i8) -> i32;
    fn evp_pkey_ctx_get_params(ctx: *mut EVPPKEYCTX, params: *mut OSSLPARAM) -> i32;
    fn evp_pkey_ctx_gettable_params(ctx: *const EVPPKEYCTX) -> *const OSSLPARAM;
    fn evp_pkey_ctx_set_params(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_ctx_settable_params(ctx: *const EVPPKEYCTX) -> *const OSSLPARAM;
    fn evp_pkey_ctx_set_algor_params(ctx: *mut EVPPKEYCTX, alg: *const X509ALGOR) -> i32;
    fn evp_pkey_ctx_get_algor_params(ctx: *mut EVPPKEYCTX, alg: *mut X509ALGOR) -> i32;
    fn evp_pkey_ctx_get_algor(ctx: *mut EVPPKEYCTX, alg: *mut *mut X509ALGOR) -> i32;
    fn evp_pkey_ctx_ctrl(
        ctx: *mut EVPPKEYCTX,
        keytype: i32,
        optype: i32,
        cmd: i32,
        p1: i32,
        p2: *mut (),
    ) -> i32;
    fn evp_pkey_ctx_ctrl_str(ctx: *mut EVPPKEYCTX, type__1: *const i8, value: *const i8) -> i32;
    fn evp_pkey_ctx_ctrl_uint64(
        ctx: *mut EVPPKEYCTX,
        keytype: i32,
        optype: i32,
        cmd: i32,
        value: u64,
    ) -> i32;
    fn evp_pkey_ctx_str2ctrl(ctx: *mut EVPPKEYCTX, cmd: i32, str: *const i8) -> i32;
    fn evp_pkey_ctx_hex2ctrl(ctx: *mut EVPPKEYCTX, cmd: i32, hex: *const i8) -> i32;
    fn evp_pkey_ctx_md(ctx: *mut EVPPKEYCTX, optype: i32, cmd: i32, md: *const i8) -> i32;
    fn evp_pkey_ctx_get_operation(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_ctx_set0_keygen_info(ctx: *mut EVPPKEYCTX, dat: *mut i32, datlen: i32) -> ();
    fn evp_pkey_new_mac_key(
        type__1: i32,
        e: *mut ENGINE,
        key: *const u8,
        keylen: i32,
    ) -> *mut EVPPKEY;
    fn evp_pkey_new_raw_private_key_ex(
        libctx: *mut OSSLLIBCTX,
        keytype: *const i8,
        propq: *const i8,
        priv__1: *const u8,
        len: u64,
    ) -> *mut EVPPKEY;
    fn evp_pkey_new_raw_private_key(
        type__1: i32,
        e: *mut ENGINE,
        priv__1: *const u8,
        len: u64,
    ) -> *mut EVPPKEY;
    fn evp_pkey_new_raw_public_key_ex(
        libctx: *mut OSSLLIBCTX,
        keytype: *const i8,
        propq: *const i8,
        pub__1: *const u8,
        len: u64,
    ) -> *mut EVPPKEY;
    fn evp_pkey_new_raw_public_key(
        type__1: i32,
        e: *mut ENGINE,
        pub__1: *const u8,
        len: u64,
    ) -> *mut EVPPKEY;
    fn evp_pkey_get_raw_private_key(pkey: *const EVPPKEY, priv__1: *mut u8, len: *mut u64) -> i32;
    fn evp_pkey_get_raw_public_key(pkey: *const EVPPKEY, pub__1: *mut u8, len: *mut u64) -> i32;
    fn evp_pkey_new_cmac_key(
        e: *mut ENGINE,
        priv__1: *const u8,
        len: u64,
        cipher: *const EVPCIPHER,
    ) -> *mut EVPPKEY;
    fn evp_pkey_ctx_set_data(ctx: *mut EVPPKEYCTX, data: *mut ()) -> ();
    fn evp_pkey_ctx_get_data(ctx: *const EVPPKEYCTX) -> *mut ();
    fn evp_pkey_ctx_get0_pkey(ctx: *mut EVPPKEYCTX) -> *mut EVPPKEY;
    fn evp_pkey_ctx_get0_peerkey(ctx: *mut EVPPKEYCTX) -> *mut EVPPKEY;
    fn evp_pkey_ctx_set_app_data(ctx: *mut EVPPKEYCTX, data: *mut ()) -> ();
    fn evp_pkey_ctx_get_app_data(ctx: *mut EVPPKEYCTX) -> *mut ();
    fn evp_pkey_ctx_set_signature(pctx: *mut EVPPKEYCTX, sig: *const u8, siglen: u64) -> i32;
    fn evp_signature_free(signature: *mut EVPSIGNATURE) -> ();
    fn evp_signature_up_ref(signature: *mut EVPSIGNATURE) -> i32;
    fn evp_signature_get0_provider(signature: *const EVPSIGNATURE) -> *mut OSSLPROVIDER;
    fn evp_signature_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPSIGNATURE;
    fn evp_signature_is_a(signature: *const EVPSIGNATURE, name: *const i8) -> i32;
    fn evp_signature_get0_name(signature: *const EVPSIGNATURE) -> *const i8;
    fn evp_signature_get0_description(signature: *const EVPSIGNATURE) -> *const i8;
    fn evp_signature_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpSignatureSt, *mut ()) -> ()>,
        data: *mut (),
    ) -> ();
    fn evp_signature_names_do_all(
        signature: *const EVPSIGNATURE,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_signature_gettable_ctx_params(sig: *const EVPSIGNATURE) -> *const OSSLPARAM;
    fn evp_signature_settable_ctx_params(sig: *const EVPSIGNATURE) -> *const OSSLPARAM;
    fn evp_asym_cipher_free(cipher: *mut EVPASYMCIPHER) -> ();
    fn evp_asym_cipher_up_ref(cipher: *mut EVPASYMCIPHER) -> i32;
    fn evp_asym_cipher_get0_provider(cipher: *const EVPASYMCIPHER) -> *mut OSSLPROVIDER;
    fn evp_asym_cipher_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPASYMCIPHER;
    fn evp_asym_cipher_is_a(cipher: *const EVPASYMCIPHER, name: *const i8) -> i32;
    fn evp_asym_cipher_get0_name(cipher: *const EVPASYMCIPHER) -> *const i8;
    fn evp_asym_cipher_get0_description(cipher: *const EVPASYMCIPHER) -> *const i8;
    fn evp_asym_cipher_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpAsymCipherSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_asym_cipher_names_do_all(
        cipher: *const EVPASYMCIPHER,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_asym_cipher_gettable_ctx_params(ciph: *const EVPASYMCIPHER) -> *const OSSLPARAM;
    fn evp_asym_cipher_settable_ctx_params(ciph: *const EVPASYMCIPHER) -> *const OSSLPARAM;
    fn evp_kem_free(wrap: *mut EVPKEM) -> ();
    fn evp_kem_up_ref(wrap: *mut EVPKEM) -> i32;
    fn evp_kem_get0_provider(wrap: *const EVPKEM) -> *mut OSSLPROVIDER;
    fn evp_kem_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPKEM;
    fn evp_kem_is_a(wrap: *const EVPKEM, name: *const i8) -> i32;
    fn evp_kem_get0_name(wrap: *const EVPKEM) -> *const i8;
    fn evp_kem_get0_description(wrap: *const EVPKEM) -> *const i8;
    fn evp_kem_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpKemSt, *mut ()) -> ()>,
        arg: *mut (),
    ) -> ();
    fn evp_kem_names_do_all(
        wrap: *const EVPKEM,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_kem_gettable_ctx_params(kem: *const EVPKEM) -> *const OSSLPARAM;
    fn evp_kem_settable_ctx_params(kem: *const EVPKEM) -> *const OSSLPARAM;
    fn evp_pkey_sign_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_sign_init_ex(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_sign_init_ex2(
        ctx: *mut EVPPKEYCTX,
        algo: *mut EVPSIGNATURE,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_pkey_sign(
        ctx: *mut EVPPKEYCTX,
        sig: *mut u8,
        siglen: *mut u64,
        tbs: *const u8,
        tbslen: u64,
    ) -> i32;
    fn evp_pkey_sign_message_init(
        ctx: *mut EVPPKEYCTX,
        algo: *mut EVPSIGNATURE,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_pkey_sign_message_update(ctx: *mut EVPPKEYCTX, in__1: *const u8, inlen: u64) -> i32;
    fn evp_pkey_sign_message_final(ctx: *mut EVPPKEYCTX, sig: *mut u8, siglen: *mut u64) -> i32;
    fn evp_pkey_verify_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_verify_init_ex(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_verify_init_ex2(
        ctx: *mut EVPPKEYCTX,
        algo: *mut EVPSIGNATURE,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_pkey_verify(
        ctx: *mut EVPPKEYCTX,
        sig: *const u8,
        siglen: u64,
        tbs: *const u8,
        tbslen: u64,
    ) -> i32;
    fn evp_pkey_verify_message_init(
        ctx: *mut EVPPKEYCTX,
        algo: *mut EVPSIGNATURE,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_pkey_verify_message_update(ctx: *mut EVPPKEYCTX, in__1: *const u8, inlen: u64) -> i32;
    fn evp_pkey_verify_message_final(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_verify_recover_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_verify_recover_init_ex(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_verify_recover_init_ex2(
        ctx: *mut EVPPKEYCTX,
        algo: *mut EVPSIGNATURE,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_pkey_verify_recover(
        ctx: *mut EVPPKEYCTX,
        rout: *mut u8,
        routlen: *mut u64,
        sig: *const u8,
        siglen: u64,
    ) -> i32;
    fn evp_pkey_encrypt_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_encrypt_init_ex(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_encrypt(
        ctx: *mut EVPPKEYCTX,
        out: *mut u8,
        outlen: *mut u64,
        in__1: *const u8,
        inlen: u64,
    ) -> i32;
    fn evp_pkey_decrypt_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_decrypt_init_ex(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_decrypt(
        ctx: *mut EVPPKEYCTX,
        out: *mut u8,
        outlen: *mut u64,
        in__1: *const u8,
        inlen: u64,
    ) -> i32;
    fn evp_pkey_derive_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_derive_init_ex(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_derive_set_peer_ex(
        ctx: *mut EVPPKEYCTX,
        peer: *mut EVPPKEY,
        validate_peer: i32,
    ) -> i32;
    fn evp_pkey_derive_set_peer(ctx: *mut EVPPKEYCTX, peer: *mut EVPPKEY) -> i32;
    fn evp_pkey_derive(ctx: *mut EVPPKEYCTX, key: *mut u8, keylen: *mut u64) -> i32;
    fn evp_pkey_derive_skey(
        ctx: *mut EVPPKEYCTX,
        mgmt: *mut EVPSKEYMGMT,
        key_type: *const i8,
        propquery: *const i8,
        keylen: u64,
        params: *const OSSLPARAM,
    ) -> *mut EVPSKEY;
    fn evp_pkey_encapsulate_init(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_auth_encapsulate_init(
        ctx: *mut EVPPKEYCTX,
        authpriv: *mut EVPPKEY,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_pkey_encapsulate(
        ctx: *mut EVPPKEYCTX,
        wrappedkey: *mut u8,
        wrappedkeylen: *mut u64,
        genkey: *mut u8,
        genkeylen: *mut u64,
    ) -> i32;
    fn evp_pkey_decapsulate_init(ctx: *mut EVPPKEYCTX, params: *const OSSLPARAM) -> i32;
    fn evp_pkey_auth_decapsulate_init(
        ctx: *mut EVPPKEYCTX,
        authpub: *mut EVPPKEY,
        params: *const OSSLPARAM,
    ) -> i32;
    fn evp_pkey_decapsulate(
        ctx: *mut EVPPKEYCTX,
        unwrapped: *mut u8,
        unwrappedlen: *mut u64,
        wrapped: *const u8,
        wrappedlen: u64,
    ) -> i32;
    fn evp_pkey_fromdata_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_fromdata(
        ctx: *mut EVPPKEYCTX,
        ppkey: *mut *mut EVPPKEY,
        selection: i32,
        param: *mut OSSLPARAM,
    ) -> i32;
    fn evp_pkey_fromdata_settable(ctx: *mut EVPPKEYCTX, selection: i32) -> *const OSSLPARAM;
    fn evp_pkey_todata(pkey: *const EVPPKEY, selection: i32, params: *mut *mut OSSLPARAM) -> i32;
    fn evp_pkey_export(
        pkey: *const EVPPKEY,
        selection: i32,
        export_cb: Option<unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32>,
        export_cbarg: *mut (),
    ) -> i32;
    fn evp_pkey_gettable_params(pkey: *const EVPPKEY) -> *const OSSLPARAM;
    fn evp_pkey_get_params(pkey: *const EVPPKEY, params: *mut OSSLPARAM) -> i32;
    fn evp_pkey_get_int_param(pkey: *const EVPPKEY, key_name: *const i8, out: *mut i32) -> i32;
    fn evp_pkey_get_size_t_param(pkey: *const EVPPKEY, key_name: *const i8, out: *mut u64) -> i32;
    fn evp_pkey_get_bn_param(
        pkey: *const EVPPKEY,
        key_name: *const i8,
        bn: *mut *mut BIGNUM,
    ) -> i32;
    fn evp_pkey_get_utf8_string_param(
        pkey: *const EVPPKEY,
        key_name: *const i8,
        str: *mut i8,
        max_buf_sz: u64,
        out_sz: *mut u64,
    ) -> i32;
    fn evp_pkey_get_octet_string_param(
        pkey: *const EVPPKEY,
        key_name: *const i8,
        buf: *mut u8,
        max_buf_sz: u64,
        out_sz: *mut u64,
    ) -> i32;
    fn evp_pkey_settable_params(pkey: *const EVPPKEY) -> *const OSSLPARAM;
    fn evp_pkey_set_params(pkey: *mut EVPPKEY, params: *mut OSSLPARAM) -> i32;
    fn evp_pkey_set_int_param(pkey: *mut EVPPKEY, key_name: *const i8, in__1: i32) -> i32;
    fn evp_pkey_set_size_t_param(pkey: *mut EVPPKEY, key_name: *const i8, in__1: u64) -> i32;
    fn evp_pkey_set_bn_param(pkey: *mut EVPPKEY, key_name: *const i8, bn: *const BIGNUM) -> i32;
    fn evp_pkey_set_utf8_string_param(
        pkey: *mut EVPPKEY,
        key_name: *const i8,
        str: *const i8,
    ) -> i32;
    fn evp_pkey_set_octet_string_param(
        pkey: *mut EVPPKEY,
        key_name: *const i8,
        buf: *const u8,
        bsize: u64,
    ) -> i32;
    fn evp_pkey_get_ec_point_conv_form(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_get_field_type(pkey: *const EVPPKEY) -> i32;
    fn evp_pkey_q_keygen(
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
        type__1: *const i8,
        ...
    ) -> *mut EVPPKEY;
    fn evp_pkey_paramgen_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_paramgen(ctx: *mut EVPPKEYCTX, ppkey: *mut *mut EVPPKEY) -> i32;
    fn evp_pkey_keygen_init(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_keygen(ctx: *mut EVPPKEYCTX, ppkey: *mut *mut EVPPKEY) -> i32;
    fn evp_pkey_generate(ctx: *mut EVPPKEYCTX, ppkey: *mut *mut EVPPKEY) -> i32;
    fn evp_pkey_check(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_public_check(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_public_check_quick(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_param_check(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_param_check_quick(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_private_check(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_pairwise_check(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_set_ex_data(key: *mut EVPPKEY, idx: i32, arg: *mut ()) -> i32;
    fn evp_pkey_get_ex_data(key: *const EVPPKEY, idx: i32) -> *mut ();
    fn evp_pkey_ctx_set_cb(
        ctx: *mut EVPPKEYCTX,
        cb: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
    ) -> ();
    fn evp_pkey_ctx_get_cb(ctx: *mut EVPPKEYCTX) -> unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32;
    fn evp_pkey_ctx_get_keygen_info(ctx: *mut EVPPKEYCTX, idx: i32) -> i32;
    fn evp_pkey_meth_set_init(
        pmeth: *mut EVPPKEYMETHOD,
        init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_copy(
        pmeth: *mut EVPPKEYMETHOD,
        copy: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *const EvpPkeyCtxSt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_cleanup(
        pmeth: *mut EVPPKEYMETHOD,
        cleanup: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> ()>,
    ) -> ();
    fn evp_pkey_meth_set_paramgen(
        pmeth: *mut EVPPKEYMETHOD,
        paramgen_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        paramgen: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_keygen(
        pmeth: *mut EVPPKEYMETHOD,
        keygen_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        keygen: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_sign(
        pmeth: *mut EVPPKEYMETHOD,
        sign_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        sign: Option<
            unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut u8, *mut u64, *const u8, u64) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_verify(
        pmeth: *mut EVPPKEYMETHOD,
        verify_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        verify: Option<
            unsafe extern "C" fn(*mut EvpPkeyCtxSt, *const u8, u64, *const u8, u64) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_verify_recover(
        pmeth: *mut EVPPKEYMETHOD,
        verify_recover_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        verify_recover: Option<
            unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut u8, *mut u64, *const u8, u64) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_signctx(
        pmeth: *mut EVPPKEYMETHOD,
        signctx_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpMdCtxSt) -> i32>,
        signctx: Option<
            unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut u8, *mut u64, *mut EvpMdCtxSt) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_verifyctx(
        pmeth: *mut EVPPKEYMETHOD,
        verifyctx_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpMdCtxSt) -> i32>,
        verifyctx: Option<
            unsafe extern "C" fn(*mut EvpPkeyCtxSt, *const u8, i32, *mut EvpMdCtxSt) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_encrypt(
        pmeth: *mut EVPPKEYMETHOD,
        encrypt_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        encryptfn: Option<
            unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut u8, *mut u64, *const u8, u64) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_decrypt(
        pmeth: *mut EVPPKEYMETHOD,
        decrypt_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        decrypt: Option<
            unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut u8, *mut u64, *const u8, u64) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_derive(
        pmeth: *mut EVPPKEYMETHOD,
        derive_init: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32>,
        derive: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut u8, *mut u64) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_ctrl(
        pmeth: *mut EVPPKEYMETHOD,
        ctrl: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, i32, i32, *mut ()) -> i32>,
        ctrl_str: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *const i8, *const i8) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_digestsign(
        pmeth: *mut EVPPKEYMETHOD,
        digestsign: Option<
            unsafe extern "C" fn(*mut EvpMdCtxSt, *mut u8, *mut u64, *const u8, u64) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_digestverify(
        pmeth: *mut EVPPKEYMETHOD,
        digestverify: Option<
            unsafe extern "C" fn(*mut EvpMdCtxSt, *const u8, u64, *const u8, u64) -> i32,
        >,
    ) -> ();
    fn evp_pkey_meth_set_check(
        pmeth: *mut EVPPKEYMETHOD,
        check: Option<unsafe extern "C" fn(*mut EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_public_check(
        pmeth: *mut EVPPKEYMETHOD,
        check: Option<unsafe extern "C" fn(*mut EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_param_check(
        pmeth: *mut EVPPKEYMETHOD,
        check: Option<unsafe extern "C" fn(*mut EvpPkeySt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_set_digest_custom(
        pmeth: *mut EVPPKEYMETHOD,
        digest_custom: Option<unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpMdCtxSt) -> i32>,
    ) -> ();
    fn evp_pkey_meth_get_init(
        pmeth: *const EVPPKEYMETHOD,
        pinit: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_copy(
        pmeth: *const EVPPKEYMETHOD,
        pcopy: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *const EvpPkeyCtxSt) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_cleanup(
        pmeth: *const EVPPKEYMETHOD,
        pcleanup: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> (),
    ) -> ();
    fn evp_pkey_meth_get_paramgen(
        pmeth: *const EVPPKEYMETHOD,
        pparamgen_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        pparamgen: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpPkeySt) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_keygen(
        pmeth: *const EVPPKEYMETHOD,
        pkeygen_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        pkeygen: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpPkeySt) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_sign(
        pmeth: *const EVPPKEYMETHOD,
        psign_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        psign: *mut unsafe extern "C" fn(
            *mut EvpPkeyCtxSt,
            *mut u8,
            *mut u64,
            *const u8,
            u64,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_verify(
        pmeth: *const EVPPKEYMETHOD,
        pverify_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        pverify: *mut unsafe extern "C" fn(
            *mut EvpPkeyCtxSt,
            *const u8,
            u64,
            *const u8,
            u64,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_verify_recover(
        pmeth: *const EVPPKEYMETHOD,
        pverify_recover_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        pverify_recover: *mut unsafe extern "C" fn(
            *mut EvpPkeyCtxSt,
            *mut u8,
            *mut u64,
            *const u8,
            u64,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_signctx(
        pmeth: *const EVPPKEYMETHOD,
        psignctx_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpMdCtxSt) -> i32,
        psignctx: *mut unsafe extern "C" fn(
            *mut EvpPkeyCtxSt,
            *mut u8,
            *mut u64,
            *mut EvpMdCtxSt,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_verifyctx(
        pmeth: *const EVPPKEYMETHOD,
        pverifyctx_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpMdCtxSt) -> i32,
        pverifyctx: *mut unsafe extern "C" fn(
            *mut EvpPkeyCtxSt,
            *const u8,
            i32,
            *mut EvpMdCtxSt,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_encrypt(
        pmeth: *const EVPPKEYMETHOD,
        pencrypt_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        pencryptfn: *mut unsafe extern "C" fn(
            *mut EvpPkeyCtxSt,
            *mut u8,
            *mut u64,
            *const u8,
            u64,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_decrypt(
        pmeth: *const EVPPKEYMETHOD,
        pdecrypt_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        pdecrypt: *mut unsafe extern "C" fn(
            *mut EvpPkeyCtxSt,
            *mut u8,
            *mut u64,
            *const u8,
            u64,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_derive(
        pmeth: *const EVPPKEYMETHOD,
        pderive_init: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt) -> i32,
        pderive: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut u8, *mut u64) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_ctrl(
        pmeth: *const EVPPKEYMETHOD,
        pctrl: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, i32, i32, *mut ()) -> i32,
        pctrl_str: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *const i8, *const i8) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_digestsign(
        pmeth: *const EVPPKEYMETHOD,
        digestsign: *mut unsafe extern "C" fn(
            *mut EvpMdCtxSt,
            *mut u8,
            *mut u64,
            *const u8,
            u64,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_digestverify(
        pmeth: *const EVPPKEYMETHOD,
        digestverify: *mut unsafe extern "C" fn(
            *mut EvpMdCtxSt,
            *const u8,
            u64,
            *const u8,
            u64,
        ) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_check(
        pmeth: *const EVPPKEYMETHOD,
        pcheck: *mut unsafe extern "C" fn(*mut EvpPkeySt) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_public_check(
        pmeth: *const EVPPKEYMETHOD,
        pcheck: *mut unsafe extern "C" fn(*mut EvpPkeySt) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_param_check(
        pmeth: *const EVPPKEYMETHOD,
        pcheck: *mut unsafe extern "C" fn(*mut EvpPkeySt) -> i32,
    ) -> ();
    fn evp_pkey_meth_get_digest_custom(
        pmeth: *const EVPPKEYMETHOD,
        pdigest_custom: *mut unsafe extern "C" fn(*mut EvpPkeyCtxSt, *mut EvpMdCtxSt) -> i32,
    ) -> ();
    fn evp_keyexch_free(exchange: *mut EVPKEYEXCH) -> ();
    fn evp_keyexch_up_ref(exchange: *mut EVPKEYEXCH) -> i32;
    fn evp_keyexch_fetch(
        ctx: *mut OSSLLIBCTX,
        algorithm: *const i8,
        properties: *const i8,
    ) -> *mut EVPKEYEXCH;
    fn evp_keyexch_get0_provider(exchange: *const EVPKEYEXCH) -> *mut OSSLPROVIDER;
    fn evp_keyexch_is_a(keyexch: *const EVPKEYEXCH, name: *const i8) -> i32;
    fn evp_keyexch_get0_name(keyexch: *const EVPKEYEXCH) -> *const i8;
    fn evp_keyexch_get0_description(keyexch: *const EVPKEYEXCH) -> *const i8;
    fn evp_keyexch_do_all_provided(
        libctx: *mut OSSLLIBCTX,
        fn__1: Option<unsafe extern "C" fn(*mut EvpKeyexchSt, *mut ()) -> ()>,
        data: *mut (),
    ) -> ();
    fn evp_keyexch_names_do_all(
        keyexch: *const EVPKEYEXCH,
        fn__1: Option<unsafe extern "C" fn(*const i8, *mut ()) -> ()>,
        data: *mut (),
    ) -> i32;
    fn evp_keyexch_gettable_ctx_params(keyexch: *const EVPKEYEXCH) -> *const OSSLPARAM;
    fn evp_keyexch_settable_ctx_params(keyexch: *const EVPKEYEXCH) -> *const OSSLPARAM;
    fn evp_add_alg_module() -> ();
    fn evp_pkey_ctx_set_group_name(ctx: *mut EVPPKEYCTX, name: *const i8) -> i32;
    fn evp_pkey_ctx_get_group_name(ctx: *mut EVPPKEYCTX, name: *mut i8, namelen: u64) -> i32;
    fn evp_pkey_get_group_name(
        pkey: *const EVPPKEY,
        name: *mut i8,
        name_sz: u64,
        gname_len: *mut u64,
    ) -> i32;
    fn evp_pkey_ctx_get0_libctx(ctx: *mut EVPPKEYCTX) -> *mut OSSLLIBCTX;
    fn evp_pkey_ctx_get0_propq(ctx: *const EVPPKEYCTX) -> *const i8;
    fn evp_pkey_ctx_get0_provider(ctx: *const EVPPKEYCTX) -> *const OSSLPROVIDER;
    fn evp_skey_is_a(skey: *const EVPSKEY, name: *const i8) -> i32;
    fn evp_skey_import(
        libctx: *mut OSSLLIBCTX,
        skeymgmtname: *const i8,
        propquery: *const i8,
        selection: i32,
        params: *const OSSLPARAM,
    ) -> *mut EVPSKEY;
    fn evp_skey_generate(
        libctx: *mut OSSLLIBCTX,
        skeymgmtname: *const i8,
        propquery: *const i8,
        params: *const OSSLPARAM,
    ) -> *mut EVPSKEY;
    fn evp_skey_import_raw_key(
        libctx: *mut OSSLLIBCTX,
        skeymgmtname: *const i8,
        key: *mut u8,
        keylen: u64,
        propquery: *const i8,
    ) -> *mut EVPSKEY;
    fn evp_skey_import_skeymgmt(
        libctx: *mut OSSLLIBCTX,
        skeymgmt: *mut EVPSKEYMGMT,
        selection: i32,
        params: *const OSSLPARAM,
    ) -> *mut EVPSKEY;
    fn evp_skey_get0_raw_key(skey: *const EVPSKEY, key: *mut *const u8, len: *mut u64) -> i32;
    fn evp_skey_get0_key_id(skey: *const EVPSKEY) -> *const i8;
    fn evp_skey_export(
        skey: *const EVPSKEY,
        selection: i32,
        export_cb: Option<unsafe extern "C" fn(*const OsslParamSt, *mut ()) -> i32>,
        export_cbarg: *mut (),
    ) -> i32;
    fn evp_skey_up_ref(skey: *mut EVPSKEY) -> i32;
    fn evp_skey_free(skey: *mut EVPSKEY) -> ();
    fn evp_skey_get0_skeymgmt_name(skey: *const EVPSKEY) -> *const i8;
    fn evp_skey_get0_provider_name(skey: *const EVPSKEY) -> *const i8;
    fn evp_skey_to_provider(
        skey: *mut EVPSKEY,
        libctx: *mut OSSLLIBCTX,
        prov: *mut OSSLPROVIDER,
        propquery: *const i8,
    ) -> *mut EVPSKEY;
    fn rand_set_rand_method(meth: *const RANDMETHOD) -> i32;
    fn rand_get_rand_method() -> *const RANDMETHOD;
    fn rand_set_rand_engine(engine: *mut ENGINE) -> i32;
    fn rand_open_ssl() -> *mut RANDMETHOD;
    fn rand_bytes(buf: *mut u8, num: i32) -> i32;
    fn rand_priv_bytes(buf: *mut u8, num: i32) -> i32;
    fn rand_priv_bytes_ex(ctx: *mut OSSLLIBCTX, buf: *mut u8, num: u64, strength: u32) -> i32;
    fn rand_bytes_ex(ctx: *mut OSSLLIBCTX, buf: *mut u8, num: u64, strength: u32) -> i32;
    fn rand_pseudo_bytes(buf: *mut u8, num: i32) -> i32;
    fn rand_get0_primary(ctx: *mut OSSLLIBCTX) -> *mut EVPRANDCTX;
    fn rand_get0_public(ctx: *mut OSSLLIBCTX) -> *mut EVPRANDCTX;
    fn rand_get0_private(ctx: *mut OSSLLIBCTX) -> *mut EVPRANDCTX;
    fn rand_set0_public(ctx: *mut OSSLLIBCTX, rand: *mut EVPRANDCTX) -> i32;
    fn rand_set0_private(ctx: *mut OSSLLIBCTX, rand: *mut EVPRANDCTX) -> i32;
    fn rand_set_drbg_type(
        ctx: *mut OSSLLIBCTX,
        drbg: *const i8,
        propq: *const i8,
        cipher: *const i8,
        digest: *const i8,
    ) -> i32;
    fn rand_set_seed_source_type(ctx: *mut OSSLLIBCTX, seed: *const i8, propq: *const i8) -> i32;
    fn rand_seed(buf: *const (), num: i32) -> ();
    fn rand_keep_random_devices_open(keep: i32) -> ();
    fn rand_add(buf: *const (), num: i32, randomness: f64) -> ();
    fn rand_load_file(file: *const i8, max_bytes: i64) -> i32;
    fn rand_write_file(file: *const i8) -> i32;
    fn rand_file_name(file: *mut i8, num: u64) -> *const i8;
    fn rand_status() -> i32;
    fn rand_poll() -> i32;
    fn rand_set1_random_provider(ctx: *mut OSSLLIBCTX, p: *mut OSSLPROVIDER) -> i32;
    fn evp_pkey_ctx_set_rsa_padding(ctx: *mut EVPPKEYCTX, pad_mode: i32) -> i32;
    fn evp_pkey_ctx_get_rsa_padding(ctx: *mut EVPPKEYCTX, pad_mode: *mut i32) -> i32;
    fn evp_pkey_ctx_set_rsa_pss_saltlen(ctx: *mut EVPPKEYCTX, saltlen: i32) -> i32;
    fn evp_pkey_ctx_get_rsa_pss_saltlen(ctx: *mut EVPPKEYCTX, saltlen: *mut i32) -> i32;
    fn evp_pkey_ctx_set_rsa_keygen_bits(ctx: *mut EVPPKEYCTX, bits: i32) -> i32;
    fn evp_pkey_ctx_set1_rsa_keygen_pubexp(ctx: *mut EVPPKEYCTX, pubexp: *mut BIGNUM) -> i32;
    fn evp_pkey_ctx_set_rsa_keygen_primes(ctx: *mut EVPPKEYCTX, primes: i32) -> i32;
    fn evp_pkey_ctx_set_rsa_pss_keygen_saltlen(ctx: *mut EVPPKEYCTX, saltlen: i32) -> i32;
    fn evp_pkey_ctx_set_rsa_keygen_pubexp(ctx: *mut EVPPKEYCTX, pubexp: *mut BIGNUM) -> i32;
    fn evp_pkey_ctx_set_rsa_mgf1_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn evp_pkey_ctx_set_rsa_mgf1_md_name(
        ctx: *mut EVPPKEYCTX,
        mdname: *const i8,
        mdprops: *const i8,
    ) -> i32;
    fn evp_pkey_ctx_get_rsa_mgf1_md(ctx: *mut EVPPKEYCTX, md: *mut *const EVPMD) -> i32;
    fn evp_pkey_ctx_get_rsa_mgf1_md_name(ctx: *mut EVPPKEYCTX, name: *mut i8, namelen: u64) -> i32;
    fn evp_pkey_ctx_set_rsa_pss_keygen_mgf1_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn evp_pkey_ctx_set_rsa_pss_keygen_mgf1_md_name(ctx: *mut EVPPKEYCTX, mdname: *const i8)
        -> i32;
    fn evp_pkey_ctx_set_rsa_pss_keygen_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn evp_pkey_ctx_set_rsa_pss_keygen_md_name(
        ctx: *mut EVPPKEYCTX,
        mdname: *const i8,
        mdprops: *const i8,
    ) -> i32;
    fn evp_pkey_ctx_set_rsa_oaep_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn evp_pkey_ctx_set_rsa_oaep_md_name(
        ctx: *mut EVPPKEYCTX,
        mdname: *const i8,
        mdprops: *const i8,
    ) -> i32;
    fn evp_pkey_ctx_get_rsa_oaep_md(ctx: *mut EVPPKEYCTX, md: *mut *const EVPMD) -> i32;
    fn evp_pkey_ctx_get_rsa_oaep_md_name(ctx: *mut EVPPKEYCTX, name: *mut i8, namelen: u64) -> i32;
    fn evp_pkey_ctx_set0_rsa_oaep_label(ctx: *mut EVPPKEYCTX, label: *mut (), llen: i32) -> i32;
    fn evp_pkey_ctx_get0_rsa_oaep_label(ctx: *mut EVPPKEYCTX, label: *mut *mut u8) -> i32;
    fn rsa_new() -> *mut RSA;
    fn rsa_new_method(engine: *mut ENGINE) -> *mut RSA;
    fn rsa_bits(rsa: *const RSA) -> i32;
    fn rsa_size(rsa: *const RSA) -> i32;
    fn rsa_security_bits(rsa: *const RSA) -> i32;
    fn rsa_set0_key(r: *mut RSA, n: *mut BIGNUM, e: *mut BIGNUM, d: *mut BIGNUM) -> i32;
    fn rsa_set0_factors(r: *mut RSA, p: *mut BIGNUM, q: *mut BIGNUM) -> i32;
    fn rsa_set0_crt_params(
        r: *mut RSA,
        dmp1: *mut BIGNUM,
        dmq1: *mut BIGNUM,
        iqmp: *mut BIGNUM,
    ) -> i32;
    fn rsa_set0_multi_prime_params(
        r: *mut RSA,
        primes: *mut *mut BIGNUM,
        exps: *mut *mut BIGNUM,
        coeffs: *mut *mut BIGNUM,
        pnum: i32,
    ) -> i32;
    fn rsa_get0_key(
        r: *const RSA,
        n: *mut *const BIGNUM,
        e: *mut *const BIGNUM,
        d: *mut *const BIGNUM,
    ) -> ();
    fn rsa_get0_factors(r: *const RSA, p: *mut *const BIGNUM, q: *mut *const BIGNUM) -> ();
    fn rsa_get_multi_prime_extra_count(r: *const RSA) -> i32;
    fn rsa_get0_multi_prime_factors(r: *const RSA, primes: *mut *const BIGNUM) -> i32;
    fn rsa_get0_crt_params(
        r: *const RSA,
        dmp1: *mut *const BIGNUM,
        dmq1: *mut *const BIGNUM,
        iqmp: *mut *const BIGNUM,
    ) -> ();
    fn rsa_get0_multi_prime_crt_params(
        r: *const RSA,
        exps: *mut *const BIGNUM,
        coeffs: *mut *const BIGNUM,
    ) -> i32;
    fn rsa_get0_n(d: *const RSA) -> *const BIGNUM;
    fn rsa_get0_e(d: *const RSA) -> *const BIGNUM;
    fn rsa_get0_d(d: *const RSA) -> *const BIGNUM;
    fn rsa_get0_p(d: *const RSA) -> *const BIGNUM;
    fn rsa_get0_q(d: *const RSA) -> *const BIGNUM;
    fn rsa_get0_dmp1(r: *const RSA) -> *const BIGNUM;
    fn rsa_get0_dmq1(r: *const RSA) -> *const BIGNUM;
    fn rsa_get0_iqmp(r: *const RSA) -> *const BIGNUM;
    fn rsa_get0_pss_params(r: *const RSA) -> *const RSAPSSPARAMS;
    fn rsa_clear_flags(r: *mut RSA, flags: i32) -> ();
    fn rsa_test_flags(r: *const RSA, flags: i32) -> i32;
    fn rsa_set_flags(r: *mut RSA, flags: i32) -> ();
    fn rsa_get_version(r: *mut RSA) -> i32;
    fn rsa_get0_engine(r: *const RSA) -> *mut ENGINE;
    fn rsa_generate_key(
        bits: i32,
        e: u64,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut ()) -> ()>,
        cb_arg: *mut (),
    ) -> *mut RSA;
    fn rsa_generate_key_ex(rsa: *mut RSA, bits: i32, e: *mut BIGNUM, cb: *mut BNGENCB) -> i32;
    fn rsa_generate_multi_prime_key(
        rsa: *mut RSA,
        bits: i32,
        primes: i32,
        e: *mut BIGNUM,
        cb: *mut BNGENCB,
    ) -> i32;
    fn rsa_x931_derive_ex(
        rsa: *mut RSA,
        p1: *mut BIGNUM,
        p2: *mut BIGNUM,
        q1: *mut BIGNUM,
        q2: *mut BIGNUM,
        xp1_1: *const BIGNUM,
        xp2_1: *const BIGNUM,
        xp_1: *const BIGNUM,
        xq1_1: *const BIGNUM,
        xq2_1: *const BIGNUM,
        xq_1: *const BIGNUM,
        e: *const BIGNUM,
        cb: *mut BNGENCB,
    ) -> i32;
    fn rsa_x931_generate_key_ex(
        rsa: *mut RSA,
        bits: i32,
        e: *const BIGNUM,
        cb: *mut BNGENCB,
    ) -> i32;
    fn rsa_check_key(_: *const RSA) -> i32;
    fn rsa_check_key_ex(_: *const RSA, cb: *mut BNGENCB) -> i32;
    fn rsa_public_encrypt(
        flen: i32,
        from: *const u8,
        to: *mut u8,
        rsa: *mut RSA,
        padding: i32,
    ) -> i32;
    fn rsa_private_encrypt(
        flen: i32,
        from: *const u8,
        to: *mut u8,
        rsa: *mut RSA,
        padding: i32,
    ) -> i32;
    fn rsa_public_decrypt(
        flen: i32,
        from: *const u8,
        to: *mut u8,
        rsa: *mut RSA,
        padding: i32,
    ) -> i32;
    fn rsa_private_decrypt(
        flen: i32,
        from: *const u8,
        to: *mut u8,
        rsa: *mut RSA,
        padding: i32,
    ) -> i32;
    fn rsa_free(r: *mut RSA) -> ();
    fn rsa_up_ref(r: *mut RSA) -> i32;
    fn rsa_flags(r: *const RSA) -> i32;
    fn rsa_set_default_method(meth: *const RSAMETHOD) -> ();
    fn rsa_get_default_method() -> *const RSAMETHOD;
    fn rsa_null_method() -> *const RSAMETHOD;
    fn rsa_get_method(rsa: *const RSA) -> *const RSAMETHOD;
    fn rsa_set_method(rsa: *mut RSA, meth: *const RSAMETHOD) -> i32;
    fn rsa_pkcs1_open_ssl() -> *const RSAMETHOD;
    fn d2i_rsa_public_key(a: *mut *mut RSA, in__1: *mut *const u8, len: i64) -> *mut RSA;
    fn i2d_rsa_public_key(a: *const RSA, out: *mut *mut u8) -> i32;
    fn rsa_public_key_it() -> *const ASN1ITEM;
    fn d2i_rsa_private_key(a: *mut *mut RSA, in__1: *mut *const u8, len: i64) -> *mut RSA;
    fn i2d_rsa_private_key(a: *const RSA, out: *mut *mut u8) -> i32;
    fn rsa_private_key_it() -> *const ASN1ITEM;
    fn rsa_pkey_ctx_ctrl(ctx: *mut EVPPKEYCTX, optype: i32, cmd: i32, p1: i32, p2: *mut ()) -> i32;
    fn rsa_pss_params_new() -> *mut RSAPSSPARAMS;
    fn rsa_pss_params_free(a: *mut RSAPSSPARAMS) -> ();
    fn d2i_rsa_pss_params(
        a: *mut *mut RSAPSSPARAMS,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut RSAPSSPARAMS;
    fn i2d_rsa_pss_params(a: *const RSAPSSPARAMS, out: *mut *mut u8) -> i32;
    fn rsa_pss_params_it() -> *const ASN1ITEM;
    fn rsa_pss_params_dup(a: *const RSAPSSPARAMS) -> *mut RSAPSSPARAMS;
    fn rsa_oaep_params_new() -> *mut RSAOAEPPARAMS;
    fn rsa_oaep_params_free(a: *mut RSAOAEPPARAMS) -> ();
    fn d2i_rsa_oaep_params(
        a: *mut *mut RSAOAEPPARAMS,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut RSAOAEPPARAMS;
    fn i2d_rsa_oaep_params(a: *const RSAOAEPPARAMS, out: *mut *mut u8) -> i32;
    fn rsa_oaep_params_it() -> *const ASN1ITEM;
    fn rsa_print_fp(fp: *mut FILE, r: *const RSA, offset: i32) -> i32;
    fn rsa_print(bp: *mut BIO, r: *const RSA, offset: i32) -> i32;
    fn rsa_sign(
        type__1: i32,
        m: *const u8,
        m_length: u32,
        sigret: *mut u8,
        siglen: *mut u32,
        rsa: *mut RSA,
    ) -> i32;
    fn rsa_verify(
        type__1: i32,
        m: *const u8,
        m_length: u32,
        sigbuf: *const u8,
        siglen: u32,
        rsa: *mut RSA,
    ) -> i32;
    fn rsa_sign_asn1_octet_string(
        type__1: i32,
        m: *const u8,
        m_length: u32,
        sigret: *mut u8,
        siglen: *mut u32,
        rsa: *mut RSA,
    ) -> i32;
    fn rsa_verify_asn1_octet_string(
        type__1: i32,
        m: *const u8,
        m_length: u32,
        sigbuf: *mut u8,
        siglen: u32,
        rsa: *mut RSA,
    ) -> i32;
    fn rsa_blinding_on(rsa: *mut RSA, ctx: *mut BNCTX) -> i32;
    fn rsa_blinding_off(rsa: *mut RSA) -> ();
    fn rsa_setup_blinding(rsa: *mut RSA, ctx: *mut BNCTX) -> *mut BNBLINDING;
    fn rsa_padding_add_pkcs1_type_1(to: *mut u8, tlen: i32, f: *const u8, fl: i32) -> i32;
    fn rsa_padding_check_pkcs1_type_1(
        to: *mut u8,
        tlen: i32,
        f: *const u8,
        fl: i32,
        rsa_len: i32,
    ) -> i32;
    fn rsa_padding_add_pkcs1_type_2(to: *mut u8, tlen: i32, f: *const u8, fl: i32) -> i32;
    fn rsa_padding_check_pkcs1_type_2(
        to: *mut u8,
        tlen: i32,
        f: *const u8,
        fl: i32,
        rsa_len: i32,
    ) -> i32;
    fn pkcs1_mgf1(
        mask: *mut u8,
        len: i64,
        seed: *const u8,
        seedlen: i64,
        dgst: *const EVPMD,
    ) -> i32;
    fn rsa_padding_add_pkcs1_oaep(
        to: *mut u8,
        tlen: i32,
        f: *const u8,
        fl: i32,
        p: *const u8,
        pl: i32,
    ) -> i32;
    fn rsa_padding_check_pkcs1_oaep(
        to: *mut u8,
        tlen: i32,
        f: *const u8,
        fl: i32,
        rsa_len: i32,
        p: *const u8,
        pl: i32,
    ) -> i32;
    fn rsa_padding_add_pkcs1_oaep_mgf1(
        to: *mut u8,
        tlen: i32,
        from: *const u8,
        flen: i32,
        param: *const u8,
        plen: i32,
        md: *const EVPMD,
        mgf1md: *const EVPMD,
    ) -> i32;
    fn rsa_padding_check_pkcs1_oaep_mgf1(
        to: *mut u8,
        tlen: i32,
        from: *const u8,
        flen: i32,
        num: i32,
        param: *const u8,
        plen: i32,
        md: *const EVPMD,
        mgf1md: *const EVPMD,
    ) -> i32;
    fn rsa_padding_add_none(to: *mut u8, tlen: i32, f: *const u8, fl: i32) -> i32;
    fn rsa_padding_check_none(to: *mut u8, tlen: i32, f: *const u8, fl: i32, rsa_len: i32) -> i32;
    fn rsa_padding_add_x931(to: *mut u8, tlen: i32, f: *const u8, fl: i32) -> i32;
    fn rsa_padding_check_x931(to: *mut u8, tlen: i32, f: *const u8, fl: i32, rsa_len: i32) -> i32;
    fn rsa_x931_hash_id(nid: i32) -> i32;
    fn rsa_verify_pkcs1_pss(
        rsa: *mut RSA,
        m_hash_1: *const u8,
        hash_1: *const EVPMD,
        em_1: *const u8,
        s_len_1: i32,
    ) -> i32;
    fn rsa_padding_add_pkcs1_pss(
        rsa: *mut RSA,
        em_1: *mut u8,
        m_hash_1: *const u8,
        hash_1: *const EVPMD,
        s_len_1: i32,
    ) -> i32;
    fn rsa_verify_pkcs1_pss_mgf1(
        rsa: *mut RSA,
        m_hash_1: *const u8,
        hash_1: *const EVPMD,
        mgf1_hash_1: *const EVPMD,
        em_1: *const u8,
        s_len_1: i32,
    ) -> i32;
    fn rsa_padding_add_pkcs1_pss_mgf1(
        rsa: *mut RSA,
        em_1: *mut u8,
        m_hash_1: *const u8,
        hash_1: *const EVPMD,
        mgf1_hash_1: *const EVPMD,
        s_len_1: i32,
    ) -> i32;
    fn rsa_set_ex_data(r: *mut RSA, idx: i32, arg: *mut ()) -> i32;
    fn rsa_get_ex_data(r: *const RSA, idx: i32) -> *mut ();
    fn rsa_public_key_dup(a: *const RSA) -> *mut RSA;
    fn rsa_private_key_dup(a: *const RSA) -> *mut RSA;
    fn rsa_meth_new(name: *const i8, flags: i32) -> *mut RSAMETHOD;
    fn rsa_meth_free(meth: *mut RSAMETHOD) -> ();
    fn rsa_meth_dup(meth: *const RSAMETHOD) -> *mut RSAMETHOD;
    fn rsa_meth_get0_name(meth: *const RSAMETHOD) -> *const i8;
    fn rsa_meth_set1_name(meth: *mut RSAMETHOD, name: *const i8) -> i32;
    fn rsa_meth_get_flags(meth: *const RSAMETHOD) -> i32;
    fn rsa_meth_set_flags(meth: *mut RSAMETHOD, flags: i32) -> i32;
    fn rsa_meth_get0_app_data(meth: *const RSAMETHOD) -> *mut ();
    fn rsa_meth_set0_app_data(meth: *mut RSAMETHOD, app_data: *mut ()) -> i32;
    fn rsa_meth_get_pub_enc(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32;
    fn rsa_meth_set_pub_enc(
        rsa: *mut RSAMETHOD,
        pub_enc: Option<unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32>,
    ) -> i32;
    fn rsa_meth_get_pub_dec(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32;
    fn rsa_meth_set_pub_dec(
        rsa: *mut RSAMETHOD,
        pub_dec: Option<unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32>,
    ) -> i32;
    fn rsa_meth_get_priv_enc(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32;
    fn rsa_meth_set_priv_enc(
        rsa: *mut RSAMETHOD,
        priv_enc: Option<unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32>,
    ) -> i32;
    fn rsa_meth_get_priv_dec(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32;
    fn rsa_meth_set_priv_dec(
        rsa: *mut RSAMETHOD,
        priv_dec: Option<unsafe extern "C" fn(i32, *const u8, *mut u8, *mut RsaSt, i32) -> i32>,
    ) -> i32;
    fn rsa_meth_get_mod_exp(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(*mut BignumSt, *const BignumSt, *mut RsaSt, *mut BignumCtx) -> i32;
    fn rsa_meth_set_mod_exp(
        rsa: *mut RSAMETHOD,
        mod_exp: Option<
            unsafe extern "C" fn(*mut BignumSt, *const BignumSt, *mut RsaSt, *mut BignumCtx) -> i32,
        >,
    ) -> i32;
    fn rsa_meth_get_bn_mod_exp(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(
        *mut BignumSt,
        *const BignumSt,
        *const BignumSt,
        *const BignumSt,
        *mut BignumCtx,
        *mut BnMontCtxSt,
    ) -> i32;
    fn rsa_meth_set_bn_mod_exp(
        rsa: *mut RSAMETHOD,
        bn_mod_exp: Option<
            unsafe extern "C" fn(
                *mut BignumSt,
                *const BignumSt,
                *const BignumSt,
                *const BignumSt,
                *mut BignumCtx,
                *mut BnMontCtxSt,
            ) -> i32,
        >,
    ) -> i32;
    fn rsa_meth_get_init(meth: *const RSAMETHOD) -> unsafe extern "C" fn(*mut RsaSt) -> i32;
    fn rsa_meth_set_init(
        rsa: *mut RSAMETHOD,
        init: Option<unsafe extern "C" fn(*mut RsaSt) -> i32>,
    ) -> i32;
    fn rsa_meth_get_finish(meth: *const RSAMETHOD) -> unsafe extern "C" fn(*mut RsaSt) -> i32;
    fn rsa_meth_set_finish(
        rsa: *mut RSAMETHOD,
        finish: Option<unsafe extern "C" fn(*mut RsaSt) -> i32>,
    ) -> i32;
    fn rsa_meth_get_sign(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(i32, *const u8, u32, *mut u8, *mut u32, *const RsaSt) -> i32;
    fn rsa_meth_set_sign(
        rsa: *mut RSAMETHOD,
        sign: Option<
            unsafe extern "C" fn(i32, *const u8, u32, *mut u8, *mut u32, *const RsaSt) -> i32,
        >,
    ) -> i32;
    fn rsa_meth_get_verify(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(i32, *const u8, u32, *const u8, u32, *const RsaSt) -> i32;
    fn rsa_meth_set_verify(
        rsa: *mut RSAMETHOD,
        verify: Option<
            unsafe extern "C" fn(i32, *const u8, u32, *const u8, u32, *const RsaSt) -> i32,
        >,
    ) -> i32;
    fn rsa_meth_get_keygen(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(*mut RsaSt, i32, *mut BignumSt, *mut BnGencbSt) -> i32;
    fn rsa_meth_set_keygen(
        rsa: *mut RSAMETHOD,
        keygen: Option<unsafe extern "C" fn(*mut RsaSt, i32, *mut BignumSt, *mut BnGencbSt) -> i32>,
    ) -> i32;
    fn rsa_meth_get_multi_prime_keygen(
        meth: *const RSAMETHOD,
    ) -> unsafe extern "C" fn(*mut RsaSt, i32, i32, *mut BignumSt, *mut BnGencbSt) -> i32;
    fn rsa_meth_set_multi_prime_keygen(
        meth: *mut RSAMETHOD,
        keygen: Option<
            unsafe extern "C" fn(*mut RsaSt, i32, i32, *mut BignumSt, *mut BnGencbSt) -> i32,
        >,
    ) -> i32;
    fn sha1_init(c: *mut SHACTX) -> i32;
    fn sha1_update(c: *mut SHACTX, data: *const (), len: u64) -> i32;
    fn sha1_final(md: *mut u8, c: *mut SHACTX) -> i32;
    fn sha1_transform(c: *mut SHACTX, data: *const u8) -> ();
    fn sha1(d: *const u8, n: u64, md: *mut u8) -> *mut u8;
    fn sha224_init(c: *mut SHA256CTX) -> i32;
    fn sha224_update(c: *mut SHA256CTX, data: *const (), len: u64) -> i32;
    fn sha224_final(md: *mut u8, c: *mut SHA256CTX) -> i32;
    fn sha256_init(c: *mut SHA256CTX) -> i32;
    fn sha256_update(c: *mut SHA256CTX, data: *const (), len: u64) -> i32;
    fn sha256_final(md: *mut u8, c: *mut SHA256CTX) -> i32;
    fn sha256_transform(c: *mut SHA256CTX, data: *const u8) -> ();
    fn sha224(d: *const u8, n: u64, md: *mut u8) -> *mut u8;
    fn sha256(d: *const u8, n: u64, md: *mut u8) -> *mut u8;
    fn sha384_init(c: *mut SHA512CTX) -> i32;
    fn sha384_update(c: *mut SHA512CTX, data: *const (), len: u64) -> i32;
    fn sha384_final(md: *mut u8, c: *mut SHA512CTX) -> i32;
    fn sha512_init(c: *mut SHA512CTX) -> i32;
    fn sha512_update(c: *mut SHA512CTX, data: *const (), len: u64) -> i32;
    fn sha512_final(md: *mut u8, c: *mut SHA512CTX) -> i32;
    fn sha512_transform(c: *mut SHA512CTX, data: *const u8) -> ();
    fn sha384(d: *const u8, n: u64, md: *mut u8) -> *mut u8;
    fn sha512(d: *const u8, n: u64, md: *mut u8) -> *mut u8;
    fn buf_mem_new() -> *mut BUFMEM;
    fn buf_mem_new_ex(flags: u64) -> *mut BUFMEM;
    fn buf_mem_free(a: *mut BUFMEM) -> ();
    fn buf_mem_grow(str: *mut BUFMEM, len: u64) -> u64;
    fn buf_mem_grow_clean(str: *mut BUFMEM, len: u64) -> u64;
    fn buf_reverse(out: *mut u8, in__1: *const u8, siz: u64) -> ();
    fn evp_pkey_ctx_set_ec_paramgen_curve_nid(ctx: *mut EVPPKEYCTX, nid: i32) -> i32;
    fn evp_pkey_ctx_set_ec_param_enc(ctx: *mut EVPPKEYCTX, param_enc: i32) -> i32;
    fn evp_pkey_ctx_set_ecdh_cofactor_mode(ctx: *mut EVPPKEYCTX, cofactor_mode: i32) -> i32;
    fn evp_pkey_ctx_get_ecdh_cofactor_mode(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_ctx_set_ecdh_kdf_type(ctx: *mut EVPPKEYCTX, kdf: i32) -> i32;
    fn evp_pkey_ctx_get_ecdh_kdf_type(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_ctx_set_ecdh_kdf_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn evp_pkey_ctx_get_ecdh_kdf_md(ctx: *mut EVPPKEYCTX, md: *mut *const EVPMD) -> i32;
    fn evp_pkey_ctx_set_ecdh_kdf_outlen(ctx: *mut EVPPKEYCTX, len: i32) -> i32;
    fn evp_pkey_ctx_get_ecdh_kdf_outlen(ctx: *mut EVPPKEYCTX, len: *mut i32) -> i32;
    fn evp_pkey_ctx_set0_ecdh_kdf_ukm(ctx: *mut EVPPKEYCTX, ukm: *mut u8, len: i32) -> i32;
    fn evp_pkey_ctx_get0_ecdh_kdf_ukm(ctx: *mut EVPPKEYCTX, ukm: *mut *mut u8) -> i32;
    fn ossl_ec_curve_nid2name(nid: i32) -> *const i8;
    fn ec_g_fp_simple_method() -> *const ECMETHOD;
    fn ec_g_fp_mont_method() -> *const ECMETHOD;
    fn ec_g_fp_nist_method() -> *const ECMETHOD;
    fn ec_g_fp_nistp224_method() -> *const ECMETHOD;
    fn ec_g_fp_nistp256_method() -> *const ECMETHOD;
    fn ec_g_fp_nistp521_method() -> *const ECMETHOD;
    fn ec_gf2m_simple_method() -> *const ECMETHOD;
    fn ec_group_new(meth: *const ECMETHOD) -> *mut ECGROUP;
    fn ec_group_clear_free(group: *mut ECGROUP) -> ();
    fn ec_group_method_of(group: *const ECGROUP) -> *const ECMETHOD;
    fn ec_method_get_field_type(meth: *const ECMETHOD) -> i32;
    fn ec_group_free(group: *mut ECGROUP) -> ();
    fn ec_group_copy(dst: *mut ECGROUP, src: *const ECGROUP) -> i32;
    fn ec_group_dup(src: *const ECGROUP) -> *mut ECGROUP;
    fn ec_group_set_generator(
        group: *mut ECGROUP,
        generator: *const ECPOINT,
        order: *const BIGNUM,
        cofactor: *const BIGNUM,
    ) -> i32;
    fn ec_group_get0_generator(group: *const ECGROUP) -> *const ECPOINT;
    fn ec_group_get_mont_data(group: *const ECGROUP) -> *mut BNMONTCTX;
    fn ec_group_get_order(group: *const ECGROUP, order: *mut BIGNUM, ctx: *mut BNCTX) -> i32;
    fn ec_group_get0_order(group: *const ECGROUP) -> *const BIGNUM;
    fn ec_group_order_bits(group: *const ECGROUP) -> i32;
    fn ec_group_get_cofactor(group: *const ECGROUP, cofactor: *mut BIGNUM, ctx: *mut BNCTX) -> i32;
    fn ec_group_get0_cofactor(group: *const ECGROUP) -> *const BIGNUM;
    fn ec_group_set_curve_name(group: *mut ECGROUP, nid: i32) -> ();
    fn ec_group_get_curve_name(group: *const ECGROUP) -> i32;
    fn ec_group_get0_field(group: *const ECGROUP) -> *const BIGNUM;
    fn ec_group_get_field_type(group: *const ECGROUP) -> i32;
    fn ec_group_set_asn1_flag(group: *mut ECGROUP, flag: i32) -> ();
    fn ec_group_get_asn1_flag(group: *const ECGROUP) -> i32;
    fn ec_group_set_point_conversion_form(group: *mut ECGROUP, form: PointConversionFormT) -> ();
    fn ec_group_get_point_conversion_form(_: *const ECGROUP) -> PointConversionFormT;
    fn ec_group_get0_seed(x: *const ECGROUP) -> *mut u8;
    fn ec_group_get_seed_len(_: *const ECGROUP) -> u64;
    fn ec_group_set_seed(_: *mut ECGROUP, _: *const u8, len: u64) -> u64;
    fn ec_group_set_curve(
        group: *mut ECGROUP,
        p: *const BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_group_get_curve(
        group: *const ECGROUP,
        p: *mut BIGNUM,
        a: *mut BIGNUM,
        b: *mut BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_group_set_curve_g_fp(
        group: *mut ECGROUP,
        p: *const BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_group_get_curve_g_fp(
        group: *const ECGROUP,
        p: *mut BIGNUM,
        a: *mut BIGNUM,
        b: *mut BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_group_set_curve_gf2m(
        group: *mut ECGROUP,
        p: *const BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_group_get_curve_gf2m(
        group: *const ECGROUP,
        p: *mut BIGNUM,
        a: *mut BIGNUM,
        b: *mut BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_group_get_degree(group: *const ECGROUP) -> i32;
    fn ec_group_check(group: *const ECGROUP, ctx: *mut BNCTX) -> i32;
    fn ec_group_check_discriminant(group: *const ECGROUP, ctx: *mut BNCTX) -> i32;
    fn ec_group_cmp(a: *const ECGROUP, b: *const ECGROUP, ctx: *mut BNCTX) -> i32;
    fn ec_group_new_curve_g_fp(
        p: *const BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> *mut ECGROUP;
    fn ec_group_new_curve_gf2m(
        p: *const BIGNUM,
        a: *const BIGNUM,
        b: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> *mut ECGROUP;
    fn ec_group_new_from_params(
        params: *const OSSLPARAM,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut ECGROUP;
    fn ec_group_to_params(
        group: *const ECGROUP,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
        bnctx: *mut BNCTX,
    ) -> *mut OSSLPARAM;
    fn ec_group_new_by_curve_name_ex(
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
        nid: i32,
    ) -> *mut ECGROUP;
    fn ec_group_new_by_curve_name(nid: i32) -> *mut ECGROUP;
    fn ec_group_new_from_ecparameters(params: *const ECPARAMETERS) -> *mut ECGROUP;
    fn ec_group_get_ecparameters(
        group: *const ECGROUP,
        params: *mut ECPARAMETERS,
    ) -> *mut ECPARAMETERS;
    fn ec_group_new_from_ecpkparameters(params: *const ECPKPARAMETERS) -> *mut ECGROUP;
    fn ec_group_get_ecpkparameters(
        group: *const ECGROUP,
        params: *mut ECPKPARAMETERS,
    ) -> *mut ECPKPARAMETERS;
    fn ec_get_builtin_curves(r: *mut ECBuiltinCurve, nitems: u64) -> u64;
    fn ec_curve_nid2nist(nid: i32) -> *const i8;
    fn ec_curve_nist2nid(name: *const i8) -> i32;
    fn ec_group_check_named_curve(group: *const ECGROUP, nist_only: i32, ctx: *mut BNCTX) -> i32;
    fn ec_point_new(group: *const ECGROUP) -> *mut ECPOINT;
    fn ec_point_free(point: *mut ECPOINT) -> ();
    fn ec_point_clear_free(point: *mut ECPOINT) -> ();
    fn ec_point_copy(dst: *mut ECPOINT, src: *const ECPOINT) -> i32;
    fn ec_point_dup(src: *const ECPOINT, group: *const ECGROUP) -> *mut ECPOINT;
    fn ec_point_set_to_infinity(group: *const ECGROUP, point: *mut ECPOINT) -> i32;
    fn ec_point_method_of(point: *const ECPOINT) -> *const ECMETHOD;
    fn ec_point_set_jprojective_coordinates_g_fp(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        x: *const BIGNUM,
        y: *const BIGNUM,
        z: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_get_jprojective_coordinates_g_fp(
        group: *const ECGROUP,
        p: *const ECPOINT,
        x: *mut BIGNUM,
        y: *mut BIGNUM,
        z: *mut BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_set_affine_coordinates(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        x: *const BIGNUM,
        y: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_get_affine_coordinates(
        group: *const ECGROUP,
        p: *const ECPOINT,
        x: *mut BIGNUM,
        y: *mut BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_set_affine_coordinates_g_fp(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        x: *const BIGNUM,
        y: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_get_affine_coordinates_g_fp(
        group: *const ECGROUP,
        p: *const ECPOINT,
        x: *mut BIGNUM,
        y: *mut BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_set_compressed_coordinates(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        x: *const BIGNUM,
        y_bit: i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_set_compressed_coordinates_g_fp(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        x: *const BIGNUM,
        y_bit: i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_set_affine_coordinates_gf2m(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        x: *const BIGNUM,
        y: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_get_affine_coordinates_gf2m(
        group: *const ECGROUP,
        p: *const ECPOINT,
        x: *mut BIGNUM,
        y: *mut BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_set_compressed_coordinates_gf2m(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        x: *const BIGNUM,
        y_bit: i32,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_point2oct(
        group: *const ECGROUP,
        p: *const ECPOINT,
        form: PointConversionFormT,
        buf: *mut u8,
        len: u64,
        ctx: *mut BNCTX,
    ) -> u64;
    fn ec_point_oct2point(
        group: *const ECGROUP,
        p: *mut ECPOINT,
        buf: *const u8,
        len: u64,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_point2buf(
        group: *const ECGROUP,
        point: *const ECPOINT,
        form: PointConversionFormT,
        pbuf: *mut *mut u8,
        ctx: *mut BNCTX,
    ) -> u64;
    fn ec_point_point2bn(
        _: *const ECGROUP,
        _: *const ECPOINT,
        form: PointConversionFormT,
        _: *mut BIGNUM,
        _: *mut BNCTX,
    ) -> *mut BIGNUM;
    fn ec_point_bn2point(
        _: *const ECGROUP,
        _: *const BIGNUM,
        _: *mut ECPOINT,
        _: *mut BNCTX,
    ) -> *mut ECPOINT;
    fn ec_point_point2hex(
        _: *const ECGROUP,
        _: *const ECPOINT,
        form: PointConversionFormT,
        _: *mut BNCTX,
    ) -> *mut i8;
    fn ec_point_hex2point(
        _: *const ECGROUP,
        _: *const i8,
        _: *mut ECPOINT,
        _: *mut BNCTX,
    ) -> *mut ECPOINT;
    fn ec_point_add(
        group: *const ECGROUP,
        r: *mut ECPOINT,
        a: *const ECPOINT,
        b: *const ECPOINT,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_dbl(
        group: *const ECGROUP,
        r: *mut ECPOINT,
        a: *const ECPOINT,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_invert(group: *const ECGROUP, a: *mut ECPOINT, ctx: *mut BNCTX) -> i32;
    fn ec_point_is_at_infinity(group: *const ECGROUP, p: *const ECPOINT) -> i32;
    fn ec_point_is_on_curve(group: *const ECGROUP, point: *const ECPOINT, ctx: *mut BNCTX) -> i32;
    fn ec_point_cmp(
        group: *const ECGROUP,
        a: *const ECPOINT,
        b: *const ECPOINT,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_make_affine(group: *const ECGROUP, point: *mut ECPOINT, ctx: *mut BNCTX) -> i32;
    fn ec_poin_ts_make_affine(
        group: *const ECGROUP,
        num: u64,
        points: *mut *mut ECPOINT,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_poin_ts_mul(
        group: *const ECGROUP,
        r: *mut ECPOINT,
        n: *const BIGNUM,
        num: u64,
        p: *mut *const ECPOINT,
        m: *mut *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_point_mul(
        group: *const ECGROUP,
        r: *mut ECPOINT,
        n: *const BIGNUM,
        q: *const ECPOINT,
        m: *const BIGNUM,
        ctx: *mut BNCTX,
    ) -> i32;
    fn ec_group_precompute_mult(group: *mut ECGROUP, ctx: *mut BNCTX) -> i32;
    fn ec_group_have_precompute_mult(group: *const ECGROUP) -> i32;
    fn ecpkparameters_it() -> *const ASN1ITEM;
    fn ecpkparameters_new() -> *mut ECPKPARAMETERS;
    fn ecpkparameters_free(a: *mut ECPKPARAMETERS) -> ();
    fn ecparameters_it() -> *const ASN1ITEM;
    fn ecparameters_new() -> *mut ECPARAMETERS;
    fn ecparameters_free(a: *mut ECPARAMETERS) -> ();
    fn ec_group_get_basis_type(_: *const ECGROUP) -> i32;
    fn ec_group_get_trinomial_basis(_: *const ECGROUP, k: *mut u32) -> i32;
    fn ec_group_get_pentanomial_basis(
        _: *const ECGROUP,
        k1: *mut u32,
        k2: *mut u32,
        k3: *mut u32,
    ) -> i32;
    fn d2i_ecpk_parameters(_: *mut *mut ECGROUP, in__1: *mut *const u8, len: i64) -> *mut ECGROUP;
    fn i2d_ecpk_parameters(_: *const ECGROUP, out: *mut *mut u8) -> i32;
    fn ecpk_parameters_print(bp: *mut BIO, x: *const ECGROUP, off: i32) -> i32;
    fn ecpk_parameters_print_fp(fp: *mut FILE, x: *const ECGROUP, off: i32) -> i32;
    fn ec_key_new_ex(ctx: *mut OSSLLIBCTX, propq: *const i8) -> *mut ECKEY;
    fn ec_key_new() -> *mut ECKEY;
    fn ec_key_get_flags(key: *const ECKEY) -> i32;
    fn ec_key_set_flags(key: *mut ECKEY, flags: i32) -> ();
    fn ec_key_clear_flags(key: *mut ECKEY, flags: i32) -> ();
    fn ec_key_decoded_from_explicit_params(key: *const ECKEY) -> i32;
    fn ec_key_new_by_curve_name_ex(ctx: *mut OSSLLIBCTX, propq: *const i8, nid: i32) -> *mut ECKEY;
    fn ec_key_new_by_curve_name(nid: i32) -> *mut ECKEY;
    fn ec_key_free(key: *mut ECKEY) -> ();
    fn ec_key_copy(dst: *mut ECKEY, src: *const ECKEY) -> *mut ECKEY;
    fn ec_key_dup(src: *const ECKEY) -> *mut ECKEY;
    fn ec_key_up_ref(key: *mut ECKEY) -> i32;
    fn ec_key_get0_engine(eckey: *const ECKEY) -> *mut ENGINE;
    fn ec_key_get0_group(key: *const ECKEY) -> *const ECGROUP;
    fn ec_key_set_group(key: *mut ECKEY, group: *const ECGROUP) -> i32;
    fn ec_key_get0_private_key(key: *const ECKEY) -> *const BIGNUM;
    fn ec_key_set_private_key(key: *mut ECKEY, prv: *const BIGNUM) -> i32;
    fn ec_key_get0_public_key(key: *const ECKEY) -> *const ECPOINT;
    fn ec_key_set_public_key(key: *mut ECKEY, pub__1: *const ECPOINT) -> i32;
    fn ec_key_get_enc_flags(key: *const ECKEY) -> u32;
    fn ec_key_set_enc_flags(eckey: *mut ECKEY, flags: u32) -> ();
    fn ec_key_get_conv_form(key: *const ECKEY) -> PointConversionFormT;
    fn ec_key_set_conv_form(eckey: *mut ECKEY, cform: PointConversionFormT) -> ();
    fn ec_key_set_ex_data(key: *mut ECKEY, idx: i32, arg: *mut ()) -> i32;
    fn ec_key_get_ex_data(key: *const ECKEY, idx: i32) -> *mut ();
    fn ec_key_set_asn1_flag(eckey: *mut ECKEY, asn1_flag: i32) -> ();
    fn ec_key_precompute_mult(key: *mut ECKEY, ctx: *mut BNCTX) -> i32;
    fn ec_key_generate_key(key: *mut ECKEY) -> i32;
    fn ec_key_check_key(key: *const ECKEY) -> i32;
    fn ec_key_can_sign(eckey: *const ECKEY) -> i32;
    fn ec_key_set_public_key_affine_coordinates(
        key: *mut ECKEY,
        x: *mut BIGNUM,
        y: *mut BIGNUM,
    ) -> i32;
    fn ec_key_key2buf(
        key: *const ECKEY,
        form: PointConversionFormT,
        pbuf: *mut *mut u8,
        ctx: *mut BNCTX,
    ) -> u64;
    fn ec_key_oct2key(key: *mut ECKEY, buf: *const u8, len: u64, ctx: *mut BNCTX) -> i32;
    fn ec_key_oct2priv(key: *mut ECKEY, buf: *const u8, len: u64) -> i32;
    fn ec_key_priv2oct(key: *const ECKEY, buf: *mut u8, len: u64) -> u64;
    fn ec_key_priv2buf(eckey: *const ECKEY, pbuf: *mut *mut u8) -> u64;
    fn d2i_ec_private_key(key: *mut *mut ECKEY, in__1: *mut *const u8, len: i64) -> *mut ECKEY;
    fn i2d_ec_private_key(key: *const ECKEY, out: *mut *mut u8) -> i32;
    fn d2i_ec_parameters(key: *mut *mut ECKEY, in__1: *mut *const u8, len: i64) -> *mut ECKEY;
    fn i2d_ec_parameters(key: *const ECKEY, out: *mut *mut u8) -> i32;
    fn o2i_ec_public_key(key: *mut *mut ECKEY, in__1: *mut *const u8, len: i64) -> *mut ECKEY;
    fn i2o_ec_public_key(key: *const ECKEY, out: *mut *mut u8) -> i32;
    fn ec_parameters_print(bp: *mut BIO, key: *const ECKEY) -> i32;
    fn ec_key_print(bp: *mut BIO, key: *const ECKEY, off: i32) -> i32;
    fn ec_parameters_print_fp(fp: *mut FILE, key: *const ECKEY) -> i32;
    fn ec_key_print_fp(fp: *mut FILE, key: *const ECKEY, off: i32) -> i32;
    fn ec_key_open_ssl() -> *const ECKEYMETHOD;
    fn ec_key_get_default_method() -> *const ECKEYMETHOD;
    fn ec_key_set_default_method(meth: *const ECKEYMETHOD) -> ();
    fn ec_key_get_method(key: *const ECKEY) -> *const ECKEYMETHOD;
    fn ec_key_set_method(key: *mut ECKEY, meth: *const ECKEYMETHOD) -> i32;
    fn ec_key_new_method(engine: *mut ENGINE) -> *mut ECKEY;
    fn ecdh_kdf_x9_62(
        out: *mut u8,
        outlen: u64,
        z_1: *const u8,
        zlen_1: u64,
        sinfo: *const u8,
        sinfolen: u64,
        md: *const EVPMD,
    ) -> i32;
    fn ecdh_compute_key(
        out: *mut (),
        outlen: u64,
        pub_key: *const ECPOINT,
        ecdh: *const ECKEY,
        kdf_1: Option<unsafe extern "C" fn(*const (), u64, *mut (), *mut u64) -> *mut ()>,
    ) -> i32;
    fn ecdsa_sig_new() -> *mut ECDSASIG;
    fn ecdsa_sig_free(sig: *mut ECDSASIG) -> ();
    fn d2i_ecdsa_sig(a: *mut *mut ECDSASIG, in__1: *mut *const u8, len: i64) -> *mut ECDSASIG;
    fn i2d_ecdsa_sig(a: *const ECDSASIG, out: *mut *mut u8) -> i32;
    fn ecdsa_sig_get0(sig: *const ECDSASIG, pr: *mut *const BIGNUM, ps: *mut *const BIGNUM) -> ();
    fn ecdsa_sig_get0_r(sig: *const ECDSASIG) -> *const BIGNUM;
    fn ecdsa_sig_get0_s(sig: *const ECDSASIG) -> *const BIGNUM;
    fn ecdsa_sig_set0(sig: *mut ECDSASIG, r: *mut BIGNUM, s: *mut BIGNUM) -> i32;
    fn ecdsa_do_sign(dgst: *const u8, dgst_len: i32, eckey: *mut ECKEY) -> *mut ECDSASIG;
    fn ecdsa_do_sign_ex(
        dgst: *const u8,
        dgstlen: i32,
        kinv: *const BIGNUM,
        rp: *const BIGNUM,
        eckey: *mut ECKEY,
    ) -> *mut ECDSASIG;
    fn ecdsa_do_verify(
        dgst: *const u8,
        dgst_len: i32,
        sig: *const ECDSASIG,
        eckey: *mut ECKEY,
    ) -> i32;
    fn ecdsa_sign_setup(
        eckey: *mut ECKEY,
        ctx: *mut BNCTX,
        kinv: *mut *mut BIGNUM,
        rp: *mut *mut BIGNUM,
    ) -> i32;
    fn ecdsa_sign(
        type__1: i32,
        dgst: *const u8,
        dgstlen: i32,
        sig: *mut u8,
        siglen: *mut u32,
        eckey: *mut ECKEY,
    ) -> i32;
    fn ecdsa_sign_ex(
        type__1: i32,
        dgst: *const u8,
        dgstlen: i32,
        sig: *mut u8,
        siglen: *mut u32,
        kinv: *const BIGNUM,
        rp: *const BIGNUM,
        eckey: *mut ECKEY,
    ) -> i32;
    fn ecdsa_verify(
        type__1: i32,
        dgst: *const u8,
        dgstlen: i32,
        sig: *const u8,
        siglen: i32,
        eckey: *mut ECKEY,
    ) -> i32;
    fn ecdsa_size(eckey: *const ECKEY) -> i32;
    fn ec_key_method_new(meth: *const ECKEYMETHOD) -> *mut ECKEYMETHOD;
    fn ec_key_method_free(meth: *mut ECKEYMETHOD) -> ();
    fn ec_key_method_set_init(
        meth: *mut ECKEYMETHOD,
        init: Option<unsafe extern "C" fn(*mut EcKeySt) -> i32>,
        finish: Option<unsafe extern "C" fn(*mut EcKeySt) -> ()>,
        copy: Option<unsafe extern "C" fn(*mut EcKeySt, *const EcKeySt) -> i32>,
        set_group: Option<unsafe extern "C" fn(*mut EcKeySt, *const EcGroupSt) -> i32>,
        set_private: Option<unsafe extern "C" fn(*mut EcKeySt, *const BignumSt) -> i32>,
        set_public: Option<unsafe extern "C" fn(*mut EcKeySt, *const EcPointSt) -> i32>,
    ) -> ();
    fn ec_key_method_set_keygen(
        meth: *mut ECKEYMETHOD,
        keygen: Option<unsafe extern "C" fn(*mut EcKeySt) -> i32>,
    ) -> ();
    fn ec_key_method_set_compute_key(
        meth: *mut ECKEYMETHOD,
        ckey: Option<
            unsafe extern "C" fn(*mut *mut u8, *mut u64, *const EcPointSt, *const EcKeySt) -> i32,
        >,
    ) -> ();
    fn ec_key_method_set_sign(
        meth: *mut ECKEYMETHOD,
        sign: Option<
            unsafe extern "C" fn(
                i32,
                *const u8,
                i32,
                *mut u8,
                *mut u32,
                *const BignumSt,
                *const BignumSt,
                *mut EcKeySt,
            ) -> i32,
        >,
        sign_setup: Option<
            unsafe extern "C" fn(
                *mut EcKeySt,
                *mut BignumCtx,
                *mut *mut BignumSt,
                *mut *mut BignumSt,
            ) -> i32,
        >,
        sign_sig: Option<
            unsafe extern "C" fn(
                *const u8,
                i32,
                *const BignumSt,
                *const BignumSt,
                *mut EcKeySt,
            ) -> *mut ECDSASIGSt,
        >,
    ) -> ();
    fn ec_key_method_set_verify(
        meth: *mut ECKEYMETHOD,
        verify: Option<
            unsafe extern "C" fn(i32, *const u8, i32, *const u8, i32, *mut EcKeySt) -> i32,
        >,
        verify_sig: Option<
            unsafe extern "C" fn(*const u8, i32, *const ECDSASIGSt, *mut EcKeySt) -> i32,
        >,
    ) -> ();
    fn ec_key_method_get_init(
        meth: *const ECKEYMETHOD,
        pinit: *mut unsafe extern "C" fn(*mut EcKeySt) -> i32,
        pfinish: *mut unsafe extern "C" fn(*mut EcKeySt) -> (),
        pcopy: *mut unsafe extern "C" fn(*mut EcKeySt, *const EcKeySt) -> i32,
        pset_group: *mut unsafe extern "C" fn(*mut EcKeySt, *const EcGroupSt) -> i32,
        pset_private: *mut unsafe extern "C" fn(*mut EcKeySt, *const BignumSt) -> i32,
        pset_public: *mut unsafe extern "C" fn(*mut EcKeySt, *const EcPointSt) -> i32,
    ) -> ();
    fn ec_key_method_get_keygen(
        meth: *const ECKEYMETHOD,
        pkeygen: *mut unsafe extern "C" fn(*mut EcKeySt) -> i32,
    ) -> ();
    fn ec_key_method_get_compute_key(
        meth: *const ECKEYMETHOD,
        pck: *mut unsafe extern "C" fn(
            *mut *mut u8,
            *mut u64,
            *const EcPointSt,
            *const EcKeySt,
        ) -> i32,
    ) -> ();
    fn ec_key_method_get_sign(
        meth: *const ECKEYMETHOD,
        psign: *mut unsafe extern "C" fn(
            i32,
            *const u8,
            i32,
            *mut u8,
            *mut u32,
            *const BignumSt,
            *const BignumSt,
            *mut EcKeySt,
        ) -> i32,
        psign_setup: *mut unsafe extern "C" fn(
            *mut EcKeySt,
            *mut BignumCtx,
            *mut *mut BignumSt,
            *mut *mut BignumSt,
        ) -> i32,
        psign_sig: *mut unsafe extern "C" fn(
            *const u8,
            i32,
            *const BignumSt,
            *const BignumSt,
            *mut EcKeySt,
        ) -> *mut ECDSASIGSt,
    ) -> ();
    fn ec_key_method_get_verify(
        meth: *const ECKEYMETHOD,
        pverify: *mut unsafe extern "C" fn(
            i32,
            *const u8,
            i32,
            *const u8,
            i32,
            *mut EcKeySt,
        ) -> i32,
        pverify_sig: *mut unsafe extern "C" fn(
            *const u8,
            i32,
            *const ECDSASIGSt,
            *mut EcKeySt,
        ) -> i32,
    ) -> ();
    fn evp_pkey_ctx_set_dh_paramgen_type(ctx: *mut EVPPKEYCTX, typ: i32) -> i32;
    fn evp_pkey_ctx_set_dh_paramgen_gindex(ctx: *mut EVPPKEYCTX, gindex: i32) -> i32;
    fn evp_pkey_ctx_set_dh_paramgen_seed(
        ctx: *mut EVPPKEYCTX,
        seed: *const u8,
        seedlen: u64,
    ) -> i32;
    fn evp_pkey_ctx_set_dh_paramgen_prime_len(ctx: *mut EVPPKEYCTX, pbits: i32) -> i32;
    fn evp_pkey_ctx_set_dh_paramgen_subprime_len(ctx: *mut EVPPKEYCTX, qlen: i32) -> i32;
    fn evp_pkey_ctx_set_dh_paramgen_generator(ctx: *mut EVPPKEYCTX, gen__1: i32) -> i32;
    fn evp_pkey_ctx_set_dh_nid(ctx: *mut EVPPKEYCTX, nid: i32) -> i32;
    fn evp_pkey_ctx_set_dh_rfc5114(ctx: *mut EVPPKEYCTX, gen__1: i32) -> i32;
    fn evp_pkey_ctx_set_dhx_rfc5114(ctx: *mut EVPPKEYCTX, gen__1: i32) -> i32;
    fn evp_pkey_ctx_set_dh_pad(ctx: *mut EVPPKEYCTX, pad: i32) -> i32;
    fn evp_pkey_ctx_set_dh_kdf_type(ctx: *mut EVPPKEYCTX, kdf: i32) -> i32;
    fn evp_pkey_ctx_get_dh_kdf_type(ctx: *mut EVPPKEYCTX) -> i32;
    fn evp_pkey_ctx_set0_dh_kdf_oid(ctx: *mut EVPPKEYCTX, oid: *mut ASN1OBJECT) -> i32;
    fn evp_pkey_ctx_get0_dh_kdf_oid(ctx: *mut EVPPKEYCTX, oid: *mut *mut ASN1OBJECT) -> i32;
    fn evp_pkey_ctx_set_dh_kdf_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn evp_pkey_ctx_get_dh_kdf_md(ctx: *mut EVPPKEYCTX, md: *mut *const EVPMD) -> i32;
    fn evp_pkey_ctx_set_dh_kdf_outlen(ctx: *mut EVPPKEYCTX, len: i32) -> i32;
    fn evp_pkey_ctx_get_dh_kdf_outlen(ctx: *mut EVPPKEYCTX, len: *mut i32) -> i32;
    fn evp_pkey_ctx_set0_dh_kdf_ukm(ctx: *mut EVPPKEYCTX, ukm: *mut u8, len: i32) -> i32;
    fn evp_pkey_ctx_get0_dh_kdf_ukm(ctx: *mut EVPPKEYCTX, ukm: *mut *mut u8) -> i32;
    fn d_hparams_it() -> *const ASN1ITEM;
    fn d_hparams_dup(a: *const DH) -> *mut DH;
    fn dh_open_ssl() -> *const DHMETHOD;
    fn dh_set_default_method(meth: *const DHMETHOD) -> ();
    fn dh_get_default_method() -> *const DHMETHOD;
    fn dh_set_method(dh: *mut DH, meth: *const DHMETHOD) -> i32;
    fn dh_new_method(engine: *mut ENGINE) -> *mut DH;
    fn dh_new() -> *mut DH;
    fn dh_free(dh: *mut DH) -> ();
    fn dh_up_ref(dh: *mut DH) -> i32;
    fn dh_bits(dh: *const DH) -> i32;
    fn dh_size(dh: *const DH) -> i32;
    fn dh_security_bits(dh: *const DH) -> i32;
    fn dh_set_ex_data(d: *mut DH, idx: i32, arg: *mut ()) -> i32;
    fn dh_get_ex_data(d: *const DH, idx: i32) -> *mut ();
    fn dh_generate_parameters_ex(
        dh: *mut DH,
        prime_len: i32,
        generator: i32,
        cb: *mut BNGENCB,
    ) -> i32;
    fn dh_check_params_ex(dh: *const DH) -> i32;
    fn dh_check_ex(dh: *const DH) -> i32;
    fn dh_check_pub_key_ex(dh: *const DH, pub_key: *const BIGNUM) -> i32;
    fn dh_check_params(dh: *const DH, ret: *mut i32) -> i32;
    fn dh_check(dh: *const DH, codes: *mut i32) -> i32;
    fn dh_check_pub_key(dh: *const DH, pub_key: *const BIGNUM, codes: *mut i32) -> i32;
    fn dh_generate_key(dh: *mut DH) -> i32;
    fn dh_compute_key(key: *mut u8, pub_key: *const BIGNUM, dh: *mut DH) -> i32;
    fn dh_compute_key_padded(key: *mut u8, pub_key: *const BIGNUM, dh: *mut DH) -> i32;
    fn d2i_d_hparams(a: *mut *mut DH, in__1: *mut *const u8, len: i64) -> *mut DH;
    fn i2d_d_hparams(a: *const DH, out: *mut *mut u8) -> i32;
    fn d2i_d_hxparams(a: *mut *mut DH, in__1: *mut *const u8, len: i64) -> *mut DH;
    fn i2d_d_hxparams(a: *const DH, out: *mut *mut u8) -> i32;
    fn d_hparams_print_fp(fp: *mut FILE, x: *const DH) -> i32;
    fn d_hparams_print(bp: *mut BIO, x: *const DH) -> i32;
    fn dh_get_1024_160() -> *mut DH;
    fn dh_get_2048_224() -> *mut DH;
    fn dh_get_2048_256() -> *mut DH;
    fn dh_new_by_nid(nid: i32) -> *mut DH;
    fn dh_get_nid(dh: *const DH) -> i32;
    fn dh_kdf_x9_42(
        out: *mut u8,
        outlen: u64,
        z_1: *const u8,
        zlen_1: u64,
        key_oid: *mut ASN1OBJECT,
        ukm: *const u8,
        ukmlen: u64,
        md: *const EVPMD,
    ) -> i32;
    fn dh_get0_pqg(
        dh: *const DH,
        p: *mut *const BIGNUM,
        q: *mut *const BIGNUM,
        g: *mut *const BIGNUM,
    ) -> ();
    fn dh_set0_pqg(dh: *mut DH, p: *mut BIGNUM, q: *mut BIGNUM, g: *mut BIGNUM) -> i32;
    fn dh_get0_key(dh: *const DH, pub_key: *mut *const BIGNUM, priv_key: *mut *const BIGNUM) -> ();
    fn dh_set0_key(dh: *mut DH, pub_key: *mut BIGNUM, priv_key: *mut BIGNUM) -> i32;
    fn dh_get0_p(dh: *const DH) -> *const BIGNUM;
    fn dh_get0_q(dh: *const DH) -> *const BIGNUM;
    fn dh_get0_g(dh: *const DH) -> *const BIGNUM;
    fn dh_get0_priv_key(dh: *const DH) -> *const BIGNUM;
    fn dh_get0_pub_key(dh: *const DH) -> *const BIGNUM;
    fn dh_clear_flags(dh: *mut DH, flags: i32) -> ();
    fn dh_test_flags(dh: *const DH, flags: i32) -> i32;
    fn dh_set_flags(dh: *mut DH, flags: i32) -> ();
    fn dh_get0_engine(d: *mut DH) -> *mut ENGINE;
    fn dh_get_length(dh: *const DH) -> i64;
    fn dh_set_length(dh: *mut DH, length: i64) -> i32;
    fn dh_meth_new(name: *const i8, flags: i32) -> *mut DHMETHOD;
    fn dh_meth_free(dhm: *mut DHMETHOD) -> ();
    fn dh_meth_dup(dhm: *const DHMETHOD) -> *mut DHMETHOD;
    fn dh_meth_get0_name(dhm: *const DHMETHOD) -> *const i8;
    fn dh_meth_set1_name(dhm: *mut DHMETHOD, name: *const i8) -> i32;
    fn dh_meth_get_flags(dhm: *const DHMETHOD) -> i32;
    fn dh_meth_set_flags(dhm: *mut DHMETHOD, flags: i32) -> i32;
    fn dh_meth_get0_app_data(dhm: *const DHMETHOD) -> *mut ();
    fn dh_meth_set0_app_data(dhm: *mut DHMETHOD, app_data: *mut ()) -> i32;
    fn dh_meth_get_generate_key(dhm: *const DHMETHOD) -> unsafe extern "C" fn(*mut DhSt) -> i32;
    fn dh_meth_set_generate_key(
        dhm: *mut DHMETHOD,
        generate_key: Option<unsafe extern "C" fn(*mut DhSt) -> i32>,
    ) -> i32;
    fn dh_meth_get_compute_key(
        dhm: *const DHMETHOD,
    ) -> unsafe extern "C" fn(*mut u8, *const BignumSt, *mut DhSt) -> i32;
    fn dh_meth_set_compute_key(
        dhm: *mut DHMETHOD,
        compute_key: Option<unsafe extern "C" fn(*mut u8, *const BignumSt, *mut DhSt) -> i32>,
    ) -> i32;
    fn dh_meth_get_bn_mod_exp(
        dhm: *const DHMETHOD,
    ) -> unsafe extern "C" fn(
        *const DhSt,
        *mut BignumSt,
        *const BignumSt,
        *const BignumSt,
        *const BignumSt,
        *mut BignumCtx,
        *mut BnMontCtxSt,
    ) -> i32;
    fn dh_meth_set_bn_mod_exp(
        dhm: *mut DHMETHOD,
        bn_mod_exp: Option<
            unsafe extern "C" fn(
                *const DhSt,
                *mut BignumSt,
                *const BignumSt,
                *const BignumSt,
                *const BignumSt,
                *mut BignumCtx,
                *mut BnMontCtxSt,
            ) -> i32,
        >,
    ) -> i32;
    fn dh_meth_get_init(dhm: *const DHMETHOD) -> unsafe extern "C" fn(*mut DhSt) -> i32;
    fn dh_meth_set_init(
        dhm: *mut DHMETHOD,
        init: Option<unsafe extern "C" fn(*mut DhSt) -> i32>,
    ) -> i32;
    fn dh_meth_get_finish(dhm: *const DHMETHOD) -> unsafe extern "C" fn(*mut DhSt) -> i32;
    fn dh_meth_set_finish(
        dhm: *mut DHMETHOD,
        finish: Option<unsafe extern "C" fn(*mut DhSt) -> i32>,
    ) -> i32;
    fn dh_meth_get_generate_params(
        dhm: *const DHMETHOD,
    ) -> unsafe extern "C" fn(*mut DhSt, i32, i32, *mut BnGencbSt) -> i32;
    fn dh_meth_set_generate_params(
        dhm: *mut DHMETHOD,
        generate_params: Option<unsafe extern "C" fn(*mut DhSt, i32, i32, *mut BnGencbSt) -> i32>,
    ) -> i32;
    fn dh_generate_parameters(
        prime_len: i32,
        generator: i32,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut ()) -> ()>,
        cb_arg: *mut (),
    ) -> *mut DH;
    fn evp_pkey_ctx_set_dsa_paramgen_bits(ctx: *mut EVPPKEYCTX, nbits: i32) -> i32;
    fn evp_pkey_ctx_set_dsa_paramgen_q_bits(ctx: *mut EVPPKEYCTX, qbits: i32) -> i32;
    fn evp_pkey_ctx_set_dsa_paramgen_md_props(
        ctx: *mut EVPPKEYCTX,
        md_name: *const i8,
        md_properties: *const i8,
    ) -> i32;
    fn evp_pkey_ctx_set_dsa_paramgen_gindex(ctx: *mut EVPPKEYCTX, gindex: i32) -> i32;
    fn evp_pkey_ctx_set_dsa_paramgen_type(ctx: *mut EVPPKEYCTX, name: *const i8) -> i32;
    fn evp_pkey_ctx_set_dsa_paramgen_seed(
        ctx: *mut EVPPKEYCTX,
        seed: *const u8,
        seedlen: u64,
    ) -> i32;
    fn evp_pkey_ctx_set_dsa_paramgen_md(ctx: *mut EVPPKEYCTX, md: *const EVPMD) -> i32;
    fn dsa_sig_new() -> *mut DSASIG;
    fn dsa_sig_free(a: *mut DSASIG) -> ();
    fn d2i_dsa_sig(a: *mut *mut DSASIG, in__1: *mut *const u8, len: i64) -> *mut DSASIG;
    fn i2d_dsa_sig(a: *const DSASIG, out: *mut *mut u8) -> i32;
    fn dsa_sig_get0(sig: *const DSASIG, pr: *mut *const BIGNUM, ps: *mut *const BIGNUM) -> ();
    fn dsa_sig_set0(sig: *mut DSASIG, r: *mut BIGNUM, s: *mut BIGNUM) -> i32;
    fn ds_aparams_dup(a: *const DSA) -> *mut DSA;
    fn dsa_do_sign(dgst: *const u8, dlen: i32, dsa: *mut DSA) -> *mut DSASIG;
    fn dsa_do_verify(dgst: *const u8, dgst_len: i32, sig: *mut DSASIG, dsa: *mut DSA) -> i32;
    fn dsa_open_ssl() -> *const DSAMETHOD;
    fn dsa_set_default_method(_: *const DSAMETHOD) -> ();
    fn dsa_get_default_method() -> *const DSAMETHOD;
    fn dsa_set_method(dsa: *mut DSA, _: *const DSAMETHOD) -> i32;
    fn dsa_get_method(d: *mut DSA) -> *const DSAMETHOD;
    fn dsa_new() -> *mut DSA;
    fn dsa_new_method(engine: *mut ENGINE) -> *mut DSA;
    fn dsa_free(r: *mut DSA) -> ();
    fn dsa_up_ref(r: *mut DSA) -> i32;
    fn dsa_size(_: *const DSA) -> i32;
    fn dsa_bits(d: *const DSA) -> i32;
    fn dsa_security_bits(d: *const DSA) -> i32;
    fn dsa_sign_setup(
        dsa: *mut DSA,
        ctx_in: *mut BNCTX,
        kinvp: *mut *mut BIGNUM,
        rp: *mut *mut BIGNUM,
    ) -> i32;
    fn dsa_sign(
        type__1: i32,
        dgst: *const u8,
        dlen: i32,
        sig: *mut u8,
        siglen: *mut u32,
        dsa: *mut DSA,
    ) -> i32;
    fn dsa_verify(
        type__1: i32,
        dgst: *const u8,
        dgst_len: i32,
        sigbuf: *const u8,
        siglen: i32,
        dsa: *mut DSA,
    ) -> i32;
    fn dsa_set_ex_data(d: *mut DSA, idx: i32, arg: *mut ()) -> i32;
    fn dsa_get_ex_data(d: *const DSA, idx: i32) -> *mut ();
    fn d2i_dsa_public_key(a: *mut *mut DSA, in__1: *mut *const u8, len: i64) -> *mut DSA;
    fn i2d_dsa_public_key(a: *const DSA, out: *mut *mut u8) -> i32;
    fn d2i_dsa_private_key(a: *mut *mut DSA, in__1: *mut *const u8, len: i64) -> *mut DSA;
    fn i2d_dsa_private_key(a: *const DSA, out: *mut *mut u8) -> i32;
    fn d2i_ds_aparams(a: *mut *mut DSA, in__1: *mut *const u8, len: i64) -> *mut DSA;
    fn i2d_ds_aparams(a: *const DSA, out: *mut *mut u8) -> i32;
    fn dsa_generate_parameters(
        bits: i32,
        seed: *mut u8,
        seed_len: i32,
        counter_ret: *mut i32,
        h_ret: *mut u64,
        callback: Option<unsafe extern "C" fn(i32, i32, *mut ()) -> ()>,
        cb_arg: *mut (),
    ) -> *mut DSA;
    fn dsa_generate_parameters_ex(
        dsa: *mut DSA,
        bits: i32,
        seed: *const u8,
        seed_len: i32,
        counter_ret: *mut i32,
        h_ret: *mut u64,
        cb: *mut BNGENCB,
    ) -> i32;
    fn dsa_generate_key(a: *mut DSA) -> i32;
    fn ds_aparams_print(bp: *mut BIO, x: *const DSA) -> i32;
    fn dsa_print(bp: *mut BIO, x: *const DSA, off: i32) -> i32;
    fn ds_aparams_print_fp(fp: *mut FILE, x: *const DSA) -> i32;
    fn dsa_print_fp(bp: *mut FILE, x: *const DSA, off: i32) -> i32;
    fn dsa_dup_dh(r: *const DSA) -> *mut DH;
    fn dsa_get0_pqg(
        d: *const DSA,
        p: *mut *const BIGNUM,
        q: *mut *const BIGNUM,
        g: *mut *const BIGNUM,
    ) -> ();
    fn dsa_set0_pqg(d: *mut DSA, p: *mut BIGNUM, q: *mut BIGNUM, g: *mut BIGNUM) -> i32;
    fn dsa_get0_key(d: *const DSA, pub_key: *mut *const BIGNUM, priv_key: *mut *const BIGNUM)
        -> ();
    fn dsa_set0_key(d: *mut DSA, pub_key: *mut BIGNUM, priv_key: *mut BIGNUM) -> i32;
    fn dsa_get0_p(d: *const DSA) -> *const BIGNUM;
    fn dsa_get0_q(d: *const DSA) -> *const BIGNUM;
    fn dsa_get0_g(d: *const DSA) -> *const BIGNUM;
    fn dsa_get0_pub_key(d: *const DSA) -> *const BIGNUM;
    fn dsa_get0_priv_key(d: *const DSA) -> *const BIGNUM;
    fn dsa_clear_flags(d: *mut DSA, flags: i32) -> ();
    fn dsa_test_flags(d: *const DSA, flags: i32) -> i32;
    fn dsa_set_flags(d: *mut DSA, flags: i32) -> ();
    fn dsa_get0_engine(d: *mut DSA) -> *mut ENGINE;
    fn dsa_meth_new(name: *const i8, flags: i32) -> *mut DSAMETHOD;
    fn dsa_meth_free(dsam: *mut DSAMETHOD) -> ();
    fn dsa_meth_dup(dsam: *const DSAMETHOD) -> *mut DSAMETHOD;
    fn dsa_meth_get0_name(dsam: *const DSAMETHOD) -> *const i8;
    fn dsa_meth_set1_name(dsam: *mut DSAMETHOD, name: *const i8) -> i32;
    fn dsa_meth_get_flags(dsam: *const DSAMETHOD) -> i32;
    fn dsa_meth_set_flags(dsam: *mut DSAMETHOD, flags: i32) -> i32;
    fn dsa_meth_get0_app_data(dsam: *const DSAMETHOD) -> *mut ();
    fn dsa_meth_set0_app_data(dsam: *mut DSAMETHOD, app_data: *mut ()) -> i32;
    fn dsa_meth_get_sign(
        dsam: *const DSAMETHOD,
    ) -> unsafe extern "C" fn(*const u8, i32, *mut DsaSt) -> *mut DSASIGSt;
    fn dsa_meth_set_sign(
        dsam: *mut DSAMETHOD,
        sign: Option<unsafe extern "C" fn(*const u8, i32, *mut DsaSt) -> *mut DSASIGSt>,
    ) -> i32;
    fn dsa_meth_get_sign_setup(
        dsam: *const DSAMETHOD,
    ) -> unsafe extern "C" fn(
        *mut DsaSt,
        *mut BignumCtx,
        *mut *mut BignumSt,
        *mut *mut BignumSt,
    ) -> i32;
    fn dsa_meth_set_sign_setup(
        dsam: *mut DSAMETHOD,
        sign_setup: Option<
            unsafe extern "C" fn(
                *mut DsaSt,
                *mut BignumCtx,
                *mut *mut BignumSt,
                *mut *mut BignumSt,
            ) -> i32,
        >,
    ) -> i32;
    fn dsa_meth_get_verify(
        dsam: *const DSAMETHOD,
    ) -> unsafe extern "C" fn(*const u8, i32, *mut DSASIGSt, *mut DsaSt) -> i32;
    fn dsa_meth_set_verify(
        dsam: *mut DSAMETHOD,
        verify: Option<unsafe extern "C" fn(*const u8, i32, *mut DSASIGSt, *mut DsaSt) -> i32>,
    ) -> i32;
    fn dsa_meth_get_mod_exp(
        dsam: *const DSAMETHOD,
    ) -> unsafe extern "C" fn(
        *mut DsaSt,
        *mut BignumSt,
        *const BignumSt,
        *const BignumSt,
        *const BignumSt,
        *const BignumSt,
        *const BignumSt,
        *mut BignumCtx,
        *mut BnMontCtxSt,
    ) -> i32;
    fn dsa_meth_set_mod_exp(
        dsam: *mut DSAMETHOD,
        mod_exp: Option<
            unsafe extern "C" fn(
                *mut DsaSt,
                *mut BignumSt,
                *const BignumSt,
                *const BignumSt,
                *const BignumSt,
                *const BignumSt,
                *const BignumSt,
                *mut BignumCtx,
                *mut BnMontCtxSt,
            ) -> i32,
        >,
    ) -> i32;
    fn dsa_meth_get_bn_mod_exp(
        dsam: *const DSAMETHOD,
    ) -> unsafe extern "C" fn(
        *mut DsaSt,
        *mut BignumSt,
        *const BignumSt,
        *const BignumSt,
        *const BignumSt,
        *mut BignumCtx,
        *mut BnMontCtxSt,
    ) -> i32;
    fn dsa_meth_set_bn_mod_exp(
        dsam: *mut DSAMETHOD,
        bn_mod_exp: Option<
            unsafe extern "C" fn(
                *mut DsaSt,
                *mut BignumSt,
                *const BignumSt,
                *const BignumSt,
                *const BignumSt,
                *mut BignumCtx,
                *mut BnMontCtxSt,
            ) -> i32,
        >,
    ) -> i32;
    fn dsa_meth_get_init(dsam: *const DSAMETHOD) -> unsafe extern "C" fn(*mut DsaSt) -> i32;
    fn dsa_meth_set_init(
        dsam: *mut DSAMETHOD,
        init: Option<unsafe extern "C" fn(*mut DsaSt) -> i32>,
    ) -> i32;
    fn dsa_meth_get_finish(dsam: *const DSAMETHOD) -> unsafe extern "C" fn(*mut DsaSt) -> i32;
    fn dsa_meth_set_finish(
        dsam: *mut DSAMETHOD,
        finish: Option<unsafe extern "C" fn(*mut DsaSt) -> i32>,
    ) -> i32;
    fn dsa_meth_get_paramgen(
        dsam: *const DSAMETHOD,
    ) -> unsafe extern "C" fn(
        *mut DsaSt,
        i32,
        *const u8,
        i32,
        *mut i32,
        *mut u64,
        *mut BnGencbSt,
    ) -> i32;
    fn dsa_meth_set_paramgen(
        dsam: *mut DSAMETHOD,
        paramgen: Option<
            unsafe extern "C" fn(
                *mut DsaSt,
                i32,
                *const u8,
                i32,
                *mut i32,
                *mut u64,
                *mut BnGencbSt,
            ) -> i32,
        >,
    ) -> i32;
    fn dsa_meth_get_keygen(dsam: *const DSAMETHOD) -> unsafe extern "C" fn(*mut DsaSt) -> i32;
    fn dsa_meth_set_keygen(
        dsam: *mut DSAMETHOD,
        keygen: Option<unsafe extern "C" fn(*mut DsaSt) -> i32>,
    ) -> i32;
    fn x509_trust_set(t: *mut i32, trust: i32) -> i32;
    fn x509_trust_get_count() -> i32;
    fn x509_trust_get0(idx: i32) -> *mut X509TRUST;
    fn x509_trust_get_by_id(id: i32) -> i32;
    fn x509_trust_add(
        id: i32,
        flags: i32,
        ck: Option<unsafe extern "C" fn(*mut X509TrustSt, *mut X509St, i32) -> i32>,
        name: *const i8,
        arg1: i32,
        arg2: *mut (),
    ) -> i32;
    fn x509_trust_cleanup() -> ();
    fn x509_trust_get_flags(xp: *const X509TRUST) -> i32;
    fn x509_trust_get0_name(xp: *const X509TRUST) -> *mut i8;
    fn x509_trust_get_trust(xp: *const X509TRUST) -> i32;
    fn x509_trusted(x: *const X509) -> i32;
    fn x509_add1_trust_object(x: *mut X509, obj: *const ASN1OBJECT) -> i32;
    fn x509_add1_reject_object(x: *mut X509, obj: *const ASN1OBJECT) -> i32;
    fn x509_trust_clear(x: *mut X509) -> ();
    fn x509_reject_clear(x: *mut X509) -> ();
    fn x509_get0_trust_objects(x: *mut X509) -> *mut StackStASN1OBJECT;
    fn x509_get0_reject_objects(x: *mut X509) -> *mut StackStASN1OBJECT;
    fn x509_trust_set_default(
        trust: Option<unsafe extern "C" fn(i32, *mut X509St, i32) -> i32>,
    ) -> unsafe extern "C" fn(i32, *mut X509St, i32) -> i32;
    fn x509_check_trust(x: *mut X509, id: i32, flags: i32) -> i32;
    fn x509_verify_cert(ctx: *mut X509STORECTX) -> i32;
    fn x509_store_ctx_verify(ctx: *mut X509STORECTX) -> i32;
    fn x509_build_chain(
        target: *mut X509,
        certs: *mut StackStX509,
        store: *mut X509STORE,
        with_self_signed: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut StackStX509;
    fn x509_store_set_depth(store: *mut X509STORE, depth: i32) -> i32;
    fn x509_store_ctx_print_verify_cb(ok: i32, ctx: *mut X509STORECTX) -> i32;
    fn x509_store_ctx_set_depth(ctx: *mut X509STORECTX, depth: i32) -> ();
    fn x509_object_idx_by_subject(
        h: *mut StackStX509OBJECT,
        type__1: X509LOOKUPTYPE,
        name: *const X509NAME,
    ) -> i32;
    fn x509_object_retrieve_by_subject(
        h: *mut StackStX509OBJECT,
        type__1: X509LOOKUPTYPE,
        name: *const X509NAME,
    ) -> *mut X509OBJECT;
    fn x509_object_retrieve_match(h: *mut StackStX509OBJECT, x: *mut X509OBJECT)
        -> *mut X509OBJECT;
    fn x509_object_up_ref_count(a: *mut X509OBJECT) -> i32;
    fn x509_object_new() -> *mut X509OBJECT;
    fn x509_object_free(a: *mut X509OBJECT) -> ();
    fn x509_object_get_type(a: *const X509OBJECT) -> X509LOOKUPTYPE;
    fn x509_object_get0_x509(a: *const X509OBJECT) -> *mut X509;
    fn x509_object_set1_x509(a: *mut X509OBJECT, obj: *mut X509) -> i32;
    fn x509_object_get0_x509_crl(a: *const X509OBJECT) -> *mut X509CRL;
    fn x509_object_set1_x509_crl(a: *mut X509OBJECT, obj: *mut X509CRL) -> i32;
    fn x509_store_new() -> *mut X509STORE;
    fn x509_store_free(xs: *mut X509STORE) -> ();
    fn x509_store_lock(xs: *mut X509STORE) -> i32;
    fn x509_store_unlock(xs: *mut X509STORE) -> i32;
    fn x509_store_up_ref(xs: *mut X509STORE) -> i32;
    fn x509_store_get0_objects(xs: *const X509STORE) -> *mut StackStX509OBJECT;
    fn x509_store_get1_objects(xs: *mut X509STORE) -> *mut StackStX509OBJECT;
    fn x509_store_get1_all_certs(xs: *mut X509STORE) -> *mut StackStX509;
    fn x509_store_ctx_get1_certs(xs: *mut X509STORECTX, nm: *const X509NAME) -> *mut StackStX509;
    fn x509_store_ctx_get1_crls(
        st: *const X509STORECTX,
        nm: *const X509NAME,
    ) -> *mut StackStX509CRL;
    fn x509_store_set_flags(xs: *mut X509STORE, flags: u64) -> i32;
    fn x509_store_set_purpose(xs: *mut X509STORE, purpose: i32) -> i32;
    fn x509_store_set_trust(xs: *mut X509STORE, trust: i32) -> i32;
    fn x509_store_set1_param(xs: *mut X509STORE, pm: *const X509VERIFYPARAM) -> i32;
    fn x509_store_get0_param(xs: *const X509STORE) -> *mut X509VERIFYPARAM;
    fn x509_store_set_verify(
        xs: *mut X509STORE,
        verify: Option<unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32>,
    ) -> ();
    fn x509_store_ctx_set_verify(
        ctx: *mut X509STORECTX,
        verify: Option<unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32>,
    ) -> ();
    fn x509_store_get_verify(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_set_verify_cb(
        xs: *mut X509STORE,
        verify_cb: Option<unsafe extern "C" fn(i32, *mut X509StoreCtxSt) -> i32>,
    ) -> ();
    fn x509_store_get_verify_cb(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(i32, *mut X509StoreCtxSt) -> i32;
    fn x509_store_set_get_issuer(
        xs: *mut X509STORE,
        get_issuer: Option<
            unsafe extern "C" fn(*mut *mut X509St, *mut X509StoreCtxSt, *mut X509St) -> i32,
        >,
    ) -> ();
    fn x509_store_get_get_issuer(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut *mut X509St, *mut X509StoreCtxSt, *mut X509St) -> i32;
    fn x509_store_set_check_issued(
        xs: *mut X509STORE,
        check_issued: Option<
            unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509St, *mut X509St) -> i32,
        >,
    ) -> ();
    fn x509_store_get_check_issued(
        s: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509St, *mut X509St) -> i32;
    fn x509_store_set_check_revocation(
        xs: *mut X509STORE,
        check_revocation: Option<unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32>,
    ) -> ();
    fn x509_store_get_check_revocation(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_set_get_crl(
        xs: *mut X509STORE,
        get_crl: Option<
            unsafe extern "C" fn(*mut X509StoreCtxSt, *mut *mut X509CrlSt, *mut X509St) -> i32,
        >,
    ) -> ();
    fn x509_store_get_get_crl(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut *mut X509CrlSt, *mut X509St) -> i32;
    fn x509_store_set_check_crl(
        xs: *mut X509STORE,
        check_crl: Option<unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt) -> i32>,
    ) -> ();
    fn x509_store_get_check_crl(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt) -> i32;
    fn x509_store_set_cert_crl(
        xs: *mut X509STORE,
        cert_crl: Option<
            unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt, *mut X509St) -> i32,
        >,
    ) -> ();
    fn x509_store_get_cert_crl(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt, *mut X509St) -> i32;
    fn x509_store_set_check_policy(
        xs: *mut X509STORE,
        check_policy: Option<unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32>,
    ) -> ();
    fn x509_store_get_check_policy(
        s: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_set_lookup_certs(
        xs: *mut X509STORE,
        lookup_certs: Option<
            unsafe extern "C" fn(*mut X509StoreCtxSt, *const X509NameSt) -> *mut StackStX509,
        >,
    ) -> ();
    fn x509_store_get_lookup_certs(
        s: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *const X509NameSt) -> *mut StackStX509;
    fn x509_store_set_lookup_crls(
        xs: *mut X509STORE,
        lookup_crls: Option<
            unsafe extern "C" fn(*const X509StoreCtxSt, *const X509NameSt) -> *mut StackStX509CRL,
        >,
    ) -> ();
    fn x509_store_get_lookup_crls(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*const X509StoreCtxSt, *const X509NameSt) -> *mut StackStX509CRL;
    fn x509_store_set_cleanup(
        xs: *mut X509STORE,
        cleanup: Option<unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32>,
    ) -> ();
    fn x509_store_get_cleanup(
        xs: *const X509STORE,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_set_ex_data(xs: *mut X509STORE, idx: i32, data: *mut ()) -> i32;
    fn x509_store_get_ex_data(xs: *const X509STORE, idx: i32) -> *mut ();
    fn x509_store_ctx_new_ex(libctx: *mut OSSLLIBCTX, propq: *const i8) -> *mut X509STORECTX;
    fn x509_store_ctx_new() -> *mut X509STORECTX;
    fn x509_store_ctx_get1_issuer(
        issuer: *mut *mut X509,
        ctx: *mut X509STORECTX,
        x: *mut X509,
    ) -> i32;
    fn x509_store_ctx_free(ctx: *mut X509STORECTX) -> ();
    fn x509_store_ctx_init(
        ctx: *mut X509STORECTX,
        trust_store: *mut X509STORE,
        target: *mut X509,
        untrusted: *mut StackStX509,
    ) -> i32;
    fn x509_store_ctx_init_rpk(
        ctx: *mut X509STORECTX,
        trust_store: *mut X509STORE,
        rpk: *mut EVPPKEY,
    ) -> i32;
    fn x509_store_ctx_set0_trusted_stack(ctx: *mut X509STORECTX, sk: *mut StackStX509) -> ();
    fn x509_store_ctx_cleanup(ctx: *mut X509STORECTX) -> ();
    fn x509_store_ctx_get0_store(ctx: *const X509STORECTX) -> *mut X509STORE;
    fn x509_store_ctx_get0_cert(ctx: *const X509STORECTX) -> *mut X509;
    fn x509_store_ctx_get0_rpk(ctx: *const X509STORECTX) -> *mut EVPPKEY;
    fn x509_store_ctx_get0_untrusted(ctx: *const X509STORECTX) -> *mut StackStX509;
    fn x509_store_ctx_set0_untrusted(ctx: *mut X509STORECTX, sk: *mut StackStX509) -> ();
    fn x509_store_ctx_set_verify_cb(
        ctx: *mut X509STORECTX,
        verify: Option<unsafe extern "C" fn(i32, *mut X509StoreCtxSt) -> i32>,
    ) -> ();
    fn x509_store_ctx_get_verify_cb(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(i32, *mut X509StoreCtxSt) -> i32;
    fn x509_store_ctx_get_verify(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_ctx_get_get_issuer(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut *mut X509St, *mut X509StoreCtxSt, *mut X509St) -> i32;
    fn x509_store_ctx_get_check_issued(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509St, *mut X509St) -> i32;
    fn x509_store_ctx_get_check_revocation(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_ctx_set_get_crl(
        ctx: *mut X509STORECTX,
        get_crl: Option<
            unsafe extern "C" fn(*mut X509StoreCtxSt, *mut *mut X509CrlSt, *mut X509St) -> i32,
        >,
    ) -> ();
    fn x509_store_ctx_get_get_crl(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut *mut X509CrlSt, *mut X509St) -> i32;
    fn x509_store_ctx_get_check_crl(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt) -> i32;
    fn x509_store_ctx_get_cert_crl(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *mut X509CrlSt, *mut X509St) -> i32;
    fn x509_store_ctx_get_check_policy(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_ctx_get_lookup_certs(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt, *const X509NameSt) -> *mut StackStX509;
    fn x509_store_ctx_get_lookup_crls(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*const X509StoreCtxSt, *const X509NameSt) -> *mut StackStX509CRL;
    fn x509_store_ctx_get_cleanup(
        ctx: *const X509STORECTX,
    ) -> unsafe extern "C" fn(*mut X509StoreCtxSt) -> i32;
    fn x509_store_add_lookup(xs: *mut X509STORE, m: *mut X509LOOKUPMETHOD) -> *mut X509LOOKUP;
    fn x509_lookup_hash_dir() -> *mut X509LOOKUPMETHOD;
    fn x509_lookup_file() -> *mut X509LOOKUPMETHOD;
    fn x509_lookup_store() -> *mut X509LOOKUPMETHOD;
    fn x509_lookup_meth_new(name: *const i8) -> *mut X509LOOKUPMETHOD;
    fn x509_lookup_meth_free(method: *mut X509LOOKUPMETHOD) -> ();
    fn x509_lookup_meth_set_new_item(
        method: *mut X509LOOKUPMETHOD,
        new_item: Option<unsafe extern "C" fn(*mut X509LookupSt) -> i32>,
    ) -> i32;
    fn x509_lookup_meth_get_new_item(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt) -> i32;
    fn x509_lookup_meth_set_free(
        method: *mut X509LOOKUPMETHOD,
        free_fn: Option<unsafe extern "C" fn(*mut X509LookupSt) -> ()>,
    ) -> i32;
    fn x509_lookup_meth_get_free(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt) -> ();
    fn x509_lookup_meth_set_init(
        method: *mut X509LOOKUPMETHOD,
        init: Option<unsafe extern "C" fn(*mut X509LookupSt) -> i32>,
    ) -> i32;
    fn x509_lookup_meth_get_init(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt) -> i32;
    fn x509_lookup_meth_set_shutdown(
        method: *mut X509LOOKUPMETHOD,
        shutdown: Option<unsafe extern "C" fn(*mut X509LookupSt) -> i32>,
    ) -> i32;
    fn x509_lookup_meth_get_shutdown(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt) -> i32;
    fn x509_lookup_meth_set_ctrl(
        method: *mut X509LOOKUPMETHOD,
        ctrl_fn: Option<
            unsafe extern "C" fn(*mut X509LookupSt, i32, *const i8, i64, *mut *mut i8) -> i32,
        >,
    ) -> i32;
    fn x509_lookup_meth_get_ctrl(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt, i32, *const i8, i64, *mut *mut i8) -> i32;
    fn x509_lookup_meth_set_get_by_subject(
        method: *mut X509LOOKUPMETHOD,
        fn__1: Option<
            unsafe extern "C" fn(
                *mut X509LookupSt,
                u32,
                *const X509NameSt,
                *mut X509ObjectSt,
            ) -> i32,
        >,
    ) -> i32;
    fn x509_lookup_meth_get_get_by_subject(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt, u32, *const X509NameSt, *mut X509ObjectSt) -> i32;
    fn x509_lookup_meth_set_get_by_issuer_serial(
        method: *mut X509LOOKUPMETHOD,
        fn__1: Option<
            unsafe extern "C" fn(
                *mut X509LookupSt,
                u32,
                *const X509NameSt,
                *const Asn1StringSt,
                *mut X509ObjectSt,
            ) -> i32,
        >,
    ) -> i32;
    fn x509_lookup_meth_get_get_by_issuer_serial(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(
        *mut X509LookupSt,
        u32,
        *const X509NameSt,
        *const Asn1StringSt,
        *mut X509ObjectSt,
    ) -> i32;
    fn x509_lookup_meth_set_get_by_fingerprint(
        method: *mut X509LOOKUPMETHOD,
        fn__1: Option<
            unsafe extern "C" fn(*mut X509LookupSt, u32, *const u8, i32, *mut X509ObjectSt) -> i32,
        >,
    ) -> i32;
    fn x509_lookup_meth_get_get_by_fingerprint(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt, u32, *const u8, i32, *mut X509ObjectSt) -> i32;
    fn x509_lookup_meth_set_get_by_alias(
        method: *mut X509LOOKUPMETHOD,
        fn__1: Option<
            unsafe extern "C" fn(*mut X509LookupSt, u32, *const i8, i32, *mut X509ObjectSt) -> i32,
        >,
    ) -> i32;
    fn x509_lookup_meth_get_get_by_alias(
        method: *const X509LOOKUPMETHOD,
    ) -> unsafe extern "C" fn(*mut X509LookupSt, u32, *const i8, i32, *mut X509ObjectSt) -> i32;
    fn x509_store_add_cert(xs: *mut X509STORE, x: *mut X509) -> i32;
    fn x509_store_add_crl(xs: *mut X509STORE, x: *mut X509CRL) -> i32;
    fn x509_store_ctx_get_by_subject(
        vs: *const X509STORECTX,
        type__1: X509LOOKUPTYPE,
        name: *const X509NAME,
        ret: *mut X509OBJECT,
    ) -> i32;
    fn x509_store_ctx_get_obj_by_subject(
        vs: *mut X509STORECTX,
        type__1: X509LOOKUPTYPE,
        name: *const X509NAME,
    ) -> *mut X509OBJECT;
    fn x509_lookup_ctrl(
        ctx: *mut X509LOOKUP,
        cmd: i32,
        argc: *const i8,
        argl: i64,
        ret: *mut *mut i8,
    ) -> i32;
    fn x509_lookup_ctrl_ex(
        ctx: *mut X509LOOKUP,
        cmd: i32,
        argc: *const i8,
        argl: i64,
        ret: *mut *mut i8,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_load_cert_file(ctx: *mut X509LOOKUP, file: *const i8, type__1: i32) -> i32;
    fn x509_load_cert_file_ex(
        ctx: *mut X509LOOKUP,
        file: *const i8,
        type__1: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_load_crl_file(ctx: *mut X509LOOKUP, file: *const i8, type__1: i32) -> i32;
    fn x509_load_cert_crl_file(ctx: *mut X509LOOKUP, file: *const i8, type__1: i32) -> i32;
    fn x509_load_cert_crl_file_ex(
        ctx: *mut X509LOOKUP,
        file: *const i8,
        type__1: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_lookup_new(method: *mut X509LOOKUPMETHOD) -> *mut X509LOOKUP;
    fn x509_lookup_free(ctx: *mut X509LOOKUP) -> ();
    fn x509_lookup_init(ctx: *mut X509LOOKUP) -> i32;
    fn x509_lookup_by_subject(
        ctx: *mut X509LOOKUP,
        type__1: X509LOOKUPTYPE,
        name: *const X509NAME,
        ret: *mut X509OBJECT,
    ) -> i32;
    fn x509_lookup_by_subject_ex(
        ctx: *mut X509LOOKUP,
        type__1: X509LOOKUPTYPE,
        name: *const X509NAME,
        ret: *mut X509OBJECT,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_lookup_by_issuer_serial(
        ctx: *mut X509LOOKUP,
        type__1: X509LOOKUPTYPE,
        name: *const X509NAME,
        serial: *const ASN1INTEGER,
        ret: *mut X509OBJECT,
    ) -> i32;
    fn x509_lookup_by_fingerprint(
        ctx: *mut X509LOOKUP,
        type__1: X509LOOKUPTYPE,
        bytes: *const u8,
        len: i32,
        ret: *mut X509OBJECT,
    ) -> i32;
    fn x509_lookup_by_alias(
        ctx: *mut X509LOOKUP,
        type__1: X509LOOKUPTYPE,
        str: *const i8,
        len: i32,
        ret: *mut X509OBJECT,
    ) -> i32;
    fn x509_lookup_set_method_data(ctx: *mut X509LOOKUP, data: *mut ()) -> i32;
    fn x509_lookup_get_method_data(ctx: *const X509LOOKUP) -> *mut ();
    fn x509_lookup_get_store(ctx: *const X509LOOKUP) -> *mut X509STORE;
    fn x509_lookup_shutdown(ctx: *mut X509LOOKUP) -> i32;
    fn x509_store_load_file(xs: *mut X509STORE, file: *const i8) -> i32;
    fn x509_store_load_path(xs: *mut X509STORE, path: *const i8) -> i32;
    fn x509_store_load_store(xs: *mut X509STORE, store: *const i8) -> i32;
    fn x509_store_load_locations(s: *mut X509STORE, file: *const i8, dir: *const i8) -> i32;
    fn x509_store_set_default_paths(xs: *mut X509STORE) -> i32;
    fn x509_store_load_file_ex(
        xs: *mut X509STORE,
        file: *const i8,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_store_load_store_ex(
        xs: *mut X509STORE,
        store: *const i8,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_store_load_locations_ex(
        xs: *mut X509STORE,
        file: *const i8,
        dir: *const i8,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_store_set_default_paths_ex(
        xs: *mut X509STORE,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_store_ctx_set_ex_data(ctx: *mut X509STORECTX, idx: i32, data: *mut ()) -> i32;
    fn x509_store_ctx_get_ex_data(ctx: *const X509STORECTX, idx: i32) -> *mut ();
    fn x509_store_ctx_get_error(ctx: *const X509STORECTX) -> i32;
    fn x509_store_ctx_set_error(ctx: *mut X509STORECTX, s: i32) -> ();
    fn x509_store_ctx_get_error_depth(ctx: *const X509STORECTX) -> i32;
    fn x509_store_ctx_set_error_depth(ctx: *mut X509STORECTX, depth: i32) -> ();
    fn x509_store_ctx_get_current_cert(ctx: *const X509STORECTX) -> *mut X509;
    fn x509_store_ctx_set_current_cert(ctx: *mut X509STORECTX, x: *mut X509) -> ();
    fn x509_store_ctx_get0_current_issuer(ctx: *const X509STORECTX) -> *mut X509;
    fn x509_store_ctx_get0_current_crl(ctx: *const X509STORECTX) -> *mut X509CRL;
    fn x509_store_ctx_get0_parent_ctx(ctx: *const X509STORECTX) -> *mut X509STORECTX;
    fn x509_store_ctx_get0_chain(ctx: *const X509STORECTX) -> *mut StackStX509;
    fn x509_store_ctx_get1_chain(ctx: *const X509STORECTX) -> *mut StackStX509;
    fn x509_store_ctx_set_cert(ctx: *mut X509STORECTX, target: *mut X509) -> ();
    fn x509_store_ctx_set0_rpk(ctx: *mut X509STORECTX, target: *mut EVPPKEY) -> ();
    fn x509_store_ctx_set0_verified_chain(c: *mut X509STORECTX, sk: *mut StackStX509) -> ();
    fn x509_store_ctx_set0_crls(ctx: *mut X509STORECTX, sk: *mut StackStX509CRL) -> ();
    fn x509_store_ctx_set_ocsp_resp(ctx: *mut X509STORECTX, sk: *mut StackStOCSPRESPONSE) -> ();
    fn x509_store_ctx_set_purpose(ctx: *mut X509STORECTX, purpose: i32) -> i32;
    fn x509_store_ctx_set_trust(ctx: *mut X509STORECTX, trust: i32) -> i32;
    fn x509_store_ctx_purpose_inherit(
        ctx: *mut X509STORECTX,
        def_purpose: i32,
        purpose: i32,
        trust: i32,
    ) -> i32;
    fn x509_store_ctx_set_flags(ctx: *mut X509STORECTX, flags: u64) -> ();
    fn x509_store_ctx_set_time(ctx: *mut X509STORECTX, flags: u64, t: TimeT) -> ();
    fn x509_store_ctx_set_current_reasons(ctx: *mut X509STORECTX, current_reasons: u32) -> ();
    fn x509_store_ctx_get0_policy_tree(ctx: *const X509STORECTX) -> *mut X509POLICYTREE;
    fn x509_store_ctx_get_explicit_policy(ctx: *const X509STORECTX) -> i32;
    fn x509_store_ctx_get_num_untrusted(ctx: *const X509STORECTX) -> i32;
    fn x509_store_ctx_get0_param(ctx: *const X509STORECTX) -> *mut X509VERIFYPARAM;
    fn x509_store_ctx_set0_param(ctx: *mut X509STORECTX, param: *mut X509VERIFYPARAM) -> ();
    fn x509_store_ctx_set_default(ctx: *mut X509STORECTX, name: *const i8) -> i32;
    fn x509_store_ctx_set0_dane(ctx: *mut X509STORECTX, dane: *mut SSLDANE) -> ();
    fn x509_verify_param_new() -> *mut X509VERIFYPARAM;
    fn x509_verify_param_free(param: *mut X509VERIFYPARAM) -> ();
    fn x509_verify_param_inherit(to: *mut X509VERIFYPARAM, from: *const X509VERIFYPARAM) -> i32;
    fn x509_verify_param_set1(to: *mut X509VERIFYPARAM, from: *const X509VERIFYPARAM) -> i32;
    fn x509_verify_param_set1_name(param: *mut X509VERIFYPARAM, name: *const i8) -> i32;
    fn x509_verify_param_set_flags(param: *mut X509VERIFYPARAM, flags: u64) -> i32;
    fn x509_verify_param_clear_flags(param: *mut X509VERIFYPARAM, flags: u64) -> i32;
    fn x509_verify_param_get_flags(param: *const X509VERIFYPARAM) -> u64;
    fn x509_verify_param_set_purpose(param: *mut X509VERIFYPARAM, purpose: i32) -> i32;
    fn x509_verify_param_get_purpose(param: *const X509VERIFYPARAM) -> i32;
    fn x509_verify_param_set_trust(param: *mut X509VERIFYPARAM, trust: i32) -> i32;
    fn x509_verify_param_set_depth(param: *mut X509VERIFYPARAM, depth: i32) -> ();
    fn x509_verify_param_set_auth_level(param: *mut X509VERIFYPARAM, auth_level: i32) -> ();
    fn x509_verify_param_get_time(param: *const X509VERIFYPARAM) -> TimeT;
    fn x509_verify_param_set_time(param: *mut X509VERIFYPARAM, t: TimeT) -> ();
    fn x509_verify_param_add0_policy(param: *mut X509VERIFYPARAM, policy: *mut ASN1OBJECT) -> i32;
    fn x509_verify_param_set1_policies(
        param: *mut X509VERIFYPARAM,
        policies: *mut StackStASN1OBJECT,
    ) -> i32;
    fn x509_verify_param_set_inh_flags(param: *mut X509VERIFYPARAM, flags: u32) -> i32;
    fn x509_verify_param_get_inh_flags(param: *const X509VERIFYPARAM) -> u32;
    fn x509_verify_param_get0_host(param: *mut X509VERIFYPARAM, idx: i32) -> *mut i8;
    fn x509_verify_param_set1_host(
        param: *mut X509VERIFYPARAM,
        name: *const i8,
        namelen: u64,
    ) -> i32;
    fn x509_verify_param_add1_host(
        param: *mut X509VERIFYPARAM,
        name: *const i8,
        namelen: u64,
    ) -> i32;
    fn x509_verify_param_set_hostflags(param: *mut X509VERIFYPARAM, flags: u32) -> ();
    fn x509_verify_param_get_hostflags(param: *const X509VERIFYPARAM) -> u32;
    fn x509_verify_param_get0_peername(param: *const X509VERIFYPARAM) -> *mut i8;
    fn x509_verify_param_move_peername(_: *mut X509VERIFYPARAM, _: *mut X509VERIFYPARAM) -> ();
    fn x509_verify_param_get0_email(param: *mut X509VERIFYPARAM) -> *mut i8;
    fn x509_verify_param_set1_email(
        param: *mut X509VERIFYPARAM,
        email: *const i8,
        emaillen: u64,
    ) -> i32;
    fn x509_verify_param_get1_ip_asc(param: *mut X509VERIFYPARAM) -> *mut i8;
    fn x509_verify_param_set1_ip(param: *mut X509VERIFYPARAM, ip: *const u8, iplen: u64) -> i32;
    fn x509_verify_param_set1_ip_asc(param: *mut X509VERIFYPARAM, ipasc: *const i8) -> i32;
    fn x509_verify_param_get_depth(param: *const X509VERIFYPARAM) -> i32;
    fn x509_verify_param_get_auth_level(param: *const X509VERIFYPARAM) -> i32;
    fn x509_verify_param_get0_name(param: *const X509VERIFYPARAM) -> *const i8;
    fn x509_verify_param_add0_table(param: *mut X509VERIFYPARAM) -> i32;
    fn x509_verify_param_get_count() -> i32;
    fn x509_verify_param_get0(id: i32) -> *const X509VERIFYPARAM;
    fn x509_verify_param_lookup(name: *const i8) -> *const X509VERIFYPARAM;
    fn x509_verify_param_table_cleanup() -> ();
    fn x509_policy_check(
        ptree: *mut *mut X509POLICYTREE,
        pexplicit_policy: *mut i32,
        certs: *mut StackStX509,
        policy_oids: *mut StackStASN1OBJECT,
        flags: u32,
    ) -> i32;
    fn x509_policy_tree_free(tree: *mut X509POLICYTREE) -> ();
    fn x509_policy_tree_level_count(tree: *const X509POLICYTREE) -> i32;
    fn x509_policy_tree_get0_level(tree: *const X509POLICYTREE, i: i32) -> *mut X509POLICYLEVEL;
    fn x509_policy_tree_get0_policies(tree: *const X509POLICYTREE) -> *mut StackStX509POLICYNODE;
    fn x509_policy_tree_get0_user_policies(
        tree: *const X509POLICYTREE,
    ) -> *mut StackStX509POLICYNODE;
    fn x509_policy_level_node_count(level: *mut X509POLICYLEVEL) -> i32;
    fn x509_policy_level_get0_node(level: *const X509POLICYLEVEL, i: i32) -> *mut X509POLICYNODE;
    fn x509_policy_node_get0_policy(node: *const X509POLICYNODE) -> *const ASN1OBJECT;
    fn x509_policy_node_get0_qualifiers(node: *const X509POLICYNODE) -> *mut StackStPOLICYQUALINFO;
    fn x509_policy_node_get0_parent(node: *const X509POLICYNODE) -> *const X509POLICYNODE;
    fn pkcs7_issuer_and_serial_new() -> *mut PKCS7ISSUERANDSERIAL;
    fn pkcs7_issuer_and_serial_free(a: *mut PKCS7ISSUERANDSERIAL) -> ();
    fn d2i_pkcs7_issuer_and_serial(
        a: *mut *mut PKCS7ISSUERANDSERIAL,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7ISSUERANDSERIAL;
    fn i2d_pkcs7_issuer_and_serial(a: *const PKCS7ISSUERANDSERIAL, out: *mut *mut u8) -> i32;
    fn pkcs7_issuer_and_serial_it() -> *const ASN1ITEM;
    fn pkcs7_issuer_and_serial_digest(
        data: *mut PKCS7ISSUERANDSERIAL,
        type__1: *const EVPMD,
        md: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn d2i_pkcs7_fp(fp: *mut FILE, p7: *mut *mut PKCS7) -> *mut PKCS7;
    fn i2d_pkcs7_fp(fp: *mut FILE, p7: *const PKCS7) -> i32;
    fn pkcs7_dup(a: *const PKCS7) -> *mut PKCS7;
    fn d2i_pkcs7_bio(bp: *mut BIO, p7: *mut *mut PKCS7) -> *mut PKCS7;
    fn i2d_pkcs7_bio(bp: *mut BIO, p7: *const PKCS7) -> i32;
    fn i2d_pkcs7_bio_stream(out: *mut BIO, p7: *mut PKCS7, in__1: *mut BIO, flags: i32) -> i32;
    fn pem_write_bio_pkcs7_stream(
        out: *mut BIO,
        p7: *mut PKCS7,
        in__1: *mut BIO,
        flags: i32,
    ) -> i32;
    fn pkcs7_signer_info_new() -> *mut PKCS7SIGNERINFO;
    fn pkcs7_signer_info_free(a: *mut PKCS7SIGNERINFO) -> ();
    fn d2i_pkcs7_signer_info(
        a: *mut *mut PKCS7SIGNERINFO,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7SIGNERINFO;
    fn i2d_pkcs7_signer_info(a: *const PKCS7SIGNERINFO, out: *mut *mut u8) -> i32;
    fn pkcs7_signer_info_it() -> *const ASN1ITEM;
    fn pkcs7_recip_info_new() -> *mut PKCS7RECIPINFO;
    fn pkcs7_recip_info_free(a: *mut PKCS7RECIPINFO) -> ();
    fn d2i_pkcs7_recip_info(
        a: *mut *mut PKCS7RECIPINFO,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7RECIPINFO;
    fn i2d_pkcs7_recip_info(a: *const PKCS7RECIPINFO, out: *mut *mut u8) -> i32;
    fn pkcs7_recip_info_it() -> *const ASN1ITEM;
    fn pkcs7_signed_new() -> *mut PKCS7SIGNED;
    fn pkcs7_signed_free(a: *mut PKCS7SIGNED) -> ();
    fn d2i_pkcs7_signed(
        a: *mut *mut PKCS7SIGNED,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7SIGNED;
    fn i2d_pkcs7_signed(a: *const PKCS7SIGNED, out: *mut *mut u8) -> i32;
    fn pkcs7_signed_it() -> *const ASN1ITEM;
    fn pkcs7_enc_content_new() -> *mut PKCS7ENCCONTENT;
    fn pkcs7_enc_content_free(a: *mut PKCS7ENCCONTENT) -> ();
    fn d2i_pkcs7_enc_content(
        a: *mut *mut PKCS7ENCCONTENT,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7ENCCONTENT;
    fn i2d_pkcs7_enc_content(a: *const PKCS7ENCCONTENT, out: *mut *mut u8) -> i32;
    fn pkcs7_enc_content_it() -> *const ASN1ITEM;
    fn pkcs7_envelope_new() -> *mut PKCS7ENVELOPE;
    fn pkcs7_envelope_free(a: *mut PKCS7ENVELOPE) -> ();
    fn d2i_pkcs7_envelope(
        a: *mut *mut PKCS7ENVELOPE,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7ENVELOPE;
    fn i2d_pkcs7_envelope(a: *const PKCS7ENVELOPE, out: *mut *mut u8) -> i32;
    fn pkcs7_envelope_it() -> *const ASN1ITEM;
    fn pkcs7_sign_envelope_new() -> *mut PKCS7SIGNENVELOPE;
    fn pkcs7_sign_envelope_free(a: *mut PKCS7SIGNENVELOPE) -> ();
    fn d2i_pkcs7_sign_envelope(
        a: *mut *mut PKCS7SIGNENVELOPE,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7SIGNENVELOPE;
    fn i2d_pkcs7_sign_envelope(a: *const PKCS7SIGNENVELOPE, out: *mut *mut u8) -> i32;
    fn pkcs7_sign_envelope_it() -> *const ASN1ITEM;
    fn pkcs7_digest_new() -> *mut PKCS7DIGEST;
    fn pkcs7_digest_free(a: *mut PKCS7DIGEST) -> ();
    fn d2i_pkcs7_digest(
        a: *mut *mut PKCS7DIGEST,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7DIGEST;
    fn i2d_pkcs7_digest(a: *const PKCS7DIGEST, out: *mut *mut u8) -> i32;
    fn pkcs7_digest_it() -> *const ASN1ITEM;
    fn pkcs7_encrypt_new() -> *mut PKCS7ENCRYPT;
    fn pkcs7_encrypt_free(a: *mut PKCS7ENCRYPT) -> ();
    fn d2i_pkcs7_encrypt(
        a: *mut *mut PKCS7ENCRYPT,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS7ENCRYPT;
    fn i2d_pkcs7_encrypt(a: *const PKCS7ENCRYPT, out: *mut *mut u8) -> i32;
    fn pkcs7_encrypt_it() -> *const ASN1ITEM;
    fn pkcs7_new() -> *mut PKCS7;
    fn pkcs7_free(a: *mut PKCS7) -> ();
    fn d2i_pkcs7(a: *mut *mut PKCS7, in__1: *mut *const u8, len: i64) -> *mut PKCS7;
    fn i2d_pkcs7(a: *const PKCS7, out: *mut *mut u8) -> i32;
    fn pkcs7_it() -> *const ASN1ITEM;
    fn pkcs7_new_ex(libctx: *mut OSSLLIBCTX, propq: *const i8) -> *mut PKCS7;
    fn pkcs7_attr_sign_it() -> *const ASN1ITEM;
    fn pkcs7_attr_verify_it() -> *const ASN1ITEM;
    fn i2d_pkcs7_ndef(a: *const PKCS7, out: *mut *mut u8) -> i32;
    fn pkcs7_print_ctx(out: *mut BIO, x: *const PKCS7, indent: i32, pctx: *const ASN1PCTX) -> i32;
    fn pkcs7_ctrl(p7: *mut PKCS7, cmd: i32, larg: i64, parg: *mut i8) -> i64;
    fn pkcs7_type_is_other(p7: *mut PKCS7) -> i32;
    fn pkcs7_set_type(p7: *mut PKCS7, type__1: i32) -> i32;
    fn pkcs7_set0_type_other(p7: *mut PKCS7, type__1: i32, other: *mut ASN1TYPE) -> i32;
    fn pkcs7_set_content(p7: *mut PKCS7, p7_data: *mut PKCS7) -> i32;
    fn pkcs7_signer_info_set(
        p7i: *mut PKCS7SIGNERINFO,
        x509: *mut X509,
        pkey: *mut EVPPKEY,
        dgst: *const EVPMD,
    ) -> i32;
    fn pkcs7_signer_info_sign(si: *mut PKCS7SIGNERINFO) -> i32;
    fn pkcs7_add_signer(p7: *mut PKCS7, p7i: *mut PKCS7SIGNERINFO) -> i32;
    fn pkcs7_add_certificate(p7: *mut PKCS7, cert: *mut X509) -> i32;
    fn pkcs7_add_crl(p7: *mut PKCS7, crl: *mut X509CRL) -> i32;
    fn pkcs7_content_new(p7: *mut PKCS7, nid: i32) -> i32;
    fn pkcs7_data_verify(
        cert_store: *mut X509STORE,
        ctx: *mut X509STORECTX,
        bio: *mut BIO,
        p7: *mut PKCS7,
        si: *mut PKCS7SIGNERINFO,
    ) -> i32;
    fn pkcs7_signature_verify(
        bio: *mut BIO,
        p7: *mut PKCS7,
        si: *mut PKCS7SIGNERINFO,
        signer: *mut X509,
    ) -> i32;
    fn pkcs7_data_init(p7: *mut PKCS7, bio: *mut BIO) -> *mut BIO;
    fn pkcs7_data_final(p7: *mut PKCS7, bio: *mut BIO) -> i32;
    fn pkcs7_data_decode(
        p7: *mut PKCS7,
        pkey: *mut EVPPKEY,
        in_bio: *mut BIO,
        pcert: *mut X509,
    ) -> *mut BIO;
    fn pkcs7_add_signature(
        p7: *mut PKCS7,
        x509: *mut X509,
        pkey: *mut EVPPKEY,
        dgst: *const EVPMD,
    ) -> *mut PKCS7SIGNERINFO;
    fn pkcs7_cert_from_signer_info(p7: *mut PKCS7, si: *mut PKCS7SIGNERINFO) -> *mut X509;
    fn pkcs7_set_digest(p7: *mut PKCS7, md: *const EVPMD) -> i32;
    fn pkcs7_get_signer_info(p7: *mut PKCS7) -> *mut StackStPKCS7SIGNERINFO;
    fn pkcs7_add_recipient(p7: *mut PKCS7, x509: *mut X509) -> *mut PKCS7RECIPINFO;
    fn pkcs7_signer_info_get0_algs(
        si: *mut PKCS7SIGNERINFO,
        pk: *mut *mut EVPPKEY,
        pdig: *mut *mut X509ALGOR,
        psig: *mut *mut X509ALGOR,
    ) -> ();
    fn pkcs7_recip_info_get0_alg(ri: *mut PKCS7RECIPINFO, penc: *mut *mut X509ALGOR) -> ();
    fn pkcs7_add_recipient_info(p7: *mut PKCS7, ri: *mut PKCS7RECIPINFO) -> i32;
    fn pkcs7_recip_info_set(p7i: *mut PKCS7RECIPINFO, x509: *mut X509) -> i32;
    fn pkcs7_set_cipher(p7: *mut PKCS7, cipher: *const EVPCIPHER) -> i32;
    fn pkcs7_stream(boundary: *mut *mut *mut u8, p7: *mut PKCS7) -> i32;
    fn pkcs7_get_issuer_and_serial(p7: *mut PKCS7, idx: i32) -> *mut PKCS7ISSUERANDSERIAL;
    fn pkcs7_get_octet_string(p7: *mut PKCS7) -> *mut ASN1OCTETSTRING;
    fn pkcs7_digest_from_attributes(sk: *mut StackStX509ATTRIBUTE) -> *mut ASN1OCTETSTRING;
    fn pkcs7_add_signed_attribute(
        p7si: *mut PKCS7SIGNERINFO,
        nid: i32,
        type__1: i32,
        data: *mut (),
    ) -> i32;
    fn pkcs7_add_attribute(
        p7si: *mut PKCS7SIGNERINFO,
        nid: i32,
        atrtype: i32,
        value: *mut (),
    ) -> i32;
    fn pkcs7_get_attribute(si: *const PKCS7SIGNERINFO, nid: i32) -> *mut ASN1TYPE;
    fn pkcs7_get_signed_attribute(si: *const PKCS7SIGNERINFO, nid: i32) -> *mut ASN1TYPE;
    fn pkcs7_set_signed_attributes(
        p7si: *mut PKCS7SIGNERINFO,
        sk: *mut StackStX509ATTRIBUTE,
    ) -> i32;
    fn pkcs7_set_attributes(p7si: *mut PKCS7SIGNERINFO, sk: *mut StackStX509ATTRIBUTE) -> i32;
    fn pkcs7_sign(
        signcert: *mut X509,
        pkey: *mut EVPPKEY,
        certs: *mut StackStX509,
        data: *mut BIO,
        flags: i32,
    ) -> *mut PKCS7;
    fn pkcs7_sign_ex(
        signcert: *mut X509,
        pkey: *mut EVPPKEY,
        certs: *mut StackStX509,
        data: *mut BIO,
        flags: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut PKCS7;
    fn pkcs7_sign_add_signer(
        p7: *mut PKCS7,
        signcert: *mut X509,
        pkey: *mut EVPPKEY,
        md: *const EVPMD,
        flags: i32,
    ) -> *mut PKCS7SIGNERINFO;
    fn pkcs7_final(p7: *mut PKCS7, data: *mut BIO, flags: i32) -> i32;
    fn pkcs7_verify(
        p7: *mut PKCS7,
        certs: *mut StackStX509,
        store: *mut X509STORE,
        indata: *mut BIO,
        out: *mut BIO,
        flags: i32,
    ) -> i32;
    fn pkcs7_get0_signers(p7: *mut PKCS7, certs: *mut StackStX509, flags: i32) -> *mut StackStX509;
    fn pkcs7_encrypt(
        certs: *mut StackStX509,
        in__1: *mut BIO,
        cipher: *const EVPCIPHER,
        flags: i32,
    ) -> *mut PKCS7;
    fn pkcs7_encrypt_ex(
        certs: *mut StackStX509,
        in__1: *mut BIO,
        cipher: *const EVPCIPHER,
        flags: i32,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut PKCS7;
    fn pkcs7_decrypt(
        p7: *mut PKCS7,
        pkey: *mut EVPPKEY,
        cert: *mut X509,
        data: *mut BIO,
        flags: i32,
    ) -> i32;
    fn pkcs7_add_attrib_smimecap(si: *mut PKCS7SIGNERINFO, cap: *mut StackStX509ALGOR) -> i32;
    fn pkcs7_get_smimecap(si: *mut PKCS7SIGNERINFO) -> *mut StackStX509ALGOR;
    fn pkcs7_simple_smimecap(sk: *mut StackStX509ALGOR, nid: i32, arg: i32) -> i32;
    fn pkcs7_add_attrib_content_type(si: *mut PKCS7SIGNERINFO, coid: *mut ASN1OBJECT) -> i32;
    fn pkcs7_add0_attrib_signing_time(si: *mut PKCS7SIGNERINFO, t: *mut ASN1TIME) -> i32;
    fn pkcs7_add1_attrib_digest(si: *mut PKCS7SIGNERINFO, md: *const u8, mdlen: i32) -> i32;
    fn smime_write_pkcs7(bio: *mut BIO, p7: *mut PKCS7, data: *mut BIO, flags: i32) -> i32;
    fn smime_read_pkcs7_ex(bio: *mut BIO, bcont: *mut *mut BIO, p7: *mut *mut PKCS7) -> *mut PKCS7;
    fn smime_read_pkcs7(bio: *mut BIO, bcont: *mut *mut BIO) -> *mut PKCS7;
    fn bio_new_pkcs7(out: *mut BIO, p7: *mut PKCS7) -> *mut BIO;
    fn x509_crl_set_default_method(meth: *const X509CRLMETHOD) -> ();
    fn x509_crl_method_new(
        crl_init: Option<unsafe extern "C" fn(*mut X509CrlSt) -> i32>,
        crl_free: Option<unsafe extern "C" fn(*mut X509CrlSt) -> i32>,
        crl_lookup: Option<
            unsafe extern "C" fn(
                *mut X509CrlSt,
                *mut *mut X509RevokedSt,
                *const Asn1StringSt,
                *const X509NameSt,
            ) -> i32,
        >,
        crl_verify: Option<unsafe extern "C" fn(*mut X509CrlSt, *mut EvpPkeySt) -> i32>,
    ) -> *mut X509CRLMETHOD;
    fn x509_crl_method_free(m: *mut X509CRLMETHOD) -> ();
    fn x509_crl_set_meth_data(crl: *mut X509CRL, dat: *mut ()) -> ();
    fn x509_crl_get_meth_data(crl: *mut X509CRL) -> *mut ();
    fn x509_verify_cert_error_string(n: i64) -> *const i8;
    fn x509_verify(a: *mut X509, r: *mut EVPPKEY) -> i32;
    fn x509_self_signed(cert: *mut X509, verify_signature: i32) -> i32;
    fn x509_req_verify_ex(
        a: *mut X509REQ,
        r: *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> i32;
    fn x509_req_verify(a: *mut X509REQ, r: *mut EVPPKEY) -> i32;
    fn x509_crl_verify(a: *mut X509CRL, r: *mut EVPPKEY) -> i32;
    fn netscape_spki_verify(a: *mut NETSCAPESPKI, r: *mut EVPPKEY) -> i32;
    fn netscape_spki_b64_decode(str: *const i8, len: i32) -> *mut NETSCAPESPKI;
    fn netscape_spki_b64_encode(x: *mut NETSCAPESPKI) -> *mut i8;
    fn netscape_spki_get_pubkey(x: *mut NETSCAPESPKI) -> *mut EVPPKEY;
    fn netscape_spki_set_pubkey(x: *mut NETSCAPESPKI, pkey: *mut EVPPKEY) -> i32;
    fn netscape_spki_print(out: *mut BIO, spki: *mut NETSCAPESPKI) -> i32;
    fn x509_signature_dump(bp: *mut BIO, sig: *const ASN1STRING, indent: i32) -> i32;
    fn x509_signature_print(bp: *mut BIO, alg: *const X509ALGOR, sig: *const ASN1STRING) -> i32;
    fn x509_sign(x: *mut X509, pkey: *mut EVPPKEY, md: *const EVPMD) -> i32;
    fn x509_sign_ctx(x: *mut X509, ctx: *mut EVPMDCTX) -> i32;
    fn x509_req_sign(x: *mut X509REQ, pkey: *mut EVPPKEY, md: *const EVPMD) -> i32;
    fn x509_req_sign_ctx(x: *mut X509REQ, ctx: *mut EVPMDCTX) -> i32;
    fn x509_crl_sign(x: *mut X509CRL, pkey: *mut EVPPKEY, md: *const EVPMD) -> i32;
    fn x509_crl_sign_ctx(x: *mut X509CRL, ctx: *mut EVPMDCTX) -> i32;
    fn netscape_spki_sign(x: *mut NETSCAPESPKI, pkey: *mut EVPPKEY, md: *const EVPMD) -> i32;
    fn x509_pubkey_digest(
        data: *const X509,
        type__1: *const EVPMD,
        md: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn x509_digest(data: *const X509, type__1: *const EVPMD, md: *mut u8, len: *mut u32) -> i32;
    fn x509_digest_sig(
        cert: *const X509,
        md_used: *mut *mut EVPMD,
        md_is_fallback: *mut i32,
    ) -> *mut ASN1OCTETSTRING;
    fn x509_crl_digest(
        data: *const X509CRL,
        type__1: *const EVPMD,
        md: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn x509_req_digest(
        data: *const X509REQ,
        type__1: *const EVPMD,
        md: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn x509_name_digest(
        data: *const X509NAME,
        type__1: *const EVPMD,
        md: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn x509_load_http(url: *const i8, bio: *mut BIO, rbio: *mut BIO, timeout: i32) -> *mut X509;
    fn x509_crl_load_http(
        url: *const i8,
        bio: *mut BIO,
        rbio: *mut BIO,
        timeout: i32,
    ) -> *mut X509CRL;
    fn conf_set_default_method(meth: *mut CONFMETHOD) -> i32;
    fn conf_set_nconf(conf: *mut CONF, hash: *mut LhashStCONFVALUE) -> ();
    fn conf_load(
        conf: *mut LhashStCONFVALUE,
        file: *const i8,
        eline: *mut i64,
    ) -> *mut LhashStCONFVALUE;
    fn conf_load_fp(
        conf: *mut LhashStCONFVALUE,
        fp: *mut FILE,
        eline: *mut i64,
    ) -> *mut LhashStCONFVALUE;
    fn conf_load_bio(
        conf: *mut LhashStCONFVALUE,
        bp: *mut BIO,
        eline: *mut i64,
    ) -> *mut LhashStCONFVALUE;
    fn conf_get_section(conf: *mut LhashStCONFVALUE, section: *const i8) -> *mut StackStCONFVALUE;
    fn conf_get_string(conf: *mut LhashStCONFVALUE, group: *const i8, name: *const i8) -> *mut i8;
    fn conf_get_number(conf: *mut LhashStCONFVALUE, group: *const i8, name: *const i8) -> i64;
    fn conf_free(conf: *mut LhashStCONFVALUE) -> ();
    fn conf_dump_fp(conf: *mut LhashStCONFVALUE, out: *mut FILE) -> i32;
    fn conf_dump_bio(conf: *mut LhashStCONFVALUE, out: *mut BIO) -> i32;
    fn openssl_config(config_name: *const i8) -> ();
    fn nconf_new_ex(libctx: *mut OSSLLIBCTX, meth: *mut CONFMETHOD) -> *mut CONF;
    fn nconf_get0_libctx(conf: *const CONF) -> *mut OSSLLIBCTX;
    fn nconf_new(meth: *mut CONFMETHOD) -> *mut CONF;
    fn nconf_default() -> *mut CONFMETHOD;
    fn nconf_win32() -> *mut CONFMETHOD;
    fn nconf_free(conf: *mut CONF) -> ();
    fn nconf_free_data(conf: *mut CONF) -> ();
    fn nconf_load(conf: *mut CONF, file: *const i8, eline: *mut i64) -> i32;
    fn nconf_load_fp(conf: *mut CONF, fp: *mut FILE, eline: *mut i64) -> i32;
    fn nconf_load_bio(conf: *mut CONF, bp: *mut BIO, eline: *mut i64) -> i32;
    fn nconf_get_section_names(conf: *const CONF) -> *mut StackStOPENSSLCSTRING;
    fn nconf_get_section(conf: *const CONF, section: *const i8) -> *mut StackStCONFVALUE;
    fn nconf_get_string(conf: *const CONF, group: *const i8, name: *const i8) -> *mut i8;
    fn nconf_get_number_e(
        conf: *const CONF,
        group: *const i8,
        name: *const i8,
        result: *mut i64,
    ) -> i32;
    fn nconf_dump_fp(conf: *const CONF, out: *mut FILE) -> i32;
    fn nconf_dump_bio(conf: *const CONF, out: *mut BIO) -> i32;
    fn conf_modules_load(cnf: *const CONF, appname: *const i8, flags: u64) -> i32;
    fn conf_modules_load_file_ex(
        libctx: *mut OSSLLIBCTX,
        filename: *const i8,
        appname: *const i8,
        flags: u64,
    ) -> i32;
    fn conf_modules_load_file(filename: *const i8, appname: *const i8, flags: u64) -> i32;
    fn conf_modules_unload(all: i32) -> ();
    fn conf_modules_finish() -> ();
    fn conf_module_add(
        name: *const i8,
        ifunc: Option<unsafe extern "C" fn(*mut ConfImoduleSt, *const ConfSt) -> i32>,
        ffunc: Option<unsafe extern "C" fn(*mut ConfImoduleSt) -> ()>,
    ) -> i32;
    fn conf_imodule_get_name(md: *const CONFIMODULE) -> *const i8;
    fn conf_imodule_get_value(md: *const CONFIMODULE) -> *const i8;
    fn conf_imodule_get_usr_data(md: *const CONFIMODULE) -> *mut ();
    fn conf_imodule_set_usr_data(md: *mut CONFIMODULE, usr_data: *mut ()) -> ();
    fn conf_imodule_get_module(md: *const CONFIMODULE) -> *mut CONFMODULE;
    fn conf_imodule_get_flags(md: *const CONFIMODULE) -> u64;
    fn conf_imodule_set_flags(md: *mut CONFIMODULE, flags: u64) -> ();
    fn conf_module_get_usr_data(pmod: *mut CONFMODULE) -> *mut ();
    fn conf_module_set_usr_data(pmod: *mut CONFMODULE, usr_data: *mut ()) -> ();
    fn conf_get1_default_config_file() -> *mut i8;
    fn conf_parse_list(
        list: *const i8,
        sep: i32,
        nospc: i32,
        list_cb: Option<unsafe extern "C" fn(*const i8, i32, *mut ()) -> i32>,
        arg: *mut (),
    ) -> i32;
    fn openssl_load_builtin_modules() -> ();
    fn ossl_parse_url(
        url: *const i8,
        pscheme: *mut *mut i8,
        puser: *mut *mut i8,
        phost: *mut *mut i8,
        pport: *mut *mut i8,
        pport_num: *mut i32,
        ppath: *mut *mut i8,
        pquery: *mut *mut i8,
        pfrag: *mut *mut i8,
    ) -> i32;
    fn ossl_http_req_ctx_new(wbio: *mut BIO, rbio: *mut BIO, buf_size: i32) -> *mut OSSLHTTPREQCTX;
    fn ossl_http_req_ctx_free(rctx: *mut OSSLHTTPREQCTX) -> ();
    fn ossl_http_req_ctx_set_request_line(
        rctx: *mut OSSLHTTPREQCTX,
        method_post_1: i32,
        server: *const i8,
        port: *const i8,
        path: *const i8,
    ) -> i32;
    fn ossl_http_req_ctx_add1_header(
        rctx: *mut OSSLHTTPREQCTX,
        name: *const i8,
        value: *const i8,
    ) -> i32;
    fn ossl_http_req_ctx_set_expected(
        rctx: *mut OSSLHTTPREQCTX,
        content_type: *const i8,
        asn1: i32,
        timeout: i32,
        keep_alive: i32,
    ) -> i32;
    fn ossl_http_req_ctx_set1_req(
        rctx: *mut OSSLHTTPREQCTX,
        content_type: *const i8,
        it: *const ASN1ITEM,
        req: *const ASN1VALUE,
    ) -> i32;
    fn ossl_http_req_ctx_nbio(rctx: *mut OSSLHTTPREQCTX) -> i32;
    fn ossl_http_req_ctx_nbio_d2i(
        rctx: *mut OSSLHTTPREQCTX,
        pval: *mut *mut ASN1VALUE,
        it: *const ASN1ITEM,
    ) -> i32;
    fn ossl_http_req_ctx_exchange(rctx: *mut OSSLHTTPREQCTX) -> *mut BIO;
    fn ossl_http_req_ctx_get0_mem_bio(rctx: *const OSSLHTTPREQCTX) -> *mut BIO;
    fn ossl_http_req_ctx_get_resp_len(rctx: *const OSSLHTTPREQCTX) -> u64;
    fn ossl_http_req_ctx_set_max_response_length(rctx: *mut OSSLHTTPREQCTX, len: u64) -> ();
    fn ossl_http_req_ctx_set_max_response_hdr_lines(rctx: *mut OSSLHTTPREQCTX, count: u64) -> ();
    fn ossl_http_is_alive(rctx: *const OSSLHTTPREQCTX) -> i32;
    fn ossl_http_open(
        server: *const i8,
        port: *const i8,
        proxy: *const i8,
        no_proxy: *const i8,
        use_ssl: i32,
        bio: *mut BIO,
        rbio: *mut BIO,
        bio_update_fn: Option<unsafe extern "C" fn(*mut BioSt, *mut (), i32, i32) -> *mut BioSt>,
        arg: *mut (),
        buf_size: i32,
        overall_timeout: i32,
    ) -> *mut OSSLHTTPREQCTX;
    fn ossl_http_proxy_connect(
        bio: *mut BIO,
        server: *const i8,
        port: *const i8,
        proxyuser: *const i8,
        proxypass: *const i8,
        timeout: i32,
        bio_err: *mut BIO,
        prog: *const i8,
    ) -> i32;
    fn ossl_http_set1_request(
        rctx: *mut OSSLHTTPREQCTX,
        path: *const i8,
        headers: *const StackStCONFVALUE,
        content_type: *const i8,
        req: *mut BIO,
        expected_content_type: *const i8,
        expect_asn1: i32,
        max_resp_len: u64,
        timeout: i32,
        keep_alive: i32,
    ) -> i32;
    fn ossl_http_exchange(rctx: *mut OSSLHTTPREQCTX, redirection_url: *mut *mut i8) -> *mut BIO;
    fn ossl_http_get(
        url: *const i8,
        proxy: *const i8,
        no_proxy: *const i8,
        bio: *mut BIO,
        rbio: *mut BIO,
        bio_update_fn: Option<unsafe extern "C" fn(*mut BioSt, *mut (), i32, i32) -> *mut BioSt>,
        arg: *mut (),
        buf_size: i32,
        headers: *const StackStCONFVALUE,
        expected_content_type: *const i8,
        expect_asn1: i32,
        max_resp_len: u64,
        timeout: i32,
    ) -> *mut BIO;
    fn ossl_http_transfer(
        prctx: *mut *mut OSSLHTTPREQCTX,
        server: *const i8,
        port: *const i8,
        path: *const i8,
        use_ssl: i32,
        proxy: *const i8,
        no_proxy: *const i8,
        bio: *mut BIO,
        rbio: *mut BIO,
        bio_update_fn: Option<unsafe extern "C" fn(*mut BioSt, *mut (), i32, i32) -> *mut BioSt>,
        arg: *mut (),
        buf_size: i32,
        headers: *const StackStCONFVALUE,
        content_type: *const i8,
        req: *mut BIO,
        expected_content_type: *const i8,
        expect_asn1: i32,
        max_resp_len: u64,
        timeout: i32,
        keep_alive: i32,
    ) -> *mut BIO;
    fn ossl_http_close(rctx: *mut OSSLHTTPREQCTX, ok: i32) -> i32;
    fn ossl_http_parse_url(
        url: *const i8,
        pssl: *mut i32,
        puser: *mut *mut i8,
        phost: *mut *mut i8,
        pport: *mut *mut i8,
        pport_num: *mut i32,
        ppath: *mut *mut i8,
        pquery: *mut *mut i8,
        pfrag: *mut *mut i8,
    ) -> i32;
    fn ossl_http_adapt_proxy(
        proxy: *const i8,
        no_proxy: *const i8,
        server: *const i8,
        use_ssl: i32,
    ) -> *const i8;
    fn d2i_x509_fp(fp: *mut FILE, x509: *mut *mut X509) -> *mut X509;
    fn i2d_x509_fp(fp: *mut FILE, x509: *const X509) -> i32;
    fn d2i_x509_crl_fp(fp: *mut FILE, crl: *mut *mut X509CRL) -> *mut X509CRL;
    fn i2d_x509_crl_fp(fp: *mut FILE, crl: *const X509CRL) -> i32;
    fn d2i_x509_req_fp(fp: *mut FILE, req: *mut *mut X509REQ) -> *mut X509REQ;
    fn i2d_x509_req_fp(fp: *mut FILE, req: *const X509REQ) -> i32;
    fn d2i_rsa_private_key_fp(fp: *mut FILE, rsa: *mut *mut RSA) -> *mut RSA;
    fn i2d_rsa_private_key_fp(fp: *mut FILE, rsa: *const RSA) -> i32;
    fn d2i_rsa_public_key_fp(fp: *mut FILE, rsa: *mut *mut RSA) -> *mut RSA;
    fn i2d_rsa_public_key_fp(fp: *mut FILE, rsa: *const RSA) -> i32;
    fn d2i_rsa_pubkey_fp(fp: *mut FILE, rsa: *mut *mut RSA) -> *mut RSA;
    fn i2d_rsa_pubkey_fp(fp: *mut FILE, rsa: *const RSA) -> i32;
    fn d2i_dsa_pubkey_fp(fp: *mut FILE, dsa: *mut *mut DSA) -> *mut DSA;
    fn i2d_dsa_pubkey_fp(fp: *mut FILE, dsa: *const DSA) -> i32;
    fn d2i_dsa_private_key_fp(fp: *mut FILE, dsa: *mut *mut DSA) -> *mut DSA;
    fn i2d_dsa_private_key_fp(fp: *mut FILE, dsa: *const DSA) -> i32;
    fn d2i_ec_pubkey_fp(fp: *mut FILE, eckey: *mut *mut ECKEY) -> *mut ECKEY;
    fn i2d_ec_pubkey_fp(fp: *mut FILE, eckey: *const ECKEY) -> i32;
    fn d2i_ec_private_key_fp(fp: *mut FILE, eckey: *mut *mut ECKEY) -> *mut ECKEY;
    fn i2d_ec_private_key_fp(fp: *mut FILE, eckey: *const ECKEY) -> i32;
    fn d2i_pkcs8_fp(fp: *mut FILE, p8: *mut *mut X509SIG) -> *mut X509SIG;
    fn i2d_pkcs8_fp(fp: *mut FILE, p8: *const X509SIG) -> i32;
    fn d2i_x509_pubkey_fp(fp: *mut FILE, xpk: *mut *mut X509PUBKEY) -> *mut X509PUBKEY;
    fn i2d_x509_pubkey_fp(fp: *mut FILE, xpk: *const X509PUBKEY) -> i32;
    fn d2i_pkcs8_priv_key_info_fp(
        fp: *mut FILE,
        p8inf: *mut *mut PKCS8PRIVKEYINFO,
    ) -> *mut PKCS8PRIVKEYINFO;
    fn i2d_pkcs8_priv_key_info_fp(fp: *mut FILE, p8inf: *const PKCS8PRIVKEYINFO) -> i32;
    fn i2d_pkcs8_private_key_info_fp(fp: *mut FILE, key: *const EVPPKEY) -> i32;
    fn i2d_private_key_fp(fp: *mut FILE, pkey: *const EVPPKEY) -> i32;
    fn d2i_private_key_ex_fp(
        fp: *mut FILE,
        a: *mut *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn d2i_private_key_fp(fp: *mut FILE, a: *mut *mut EVPPKEY) -> *mut EVPPKEY;
    fn i2d_pubkey_fp(fp: *mut FILE, pkey: *const EVPPKEY) -> i32;
    fn d2i_pubkey_ex_fp(
        fp: *mut FILE,
        a: *mut *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn d2i_pubkey_fp(fp: *mut FILE, a: *mut *mut EVPPKEY) -> *mut EVPPKEY;
    fn d2i_x509_bio(bp: *mut BIO, x509: *mut *mut X509) -> *mut X509;
    fn i2d_x509_bio(bp: *mut BIO, x509: *const X509) -> i32;
    fn d2i_x509_crl_bio(bp: *mut BIO, crl: *mut *mut X509CRL) -> *mut X509CRL;
    fn i2d_x509_crl_bio(bp: *mut BIO, crl: *const X509CRL) -> i32;
    fn d2i_x509_req_bio(bp: *mut BIO, req: *mut *mut X509REQ) -> *mut X509REQ;
    fn i2d_x509_req_bio(bp: *mut BIO, req: *const X509REQ) -> i32;
    fn d2i_rsa_private_key_bio(bp: *mut BIO, rsa: *mut *mut RSA) -> *mut RSA;
    fn i2d_rsa_private_key_bio(bp: *mut BIO, rsa: *const RSA) -> i32;
    fn d2i_rsa_public_key_bio(bp: *mut BIO, rsa: *mut *mut RSA) -> *mut RSA;
    fn i2d_rsa_public_key_bio(bp: *mut BIO, rsa: *const RSA) -> i32;
    fn d2i_rsa_pubkey_bio(bp: *mut BIO, rsa: *mut *mut RSA) -> *mut RSA;
    fn i2d_rsa_pubkey_bio(bp: *mut BIO, rsa: *const RSA) -> i32;
    fn d2i_dsa_pubkey_bio(bp: *mut BIO, dsa: *mut *mut DSA) -> *mut DSA;
    fn i2d_dsa_pubkey_bio(bp: *mut BIO, dsa: *const DSA) -> i32;
    fn d2i_dsa_private_key_bio(bp: *mut BIO, dsa: *mut *mut DSA) -> *mut DSA;
    fn i2d_dsa_private_key_bio(bp: *mut BIO, dsa: *const DSA) -> i32;
    fn d2i_ec_pubkey_bio(bp: *mut BIO, eckey: *mut *mut ECKEY) -> *mut ECKEY;
    fn i2d_ec_pubkey_bio(bp: *mut BIO, eckey: *const ECKEY) -> i32;
    fn d2i_ec_private_key_bio(bp: *mut BIO, eckey: *mut *mut ECKEY) -> *mut ECKEY;
    fn i2d_ec_private_key_bio(bp: *mut BIO, eckey: *const ECKEY) -> i32;
    fn d2i_pkcs8_bio(bp: *mut BIO, p8: *mut *mut X509SIG) -> *mut X509SIG;
    fn i2d_pkcs8_bio(bp: *mut BIO, p8: *const X509SIG) -> i32;
    fn d2i_x509_pubkey_bio(bp: *mut BIO, xpk: *mut *mut X509PUBKEY) -> *mut X509PUBKEY;
    fn i2d_x509_pubkey_bio(bp: *mut BIO, xpk: *const X509PUBKEY) -> i32;
    fn d2i_pkcs8_priv_key_info_bio(
        bp: *mut BIO,
        p8inf: *mut *mut PKCS8PRIVKEYINFO,
    ) -> *mut PKCS8PRIVKEYINFO;
    fn i2d_pkcs8_priv_key_info_bio(bp: *mut BIO, p8inf: *const PKCS8PRIVKEYINFO) -> i32;
    fn i2d_pkcs8_private_key_info_bio(bp: *mut BIO, key: *const EVPPKEY) -> i32;
    fn i2d_private_key_bio(bp: *mut BIO, pkey: *const EVPPKEY) -> i32;
    fn d2i_private_key_ex_bio(
        bp: *mut BIO,
        a: *mut *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn d2i_private_key_bio(bp: *mut BIO, a: *mut *mut EVPPKEY) -> *mut EVPPKEY;
    fn i2d_pubkey_bio(bp: *mut BIO, pkey: *const EVPPKEY) -> i32;
    fn d2i_pubkey_ex_bio(
        bp: *mut BIO,
        a: *mut *mut EVPPKEY,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn d2i_pubkey_bio(bp: *mut BIO, a: *mut *mut EVPPKEY) -> *mut EVPPKEY;
    fn x509_dup(a: *const X509) -> *mut X509;
    fn x509_algor_dup(a: *const X509ALGOR) -> *mut X509ALGOR;
    fn x509_attribute_dup(a: *const X509ATTRIBUTE) -> *mut X509ATTRIBUTE;
    fn x509_crl_dup(a: *const X509CRL) -> *mut X509CRL;
    fn x509_extension_dup(a: *const X509EXTENSION) -> *mut X509EXTENSION;
    fn x509_pubkey_dup(a: *const X509PUBKEY) -> *mut X509PUBKEY;
    fn x509_req_dup(a: *const X509REQ) -> *mut X509REQ;
    fn x509_revoked_dup(a: *const X509REVOKED) -> *mut X509REVOKED;
    fn x509_algor_set0(
        alg: *mut X509ALGOR,
        aobj: *mut ASN1OBJECT,
        ptype: i32,
        pval: *mut (),
    ) -> i32;
    fn x509_algor_get0(
        paobj: *mut *const ASN1OBJECT,
        pptype: *mut i32,
        ppval: *mut *const (),
        algor: *const X509ALGOR,
    ) -> ();
    fn x509_algor_set_md(alg: *mut X509ALGOR, md: *const EVPMD) -> ();
    fn x509_algor_cmp(a: *const X509ALGOR, b: *const X509ALGOR) -> i32;
    fn x509_algor_copy(dest: *mut X509ALGOR, src: *const X509ALGOR) -> i32;
    fn x509_name_dup(a: *const X509NAME) -> *mut X509NAME;
    fn x509_name_entry_dup(a: *const X509NAMEENTRY) -> *mut X509NAMEENTRY;
    fn x509_cmp_time(s: *const ASN1TIME, t: *mut TimeT) -> i32;
    fn x509_cmp_current_time(s: *const ASN1TIME) -> i32;
    fn x509_cmp_timeframe(
        vpm: *const X509VERIFYPARAM,
        start: *const ASN1TIME,
        end: *const ASN1TIME,
    ) -> i32;
    fn x509_time_adj(s: *mut ASN1TIME, adj: i64, t: *mut TimeT) -> *mut ASN1TIME;
    fn x509_time_adj_ex(
        s: *mut ASN1TIME,
        offset_day: i32,
        offset_sec: i64,
        t: *mut TimeT,
    ) -> *mut ASN1TIME;
    fn x509_gmtime_adj(s: *mut ASN1TIME, adj: i64) -> *mut ASN1TIME;
    fn x509_get_default_cert_area() -> *const i8;
    fn x509_get_default_cert_dir() -> *const i8;
    fn x509_get_default_cert_file() -> *const i8;
    fn x509_get_default_cert_dir_env() -> *const i8;
    fn x509_get_default_cert_file_env() -> *const i8;
    fn x509_get_default_private_dir() -> *const i8;
    fn x509_to_x509_req(x: *mut X509, pkey: *mut EVPPKEY, md: *const EVPMD) -> *mut X509REQ;
    fn x509_req_to_x509(r: *mut X509REQ, days: i32, pkey: *mut EVPPKEY) -> *mut X509;
    fn x509_algor_new() -> *mut X509ALGOR;
    fn x509_algor_free(a: *mut X509ALGOR) -> ();
    fn d2i_x509_algor(a: *mut *mut X509ALGOR, in__1: *mut *const u8, len: i64) -> *mut X509ALGOR;
    fn i2d_x509_algor(a: *const X509ALGOR, out: *mut *mut u8) -> i32;
    fn x509_algor_it() -> *const ASN1ITEM;
    fn d2i_x509_algors(a: *mut *mut X509ALGORS, in__1: *mut *const u8, len: i64)
        -> *mut X509ALGORS;
    fn i2d_x509_algors(a: *const X509ALGORS, out: *mut *mut u8) -> i32;
    fn x509_algors_it() -> *const ASN1ITEM;
    fn x509_val_new() -> *mut X509VAL;
    fn x509_val_free(a: *mut X509VAL) -> ();
    fn d2i_x509_val(a: *mut *mut X509VAL, in__1: *mut *const u8, len: i64) -> *mut X509VAL;
    fn i2d_x509_val(a: *const X509VAL, out: *mut *mut u8) -> i32;
    fn x509_val_it() -> *const ASN1ITEM;
    fn x509_pubkey_new() -> *mut X509PUBKEY;
    fn x509_pubkey_free(a: *mut X509PUBKEY) -> ();
    fn d2i_x509_pubkey(a: *mut *mut X509PUBKEY, in__1: *mut *const u8, len: i64)
        -> *mut X509PUBKEY;
    fn i2d_x509_pubkey(a: *const X509PUBKEY, out: *mut *mut u8) -> i32;
    fn x509_pubkey_it() -> *const ASN1ITEM;
    fn x509_pubkey_new_ex(libctx: *mut OSSLLIBCTX, propq: *const i8) -> *mut X509PUBKEY;
    fn x509_pubkey_set(x: *mut *mut X509PUBKEY, pkey: *mut EVPPKEY) -> i32;
    fn x509_pubkey_get0(key: *const X509PUBKEY) -> *mut EVPPKEY;
    fn x509_pubkey_get(key: *const X509PUBKEY) -> *mut EVPPKEY;
    fn x509_get_pubkey_parameters(pkey: *mut EVPPKEY, chain: *mut StackStX509) -> i32;
    fn x509_get_pathlen(x: *mut X509) -> i64;
    fn d2i_pubkey(a: *mut *mut EVPPKEY, in__1: *mut *const u8, len: i64) -> *mut EVPPKEY;
    fn i2d_pubkey(a: *const EVPPKEY, out: *mut *mut u8) -> i32;
    fn d2i_pubkey_ex(
        a: *mut *mut EVPPKEY,
        pp: *mut *const u8,
        length: i64,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn d2i_rsa_pubkey(a: *mut *mut RSA, in__1: *mut *const u8, len: i64) -> *mut RSA;
    fn i2d_rsa_pubkey(a: *const RSA, out: *mut *mut u8) -> i32;
    fn d2i_dsa_pubkey(a: *mut *mut DSA, in__1: *mut *const u8, len: i64) -> *mut DSA;
    fn i2d_dsa_pubkey(a: *const DSA, out: *mut *mut u8) -> i32;
    fn d2i_ec_pubkey(a: *mut *mut ECKEY, in__1: *mut *const u8, len: i64) -> *mut ECKEY;
    fn i2d_ec_pubkey(a: *const ECKEY, out: *mut *mut u8) -> i32;
    fn x509_sig_new() -> *mut X509SIG;
    fn x509_sig_free(a: *mut X509SIG) -> ();
    fn d2i_x509_sig(a: *mut *mut X509SIG, in__1: *mut *const u8, len: i64) -> *mut X509SIG;
    fn i2d_x509_sig(a: *const X509SIG, out: *mut *mut u8) -> i32;
    fn x509_sig_it() -> *const ASN1ITEM;
    fn x509_sig_get0(
        sig: *const X509SIG,
        palg: *mut *const X509ALGOR,
        pdigest: *mut *const ASN1OCTETSTRING,
    ) -> ();
    fn x509_sig_getm(
        sig: *mut X509SIG,
        palg: *mut *mut X509ALGOR,
        pdigest: *mut *mut ASN1OCTETSTRING,
    ) -> ();
    fn x509_req_info_new() -> *mut X509REQINFO;
    fn x509_req_info_free(a: *mut X509REQINFO) -> ();
    fn d2i_x509_req_info(
        a: *mut *mut X509REQINFO,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509REQINFO;
    fn i2d_x509_req_info(a: *const X509REQINFO, out: *mut *mut u8) -> i32;
    fn x509_req_info_it() -> *const ASN1ITEM;
    fn x509_req_new() -> *mut X509REQ;
    fn x509_req_free(a: *mut X509REQ) -> ();
    fn d2i_x509_req(a: *mut *mut X509REQ, in__1: *mut *const u8, len: i64) -> *mut X509REQ;
    fn i2d_x509_req(a: *const X509REQ, out: *mut *mut u8) -> i32;
    fn x509_req_it() -> *const ASN1ITEM;
    fn x509_req_new_ex(libctx: *mut OSSLLIBCTX, propq: *const i8) -> *mut X509REQ;
    fn x509_attribute_new() -> *mut X509ATTRIBUTE;
    fn x509_attribute_free(a: *mut X509ATTRIBUTE) -> ();
    fn d2i_x509_attribute(
        a: *mut *mut X509ATTRIBUTE,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509ATTRIBUTE;
    fn i2d_x509_attribute(a: *const X509ATTRIBUTE, out: *mut *mut u8) -> i32;
    fn x509_attribute_it() -> *const ASN1ITEM;
    fn x509_attribute_create(nid: i32, atrtype: i32, value: *mut ()) -> *mut X509ATTRIBUTE;
    fn x509_extension_new() -> *mut X509EXTENSION;
    fn x509_extension_free(a: *mut X509EXTENSION) -> ();
    fn d2i_x509_extension(
        a: *mut *mut X509EXTENSION,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509EXTENSION;
    fn i2d_x509_extension(a: *const X509EXTENSION, out: *mut *mut u8) -> i32;
    fn x509_extension_it() -> *const ASN1ITEM;
    fn d2i_x509_extensions(
        a: *mut *mut X509EXTENSIONS,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509EXTENSIONS;
    fn i2d_x509_extensions(a: *const X509EXTENSIONS, out: *mut *mut u8) -> i32;
    fn x509_extensions_it() -> *const ASN1ITEM;
    fn x509_name_entry_new() -> *mut X509NAMEENTRY;
    fn x509_name_entry_free(a: *mut X509NAMEENTRY) -> ();
    fn d2i_x509_name_entry(
        a: *mut *mut X509NAMEENTRY,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509NAMEENTRY;
    fn i2d_x509_name_entry(a: *const X509NAMEENTRY, out: *mut *mut u8) -> i32;
    fn x509_name_entry_it() -> *const ASN1ITEM;
    fn x509_name_new() -> *mut X509NAME;
    fn x509_name_free(a: *mut X509NAME) -> ();
    fn d2i_x509_name(a: *mut *mut X509NAME, in__1: *mut *const u8, len: i64) -> *mut X509NAME;
    fn i2d_x509_name(a: *const X509NAME, out: *mut *mut u8) -> i32;
    fn x509_name_it() -> *const ASN1ITEM;
    fn x509_name_set(xn: *mut *mut X509NAME, name: *const X509NAME) -> i32;
    fn x509_cinf_new() -> *mut X509CINF;
    fn x509_cinf_free(a: *mut X509CINF) -> ();
    fn d2i_x509_cinf(a: *mut *mut X509CINF, in__1: *mut *const u8, len: i64) -> *mut X509CINF;
    fn i2d_x509_cinf(a: *const X509CINF, out: *mut *mut u8) -> i32;
    fn x509_cinf_it() -> *const ASN1ITEM;
    fn x509_new() -> *mut X509;
    fn x509_free(a: *mut X509) -> ();
    fn d2i_x509(a: *mut *mut X509, in__1: *mut *const u8, len: i64) -> *mut X509;
    fn i2d_x509(a: *const X509, out: *mut *mut u8) -> i32;
    fn x509_it() -> *const ASN1ITEM;
    fn x509_new_ex(libctx: *mut OSSLLIBCTX, propq: *const i8) -> *mut X509;
    fn x509_cert_aux_new() -> *mut X509CERTAUX;
    fn x509_cert_aux_free(a: *mut X509CERTAUX) -> ();
    fn d2i_x509_cert_aux(
        a: *mut *mut X509CERTAUX,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509CERTAUX;
    fn i2d_x509_cert_aux(a: *const X509CERTAUX, out: *mut *mut u8) -> i32;
    fn x509_cert_aux_it() -> *const ASN1ITEM;
    fn x509_set_ex_data(r: *mut X509, idx: i32, arg: *mut ()) -> i32;
    fn x509_get_ex_data(r: *const X509, idx: i32) -> *mut ();
    fn d2i_x509_aux(a: *mut *mut X509, in__1: *mut *const u8, len: i64) -> *mut X509;
    fn i2d_x509_aux(a: *const X509, out: *mut *mut u8) -> i32;
    fn i2d_re_x509_tbs(x: *mut X509, pp: *mut *mut u8) -> i32;
    fn x509_sig_info_get(
        siginf: *const X509SIGINFO,
        mdnid: *mut i32,
        pknid: *mut i32,
        secbits: *mut i32,
        flags: *mut u32,
    ) -> i32;
    fn x509_sig_info_set(
        siginf: *mut X509SIGINFO,
        mdnid: i32,
        pknid: i32,
        secbits: i32,
        flags: u32,
    ) -> ();
    fn x509_get_signature_info(
        x: *mut X509,
        mdnid: *mut i32,
        pknid: *mut i32,
        secbits: *mut i32,
        flags: *mut u32,
    ) -> i32;
    fn x509_get0_signature(
        psig: *mut *const ASN1BITSTRING,
        palg: *mut *const X509ALGOR,
        x: *const X509,
    ) -> ();
    fn x509_get_signature_nid(x: *const X509) -> i32;
    fn x509_set0_distinguishing_id(x: *mut X509, d_id: *mut ASN1OCTETSTRING) -> ();
    fn x509_get0_distinguishing_id(x: *mut X509) -> *mut ASN1OCTETSTRING;
    fn x509_req_set0_distinguishing_id(x: *mut X509REQ, d_id: *mut ASN1OCTETSTRING) -> ();
    fn x509_req_get0_distinguishing_id(x: *mut X509REQ) -> *mut ASN1OCTETSTRING;
    fn x509_alias_set1(x: *mut X509, name: *const u8, len: i32) -> i32;
    fn x509_keyid_set1(x: *mut X509, id: *const u8, len: i32) -> i32;
    fn x509_alias_get0(x: *mut X509, len: *mut i32) -> *mut u8;
    fn x509_keyid_get0(x: *mut X509, len: *mut i32) -> *mut u8;
    fn x509_revoked_new() -> *mut X509REVOKED;
    fn x509_revoked_free(a: *mut X509REVOKED) -> ();
    fn d2i_x509_revoked(
        a: *mut *mut X509REVOKED,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509REVOKED;
    fn i2d_x509_revoked(a: *const X509REVOKED, out: *mut *mut u8) -> i32;
    fn x509_revoked_it() -> *const ASN1ITEM;
    fn x509_crl_info_new() -> *mut X509CRLINFO;
    fn x509_crl_info_free(a: *mut X509CRLINFO) -> ();
    fn d2i_x509_crl_info(
        a: *mut *mut X509CRLINFO,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut X509CRLINFO;
    fn i2d_x509_crl_info(a: *const X509CRLINFO, out: *mut *mut u8) -> i32;
    fn x509_crl_info_it() -> *const ASN1ITEM;
    fn x509_crl_new() -> *mut X509CRL;
    fn x509_crl_free(a: *mut X509CRL) -> ();
    fn d2i_x509_crl(a: *mut *mut X509CRL, in__1: *mut *const u8, len: i64) -> *mut X509CRL;
    fn i2d_x509_crl(a: *const X509CRL, out: *mut *mut u8) -> i32;
    fn x509_crl_it() -> *const ASN1ITEM;
    fn x509_crl_new_ex(libctx: *mut OSSLLIBCTX, propq: *const i8) -> *mut X509CRL;
    fn x509_crl_add0_revoked(crl: *mut X509CRL, rev: *mut X509REVOKED) -> i32;
    fn x509_crl_get0_by_serial(
        crl: *mut X509CRL,
        ret: *mut *mut X509REVOKED,
        serial: *const ASN1INTEGER,
    ) -> i32;
    fn x509_crl_get0_by_cert(crl: *mut X509CRL, ret: *mut *mut X509REVOKED, x: *mut X509) -> i32;
    fn x509_pkey_new() -> *mut X509PKEY;
    fn x509_pkey_free(a: *mut X509PKEY) -> ();
    fn netscape_spki_new() -> *mut NETSCAPESPKI;
    fn netscape_spki_free(a: *mut NETSCAPESPKI) -> ();
    fn d2i_netscape_spki(
        a: *mut *mut NETSCAPESPKI,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut NETSCAPESPKI;
    fn i2d_netscape_spki(a: *const NETSCAPESPKI, out: *mut *mut u8) -> i32;
    fn netscape_spki_it() -> *const ASN1ITEM;
    fn netscape_spkac_new() -> *mut NETSCAPESPKAC;
    fn netscape_spkac_free(a: *mut NETSCAPESPKAC) -> ();
    fn d2i_netscape_spkac(
        a: *mut *mut NETSCAPESPKAC,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut NETSCAPESPKAC;
    fn i2d_netscape_spkac(a: *const NETSCAPESPKAC, out: *mut *mut u8) -> i32;
    fn netscape_spkac_it() -> *const ASN1ITEM;
    fn netscape_cert_sequence_new() -> *mut NETSCAPECERTSEQUENCE;
    fn netscape_cert_sequence_free(a: *mut NETSCAPECERTSEQUENCE) -> ();
    fn d2i_netscape_cert_sequence(
        a: *mut *mut NETSCAPECERTSEQUENCE,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut NETSCAPECERTSEQUENCE;
    fn i2d_netscape_cert_sequence(a: *const NETSCAPECERTSEQUENCE, out: *mut *mut u8) -> i32;
    fn netscape_cert_sequence_it() -> *const ASN1ITEM;
    fn x509_info_new() -> *mut X509INFO;
    fn x509_info_free(a: *mut X509INFO) -> ();
    fn x509_name_oneline(a: *const X509NAME, buf: *mut i8, size: i32) -> *mut i8;
    fn asn1_verify(
        i2d: Option<unsafe extern "C" fn(*const (), *mut *mut u8) -> i32>,
        algor1: *mut X509ALGOR,
        signature: *mut ASN1BITSTRING,
        data: *mut i8,
        pkey: *mut EVPPKEY,
    ) -> i32;
    fn asn1_digest(
        i2d: Option<unsafe extern "C" fn(*const (), *mut *mut u8) -> i32>,
        type__1: *const EVPMD,
        data: *mut i8,
        md: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn asn1_sign(
        i2d: Option<unsafe extern "C" fn(*const (), *mut *mut u8) -> i32>,
        algor1: *mut X509ALGOR,
        algor2: *mut X509ALGOR,
        signature: *mut ASN1BITSTRING,
        data: *mut i8,
        pkey: *mut EVPPKEY,
        type__1: *const EVPMD,
    ) -> i32;
    fn asn1_item_digest(
        it: *const ASN1ITEM,
        type__1: *const EVPMD,
        data: *mut (),
        md: *mut u8,
        len: *mut u32,
    ) -> i32;
    fn asn1_item_verify(
        it: *const ASN1ITEM,
        alg: *const X509ALGOR,
        signature: *const ASN1BITSTRING,
        data: *const (),
        pkey: *mut EVPPKEY,
    ) -> i32;
    fn asn1_item_verify_ctx(
        it: *const ASN1ITEM,
        alg: *const X509ALGOR,
        signature: *const ASN1BITSTRING,
        data: *const (),
        ctx: *mut EVPMDCTX,
    ) -> i32;
    fn asn1_item_sign(
        it: *const ASN1ITEM,
        algor1: *mut X509ALGOR,
        algor2: *mut X509ALGOR,
        signature: *mut ASN1BITSTRING,
        data: *const (),
        pkey: *mut EVPPKEY,
        md: *const EVPMD,
    ) -> i32;
    fn asn1_item_sign_ctx(
        it: *const ASN1ITEM,
        algor1: *mut X509ALGOR,
        algor2: *mut X509ALGOR,
        signature: *mut ASN1BITSTRING,
        data: *const (),
        ctx: *mut EVPMDCTX,
    ) -> i32;
    fn x509_get_version(x: *const X509) -> i64;
    fn x509_set_version(x: *mut X509, version: i64) -> i32;
    fn x509_set_serial_number(x: *mut X509, serial: *mut ASN1INTEGER) -> i32;
    fn x509_get_serial_number(x: *mut X509) -> *mut ASN1INTEGER;
    fn x509_get0_serial_number(x: *const X509) -> *const ASN1INTEGER;
    fn x509_set_issuer_name(x: *mut X509, name: *const X509NAME) -> i32;
    fn x509_get_issuer_name(a: *const X509) -> *mut X509NAME;
    fn x509_set_subject_name(x: *mut X509, name: *const X509NAME) -> i32;
    fn x509_get_subject_name(a: *const X509) -> *mut X509NAME;
    fn x509_get0_not_before(x: *const X509) -> *const ASN1TIME;
    fn x509_getm_not_before(x: *const X509) -> *mut ASN1TIME;
    fn x509_set1_not_before(x: *mut X509, tm: *const ASN1TIME) -> i32;
    fn x509_get0_not_after(x: *const X509) -> *const ASN1TIME;
    fn x509_getm_not_after(x: *const X509) -> *mut ASN1TIME;
    fn x509_set1_not_after(x: *mut X509, tm: *const ASN1TIME) -> i32;
    fn x509_set_pubkey(x: *mut X509, pkey: *mut EVPPKEY) -> i32;
    fn x509_up_ref(x: *mut X509) -> i32;
    fn x509_get_signature_type(x: *const X509) -> i32;
    fn x509_get_x509_pubkey(x: *const X509) -> *mut X509PUBKEY;
    fn x509_get0_extensions(x: *const X509) -> *const StackStX509EXTENSION;
    fn x509_get0_uids(
        x: *const X509,
        piuid: *mut *const ASN1BITSTRING,
        psuid: *mut *const ASN1BITSTRING,
    ) -> ();
    fn x509_get0_tbs_sigalg(x: *const X509) -> *const X509ALGOR;
    fn x509_get0_pubkey(x: *const X509) -> *mut EVPPKEY;
    fn x509_get_pubkey(x: *mut X509) -> *mut EVPPKEY;
    fn x509_get0_pubkey_bitstr(x: *const X509) -> *mut ASN1BITSTRING;
    fn x509_req_get_version(req: *const X509REQ) -> i64;
    fn x509_req_set_version(x: *mut X509REQ, version: i64) -> i32;
    fn x509_req_get_subject_name(req: *const X509REQ) -> *mut X509NAME;
    fn x509_req_set_subject_name(req: *mut X509REQ, name: *const X509NAME) -> i32;
    fn x509_req_get0_signature(
        req: *const X509REQ,
        psig: *mut *const ASN1BITSTRING,
        palg: *mut *const X509ALGOR,
    ) -> ();
    fn x509_req_set0_signature(req: *mut X509REQ, psig: *mut ASN1BITSTRING) -> ();
    fn x509_req_set1_signature_algo(req: *mut X509REQ, palg: *mut X509ALGOR) -> i32;
    fn x509_req_get_signature_nid(req: *const X509REQ) -> i32;
    fn i2d_re_x509_req_tbs(req: *mut X509REQ, pp: *mut *mut u8) -> i32;
    fn x509_req_set_pubkey(x: *mut X509REQ, pkey: *mut EVPPKEY) -> i32;
    fn x509_req_get_pubkey(req: *mut X509REQ) -> *mut EVPPKEY;
    fn x509_req_get0_pubkey(req: *const X509REQ) -> *mut EVPPKEY;
    fn x509_req_get_x509_pubkey(req: *mut X509REQ) -> *mut X509PUBKEY;
    fn x509_req_extension_nid(nid: i32) -> i32;
    fn x509_req_get_extension_nids() -> *mut i32;
    fn x509_req_set_extension_nids(nids: *mut i32) -> ();
    fn x509_req_get_extensions(req: *mut X509REQ) -> *mut StackStX509EXTENSION;
    fn x509_req_add_extensions_nid(
        req: *mut X509REQ,
        exts: *const StackStX509EXTENSION,
        nid: i32,
    ) -> i32;
    fn x509_req_add_extensions(req: *mut X509REQ, ext: *const StackStX509EXTENSION) -> i32;
    fn x509_req_get_attr_count(req: *const X509REQ) -> i32;
    fn x509_req_get_attr_by_nid(req: *const X509REQ, nid: i32, lastpos: i32) -> i32;
    fn x509_req_get_attr_by_obj(req: *const X509REQ, obj: *const ASN1OBJECT, lastpos: i32) -> i32;
    fn x509_req_get_attr(req: *const X509REQ, loc: i32) -> *mut X509ATTRIBUTE;
    fn x509_req_delete_attr(req: *mut X509REQ, loc: i32) -> *mut X509ATTRIBUTE;
    fn x509_req_add1_attr(req: *mut X509REQ, attr: *mut X509ATTRIBUTE) -> i32;
    fn x509_req_add1_attr_by_obj(
        req: *mut X509REQ,
        obj: *const ASN1OBJECT,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn x509_req_add1_attr_by_nid(
        req: *mut X509REQ,
        nid: i32,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn x509_req_add1_attr_by_txt(
        req: *mut X509REQ,
        attrname: *const i8,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn x509_crl_set_version(x: *mut X509CRL, version: i64) -> i32;
    fn x509_crl_set_issuer_name(x: *mut X509CRL, name: *const X509NAME) -> i32;
    fn x509_crl_set1_last_update(x: *mut X509CRL, tm: *const ASN1TIME) -> i32;
    fn x509_crl_set1_next_update(x: *mut X509CRL, tm: *const ASN1TIME) -> i32;
    fn x509_crl_sort(crl: *mut X509CRL) -> i32;
    fn x509_crl_up_ref(crl: *mut X509CRL) -> i32;
    fn x509_crl_get_version(crl: *const X509CRL) -> i64;
    fn x509_crl_get0_last_update(crl: *const X509CRL) -> *const ASN1TIME;
    fn x509_crl_get0_next_update(crl: *const X509CRL) -> *const ASN1TIME;
    fn x509_crl_get_last_update(crl: *mut X509CRL) -> *mut ASN1TIME;
    fn x509_crl_get_next_update(crl: *mut X509CRL) -> *mut ASN1TIME;
    fn x509_crl_get_issuer(crl: *const X509CRL) -> *mut X509NAME;
    fn x509_crl_get0_extensions(crl: *const X509CRL) -> *const StackStX509EXTENSION;
    fn x509_crl_get_revoked(crl: *mut X509CRL) -> *mut StackStX509REVOKED;
    fn x509_crl_get0_tbs_sigalg(crl: *const X509CRL) -> *const X509ALGOR;
    fn x509_crl_get0_signature(
        crl: *const X509CRL,
        psig: *mut *const ASN1BITSTRING,
        palg: *mut *const X509ALGOR,
    ) -> ();
    fn x509_crl_get_signature_nid(crl: *const X509CRL) -> i32;
    fn i2d_re_x509_crl_tbs(req: *mut X509CRL, pp: *mut *mut u8) -> i32;
    fn x509_revoked_get0_serial_number(x: *const X509REVOKED) -> *const ASN1INTEGER;
    fn x509_revoked_set_serial_number(x: *mut X509REVOKED, serial: *mut ASN1INTEGER) -> i32;
    fn x509_revoked_get0_revocation_date(x: *const X509REVOKED) -> *const ASN1TIME;
    fn x509_revoked_set_revocation_date(r: *mut X509REVOKED, tm: *mut ASN1TIME) -> i32;
    fn x509_revoked_get0_extensions(r: *const X509REVOKED) -> *const StackStX509EXTENSION;
    fn x509_crl_diff(
        base: *mut X509CRL,
        newer: *mut X509CRL,
        skey: *mut EVPPKEY,
        md: *const EVPMD,
        flags: u32,
    ) -> *mut X509CRL;
    fn x509_req_check_private_key(req: *const X509REQ, pkey: *mut EVPPKEY) -> i32;
    fn x509_check_private_key(cert: *const X509, pkey: *const EVPPKEY) -> i32;
    fn x509_chain_check_suiteb(
        perror_depth: *mut i32,
        x: *mut X509,
        chain: *mut StackStX509,
        flags: u64,
    ) -> i32;
    fn x509_crl_check_suiteb(crl: *mut X509CRL, pk: *mut EVPPKEY, flags: u64) -> i32;
    fn ossl_stack_of_x509_free(certs: *mut StackStX509) -> ();
    fn x509_chain_up_ref(chain: *mut StackStX509) -> *mut StackStX509;
    fn x509_issuer_and_serial_cmp(a: *const X509, b: *const X509) -> i32;
    fn x509_issuer_and_serial_hash(a: *mut X509) -> u64;
    fn x509_issuer_name_cmp(a: *const X509, b: *const X509) -> i32;
    fn x509_issuer_name_hash(a: *mut X509) -> u64;
    fn x509_subject_name_cmp(a: *const X509, b: *const X509) -> i32;
    fn x509_subject_name_hash(x: *mut X509) -> u64;
    fn x509_issuer_name_hash_old(a: *mut X509) -> u64;
    fn x509_subject_name_hash_old(x: *mut X509) -> u64;
    fn x509_add_cert(sk: *mut StackStX509, cert: *mut X509, flags: i32) -> i32;
    fn x509_add_certs(sk: *mut StackStX509, certs: *mut StackStX509, flags: i32) -> i32;
    fn x509_cmp(a: *const X509, b: *const X509) -> i32;
    fn x509_name_cmp(a: *const X509NAME, b: *const X509NAME) -> i32;
    fn x509_certificate_type(x: *const X509, pubkey: *const EVPPKEY) -> i32;
    fn x509_name_hash_ex(
        x: *const X509NAME,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
        ok: *mut i32,
    ) -> u64;
    fn x509_name_hash_old(x: *const X509NAME) -> u64;
    fn x509_crl_cmp(a: *const X509CRL, b: *const X509CRL) -> i32;
    fn x509_crl_match(a: *const X509CRL, b: *const X509CRL) -> i32;
    fn x509_aux_print(out: *mut BIO, x: *mut X509, indent: i32) -> i32;
    fn x509_print_ex_fp(bp: *mut FILE, x: *mut X509, nmflag: u64, cflag: u64) -> i32;
    fn x509_print_fp(bp: *mut FILE, x: *mut X509) -> i32;
    fn x509_crl_print_fp(bp: *mut FILE, x: *mut X509CRL) -> i32;
    fn x509_req_print_fp(bp: *mut FILE, req: *mut X509REQ) -> i32;
    fn x509_name_print_ex_fp(fp: *mut FILE, nm: *const X509NAME, indent: i32, flags: u64) -> i32;
    fn x509_name_print(bp: *mut BIO, name: *const X509NAME, obase: i32) -> i32;
    fn x509_name_print_ex(out: *mut BIO, nm: *const X509NAME, indent: i32, flags: u64) -> i32;
    fn x509_print_ex(bp: *mut BIO, x: *mut X509, nmflag: u64, cflag: u64) -> i32;
    fn x509_print(bp: *mut BIO, x: *mut X509) -> i32;
    fn x509_ocspid_print(bp: *mut BIO, x: *mut X509) -> i32;
    fn x509_crl_print_ex(out: *mut BIO, x: *mut X509CRL, nmflag: u64) -> i32;
    fn x509_crl_print(bp: *mut BIO, x: *mut X509CRL) -> i32;
    fn x509_req_print_ex(bp: *mut BIO, x: *mut X509REQ, nmflag: u64, cflag: u64) -> i32;
    fn x509_req_print(bp: *mut BIO, req: *mut X509REQ) -> i32;
    fn x509_name_entry_count(name: *const X509NAME) -> i32;
    fn x509_name_get_text_by_nid(name: *const X509NAME, nid: i32, buf: *mut i8, len: i32) -> i32;
    fn x509_name_get_text_by_obj(
        name: *const X509NAME,
        obj: *const ASN1OBJECT,
        buf: *mut i8,
        len: i32,
    ) -> i32;
    fn x509_name_get_index_by_nid(name: *const X509NAME, nid: i32, lastpos: i32) -> i32;
    fn x509_name_get_index_by_obj(
        name: *const X509NAME,
        obj: *const ASN1OBJECT,
        lastpos: i32,
    ) -> i32;
    fn x509_name_get_entry(name: *const X509NAME, loc: i32) -> *mut X509NAMEENTRY;
    fn x509_name_delete_entry(name: *mut X509NAME, loc: i32) -> *mut X509NAMEENTRY;
    fn x509_name_add_entry(
        name: *mut X509NAME,
        ne: *const X509NAMEENTRY,
        loc: i32,
        set: i32,
    ) -> i32;
    fn x509_name_add_entry_by_obj(
        name: *mut X509NAME,
        obj: *const ASN1OBJECT,
        type__1: i32,
        bytes: *const u8,
        len: i32,
        loc: i32,
        set: i32,
    ) -> i32;
    fn x509_name_add_entry_by_nid(
        name: *mut X509NAME,
        nid: i32,
        type__1: i32,
        bytes: *const u8,
        len: i32,
        loc: i32,
        set: i32,
    ) -> i32;
    fn x509_name_entry_create_by_txt(
        ne: *mut *mut X509NAMEENTRY,
        field: *const i8,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> *mut X509NAMEENTRY;
    fn x509_name_entry_create_by_nid(
        ne: *mut *mut X509NAMEENTRY,
        nid: i32,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> *mut X509NAMEENTRY;
    fn x509_name_add_entry_by_txt(
        name: *mut X509NAME,
        field: *const i8,
        type__1: i32,
        bytes: *const u8,
        len: i32,
        loc: i32,
        set: i32,
    ) -> i32;
    fn x509_name_entry_create_by_obj(
        ne: *mut *mut X509NAMEENTRY,
        obj: *const ASN1OBJECT,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> *mut X509NAMEENTRY;
    fn x509_name_entry_set_object(ne: *mut X509NAMEENTRY, obj: *const ASN1OBJECT) -> i32;
    fn x509_name_entry_set_data(
        ne: *mut X509NAMEENTRY,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn x509_name_entry_get_object(ne: *const X509NAMEENTRY) -> *mut ASN1OBJECT;
    fn x509_name_entry_get_data(ne: *const X509NAMEENTRY) -> *mut ASN1STRING;
    fn x509_name_entry_set(ne: *const X509NAMEENTRY) -> i32;
    fn x509_name_get0_der(nm: *const X509NAME, pder: *mut *const u8, pderlen: *mut u64) -> i32;
    fn x509v3_get_ext_count(x: *const StackStX509EXTENSION) -> i32;
    fn x509v3_get_ext_by_nid(x: *const StackStX509EXTENSION, nid: i32, lastpos: i32) -> i32;
    fn x509v3_get_ext_by_obj(
        x: *const StackStX509EXTENSION,
        obj: *const ASN1OBJECT,
        lastpos: i32,
    ) -> i32;
    fn x509v3_get_ext_by_critical(x: *const StackStX509EXTENSION, crit: i32, lastpos: i32) -> i32;
    fn x509v3_get_ext(x: *const StackStX509EXTENSION, loc: i32) -> *mut X509EXTENSION;
    fn x509v3_delete_ext(x: *mut StackStX509EXTENSION, loc: i32) -> *mut X509EXTENSION;
    fn x509v3_add_ext(
        x: *mut *mut StackStX509EXTENSION,
        ex: *mut X509EXTENSION,
        loc: i32,
    ) -> *mut StackStX509EXTENSION;
    fn x509v3_add_extensions(
        target: *mut *mut StackStX509EXTENSION,
        exts: *const StackStX509EXTENSION,
    ) -> *mut StackStX509EXTENSION;
    fn x509_get_ext_count(x: *const X509) -> i32;
    fn x509_get_ext_by_nid(x: *const X509, nid: i32, lastpos: i32) -> i32;
    fn x509_get_ext_by_obj(x: *const X509, obj: *const ASN1OBJECT, lastpos: i32) -> i32;
    fn x509_get_ext_by_critical(x: *const X509, crit: i32, lastpos: i32) -> i32;
    fn x509_get_ext(x: *const X509, loc: i32) -> *mut X509EXTENSION;
    fn x509_delete_ext(x: *mut X509, loc: i32) -> *mut X509EXTENSION;
    fn x509_add_ext(x: *mut X509, ex: *mut X509EXTENSION, loc: i32) -> i32;
    fn x509_get_ext_d2i(x: *const X509, nid: i32, crit: *mut i32, idx: *mut i32) -> *mut ();
    fn x509_add1_ext_i2d(x: *mut X509, nid: i32, value: *mut (), crit: i32, flags: u64) -> i32;
    fn x509_crl_get_ext_count(x: *const X509CRL) -> i32;
    fn x509_crl_get_ext_by_nid(x: *const X509CRL, nid: i32, lastpos: i32) -> i32;
    fn x509_crl_get_ext_by_obj(x: *const X509CRL, obj: *const ASN1OBJECT, lastpos: i32) -> i32;
    fn x509_crl_get_ext_by_critical(x: *const X509CRL, crit: i32, lastpos: i32) -> i32;
    fn x509_crl_get_ext(x: *const X509CRL, loc: i32) -> *mut X509EXTENSION;
    fn x509_crl_delete_ext(x: *mut X509CRL, loc: i32) -> *mut X509EXTENSION;
    fn x509_crl_add_ext(x: *mut X509CRL, ex: *mut X509EXTENSION, loc: i32) -> i32;
    fn x509_crl_get_ext_d2i(x: *const X509CRL, nid: i32, crit: *mut i32, idx: *mut i32) -> *mut ();
    fn x509_crl_add1_ext_i2d(
        x: *mut X509CRL,
        nid: i32,
        value: *mut (),
        crit: i32,
        flags: u64,
    ) -> i32;
    fn x509_revoked_get_ext_count(x: *const X509REVOKED) -> i32;
    fn x509_revoked_get_ext_by_nid(x: *const X509REVOKED, nid: i32, lastpos: i32) -> i32;
    fn x509_revoked_get_ext_by_obj(
        x: *const X509REVOKED,
        obj: *const ASN1OBJECT,
        lastpos: i32,
    ) -> i32;
    fn x509_revoked_get_ext_by_critical(x: *const X509REVOKED, crit: i32, lastpos: i32) -> i32;
    fn x509_revoked_get_ext(x: *const X509REVOKED, loc: i32) -> *mut X509EXTENSION;
    fn x509_revoked_delete_ext(x: *mut X509REVOKED, loc: i32) -> *mut X509EXTENSION;
    fn x509_revoked_add_ext(x: *mut X509REVOKED, ex: *mut X509EXTENSION, loc: i32) -> i32;
    fn x509_revoked_get_ext_d2i(
        x: *const X509REVOKED,
        nid: i32,
        crit: *mut i32,
        idx: *mut i32,
    ) -> *mut ();
    fn x509_revoked_add1_ext_i2d(
        x: *mut X509REVOKED,
        nid: i32,
        value: *mut (),
        crit: i32,
        flags: u64,
    ) -> i32;
    fn x509_extension_create_by_nid(
        ex: *mut *mut X509EXTENSION,
        nid: i32,
        crit: i32,
        data: *mut ASN1OCTETSTRING,
    ) -> *mut X509EXTENSION;
    fn x509_extension_create_by_obj(
        ex: *mut *mut X509EXTENSION,
        obj: *const ASN1OBJECT,
        crit: i32,
        data: *mut ASN1OCTETSTRING,
    ) -> *mut X509EXTENSION;
    fn x509_extension_set_object(ex: *mut X509EXTENSION, obj: *const ASN1OBJECT) -> i32;
    fn x509_extension_set_critical(ex: *mut X509EXTENSION, crit: i32) -> i32;
    fn x509_extension_set_data(ex: *mut X509EXTENSION, data: *mut ASN1OCTETSTRING) -> i32;
    fn x509_extension_get_object(ex: *mut X509EXTENSION) -> *mut ASN1OBJECT;
    fn x509_extension_get_data(ne: *mut X509EXTENSION) -> *mut ASN1OCTETSTRING;
    fn x509_extension_get_critical(ex: *const X509EXTENSION) -> i32;
    fn x509at_get_attr_count(x: *const StackStX509ATTRIBUTE) -> i32;
    fn x509at_get_attr_by_nid(x: *const StackStX509ATTRIBUTE, nid: i32, lastpos: i32) -> i32;
    fn x509at_get_attr_by_obj(
        sk: *const StackStX509ATTRIBUTE,
        obj: *const ASN1OBJECT,
        lastpos: i32,
    ) -> i32;
    fn x509at_get_attr(x: *const StackStX509ATTRIBUTE, loc: i32) -> *mut X509ATTRIBUTE;
    fn x509at_delete_attr(x: *mut StackStX509ATTRIBUTE, loc: i32) -> *mut X509ATTRIBUTE;
    fn x509at_add1_attr(
        x: *mut *mut StackStX509ATTRIBUTE,
        attr: *mut X509ATTRIBUTE,
    ) -> *mut StackStX509ATTRIBUTE;
    fn x509at_add1_attr_by_obj(
        x: *mut *mut StackStX509ATTRIBUTE,
        obj: *const ASN1OBJECT,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> *mut StackStX509ATTRIBUTE;
    fn x509at_add1_attr_by_nid(
        x: *mut *mut StackStX509ATTRIBUTE,
        nid: i32,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> *mut StackStX509ATTRIBUTE;
    fn x509at_add1_attr_by_txt(
        x: *mut *mut StackStX509ATTRIBUTE,
        attrname: *const i8,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> *mut StackStX509ATTRIBUTE;
    fn x509at_get0_data_by_obj(
        x: *const StackStX509ATTRIBUTE,
        obj: *const ASN1OBJECT,
        lastpos: i32,
        type__1: i32,
    ) -> *mut ();
    fn x509_attribute_create_by_nid(
        attr: *mut *mut X509ATTRIBUTE,
        nid: i32,
        atrtype: i32,
        data: *const (),
        len: i32,
    ) -> *mut X509ATTRIBUTE;
    fn x509_attribute_create_by_obj(
        attr: *mut *mut X509ATTRIBUTE,
        obj: *const ASN1OBJECT,
        atrtype: i32,
        data: *const (),
        len: i32,
    ) -> *mut X509ATTRIBUTE;
    fn x509_attribute_create_by_txt(
        attr: *mut *mut X509ATTRIBUTE,
        atrname: *const i8,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> *mut X509ATTRIBUTE;
    fn x509_attribute_set1_object(attr: *mut X509ATTRIBUTE, obj: *const ASN1OBJECT) -> i32;
    fn x509_attribute_set1_data(
        attr: *mut X509ATTRIBUTE,
        attrtype: i32,
        data: *const (),
        len: i32,
    ) -> i32;
    fn x509_attribute_get0_data(
        attr: *mut X509ATTRIBUTE,
        idx: i32,
        atrtype: i32,
        data: *mut (),
    ) -> *mut ();
    fn x509_attribute_count(attr: *const X509ATTRIBUTE) -> i32;
    fn x509_attribute_get0_object(attr: *mut X509ATTRIBUTE) -> *mut ASN1OBJECT;
    fn x509_attribute_get0_type(attr: *mut X509ATTRIBUTE, idx: i32) -> *mut ASN1TYPE;
    fn evp_pkey_get_attr_count(key: *const EVPPKEY) -> i32;
    fn evp_pkey_get_attr_by_nid(key: *const EVPPKEY, nid: i32, lastpos: i32) -> i32;
    fn evp_pkey_get_attr_by_obj(key: *const EVPPKEY, obj: *const ASN1OBJECT, lastpos: i32) -> i32;
    fn evp_pkey_get_attr(key: *const EVPPKEY, loc: i32) -> *mut X509ATTRIBUTE;
    fn evp_pkey_delete_attr(key: *mut EVPPKEY, loc: i32) -> *mut X509ATTRIBUTE;
    fn evp_pkey_add1_attr(key: *mut EVPPKEY, attr: *mut X509ATTRIBUTE) -> i32;
    fn evp_pkey_add1_attr_by_obj(
        key: *mut EVPPKEY,
        obj: *const ASN1OBJECT,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn evp_pkey_add1_attr_by_nid(
        key: *mut EVPPKEY,
        nid: i32,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn evp_pkey_add1_attr_by_txt(
        key: *mut EVPPKEY,
        attrname: *const i8,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn x509_find_by_issuer_and_serial(
        sk: *mut StackStX509,
        name: *const X509NAME,
        serial: *const ASN1INTEGER,
    ) -> *mut X509;
    fn x509_find_by_subject(sk: *mut StackStX509, name: *const X509NAME) -> *mut X509;
    fn pbeparam_new() -> *mut PBEPARAM;
    fn pbeparam_free(a: *mut PBEPARAM) -> ();
    fn d2i_pbeparam(a: *mut *mut PBEPARAM, in__1: *mut *const u8, len: i64) -> *mut PBEPARAM;
    fn i2d_pbeparam(a: *const PBEPARAM, out: *mut *mut u8) -> i32;
    fn pbeparam_it() -> *const ASN1ITEM;
    fn pbe2_param_new() -> *mut PBE2PARAM;
    fn pbe2_param_free(a: *mut PBE2PARAM) -> ();
    fn d2i_pbe2_param(a: *mut *mut PBE2PARAM, in__1: *mut *const u8, len: i64) -> *mut PBE2PARAM;
    fn i2d_pbe2_param(a: *const PBE2PARAM, out: *mut *mut u8) -> i32;
    fn pbe2_param_it() -> *const ASN1ITEM;
    fn pbkdf2_param_new() -> *mut PBKDF2PARAM;
    fn pbkdf2_param_free(a: *mut PBKDF2PARAM) -> ();
    fn d2i_pbkdf2_param(
        a: *mut *mut PBKDF2PARAM,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PBKDF2PARAM;
    fn i2d_pbkdf2_param(a: *const PBKDF2PARAM, out: *mut *mut u8) -> i32;
    fn pbkdf2_param_it() -> *const ASN1ITEM;
    fn pbmac1_param_new() -> *mut PBMAC1PARAM;
    fn pbmac1_param_free(a: *mut PBMAC1PARAM) -> ();
    fn d2i_pbmac1_param(
        a: *mut *mut PBMAC1PARAM,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PBMAC1PARAM;
    fn i2d_pbmac1_param(a: *const PBMAC1PARAM, out: *mut *mut u8) -> i32;
    fn pbmac1_param_it() -> *const ASN1ITEM;
    fn scrypt_params_new() -> *mut SCRYPTPARAMS;
    fn scrypt_params_free(a: *mut SCRYPTPARAMS) -> ();
    fn d2i_scrypt_params(
        a: *mut *mut SCRYPTPARAMS,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut SCRYPTPARAMS;
    fn i2d_scrypt_params(a: *const SCRYPTPARAMS, out: *mut *mut u8) -> i32;
    fn scrypt_params_it() -> *const ASN1ITEM;
    fn pkcs5_pbe_set0_algor(
        algor: *mut X509ALGOR,
        alg: i32,
        iter: i32,
        salt: *const u8,
        saltlen: i32,
    ) -> i32;
    fn pkcs5_pbe_set0_algor_ex(
        algor: *mut X509ALGOR,
        alg: i32,
        iter: i32,
        salt: *const u8,
        saltlen: i32,
        libctx: *mut OSSLLIBCTX,
    ) -> i32;
    fn pkcs5_pbe_set(alg: i32, iter: i32, salt: *const u8, saltlen: i32) -> *mut X509ALGOR;
    fn pkcs5_pbe_set_ex(
        alg: i32,
        iter: i32,
        salt: *const u8,
        saltlen: i32,
        libctx: *mut OSSLLIBCTX,
    ) -> *mut X509ALGOR;
    fn pkcs5_pbe2_set(
        cipher: *const EVPCIPHER,
        iter: i32,
        salt: *mut u8,
        saltlen: i32,
    ) -> *mut X509ALGOR;
    fn pkcs5_pbe2_set_iv(
        cipher: *const EVPCIPHER,
        iter: i32,
        salt: *mut u8,
        saltlen: i32,
        aiv: *mut u8,
        prf_nid: i32,
    ) -> *mut X509ALGOR;
    fn pkcs5_pbe2_set_iv_ex(
        cipher: *const EVPCIPHER,
        iter: i32,
        salt: *mut u8,
        saltlen: i32,
        aiv: *mut u8,
        prf_nid: i32,
        libctx: *mut OSSLLIBCTX,
    ) -> *mut X509ALGOR;
    fn pkcs5_pbe2_set_scrypt(
        cipher: *const EVPCIPHER,
        salt: *const u8,
        saltlen: i32,
        aiv: *mut u8,
        n_1: u64,
        r: u64,
        p: u64,
    ) -> *mut X509ALGOR;
    fn pkcs5_pbkdf2_set(
        iter: i32,
        salt: *mut u8,
        saltlen: i32,
        prf_nid: i32,
        keylen: i32,
    ) -> *mut X509ALGOR;
    fn pkcs5_pbkdf2_set_ex(
        iter: i32,
        salt: *mut u8,
        saltlen: i32,
        prf_nid: i32,
        keylen: i32,
        libctx: *mut OSSLLIBCTX,
    ) -> *mut X509ALGOR;
    fn pbmac1_get1_pbkdf2_param(macalg: *const X509ALGOR) -> *mut PBKDF2PARAM;
    fn pkcs8_priv_key_info_new() -> *mut PKCS8PRIVKEYINFO;
    fn pkcs8_priv_key_info_free(a: *mut PKCS8PRIVKEYINFO) -> ();
    fn d2i_pkcs8_priv_key_info(
        a: *mut *mut PKCS8PRIVKEYINFO,
        in__1: *mut *const u8,
        len: i64,
    ) -> *mut PKCS8PRIVKEYINFO;
    fn i2d_pkcs8_priv_key_info(a: *const PKCS8PRIVKEYINFO, out: *mut *mut u8) -> i32;
    fn pkcs8_priv_key_info_it() -> *const ASN1ITEM;
    fn evp_pkcs82_pkey(p8: *const PKCS8PRIVKEYINFO) -> *mut EVPPKEY;
    fn evp_pkcs82_pkey_ex(
        p8: *const PKCS8PRIVKEYINFO,
        libctx: *mut OSSLLIBCTX,
        propq: *const i8,
    ) -> *mut EVPPKEY;
    fn evp_pkey2_pkcs8(pkey: *const EVPPKEY) -> *mut PKCS8PRIVKEYINFO;
    fn pkcs8_pkey_set0(
        priv__1: *mut PKCS8PRIVKEYINFO,
        aobj: *mut ASN1OBJECT,
        version: i32,
        ptype: i32,
        pval: *mut (),
        penc: *mut u8,
        penclen: i32,
    ) -> i32;
    fn pkcs8_pkey_get0(
        ppkalg: *mut *const ASN1OBJECT,
        pk: *mut *const u8,
        ppklen: *mut i32,
        pa: *mut *const X509ALGOR,
        p8: *const PKCS8PRIVKEYINFO,
    ) -> i32;
    fn pkcs8_pkey_get0_attrs(p8: *const PKCS8PRIVKEYINFO) -> *const StackStX509ATTRIBUTE;
    fn pkcs8_pkey_add1_attr(p8: *mut PKCS8PRIVKEYINFO, attr: *mut X509ATTRIBUTE) -> i32;
    fn pkcs8_pkey_add1_attr_by_nid(
        p8: *mut PKCS8PRIVKEYINFO,
        nid: i32,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn pkcs8_pkey_add1_attr_by_obj(
        p8: *mut PKCS8PRIVKEYINFO,
        obj: *const ASN1OBJECT,
        type__1: i32,
        bytes: *const u8,
        len: i32,
    ) -> i32;
    fn x509_pubkey_set0_public_key(pub__1: *mut X509PUBKEY, penc: *mut u8, penclen: i32) -> ();
    fn x509_pubkey_set0_param(
        pub__1: *mut X509PUBKEY,
        aobj: *mut ASN1OBJECT,
        ptype: i32,
        pval: *mut (),
        penc: *mut u8,
        penclen: i32,
    ) -> i32;
    fn x509_pubkey_get0_param(
        ppkalg: *mut *mut ASN1OBJECT,
        pk: *mut *const u8,
        ppklen: *mut i32,
        pa: *mut *mut X509ALGOR,
        pub__1: *const X509PUBKEY,
    ) -> i32;
    fn x509_pubkey_eq(a: *const X509PUBKEY, b: *const X509PUBKEY) -> i32;
    fn __builtin_object_size(_: *const (), _: i32) -> u64;
    fn __builtin___memcpy_chk(_: *mut (), _: *const (), _: u64, _: u64) -> *mut ();
    fn memcmp(__s1: *const (), __s2: *const (), __n: u64) -> i32;
    fn __builtin___memset_chk(_: *mut (), _: i32, _: u64, _: u64) -> *mut ();
    fn __assert_rtn(_: *const i8, _: *const i8, _: i32, _: *const i8) -> ();
    fn printf(_: *const i8, ...) -> i32;
    fn __builtin_expect(_: i64, _: i64) -> i64;
}
