use super::*;
use crate::blind_rsa::{
    brsa_blind_message_deinit, brsa_blind_message_generate, brsa_blind_sign,
    brsa_blind_signature_deinit, brsa_blinding_secret_deinit, brsa_context_init_custom,
    brsa_context_init_default, brsa_context_init_deterministic, brsa_finalize,
    brsa_keypair_generate, brsa_publickey_deinit, brsa_publickey_export, brsa_publickey_id,
    brsa_publickey_import, brsa_secretkey_deinit, brsa_secretkey_export, brsa_secretkey_import,
    brsa_serializedkey_deinit, brsa_signature_deinit, brsa_verify,
};
use crate::blind_rsa_h::{
    BRSABlindMessage, BRSABlindSignature, BRSABlindingSecret, BRSAContext, BRSAMessageRandomizer,
    BRSAPublicKey, BRSASecretKey, BRSASerializedKey, BRSASignature, BRSA_SHA256,
};

#[allow(unused_doc_comments)]
extern "C" fn test_default() -> () {
    let mut context: BRSAContext = unsafe { core::mem::zeroed() };
    brsa_context_init_default(&mut context);
    let mut sk: BRSASecretKey = unsafe { core::mem::zeroed() };
    let mut pk: BRSAPublicKey = unsafe { core::mem::zeroed() };

    ///Generic function pointer for provider method arrays, or other contexts where
    ///functions of various signatures must occupy a common slot in an array of
    ///structures.
    if !(brsa_keypair_generate(&mut sk, &mut pk, 2048) == 0) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                23,
                c"brsa_keypair_generate(&sk, &pk, 2048) == 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let msg_randomizer: *const BRSAMessageRandomizer = 0 as *mut () as *const BRSAMessageRandomizer;
    let mut msg: [u8; 32] = [0; 32];
    let msg_len: u64 = core::mem::size_of::<[u8; 32]>() as u64;
    let mut blind_msg: BRSABlindMessage = unsafe { core::mem::zeroed() };
    let mut client_secret: BRSABlindingSecret = unsafe { core::mem::zeroed() };
    if !(brsa_blind_message_generate(
        &raw mut context as *const BRSAContext,
        &mut blind_msg,
        &raw mut msg[0 as usize] as *mut u8,
        msg_len,
        &mut client_secret,
        &mut pk,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8, 36,
                c"brsa_blind_message_generate(&context, &blind_msg, msg, msg_len, &client_secret, &pk) == 0".as_ptr()
                        as *mut i8 as *const i8)
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut blind_sig: BRSABlindSignature = unsafe { core::mem::zeroed() };
    if !(brsa_blind_sign(
        &raw mut context as *const BRSAContext,
        &mut blind_sig,
        &mut sk,
        &raw mut blind_msg as *const BRSABlindMessage,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                41,
                c"brsa_blind_sign(&context, &blind_sig, &sk, &blind_msg) == 0".as_ptr() as *mut i8
                    as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_blind_message_deinit(&mut blind_msg);
    let mut sig: BRSASignature = unsafe { core::mem::zeroed() };
    if !(brsa_finalize(
        &raw mut context as *const BRSAContext,
        &mut sig,
        &raw mut blind_sig as *const BRSABlindSignature,
        &raw mut client_secret as *const BRSABlindingSecret,
        msg_randomizer as *const BRSAMessageRandomizer,
        &mut pk,
        &raw mut msg[0 as usize] as *mut u8 as *const u8,
        msg_len,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8, 53,
                c"brsa_finalize( &context, &sig, &blind_sig, &client_secret, msg_randomizer, &pk, msg, msg_len) == 0".as_ptr()
                        as *mut i8 as *const i8)
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_blind_signature_deinit(&mut blind_sig);
    brsa_blinding_secret_deinit(&mut client_secret);
    if !(brsa_verify(
        &raw mut context as *const BRSAContext,
        &raw mut sig as *const BRSASignature,
        &mut pk,
        msg_randomizer as *const BRSAMessageRandomizer,
        &raw mut msg[0 as usize] as *mut u8 as *const u8,
        msg_len,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                58,
                c"brsa_verify(&context, &sig, &pk, msg_randomizer, msg, msg_len) == 0".as_ptr()
                    as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_signature_deinit(&mut sig);
    let mut key_id: [u8; 4] = [0; 4];
    if !(brsa_publickey_id(
        &raw mut context as *const BRSAContext,
        &raw mut key_id[0 as usize] as *mut u8,
        core::mem::size_of::<[u8; 4]>() as u64,
        &raw mut pk as *const BRSAPublicKey,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                63,
                c"brsa_publickey_id(&context, key_id, sizeof key_id, &pk) == 0".as_ptr() as *mut i8
                    as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut sk_der: BRSASerializedKey = unsafe { core::mem::zeroed() };
    let mut pk_der: BRSASerializedKey = unsafe { core::mem::zeroed() };
    if !(brsa_secretkey_export(&mut sk_der, &sk) == 0) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                67,
                c"brsa_secretkey_export(&sk_der, &sk) == 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if !(brsa_publickey_export(&mut pk_der, &pk) == 0) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                68,
                c"brsa_publickey_export(&pk_der, &pk) == 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_secretkey_deinit(&mut sk);
    brsa_publickey_deinit(&mut pk);
    if !(brsa_secretkey_import(&mut sk, sk_der.bytes as *const u8, sk_der.bytes_len as u64) == 0)
        as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                75,
                c"brsa_secretkey_import(&sk, sk_der.bytes, sk_der.bytes_len) == 0".as_ptr()
                    as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if !(brsa_publickey_import(&mut pk, pk_der.bytes as *const u8, pk_der.bytes_len as u64) == 0)
        as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_default".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                76,
                c"brsa_publickey_import(&pk, pk_der.bytes, pk_der.bytes_len) == 0".as_ptr()
                    as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_serializedkey_deinit(&mut sk_der);
    brsa_serializedkey_deinit(&mut pk_der);
    brsa_secretkey_deinit(&mut sk);
    brsa_publickey_deinit(&mut pk);
}

extern "C" fn test_deterministic() -> () {
    let mut context: BRSAContext = unsafe { core::mem::zeroed() };
    brsa_context_init_deterministic(&mut context);
    let mut sk: BRSASecretKey = unsafe { core::mem::zeroed() };
    let mut pk: BRSAPublicKey = unsafe { core::mem::zeroed() };
    if !(brsa_keypair_generate(&mut sk, &mut pk, 2048) == 0) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"test_deterministic".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                94,
                c"brsa_keypair_generate(&sk, &pk, 2048) == 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let msg_randomizer: *const BRSAMessageRandomizer = 0 as *mut () as *const BRSAMessageRandomizer;
    let mut msg: [u8; 32] = [0; 32];
    let msg_len: u64 = core::mem::size_of::<[u8; 32]>() as u64;
    let mut blind_msg: BRSABlindMessage = unsafe { core::mem::zeroed() };
    let mut client_secret: BRSABlindingSecret = unsafe { core::mem::zeroed() };
    if !(brsa_blind_message_generate(
        &raw mut context as *const BRSAContext,
        &mut blind_msg,
        &raw mut msg[0 as usize] as *mut u8,
        msg_len,
        &mut client_secret,
        &mut pk,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(c"test_deterministic".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8, 106,
                c"brsa_blind_message_generate(&context, &blind_msg, msg, msg_len, &client_secret, &pk) == 0".as_ptr()
                        as *mut i8 as *const i8)
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut blind_sig: BRSABlindSignature = unsafe { core::mem::zeroed() };
    if !(brsa_blind_sign(
        &raw mut context as *const BRSAContext,
        &mut blind_sig,
        &mut sk,
        &raw mut blind_msg as *const BRSABlindMessage,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_deterministic".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                111,
                c"brsa_blind_sign(&context, &blind_sig, &sk, &blind_msg) == 0".as_ptr() as *mut i8
                    as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut sig: BRSASignature = unsafe { core::mem::zeroed() };
    if !(brsa_finalize(
        &raw mut context as *const BRSAContext,
        &mut sig,
        &raw mut blind_sig as *const BRSABlindSignature,
        &raw mut client_secret as *const BRSABlindingSecret,
        msg_randomizer as *const BRSAMessageRandomizer,
        &mut pk,
        &raw mut msg[0 as usize] as *mut u8 as *const u8,
        msg_len,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(c"test_deterministic".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8, 122,
                c"brsa_finalize( &context, &sig, &blind_sig, &client_secret, msg_randomizer, &pk, msg, msg_len) == 0".as_ptr()
                        as *mut i8 as *const i8)
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_blinding_secret_deinit(&mut client_secret);
    if !(brsa_verify(
        &raw mut context as *const BRSAContext,
        &raw mut sig as *const BRSASignature,
        &mut pk,
        msg_randomizer as *const BRSAMessageRandomizer,
        &raw mut msg[0 as usize] as *mut u8 as *const u8,
        msg_len,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_deterministic".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                126,
                c"brsa_verify(&context, &sig, &pk, msg_randomizer, msg, msg_len) == 0".as_ptr()
                    as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_signature_deinit(&mut sig);
    let mut blind_sig2: BRSABlindSignature = unsafe { core::mem::zeroed() };
    if !(brsa_blind_sign(
        &raw mut context as *const BRSAContext,
        &mut blind_sig2,
        &mut sk,
        &raw mut blind_msg as *const BRSABlindMessage,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_deterministic".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                131,
                c"brsa_blind_sign(&context, &blind_sig2, &sk, &blind_msg) == 0".as_ptr() as *mut i8
                    as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_blind_message_deinit(&mut blind_msg);
    brsa_secretkey_deinit(&mut sk);
    brsa_publickey_deinit(&mut pk);
    if !(unsafe {
        memcmp(
            blind_sig.blind_sig as *const (),
            blind_sig2.blind_sig as *const (),
            blind_sig.blind_sig_len,
        )
    } == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_deterministic".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                137,
                c"memcmp(blind_sig.blind_sig, blind_sig2.blind_sig, blind_sig.blind_sig_len) == 0"
                    .as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_blind_signature_deinit(&mut blind_sig);
    brsa_blind_signature_deinit(&mut blind_sig2);
}

extern "C" fn test_custom_parameters() -> () {
    let mut context: BRSAContext = unsafe { core::mem::zeroed() };
    brsa_context_init_custom(&mut context, BRSA_SHA256, 48 as u64);
    let mut sk: BRSASecretKey = unsafe { core::mem::zeroed() };
    let mut pk: BRSAPublicKey = unsafe { core::mem::zeroed() };
    if !(brsa_keypair_generate(&mut sk, &mut pk, 2048) == 0) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"test_custom_parameters".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                151,
                c"brsa_keypair_generate(&sk, &pk, 2048) == 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let msg_randomizer: *const BRSAMessageRandomizer = 0 as *mut () as *const BRSAMessageRandomizer;
    let mut msg: [u8; 32] = [0; 32];
    let msg_len: u64 = core::mem::size_of::<[u8; 32]>() as u64;
    let mut blind_msg: BRSABlindMessage = unsafe { core::mem::zeroed() };
    let mut client_secret: BRSABlindingSecret = unsafe { core::mem::zeroed() };
    if !(brsa_blind_message_generate(
        &raw mut context as *const BRSAContext,
        &mut blind_msg,
        &raw mut msg[0 as usize] as *mut u8,
        msg_len,
        &mut client_secret,
        &mut pk,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(c"test_custom_parameters".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8, 161,
                c"brsa_blind_message_generate(&context, &blind_msg, msg, msg_len, &client_secret, &pk) == 0".as_ptr()
                        as *mut i8 as *const i8)
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut blind_sig: BRSABlindSignature = unsafe { core::mem::zeroed() };
    if !(brsa_blind_sign(
        &raw mut context as *const BRSAContext,
        &mut blind_sig,
        &mut sk,
        &raw mut blind_msg as *const BRSABlindMessage,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_custom_parameters".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                164,
                c"brsa_blind_sign(&context, &blind_sig, &sk, &blind_msg) == 0".as_ptr() as *mut i8
                    as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_blind_message_deinit(&mut blind_msg);
    let mut sig: BRSASignature = unsafe { core::mem::zeroed() };
    if !(brsa_finalize(
        &raw mut context as *const BRSAContext,
        &mut sig,
        &raw mut blind_sig as *const BRSABlindSignature,
        &raw mut client_secret as *const BRSABlindingSecret,
        msg_randomizer as *const BRSAMessageRandomizer,
        &mut pk,
        &raw mut msg[0 as usize] as *mut u8 as *const u8,
        msg_len,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(c"test_custom_parameters".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8, 169,
                c"brsa_finalize( &context, &sig, &blind_sig, &client_secret, msg_randomizer, &pk, msg, msg_len) == 0".as_ptr()
                        as *mut i8 as *const i8)
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_blind_signature_deinit(&mut blind_sig);
    brsa_blinding_secret_deinit(&mut client_secret);
    if !(brsa_verify(
        &raw mut context as *const BRSAContext,
        &raw mut sig as *const BRSASignature,
        &mut pk,
        msg_randomizer as *const BRSAMessageRandomizer,
        &raw mut msg[0 as usize] as *mut u8 as *const u8,
        msg_len,
    ) == 0) as i32 as i64
        != 0
    {
        unsafe {
            __assert_rtn(
                c"test_custom_parameters".as_ptr() as *const i8,
                c"test_blind_rsa.c".as_ptr() as *mut i8 as *const i8,
                173,
                c"brsa_verify(&context, &sig, &pk, msg_randomizer, msg, msg_len) == 0".as_ptr()
                    as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    brsa_signature_deinit(&mut sig);
    brsa_secretkey_deinit(&mut sk);
    brsa_publickey_deinit(&mut pk);
}

pub(crate) extern "C" fn __main_inner() -> Result<(), i32> {
    test_default();
    test_deterministic();
    test_custom_parameters();
    unsafe { printf(c"All tests passed.\n".as_ptr() as *mut i8 as *const i8) };
    return Ok(());
}
