use super::*;
use crate::{
    ASN1ITEMSt, AUTHORITYKEYIDSt, Asn1ObjectSt, Asn1PctxSt, Asn1SctxSt,
    BignumCtx, BignumSt, BioSt, BnBlindingSt, BnGencbSt, BnMontCtxSt,
    BnRecpCtxSt, CompCtxSt, CompMethodSt, CtPolicyEvalCtxSt, CtlogSt,
    CtlogStoreSt, DISTPOINTSt, DhMethod, DhSt, DsaMethod, DsaSt,
    EcKeyMethodSt, EcKeySt, EngineSt, EvpAsymCipherSt, EvpCipherCtxSt,
    EvpCipherSt, EvpEncodeCtxSt, EvpKdfCtxSt, EvpKdfSt, EvpKemSt,
    EvpKeyexchSt, EvpKeymgmtSt, EvpMacCtxSt, EvpMacSt, EvpMdCtxSt, EvpMdSt,
    EvpPkeyAsn1MethodSt, EvpPkeyCtxSt, EvpPkeyMethodSt, EvpPkeySt,
    EvpRandCtxSt, EvpRandSt, EvpSignatureSt, EvpSkeySt, EvpSkeymgmtSt,
    HmacCtxSt, ISSUINGDISTPOINTSt, NAMECONSTRAINTSSt, OcspResponderIdSt,
    OcspResponseSt, OsslDecoderCtxSt, OsslDecoderSt, OsslEncoderCtxSt,
    OsslEncoderSt, OsslHttpReqCtxSt, OsslInitSettingsSt, OsslLibCtxSt,
    OsslParamBldSt, OsslProviderSt, OsslSelfTestSt, OsslStoreInfoSt,
    OsslStoreSearchSt, Pkcs8PrivKeyInfoSt, RandDrbgSt, RsaMethSt, RsaSt,
    SctCtxSt, SctSt, SslCtxSt, SslDaneSt, SslSt, UiMethodSt, UiSt, V3ExtCtx,
    X509CrlMethodSt, X509CrlSt, X509LookupMethodSt, X509LookupSt, X509NameSt,
    X509ObjectSt, X509POLICYCACHESt, X509POLICYLEVELSt, X509POLICYNODESt,
    X509POLICYTREESt, X509PubkeySt, X509RevokedSt, X509SigInfoSt, X509St,
    X509StoreCtxSt, X509StoreSt, X509VERIFYPARAMSt,
};
use crate::gen::asn1_h::{Asn1StringSt, Asn1StringTableSt, Asn1TypeSt};
use crate::gen::buffer_h::BufMemSt;
use crate::gen::conftypes_h::ConfSt;
use crate::gen::core_h::{
    OsslAlgorithmSt, OsslDispatchSt, OsslItemSt, OsslParamSt,
};
use crate::gen::crypto_h::CryptoExDataSt;
use crate::gen::err_h::ErrStateSt;
use crate::gen::rand_h::RandMethSt;
use crate::gen::rsa_h::{RsaOaepParamsSt, RsaPssParamsSt};
use crate::gen::x509_h::X509AlgorSt;

pub(crate) type OSSLPROVIDER = OsslProviderSt;

pub(crate) type ASN1INTEGER = Asn1StringSt;

pub(crate) type ASN1ENUMERATED = Asn1StringSt;

pub(crate) type ASN1BITSTRING = Asn1StringSt;

pub(crate) type ASN1OCTETSTRING = Asn1StringSt;

pub(crate) type ASN1PRINTABLESTRING = Asn1StringSt;

pub(crate) type ASN1T61STRING = Asn1StringSt;

pub(crate) type ASN1IA5STRING = Asn1StringSt;

pub(crate) type ASN1GENERALSTRING = Asn1StringSt;

pub(crate) type ASN1UNIVERSALSTRING = Asn1StringSt;

pub(crate) type ASN1BMPSTRING = Asn1StringSt;

pub(crate) type ASN1UTCTIME = Asn1StringSt;

pub(crate) type ASN1TIME = Asn1StringSt;

pub(crate) type ASN1GENERALIZEDTIME = Asn1StringSt;

pub(crate) type ASN1VISIBLESTRING = Asn1StringSt;

pub(crate) type ASN1UTF8STRING = Asn1StringSt;

pub(crate) type ASN1STRING = Asn1StringSt;

pub(crate) type ASN1BOOLEAN = i32;

pub(crate) type ASN1NULL = i32;

pub(crate) type ASN1OBJECT = Asn1ObjectSt;

pub(crate) type ASN1TYPE = Asn1TypeSt;

pub(crate) type ASN1STRINGTABLE = Asn1StringTableSt;

pub(crate) type ASN1ITEM = ASN1ITEMSt;

pub(crate) type ASN1PCTX = Asn1PctxSt;

pub(crate) type ASN1SCTX = Asn1SctxSt;

pub(crate) type BIO = BioSt;

pub(crate) type BIGNUM = BignumSt;

pub(crate) type BNCTX = BignumCtx;

pub(crate) type BNBLINDING = BnBlindingSt;

pub(crate) type BNMONTCTX = BnMontCtxSt;

pub(crate) type BNRECPCTX = BnRecpCtxSt;

pub(crate) type BNGENCB = BnGencbSt;

pub(crate) type BUFMEM = BufMemSt;

pub(crate) type ERRSTATE = ErrStateSt;

pub(crate) type EVPCIPHER = EvpCipherSt;

pub(crate) type EVPCIPHERCTX = EvpCipherCtxSt;

pub(crate) type EVPMD = EvpMdSt;

pub(crate) type EVPMDCTX = EvpMdCtxSt;

pub(crate) type EVPMAC = EvpMacSt;

pub(crate) type EVPMACCTX = EvpMacCtxSt;

pub(crate) type EVPPKEY = EvpPkeySt;

pub(crate) type EVPSKEY = EvpSkeySt;

pub(crate) type EVPPKEYASN1METHOD = EvpPkeyAsn1MethodSt;

pub(crate) type EVPPKEYMETHOD = EvpPkeyMethodSt;

pub(crate) type EVPPKEYCTX = EvpPkeyCtxSt;

pub(crate) type EVPKEYMGMT = EvpKeymgmtSt;

pub(crate) type EVPKDF = EvpKdfSt;

pub(crate) type EVPKDFCTX = EvpKdfCtxSt;

pub(crate) type EVPRAND = EvpRandSt;

pub(crate) type EVPRANDCTX = EvpRandCtxSt;

pub(crate) type EVPKEYEXCH = EvpKeyexchSt;

pub(crate) type EVPSIGNATURE = EvpSignatureSt;

pub(crate) type EVPSKEYMGMT = EvpSkeymgmtSt;

pub(crate) type EVPASYMCIPHER = EvpAsymCipherSt;

pub(crate) type EVPKEM = EvpKemSt;

pub(crate) type EVPENCODECTX = EvpEncodeCtxSt;

pub(crate) type HMACCTX = HmacCtxSt;

pub(crate) type DH = DhSt;

pub(crate) type DHMETHOD = DhMethod;

pub(crate) type DSA = DsaSt;

pub(crate) type DSAMETHOD = DsaMethod;

pub(crate) type RSA = RsaSt;

pub(crate) type RSAMETHOD = RsaMethSt;

pub(crate) type X509ALGOR = X509AlgorSt;

pub(crate) type RSAPSSPARAMS = RsaPssParamsSt;

pub(crate) type RSAOAEPPARAMS = RsaOaepParamsSt;

pub(crate) type ECKEY = EcKeySt;

pub(crate) type ECKEYMETHOD = EcKeyMethodSt;

pub(crate) type RANDMETHOD = RandMethSt;

pub(crate) type RANDDRBG = RandDrbgSt;

pub(crate) type SSLDANE = SslDaneSt;

pub(crate) type X509 = X509St;

pub(crate) type X509CRL = X509CrlSt;

pub(crate) type X509CRLMETHOD = X509CrlMethodSt;

pub(crate) type X509REVOKED = X509RevokedSt;

pub(crate) type X509NAME = X509NameSt;

pub(crate) type X509PUBKEY = X509PubkeySt;

pub(crate) type X509STORE = X509StoreSt;

pub(crate) type X509STORECTX = X509StoreCtxSt;

pub(crate) type X509OBJECT = X509ObjectSt;

pub(crate) type X509LOOKUP = X509LookupSt;

pub(crate) type X509LOOKUPMETHOD = X509LookupMethodSt;

pub(crate) type X509VERIFYPARAM = X509VERIFYPARAMSt;

pub(crate) type X509SIGINFO = X509SigInfoSt;

pub(crate) type PKCS8PRIVKEYINFO = Pkcs8PrivKeyInfoSt;

pub(crate) type X509V3CTX = V3ExtCtx;

pub(crate) type CONF = ConfSt;

pub(crate) type OSSLLIBCTX = OsslLibCtxSt;

pub(crate) type OPENSSLINITSETTINGS = OsslInitSettingsSt;

pub(crate) type UI = UiSt;

pub(crate) type UIMETHOD = UiMethodSt;

pub(crate) type ENGINE = EngineSt;

pub(crate) type SSL = SslSt;

pub(crate) type SSLCTX = SslCtxSt;

pub(crate) type COMPCTX = CompCtxSt;

pub(crate) type COMPMETHOD = CompMethodSt;

pub(crate) type X509POLICYNODE = X509POLICYNODESt;

pub(crate) type X509POLICYLEVEL = X509POLICYLEVELSt;

pub(crate) type X509POLICYTREE = X509POLICYTREESt;

pub(crate) type X509POLICYCACHE = X509POLICYCACHESt;

pub(crate) type AUTHORITYKEYID = AUTHORITYKEYIDSt;

pub(crate) type DISTPOINT = DISTPOINTSt;

pub(crate) type ISSUINGDISTPOINT = ISSUINGDISTPOINTSt;

pub(crate) type NAMECONSTRAINTS = NAMECONSTRAINTSSt;

pub(crate) type CRYPTOEXDATA = CryptoExDataSt;

pub(crate) type OSSLHTTPREQCTX = OsslHttpReqCtxSt;

pub(crate) type OCSPRESPONSE = OcspResponseSt;

pub(crate) type OCSPRESPID = OcspResponderIdSt;

pub(crate) type SCT = SctSt;

pub(crate) type SCTCTX = SctCtxSt;

pub(crate) type CTLOG = CtlogSt;

pub(crate) type CTLOGSTORE = CtlogStoreSt;

pub(crate) type CTPOLICYEVALCTX = CtPolicyEvalCtxSt;

pub(crate) type OSSLSTOREINFO = OsslStoreInfoSt;

pub(crate) type OSSLSTORESEARCH = OsslStoreSearchSt;

pub(crate) type OSSLDISPATCH = OsslDispatchSt;

pub(crate) type OSSLITEM = OsslItemSt;

pub(crate) type OSSLALGORITHM = OsslAlgorithmSt;

pub(crate) type OSSLPARAM = OsslParamSt;

pub(crate) type OSSLPARAMBLD = OsslParamBldSt;

pub(crate) type PemPasswordCb =
    unsafe extern "C" fn(*mut i8, i32, i32, *mut ()) -> i32;

pub(crate) type OSSLENCODER = OsslEncoderSt;

pub(crate) type OSSLENCODERCTX = OsslEncoderCtxSt;

pub(crate) type OSSLDECODER = OsslDecoderSt;

pub(crate) type OSSLDECODERCTX = OsslDecoderCtxSt;

pub(crate) type OSSLSELFTEST = OsslSelfTestSt;
