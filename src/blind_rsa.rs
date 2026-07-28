use super::*;
use crate::blind_rsa_h::{
    BRSABlindMessage, BRSABlindSignature, BRSABlindingSecret, BRSAContext, BRSAMessageRandomizer,
    BRSAPublicKey, BRSASecretKey, BRSASerializedKey, BRSASignature, BRSA_DEFAULT_SALT_LENGTH,
    BRSA_SHA256, BRSA_SHA384, BRSA_SHA512,
};
use crate::gen::err_h::ERR_LIB_NONE;
use crate::gen::evp_h::EVP_PKEY_RSA;
use crate::gen::rsa_h::{RSA_3, RSA_F4, RSA_NO_PADDING};
use crate::gen::sha_h::SHA256CTX;
use crate::gen::types_h::{
    ASN1OCTETSTRING, ASN1STRING, BIGNUM, BNCTX, BNGENCB, BNMONTCTX, EVPMD, EVPMDCTX, EVPPKEY, RSA,
    X509ALGOR,
};

pub const MIN_MODULUS_BITS: i32 = 2048;

pub const MAX_MODULUS_BITS: i32 = 4096;

pub const MAX_SERIALIZED_PK_LEN: i32 = 1000;

pub const SEQ: i32 = 0x30;

pub const EXT: i32 = 0x80;

pub const CON: i32 = 0xa0;

pub const INT: i32 = 0x02;

pub const BIT: i32 = 0x03;

pub const OBJ: i32 = 0x06;

/// Initialize a context with custom parameters.
/// The salt length can be set to BRSA_DEFAULT_SALT_LENGTH to match the hash function output size
pub(crate) extern "C" fn brsa_context_init_custom(
    context: &mut BRSAContext,
    hash_function: BRSAHashFunction,
    salt_len: u64,
) -> i32 {
    let mut evp_md: *const EVPMD = core::ptr::null();
    '__s0: {
        match hash_function {
            BRSA_SHA256 => {
                evp_md = unsafe { evp_sha256() };
            }
            BRSA_SHA384 => {
                evp_md = unsafe { evp_sha384() };
            }
            BRSA_SHA512 => {
                evp_md = unsafe { evp_sha512() };
            }
            _ => {
                return -1;
            }
        }
    }
    (*context).evp_md = evp_md;
    if salt_len == BRSA_DEFAULT_SALT_LENGTH {
        (*context).salt_len = unsafe { evp_md_get_size(evp_md) } as u64;
    } else {
        (*context).salt_len = salt_len;
    }
    return 0;
}

/// Initialize a standard context for probabilistic padding (recommended for most applications)
pub(crate) extern "C" fn brsa_context_init_default(context: *mut BRSAContext) -> () {
    brsa_context_init_custom(
        unsafe { &mut *context },
        BRSA_SHA384,
        BRSA_DEFAULT_SALT_LENGTH,
    );
}

/// Initialize a context for deterministic padding
pub(crate) extern "C" fn brsa_context_init_deterministic(context: *mut BRSAContext) -> () {
    brsa_context_init_custom(unsafe { &mut *context }, BRSA_SHA384, 0 as u64);
}

/// Free the internal structures of a public key
pub(crate) extern "C" fn brsa_publickey_deinit(pk: &mut BRSAPublicKey) -> () {
    unsafe { evp_pkey_free((*pk).evp_pkey) };
    (*pk).evp_pkey = 0 as *mut () as *mut EVPPKEY;
    unsafe { bn_mont_ctx_free((*pk).mont_ctx) };
    (*pk).mont_ctx = 0 as *mut () as *mut BNMONTCTX;
}

extern "C" fn _rsa_bits(evp_pkey: *const EVPPKEY) -> i32 {
    return unsafe { evp_pkey_get_bits(evp_pkey) };
}

extern "C" fn _rsa_e(evp_pkey: *const EVPPKEY) -> *mut BIGNUM {
    let mut bn: *mut BIGNUM = 0 as *mut () as *mut BIGNUM;
    unsafe { evp_pkey_get_bn_param(evp_pkey, c"e".as_ptr() as *mut i8 as *const i8, &mut bn) };
    return bn;
}

extern "C" fn _rsa_parameters_check(evp_pkey: *const EVPPKEY) -> i32 {
    let modulus_bits: i32 = _rsa_bits(evp_pkey) as i32;
    if (modulus_bits as i32) < MIN_MODULUS_BITS {
        {
            {
                unsafe { err_new() };
                unsafe {
                    err_set_debug(c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                as *mut i8 as *const i8, 228,
                        c"_rsa_parameters_check".as_ptr() as *const i8)
                }
            };
            unsafe { err_set_error(4, 112, 0 as *mut () as *const i8) }
        };
        return -1;
    }
    if modulus_bits as i32 > MAX_MODULUS_BITS {
        {
            {
                unsafe { err_new() };
                unsafe {
                    err_set_debug(c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                as *mut i8 as *const i8, 232,
                        c"_rsa_parameters_check".as_ptr() as *const i8)
                }
            };
            unsafe { err_set_error(4, 105, 0 as *mut () as *const i8) }
        };
        return -1;
    }
    let e3: *mut BIGNUM = unsafe { bn_new() };
    if e3 as *mut () == 0 as *mut () {
        return -1;
    }
    let ef4: *mut BIGNUM = unsafe { bn_new() };
    if ef4 as *mut () == 0 as *mut () {
        unsafe { bn_free(e3) };
        return -1;
    }
    unsafe { bn_set_word(e3, RSA_3 as u64) };
    unsafe { bn_set_word(ef4, RSA_F4 as u64) };
    let mut ret: i32 = -1;
    let e: *mut BIGNUM = _rsa_e(evp_pkey);
    if e as *mut () != 0 as *mut ()
        && (unsafe { bn_cmp(e as *const BIGNUM, e3 as *const BIGNUM) } == 0
            || unsafe { bn_cmp(e as *const BIGNUM, ef4 as *const BIGNUM) } == 0)
    {
        ret = 0;
    }
    unsafe { bn_free(e) };
    unsafe { bn_free(ef4) };
    unsafe { bn_free(e3) };
    return ret;
}

extern "C" fn _rsa_n(evp_pkey: *const EVPPKEY) -> *mut BIGNUM {
    let mut bn: *mut BIGNUM = 0 as *mut () as *mut BIGNUM;
    unsafe { evp_pkey_get_bn_param(evp_pkey, c"n".as_ptr() as *mut i8 as *const i8, &mut bn) };
    return bn;
}

extern "C" fn new_mont_domain(n: *const BIGNUM) -> *mut BNMONTCTX {
    let mut mont_ctx: *mut BNMONTCTX = unsafe { bn_mont_ctx_new() };
    if mont_ctx as *mut () == 0 as *mut () {
        return 0 as *mut () as *mut BNMONTCTX;
    }
    let bn_ctx: *mut BNCTX = unsafe { bn_ctx_new() };
    if bn_ctx as *mut () == 0 as *mut () {
        return 0 as *mut () as *mut BNMONTCTX;
    }
    unsafe { bn_ctx_start(bn_ctx) };
    let ret: i32 = unsafe { bn_mont_ctx_set(mont_ctx, n, bn_ctx) } as i32;
    if ret as i32 != ERR_LIB_NONE {
        mont_ctx = 0 as *mut () as *mut BNMONTCTX;
    }
    unsafe { bn_ctx_end(bn_ctx) };
    unsafe { bn_ctx_free(bn_ctx) };
    return mont_ctx;
}

/// Import a DER-serialized public key into `pk`
pub(crate) extern "C" fn brsa_publickey_import(
    pk: *mut BRSAPublicKey,
    der: *const u8,
    der_len: u64,
) -> i32 {
    let mut der_: *const u8 = der;
    unsafe { (*pk).evp_pkey = 0 as *mut () as *mut EVPPKEY };
    unsafe { (*pk).mont_ctx = 0 as *mut () as *mut BNMONTCTX };
    if der_len as u64 > MAX_SERIALIZED_PK_LEN as u64 {
        return -1;
    }
    if unsafe {
        d2i_public_key(
            EVP_PKEY_RSA,
            unsafe { &mut (*pk).evp_pkey },
            &mut der_,
            der_len as i64,
        )
    } as *mut ()
        == 0 as *mut ()
    {
        return -1;
    }
    unsafe { (*pk).mont_ctx = 0 as *mut () as *mut BNMONTCTX };
    if unsafe { (*pk).evp_pkey } as *mut () == 0 as *mut () {
        brsa_publickey_deinit(unsafe { &mut *pk });
        return -1;
    }
    if _rsa_parameters_check(unsafe { (*pk).evp_pkey } as *const EVPPKEY) != 0 {
        brsa_publickey_deinit(unsafe { &mut *pk });
        return -1;
    }
    let n: *mut BIGNUM = _rsa_n(unsafe { (*pk).evp_pkey } as *const EVPPKEY);
    if n as *mut () == 0 as *mut () {
        brsa_publickey_deinit(unsafe { &mut *pk });
        return -1;
    }
    unsafe { (*pk).mont_ctx = new_mont_domain(n as *const BIGNUM) };
    unsafe { bn_free(n) };
    if unsafe { (*pk).mont_ctx } as *mut () == 0 as *mut () {
        brsa_publickey_deinit(unsafe { &mut *pk });
        return -1;
    }
    return 0;
}

/// Free thel internal structures of a serialized key
pub(crate) extern "C" fn brsa_serializedkey_deinit(serialized: &mut BRSASerializedKey) -> () {
    unsafe {
        crypto_clear_free((*serialized).bytes as *mut (),
            (*serialized).bytes_len,
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 330)
    };
    (*serialized).bytes = 0 as *mut () as *mut u8;
}

/// Recover a public key from a secret key
pub(crate) extern "C" fn brsa_publickey_recover(pk: *mut BRSAPublicKey, sk: &BRSASecretKey) -> i32 {
    let mut serialized: BRSASerializedKey = BRSASerializedKey {
        bytes: 0 as *mut () as *mut u8,
        bytes_len: 0 as u64,
    };
    let mut ret: i32 =
        unsafe { i2d_public_key((*sk).evp_pkey as *const EVPPKEY, &mut serialized.bytes) };
    if ret <= 0 {
        return -1;
    }
    serialized.bytes_len = ret as u64;
    ret = brsa_publickey_import(
        pk,
        serialized.bytes as *const u8,
        serialized.bytes_len as u64,
    );
    brsa_serializedkey_deinit(&mut serialized);
    return ret;
}

/// Generate a new key pair, and put the key pair into `sk` and a key with the public information
/// only into `pk`
pub(crate) extern "C" fn brsa_keypair_generate(
    sk: *mut BRSASecretKey,
    pk: *mut BRSAPublicKey,
    modulus_bits: i32,
) -> i32 {
    unsafe { (*sk).evp_pkey = 0 as *mut () as *mut EVPPKEY };
    if pk as *mut () != 0 as *mut () {
        unsafe { (*pk).evp_pkey = 0 as *mut () as *mut EVPPKEY };
        unsafe { (*pk).mont_ctx = 0 as *mut () as *mut BNMONTCTX };
    }
    let rsa: *mut RSA = unsafe { rsa_new() };
    if rsa as *mut () == 0 as *mut () {
        return -1;
    }
    let e: *mut BIGNUM = unsafe { bn_new() };
    if e as *mut () == 0 as *mut () {
        unsafe { rsa_free(rsa) };
        return -1;
    }
    unsafe { bn_set_word(e, RSA_F4 as u64) };
    if unsafe { rsa_generate_key_ex(rsa, modulus_bits, e, 0 as *mut () as *mut BNGENCB) }
        != ERR_LIB_NONE
    {
        unsafe { rsa_free(rsa) };
        unsafe { bn_free(e) };
        return -1;
    }
    unsafe { bn_free(e) };
    if {
        let __v = unsafe { evp_pkey_new() };
        unsafe { (*sk).evp_pkey = __v };
        __v
    } as *mut ()
        == 0 as *mut ()
    {
        unsafe { rsa_free(rsa) };
        return -1;
    }
    unsafe { evp_pkey_assign(unsafe { (*sk).evp_pkey }, EVP_PKEY_RSA, rsa as *mut ()) };
    if pk as *mut () != 0 as *mut () {
        return brsa_publickey_recover(pk, unsafe { &*sk });
    }
    return 0;
}

/// Import a DER-serialized secret key into `sk`
pub(crate) extern "C" fn brsa_secretkey_import(
    sk: &mut BRSASecretKey,
    der: *const u8,
    der_len: u64,
) -> i32 {
    let mut der_: *const u8 = der;
    (*sk).evp_pkey = 0 as *mut () as *mut EVPPKEY;
    if der_len as u64 > i64::MAX as u64 {
        return -1;
    }
    if unsafe { d2i_private_key(EVP_PKEY_RSA, &mut (*sk).evp_pkey, &mut der_, der_len as i64) }
        as *mut ()
        == 0 as *mut ()
    {
        return -1;
    }
    return 0;
}

/// Export a secret key into a DER representation and put the result into `serialized`
pub(crate) extern "C" fn brsa_secretkey_export(
    serialized: &mut BRSASerializedKey,
    sk: &BRSASecretKey,
) -> i32 {
    (*serialized).bytes = 0 as *mut () as *mut u8;
    let ret: i32 =
        unsafe { i2d_private_key((*sk).evp_pkey as *const EVPPKEY, &mut (*serialized).bytes) }
            as i32;
    if ret as i32 <= 0 {
        return -1;
    }
    (*serialized).bytes_len = ret as u64;
    return 0;
}

/// Export a public key into a DER representation, and put the result into `serialized`
pub(crate) extern "C" fn brsa_publickey_export(
    serialized: &mut BRSASerializedKey,
    pk: &BRSAPublicKey,
) -> i32 {
    (*serialized).bytes = 0 as *mut () as *mut u8;
    (*serialized).bytes_len = 0 as u64;
    let ret: i32 =
        unsafe { i2d_public_key((*pk).evp_pkey as *const EVPPKEY, &mut (*serialized).bytes) }
            as i32;
    if ret as i32 <= 0 {
        return -1;
    }
    (*serialized).bytes_len = ret as u64;
    return 0;
}

static rsassa_pss_s_template: [u8; 72] = [
    SEQ as u8,
    (EXT | 2) as u8,
    0 as u8,
    0 as u8,
    SEQ as u8,
    61 as u8,
    OBJ as u8,
    9 as u8,
    42 as u8,
    134 as u8,
    72 as u8,
    134 as u8,
    247 as u8,
    13 as u8,
    1 as u8,
    1 as u8,
    10 as u8,
    SEQ as u8,
    48 as u8,
    (CON | 0) as u8,
    (2 + 2 + 9) as u8,
    SEQ as u8,
    (2 + 9) as u8,
    OBJ as u8,
    9 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    (CON | 1) as u8,
    (2 + 24) as u8,
    SEQ as u8,
    24 as u8,
    OBJ as u8,
    9 as u8,
    42 as u8,
    134 as u8,
    72 as u8,
    134 as u8,
    247 as u8,
    13 as u8,
    1 as u8,
    1 as u8,
    8 as u8,
    SEQ as u8,
    (2 + 9) as u8,
    OBJ as u8,
    9 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    0 as u8,
    (CON | 2) as u8,
    (2 + 1) as u8,
    INT as u8,
    1 as u8,
    0 as u8,
    BIT as u8,
    (EXT | 2) as u8,
    0 as u8,
    0 as u8,
    0 as u8,
];

/// Put the SubjectPublicKeyInfo for the public key into `spki`
pub(crate) extern "C" fn brsa_publickey_export_spki(
    context: &BRSAContext,
    spki: &mut BRSASerializedKey,
    pk: &BRSAPublicKey,
) -> i32 {
    (*spki).bytes = 0 as *mut () as *mut u8;
    (*spki).bytes_len = 0 as u64;
    let mut spki_raw: BRSASerializedKey = BRSASerializedKey {
        bytes: 0 as *mut () as *mut u8,
        bytes_len: 0 as u64,
    };
    let ret: i32 = unsafe { i2d_public_key((*pk).evp_pkey as *const EVPPKEY, &mut spki_raw.bytes) };
    if ret <= 0 {
        return -1;
    }
    spki_raw.bytes_len = ret as u64;
    let template_len: u64 = core::mem::size_of::<[u8; 72]>() as u64;
    let container_len: u64 = template_len
        .wrapping_sub(4 as u64)
        .wrapping_add(spki_raw.bytes_len) as u64;
    let spki_bytes: *mut u8 = unsafe {
        crypto_malloc(template_len.wrapping_add(spki_raw.bytes_len),
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                            as *mut i8 as *const i8, 815)
    } as *mut u8;
    if spki_bytes as *mut () == 0 as *mut () {
        brsa_serializedkey_deinit(&mut spki_raw);
        return -1;
    }
    unsafe {
        __builtin___memcpy_chk(
            spki_bytes as *mut (),
            &raw const rsassa_pss_s_template[0 as usize] as *const u8 as *const (),
            template_len,
            unsafe { __builtin_object_size(spki_bytes as *const (), 0) },
        )
    };
    unsafe {
        __builtin___memcpy_chk(
            unsafe { &raw mut *spki_bytes.add(template_len as usize) } as *mut (),
            spki_raw.bytes as *const (),
            spki_raw.bytes_len,
            unsafe {
                __builtin_object_size(
                    unsafe { &raw mut *spki_bytes.add(template_len as usize) } as *const (),
                    0,
                )
            },
        )
    };
    unsafe { *spki_bytes.offset(2 as isize) = (container_len >> 8) as u8 };
    unsafe { *spki_bytes.offset(3 as isize) = (container_len & 255 as u64) as u8 };
    unsafe { *spki_bytes.offset(66 as isize) = ((*context).salt_len & 255 as u64) as u8 };
    unsafe {
        *spki_bytes.offset(69 as isize) = ((1 as u64).wrapping_add(spki_raw.bytes_len) >> 8) as u8
    };
    unsafe {
        *spki_bytes.offset(70 as isize) =
            ((1 as u64).wrapping_add(spki_raw.bytes_len) & 255 as u64) as u8
    };
    brsa_serializedkey_deinit(&mut spki_raw);
    let algor_mgf1: *mut X509ALGOR = unsafe { x509_algor_new() };
    if algor_mgf1 as *mut () == 0 as *mut () {
        unsafe {
            crypto_free(spki_bytes as *mut (),
                c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                        as *mut i8 as *const i8, 831)
        };
        return -1;
    }
    unsafe { x509_algor_set_md(algor_mgf1, (*context).evp_md) };
    let mut algor_mgf1_s: *mut ASN1STRING = unsafe { asn1_string_new() };
    if algor_mgf1_s as *mut () == 0 as *mut () {
        unsafe {
            crypto_free(spki_bytes as *mut (),
                c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                        as *mut i8 as *const i8, 837)
        };
        unsafe { x509_algor_free(algor_mgf1) };
        return -1;
    }
    unsafe {
        asn1_item_pack(
            algor_mgf1 as *mut (),
            unsafe { x509_algor_it() },
            &raw mut algor_mgf1_s as *mut *mut ASN1OCTETSTRING,
        )
    };
    unsafe { x509_algor_free(algor_mgf1) };
    let mut mgf1_s_data: [u8; 13] = [0; 13];
    let alg_data: *const u8 = unsafe { asn1_string_get0_data(algor_mgf1_s as *const ASN1STRING) };
    if unsafe { asn1_string_length(algor_mgf1_s as *const ASN1STRING) } as u64
        == core::mem::size_of::<[u8; 13]>() as u64
    {
        unsafe {
            __builtin___memcpy_chk(
                &raw mut mgf1_s_data[0 as usize] as *mut u8 as *mut (),
                alg_data as *const (),
                core::mem::size_of::<[u8; 13]>() as u64,
                unsafe {
                    __builtin_object_size(
                        &raw mut mgf1_s_data[0 as usize] as *mut u8 as *const (),
                        0,
                    )
                },
            )
        };
    } else if unsafe { asn1_string_length(algor_mgf1_s as *const ASN1STRING) } as u64
        == (core::mem::size_of::<[u8; 13]>() as u64).wrapping_add(2 as u64)
    {
        if unsafe { *alg_data.offset(1 as isize) } as u64 != core::mem::size_of::<[u8; 13]>() as u64
            || unsafe { *alg_data.offset(3 as isize) } as i32 != 9
            || unsafe { *alg_data.add(core::mem::size_of::<[u8; 13]>() as usize) } as i32 != 5
            || unsafe {
                *alg_data
                    .add((1 as u64).wrapping_add(core::mem::size_of::<[u8; 13]>() as u64) as usize)
            } as i32
                != 0
        {
            unsafe {
                crypto_free(spki_bytes as *mut (),
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                            as *mut i8 as *const i8, 851)
            };
            unsafe { asn1_string_free(algor_mgf1_s) };
            return -1;
        }
        unsafe {
            __builtin___memcpy_chk(
                &raw mut mgf1_s_data[0 as usize] as *mut u8 as *mut (),
                alg_data as *const (),
                core::mem::size_of::<[u8; 13]>() as u64,
                unsafe {
                    __builtin_object_size(
                        &raw mut mgf1_s_data[0 as usize] as *mut u8 as *const (),
                        0,
                    )
                },
            )
        };
        mgf1_s_data[1 as usize] = mgf1_s_data[1 as usize].wrapping_sub(2 as u8);
    } else {
        unsafe {
            crypto_free(spki_bytes as *mut (),
                c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                        as *mut i8 as *const i8, 858)
        };
        unsafe { asn1_string_free(algor_mgf1_s) };
        return -1;
    }
    unsafe {
        __builtin___memcpy_chk(
            unsafe { &raw mut *spki_bytes.offset(21 as isize) } as *mut (),
            &raw mut mgf1_s_data[0 as usize] as *mut u8 as *const (),
            core::mem::size_of::<[u8; 13]>() as u64,
            unsafe {
                __builtin_object_size(
                    unsafe { &raw mut *spki_bytes.offset(21 as isize) } as *const (),
                    0,
                )
            },
        )
    };
    unsafe {
        __builtin___memcpy_chk(
            unsafe { &raw mut *spki_bytes.offset(49 as isize) } as *mut (),
            &raw mut mgf1_s_data[0 as usize] as *mut u8 as *const (),
            core::mem::size_of::<[u8; 13]>() as u64,
            unsafe {
                __builtin_object_size(
                    unsafe { &raw mut *spki_bytes.offset(49 as isize) } as *const (),
                    0,
                )
            },
        )
    };
    unsafe { asn1_string_free(algor_mgf1_s) };
    (*spki).bytes = spki_bytes;
    (*spki).bytes_len = template_len.wrapping_add(spki_raw.bytes_len);
    return 0;
}

/// Import a public key encoded as SPKI.
pub(crate) extern "C" fn brsa_publickey_import_spki(
    context: *const BRSAContext,
    pk: *mut BRSAPublicKey,
    spki: *const u8,
    spki_len: u64,
) -> i32 {
    {
        let _ = context;
    };
    let template_len: u64 = core::mem::size_of::<[u8; 72]>() as u64;
    if spki_len as u64 > MAX_SERIALIZED_PK_LEN as u64 || spki_len as u64 <= template_len {
        return -1;
    }
    if unsafe {
        memcmp(
            &raw const rsassa_pss_s_template[6 as usize] as *const (),
            unsafe { &raw const *spki.offset(6 as isize) } as *const (),
            (18 - 6) as u64,
        )
    } != 0
    {
        return -1;
    }
    let alg_len: u64 = unsafe { *spki.offset(5 as isize) } as u64;
    if spki_len as u64 <= alg_len.wrapping_add(11 as u64) {
        return -1;
    }
    return brsa_publickey_import(
        pk,
        unsafe { &*spki.add(alg_len.wrapping_add(11 as u64) as usize) },
        spki_len
            .wrapping_sub(alg_len as u64)
            .wrapping_sub(11 as u64) as u64,
    );
}

/// Return an identifier for a public key.
/// Up to `id_len` bytes will be stored into `id`.
pub(crate) extern "C" fn brsa_publickey_id(
    context: *const BRSAContext,
    id: *mut u8,
    id_len: u64,
    pk: *const BRSAPublicKey,
) -> i32 {
    let mut spki: BRSASerializedKey = unsafe { core::mem::zeroed() };
    if brsa_publickey_export_spki(unsafe { &*context }, &mut spki, unsafe { &*pk }) != 0 {
        return -1;
    }
    let mut h: [u8; 32] = [0; 32];
    let mut hash_ctx: SHA256CTX = unsafe { core::mem::zeroed() };
    if unsafe { sha256_init(&mut hash_ctx) } != ERR_LIB_NONE
        || unsafe { sha256_update(&mut hash_ctx, spki.bytes as *const (), spki.bytes_len) }
            != ERR_LIB_NONE
        || unsafe { sha256_final(&raw mut h[0 as usize] as *mut u8, &mut hash_ctx) } != ERR_LIB_NONE
    {
        return -1;
    }
    brsa_serializedkey_deinit(&mut spki);
    let mut out_len: u64 = id_len;
    if out_len > core::mem::size_of::<[u8; 32]>() as u64 {
        out_len = core::mem::size_of::<[u8; 32]>() as u64;
        unsafe {
            __builtin___memset_chk(
                unsafe { id.add(out_len as usize) } as *mut (),
                0,
                id_len.wrapping_sub(out_len),
                unsafe {
                    __builtin_object_size(unsafe { id.add(out_len as usize) } as *const (), 0)
                },
            )
        };
    }
    unsafe {
        __builtin___memcpy_chk(
            id as *mut (),
            &raw mut h[0 as usize] as *mut u8 as *const (),
            out_len,
            unsafe { __builtin_object_size(id as *const (), 0) },
        )
    };
    return 0;
}

/// Free the internal structures of a secret key
pub(crate) extern "C" fn brsa_secretkey_deinit(sk: &mut BRSASecretKey) -> () {
    unsafe { evp_pkey_free((*sk).evp_pkey) };
    (*sk).evp_pkey = 0 as *mut () as *mut EVPPKEY;
}

/// Free the internal structures of a blind message
pub(crate) extern "C" fn brsa_blind_message_deinit(blind_message: &mut BRSABlindMessage) -> () {
    unsafe {
        crypto_clear_free((*blind_message).blind_message as *mut (),
            (*blind_message).blind_message_len,
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 337)
    };
    (*blind_message).blind_message = 0 as *mut () as *mut u8;
}

/// Free the internal structures of a secret blinding factor
pub(crate) extern "C" fn brsa_blinding_secret_deinit(secret: &mut BRSABlindingSecret) -> () {
    unsafe {
        crypto_clear_free((*secret).secret as *mut (), (*secret).secret_len,
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 355)
    };
    (*secret).secret = 0 as *mut () as *mut u8;
}

/// Free the internal structures of a blind signature
pub(crate) extern "C" fn brsa_blind_signature_deinit(blind_sig: &mut BRSABlindSignature) -> () {
    unsafe {
        crypto_free((*blind_sig).blind_sig as *mut (),
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 373)
    };
    (*blind_sig).blind_sig = 0 as *mut () as *mut u8;
}

/// Free the internal structures of a signature
pub(crate) extern "C" fn brsa_signature_deinit(sig: &mut BRSASignature) -> () {
    unsafe {
        crypto_free((*sig).sig as *mut (),
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 391)
    };
    (*sig).sig = 0 as *mut () as *mut u8;
}

extern "C" fn _rsa_size(evp_pkey: *const EVPPKEY) -> u64 {
    return unsafe { evp_pkey_get_size(evp_pkey) } as u64;
}

extern "C" fn _hash(
    evp_md: *const EVPMD,
    prefix: *const BRSAMessageRandomizer,
    msg_hash: *mut u8,
    msg_hash_len: u64,
    msg: *const u8,
    msg_len: u64,
) -> i32 {
    let mut hash_ctx: *mut EVPMDCTX = core::ptr::null_mut();
    if (msg_hash_len as u64) < unsafe { evp_md_get_size(evp_md) } as u64 {
        return -1;
    }
    if {
        hash_ctx = unsafe { evp_md_ctx_new() };
        hash_ctx
    } as *mut ()
        == 0 as *mut ()
    {
        return -1;
    }
    let mut ret: i32 = -1;
    '__b1: loop {
        '__c1: loop {
            if unsafe { evp_digest_init(hash_ctx, evp_md) } != ERR_LIB_NONE {
                break '__b1;
            }
            if prefix as *mut () != 0 as *mut ()
                && unsafe { evp_digest_update(hash_ctx, msg as *const (), msg_len) } != ERR_LIB_NONE
            {
                break '__b1;
            }
            if unsafe { evp_digest_update(hash_ctx, msg as *const (), msg_len) } != ERR_LIB_NONE
                || unsafe { evp_digest_final_ex(hash_ctx, msg_hash, 0 as *mut () as *mut u32) }
                    != ERR_LIB_NONE
            {
                break '__b1;
            }
            ret = 0;
            break '__c1;
        }
        if !(0 != 0) {
            break '__b1;
        }
    }
    unsafe { evp_md_ctx_free(hash_ctx) };
    return ret;
}

extern "C" fn brsa_blind_message_init(
    blind_message: *mut BRSABlindMessage,
    modulus_bytes: u64,
) -> i32 {
    unsafe { (*blind_message).blind_message_len = modulus_bytes };
    if {
        let __v = unsafe {
            crypto_malloc(unsafe { (*blind_message).blind_message_len },
                                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                            as *mut i8 as *const i8, 345)
        } as *mut u8;
        unsafe { (*blind_message).blind_message = __v };
        __v
    } as *mut ()
        == 0 as *mut ()
    {
        brsa_blind_message_deinit(unsafe { &mut *blind_message });
        return -1;
    }
    return 0;
}

extern "C" fn brsa_blinding_secret_init(
    secret: *mut BRSABlindingSecret,
    modulus_bytes: u64,
) -> i32 {
    unsafe { (*secret).secret_len = modulus_bytes };
    if {
        let __v = unsafe {
            crypto_malloc(unsafe { (*secret).secret_len },
                                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                            as *mut i8 as *const i8, 363)
        } as *mut u8;
        unsafe { (*secret).secret = __v };
        __v
    } as *mut ()
        == 0 as *mut ()
    {
        brsa_blinding_secret_deinit(unsafe { &mut *secret });
        return -1;
    }
    return 0;
}

#[allow(unused_doc_comments)]
extern "C" fn _blind(
    blind_message: *mut BRSABlindMessage,
    secret_: *mut BRSABlindingSecret,
    pk: &BRSAPublicKey,
    bn_ctx: *mut BNCTX,
    padded: *const u8,
    padded_len: u64,
) -> i32 {
    let m: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    if unsafe { bn_bin2bn(padded, padded_len as i32, m) } as *mut () == 0 as *mut () {
        return -1;
    }
    let n: *mut BIGNUM = _rsa_n((*pk).evp_pkey as *const EVPPKEY);
    if n as *mut () == 0 as *mut () {
        return -1;
    }
    /// Check that gcd(m, n) == 1
    let gcd: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    if gcd as *mut () == 0 as *mut () {
        unsafe { bn_free(n) };
        return -1;
    }
    unsafe { bn_gcd(gcd, m as *const BIGNUM, n as *const BIGNUM, bn_ctx) };
    if unsafe { bn_is_one(gcd as *const BIGNUM) } == 0 {
        unsafe { bn_free(n) };
        return -1;
    }
    /// Compute a blind factor and its inverse
    let secret_inv: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    let secret: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    if secret_inv as *mut () == 0 as *mut () || secret as *mut () == 0 as *mut () {
        unsafe { bn_free(n) };
        return -1;
    }
    '__b2: loop {
        '__c2: loop {
            if unsafe { bn_rand_range(secret_inv, n as *const BIGNUM) } != ERR_LIB_NONE {
                unsafe { bn_free(n) };
                return -1;
            }
            break '__c2;
        }
        if !(unsafe { bn_is_one(secret_inv as *const BIGNUM) } != 0
            || unsafe {
                bn_mod_inverse(
                    secret,
                    secret_inv as *const BIGNUM,
                    n as *const BIGNUM,
                    bn_ctx,
                )
            } as *mut ()
                == 0 as *mut ())
        {
            break '__b2;
        }
    }
    /// Blind the message
    let x: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    let blind_m: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    if x as *mut () == 0 as *mut () || blind_m as *mut () == 0 as *mut () {
        unsafe { bn_free(n) };
        return -1;
    }
    let e: *mut BIGNUM = _rsa_e((*pk).evp_pkey as *const EVPPKEY);
    if e as *mut () == 0 as *mut () {
        unsafe { bn_free(n) };
        return -1;
    }
    if unsafe {
        bn_mod_exp_mont(
            x,
            secret_inv as *const BIGNUM,
            e as *const BIGNUM,
            n as *const BIGNUM,
            bn_ctx,
            (*pk).mont_ctx,
        )
    } != ERR_LIB_NONE
    {
        unsafe { bn_free(e) };
        unsafe { bn_free(n) };
        return -1;
    }
    unsafe { bn_free(e) };
    unsafe { bn_clear(secret_inv) };
    if unsafe {
        bn_mod_mul(
            blind_m,
            m as *const BIGNUM,
            x as *const BIGNUM,
            n as *const BIGNUM,
            bn_ctx,
        )
    } != ERR_LIB_NONE
    {
        unsafe { bn_free(n) };
        return -1;
    }
    unsafe { bn_free(n) };
    /// Serialize the blind message
    let modulus_bytes: u64 = _rsa_size((*pk).evp_pkey as *const EVPPKEY) as u64;
    if brsa_blind_message_init(blind_message, modulus_bytes) != 0 {
        return -1;
    }
    if brsa_blinding_secret_init(secret_, modulus_bytes) != 0 {
        return -1;
    }
    if (unsafe {
        bn_bn2binpad(
            blind_m as *const BIGNUM,
            unsafe { (*blind_message).blind_message },
            unsafe { (*blind_message).blind_message_len } as i32,
        )
    } as u64
        == unsafe { (*blind_message).blind_message_len } as i32 as u64) as i32
        != ERR_LIB_NONE
    {
        return -1;
    }
    if (unsafe {
        bn_bn2binpad(
            secret as *const BIGNUM,
            unsafe { (*secret_).secret },
            unsafe { (*secret_).secret_len } as i32,
        )
    } as u64
        == unsafe { (*secret_).secret_len } as i32 as u64) as i32
        != ERR_LIB_NONE
    {
        return -1;
    }
    return 0;
}

/// Blind a message `msg` of length `msg_len` bytes, using the public RSA key
/// `pk`, and put the serialized blind message into `blind_message`, as well as
/// the secret blinding factor into `secret`
#[allow(unused_doc_comments)]
pub(crate) extern "C" fn brsa_blind(
    context: &BRSAContext,
    blind_message: *mut BRSABlindMessage,
    secret: *mut BRSABlindingSecret,
    msg_randomizer: *mut BRSAMessageRandomizer,
    pk: *mut BRSAPublicKey,
    msg: *const u8,
    msg_len: u64,
) -> i32 {
    if _rsa_parameters_check(unsafe { (*pk).evp_pkey } as *const EVPPKEY) != 0 {
        return -1;
    }
    let modulus_bytes: u64 = _rsa_size(unsafe { (*pk).evp_pkey } as *const EVPPKEY) as u64;
    if msg_randomizer as *mut () != 0 as *mut () {
        if unsafe {
            rand_bytes(
                unsafe { &raw mut (*msg_randomizer).noise[0 as usize] } as *mut u8,
                core::mem::size_of::<[u8; 32]>() as i32,
            )
        } != ERR_LIB_NONE
        {
            return -1;
        }
    }
    let mut msg_hash: [u8; 64] = [0; 64];
    if _hash(
        (*context).evp_md,
        msg_randomizer as *const BRSAMessageRandomizer,
        &raw mut msg_hash[0 as usize] as *mut u8,
        core::mem::size_of::<[u8; 64]>() as u64,
        msg,
        msg_len as u64,
    ) != 0
    {
        return -1;
    }
    /// PSS-MGF1 padding
    let padded_len: u64 = modulus_bytes as u64;
    let padded: *mut u8 = unsafe {
        crypto_malloc(padded_len,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                            as *mut i8 as *const i8, 590)
    } as *mut u8;
    if padded as *mut () == 0 as *mut () {
        return -1;
    }
    let evp_md: *const EVPMD = (*context).evp_md;
    if unsafe {
        rsa_padding_add_pkcs1_pss_mgf1(
            unsafe { evp_pkey_get0_rsa(unsafe { (*pk).evp_pkey } as *const EVPPKEY) } as *mut RSA,
            padded,
            &raw mut msg_hash[0 as usize] as *mut u8 as *const u8,
            evp_md,
            evp_md,
            (*context).salt_len as i32,
        )
    } != ERR_LIB_NONE
    {
        return -1;
    }
    unsafe {
        openssl_cleanse(
            &raw mut msg_hash[0 as usize] as *mut u8 as *mut (),
            core::mem::size_of::<[u8; 64]>() as u64,
        )
    };
    /// Blind the padded message
    let bn_ctx: *mut BNCTX = unsafe { bn_ctx_new() };
    if bn_ctx as *mut () == 0 as *mut () {
        return -1;
    }
    unsafe { bn_ctx_start(bn_ctx) };
    let ret: i32 = _blind(
        blind_message,
        secret,
        unsafe { &*pk },
        bn_ctx,
        padded as *const u8,
        padded_len,
    ) as i32;
    unsafe { bn_ctx_end(bn_ctx) };
    unsafe { bn_ctx_free(bn_ctx) };
    unsafe {
        crypto_clear_free(padded as *mut (), padded_len,
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 614)
    };
    return ret as i32;
}

/// Generate a random message of length `msg_len`, blind it using the public
/// key `pk` and put the serialized blind message into `blind_message`, as well as
/// the secret blinding factor into `secret`
pub(crate) extern "C" fn brsa_blind_message_generate(
    context: *const BRSAContext,
    blind_message: *mut BRSABlindMessage,
    msg: *mut u8,
    msg_len: u64,
    secret: *mut BRSABlindingSecret,
    pk: *mut BRSAPublicKey,
) -> i32 {
    if unsafe { rand_bytes(msg, msg_len as i32) } != ERR_LIB_NONE {
        return -1;
    }
    return brsa_blind(
        unsafe { &*context },
        blind_message,
        secret,
        0 as *mut () as *mut BRSAMessageRandomizer,
        pk,
        msg as *const u8,
        msg_len,
    );
}

extern "C" fn _check_canonical(sk: &BRSASecretKey, blind_message: &BRSABlindMessage) -> i32 {
    let evp_pkey: *const EVPPKEY = (*sk).evp_pkey as *const EVPPKEY;
    let modulus_bytes: u64 = _rsa_size(evp_pkey) as u64;
    if (*blind_message).blind_message_len as u64 != modulus_bytes {
        {
            {
                unsafe { err_new() };
                unsafe {
                    err_set_debug(c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                as *mut i8 as *const i8, 528,
                        c"_check_canonical".as_ptr() as *const i8)
                }
            };
            unsafe { err_set_error(4, 132, 0 as *mut () as *const i8) }
        };
        return -1;
    }
    let mut n: *mut BIGNUM = core::ptr::null_mut();
    let mut n_s: *mut u8 = core::ptr::null_mut();
    if {
        n = _rsa_n(evp_pkey);
        n
    } as *mut ()
        == 0 as *mut ()
    {
        return -1;
    }
    if {
        n_s = unsafe {
            crypto_malloc(modulus_bytes,
                                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                            as *mut i8 as *const i8, 537)
        } as *mut u8;
        n_s
    } as *mut ()
        == 0 as *mut ()
    {
        unsafe { bn_free(n) };
        return -1;
    }
    if (unsafe { bn_bn2binpad(n as *const BIGNUM, n_s, modulus_bytes as i32) } as u64
        == modulus_bytes as i32 as u64) as i32
        != ERR_LIB_NONE
    {
        unsafe {
            crypto_free(n_s as *mut (),
                c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                        as *mut i8 as *const i8, 542)
        };
        unsafe { bn_free(n) };
        return -1;
    }
    unsafe { bn_free(n) };
    let mut i: u64 = 0 as u64;
    {
        i = 0 as u64;
        '__b3: loop {
            if !(i < modulus_bytes) {
                break '__b3;
            }
            '__c3: loop {
                let a: u8 = unsafe { *(*blind_message).blind_message.add(i as usize) } as u8;
                let b: u8 = unsafe { *n_s.add(i as usize) } as u8;
                if (a as i32) < b as i32 {
                    break '__b3;
                }
                if a as i32 > b as i32 || i.wrapping_add(1 as u64) == modulus_bytes {
                    unsafe {
                        crypto_free(n_s as *mut (),
                            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                    as *mut i8 as *const i8, 555)
                    };
                    {
                        {
                            unsafe { err_new() };
                            unsafe {
                                err_set_debug(c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                            as *mut i8 as *const i8, 556,
                                    c"_check_canonical".as_ptr() as *const i8)
                            }
                        };
                        unsafe { err_set_error(4, 132, 0 as *mut () as *const i8) }
                    };
                    return -1;
                }
                break '__c3;
            }
            {
                let __p = &mut i;
                let __t = *__p;
                *__p = (*__p).wrapping_add(1);
                __t
            };
        }
    }
    unsafe {
        crypto_free(n_s as *mut (),
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 560)
    };
    return 0;
}

extern "C" fn brsa_blind_signature_init(
    blind_sig: *mut BRSABlindSignature,
    blind_sig_len: u64,
) -> i32 {
    unsafe { (*blind_sig).blind_sig_len = blind_sig_len };
    if {
        let __v = unsafe {
            crypto_malloc(unsafe { (*blind_sig).blind_sig_len },
                                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                            as *mut i8 as *const i8, 381)
        } as *mut u8;
        unsafe { (*blind_sig).blind_sig = __v };
        __v
    } as *mut ()
        == 0 as *mut ()
    {
        brsa_blind_signature_deinit(unsafe { &mut *blind_sig });
        return -1;
    }
    return 0;
}

/// Compute a signature for a blind message `blind_message` of
/// length `blind_message_len` bytes using a key pair `sk`, and put the
/// serialized signature into `blind_sig`
pub(crate) extern "C" fn brsa_blind_sign(
    context: *const BRSAContext,
    blind_sig: *mut BRSABlindSignature,
    sk: *mut BRSASecretKey,
    blind_message: *const BRSABlindMessage,
) -> i32 {
    {
        let _ = context;
    };
    if _rsa_parameters_check(unsafe { (*sk).evp_pkey } as *const EVPPKEY) != 0 {
        return -1;
    }
    if _check_canonical(unsafe { &*sk }, unsafe { &*blind_message }) != 0 {
        return -1;
    }
    if brsa_blind_signature_init(
        blind_sig,
        _rsa_size(unsafe { (*sk).evp_pkey } as *const EVPPKEY),
    ) != 0
    {
        return -1;
    }
    if unsafe {
        rsa_private_encrypt(
            unsafe { (*blind_sig).blind_sig_len } as i32,
            unsafe { (*blind_message).blind_message } as *const u8,
            unsafe { (*blind_sig).blind_sig },
            unsafe { evp_pkey_get0_rsa(unsafe { (*sk).evp_pkey } as *const EVPPKEY) } as *mut RSA,
            RSA_NO_PADDING,
        )
    } < 0
    {
        brsa_blind_signature_deinit(unsafe { &mut *blind_sig });
        return -1;
    }
    return 0;
}

extern "C" fn brsa_signature_init(sig: *mut BRSASignature, sig_len: u64) -> i32 {
    unsafe { (*sig).sig_len = sig_len };
    if {
        let __v = unsafe {
            crypto_malloc(unsafe { (*sig).sig_len },
                                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                            as *mut i8 as *const i8, 399)
        } as *mut u8;
        unsafe { (*sig).sig = __v };
        __v
    } as *mut ()
        == 0 as *mut ()
    {
        brsa_signature_deinit(unsafe { &mut *sig });
        return -1;
    }
    return 0;
}

extern "C" fn rsassa_pss_verify(
    context: &BRSAContext,
    sig: &BRSASignature,
    pk: &BRSAPublicKey,
    msg_randomizer: *const BRSAMessageRandomizer,
    msg: *const u8,
    msg_len: u64,
) -> i32 {
    let modulus_bytes: u64 = _rsa_size((*pk).evp_pkey as *const EVPPKEY) as u64;
    if (*sig).sig_len as u64 != modulus_bytes {
        {
            {
                unsafe { err_new() };
                unsafe {
                    err_set_debug(c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                as *mut i8 as *const i8, 662,
                        c"rsassa_pss_verify".as_ptr() as *const i8)
                }
            };
            unsafe { err_set_error(4, 132, 0 as *mut () as *const i8) }
        };
        return -1;
    }
    let mut msg_hash: [u8; 64] = [0; 64];
    if _hash(
        (*context).evp_md,
        msg_randomizer,
        &raw mut msg_hash[0 as usize] as *mut u8,
        core::mem::size_of::<[u8; 64]>() as u64,
        msg,
        msg_len as u64,
    ) != 0
    {
        return -1;
    }
    let em_len: u64 = (*sig).sig_len as u64;
    let em: *mut u8 = unsafe {
        crypto_malloc(em_len,
                    c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                            as *mut i8 as *const i8, 672)
    } as *mut u8;
    if em as *mut () == 0 as *mut () {
        return -1;
    }
    if unsafe {
        rsa_public_decrypt(
            (*sig).sig_len as i32,
            (*sig).sig as *const u8,
            em,
            unsafe { evp_pkey_get0_rsa((*pk).evp_pkey as *const EVPPKEY) } as *mut RSA,
            RSA_NO_PADDING,
        )
    } < 0
    {
        unsafe {
            crypto_free(em as *mut (),
                c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                        as *mut i8 as *const i8, 679)
        };
        return -1;
    }
    let evp_md: *const EVPMD = (*context).evp_md;
    if unsafe {
        rsa_verify_pkcs1_pss_mgf1(
            unsafe { evp_pkey_get0_rsa((*pk).evp_pkey as *const EVPPKEY) } as *mut RSA,
            &raw mut msg_hash[0 as usize] as *mut u8 as *const u8,
            evp_md,
            evp_md,
            em as *const u8,
            (*context).salt_len as i32,
        )
    } != ERR_LIB_NONE
    {
        unsafe {
            crypto_free(em as *mut (),
                c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                        as *mut i8 as *const i8, 686)
        };
        return -1;
    }
    unsafe {
        crypto_free(em as *mut (),
            c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                    as *mut i8 as *const i8, 689)
    };
    return 0;
}

extern "C" fn _finalize(
    context: *const BRSAContext,
    sig: *mut BRSASignature,
    blind_sig: &BRSABlindSignature,
    secret_: &BRSABlindingSecret,
    msg_randomizer: *const BRSAMessageRandomizer,
    pk: *mut BRSAPublicKey,
    bn_ctx: *mut BNCTX,
    msg: *const u8,
    msg_len: u64,
) -> i32 {
    let secret: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    let blind_z: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    let z: *mut BIGNUM = unsafe { bn_ctx_get(bn_ctx) };
    if secret as *mut () == 0 as *mut ()
        || blind_z as *mut () == 0 as *mut ()
        || z as *mut () == 0 as *mut ()
    {
        return -1;
    }
    if unsafe {
        bn_bin2bn(
            (*secret_).secret as *const u8,
            (*secret_).secret_len as i32,
            secret,
        )
    } as *mut ()
        == 0 as *mut ()
    {
        return -1;
    }
    if unsafe {
        bn_bin2bn(
            (*blind_sig).blind_sig as *const u8,
            (*blind_sig).blind_sig_len as i32,
            blind_z,
        )
    } as *mut ()
        == 0 as *mut ()
    {
        return -1;
    }
    let n: *mut BIGNUM = _rsa_n(unsafe { (*pk).evp_pkey } as *const EVPPKEY);
    if n as *mut () == 0 as *mut () {
        return -1;
    }
    if unsafe {
        bn_mod_mul(
            z,
            blind_z as *const BIGNUM,
            secret as *const BIGNUM,
            n as *const BIGNUM,
            bn_ctx,
        )
    } != ERR_LIB_NONE
    {
        unsafe { bn_free(n) };
        return -1;
    }
    unsafe { bn_free(n) };
    if brsa_signature_init(sig, _rsa_size(unsafe { (*pk).evp_pkey } as *const EVPPKEY)) != 0 {
        return -1;
    }
    if (unsafe {
        bn_bn2binpad(
            z as *const BIGNUM,
            unsafe { (*sig).sig },
            unsafe { (*sig).sig_len } as i32,
        )
    } as u64
        == unsafe { (*sig).sig_len } as i32 as u64) as i32
        != ERR_LIB_NONE
    {
        brsa_signature_deinit(unsafe { &mut *sig });
        return -1;
    }
    if rsassa_pss_verify(
        unsafe { &*context },
        unsafe { &*sig },
        unsafe { &*pk },
        msg_randomizer,
        msg,
        msg_len as u64,
    ) != 0
    {
        brsa_signature_deinit(unsafe { &mut *sig });
        return -1;
    }
    return 0;
}

/// Compute a signature for a message `msg` given the signature `blind(msg, secret)`.
/// The signature of `msg` is put into `sig`. Note that before returning, the function
/// automatically verifies that the new signature is valid for the given public key.
pub(crate) extern "C" fn brsa_finalize(
    context: *const BRSAContext,
    sig: *mut BRSASignature,
    blind_sig: *const BRSABlindSignature,
    secret: *const BRSABlindingSecret,
    msg_randomizer: *const BRSAMessageRandomizer,
    pk: *mut BRSAPublicKey,
    msg: *const u8,
    msg_len: u64,
) -> i32 {
    if _rsa_parameters_check(unsafe { (*pk).evp_pkey } as *const EVPPKEY) != 0 {
        return -1;
    }
    let modulus_bytes: u64 = _rsa_size(unsafe { (*pk).evp_pkey } as *const EVPPKEY) as u64;
    if unsafe { (*blind_sig).blind_sig_len } as u64 != modulus_bytes
        || unsafe { (*secret).secret_len } as u64 != modulus_bytes
    {
        {
            {
                unsafe { err_new() };
                unsafe {
                    err_set_debug(c"/Users/alexanderfedin/.cache/clang2rust/crust-bench/dataset/CBench/c-blind-rsa-signatures/src/blind_rsa.c".as_ptr()
                                as *mut i8 as *const i8, 745,
                        c"brsa_finalize".as_ptr() as *const i8)
                }
            };
            unsafe { err_set_error(4, 132, 0 as *mut () as *const i8) }
        };
        return -1;
    }
    let bn_ctx: *mut BNCTX = unsafe { bn_ctx_new() };
    if bn_ctx as *mut () == 0 as *mut () {
        return -1;
    }
    unsafe { bn_ctx_start(bn_ctx) };
    let ret: i32 = _finalize(
        context,
        sig,
        unsafe { &*blind_sig },
        unsafe { &*secret },
        msg_randomizer,
        pk,
        bn_ctx,
        msg,
        msg_len,
    ) as i32;
    unsafe { bn_ctx_end(bn_ctx) };
    unsafe { bn_ctx_free(bn_ctx) };
    return ret as i32;
}

/// Verify a non-blind signature `sig` for a message `msg` of length `msg_len` using the public key
/// `pk`. The function returns `0` if the signature if valid, and `-1` on error.
pub(crate) extern "C" fn brsa_verify(
    context: *const BRSAContext,
    sig: *const BRSASignature,
    pk: *mut BRSAPublicKey,
    msg_randomizer: *const BRSAMessageRandomizer,
    msg: *const u8,
    msg_len: u64,
) -> i32 {
    return rsassa_pss_verify(
        unsafe { &*context },
        unsafe { &*sig },
        unsafe { &*pk },
        msg_randomizer,
        msg,
        msg_len as u64,
    );
}
