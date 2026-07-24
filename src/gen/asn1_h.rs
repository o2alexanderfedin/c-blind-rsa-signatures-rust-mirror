use super::*;
use crate::{
    ASN1ITEMSt, ASN1TEMPLATESt, ASN1TLCSt, ASN1VALUESt, Asn1ObjectSt,
    StackStASN1GENERALSTRING, StackStASN1INTEGER, StackStASN1OBJECT,
    StackStASN1STRINGTABLE, StackStASN1TYPE, StackStASN1UTF8STRING,
    StackStX509ALGOR,
};
use crate::gen::stack_h::OPENSSLSTACK;
use crate::gen::types_h::{
    ASN1BITSTRING, ASN1BMPSTRING, ASN1BOOLEAN, ASN1ENUMERATED,
    ASN1GENERALIZEDTIME, ASN1GENERALSTRING, ASN1IA5STRING, ASN1INTEGER,
    ASN1OBJECT, ASN1OCTETSTRING, ASN1PRINTABLESTRING, ASN1STRING,
    ASN1STRINGTABLE, ASN1T61STRING, ASN1TYPE, ASN1UNIVERSALSTRING,
    ASN1UTCTIME, ASN1UTF8STRING, ASN1VISIBLESTRING, X509ALGOR,
};
use crate::gen::x509_h::X509AlgorSt;

/// This is the base type that holds just about everything :-)
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Asn1StringSt {
    pub(crate) length: i32,
    pub(crate) type_: i32,
    pub(crate) data: *mut u8,
    pub(crate) flags: i64,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Asn1TypeSt {
    pub(crate) type_: i32,
    pub(crate) value: Asn1TypeStU0,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) union Asn1TypeStU0 {
    pub(crate) ptr: *mut i8,
    pub(crate) boolean: ASN1BOOLEAN,
    pub(crate) asn1_string: *mut ASN1STRING,
    pub(crate) object: *mut ASN1OBJECT,
    pub(crate) integer: *mut ASN1INTEGER,
    pub(crate) enumerated: *mut ASN1ENUMERATED,
    pub(crate) bit_string: *mut ASN1BITSTRING,
    pub(crate) octet_string: *mut ASN1OCTETSTRING,
    pub(crate) printablestring: *mut ASN1PRINTABLESTRING,
    pub(crate) t61string: *mut ASN1T61STRING,
    pub(crate) ia5string: *mut ASN1IA5STRING,
    pub(crate) generalstring: *mut ASN1GENERALSTRING,
    pub(crate) bmpstring: *mut ASN1BMPSTRING,
    pub(crate) universalstring: *mut ASN1UNIVERSALSTRING,
    pub(crate) utctime: *mut ASN1UTCTIME,
    pub(crate) generalizedtime: *mut ASN1GENERALIZEDTIME,
    pub(crate) visiblestring: *mut ASN1VISIBLESTRING,
    pub(crate) utf8string: *mut ASN1UTF8STRING,
    pub(crate) set: *mut ASN1STRING,
    pub(crate) sequence: *mut ASN1STRING,
    pub(crate) asn1_value: *mut ASN1VALUE,
}

/// This is just an opaque pointer
pub(crate) type ASN1VALUE = ASN1VALUESt;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Asn1StringTableSt {
    pub(crate) nid: i32,
    pub(crate) minsize: i64,
    pub(crate) maxsize: i64,
    pub(crate) mask: u64,
    pub(crate) flags: u64,
}

/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) type SkX509ALGORCompfunc =
    unsafe extern "C" fn(*const *const X509AlgorSt, *const *const X509AlgorSt)
        -> i32;

/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) type SkX509ALGORFreefunc =
    unsafe extern "C" fn(*mut X509AlgorSt) -> ();

/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) type SkX509ALGORCopyfunc =
    unsafe extern "C" fn(*const X509AlgorSt) -> *mut X509AlgorSt;

#[inline]
/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) extern "C" fn sk_x509_algor_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut X509AlgorSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut X509AlgorSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut X509ALGOR as *mut X509AlgorSt) };
}

#[inline]
/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_algor_type(ptr: *mut X509ALGOR)
    -> *mut X509ALGOR {
    return ptr;
}

#[inline]
/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) extern "C" fn ossl_check_const_x509_algor_sk_type(sk:
        *const StackStX509ALGOR) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_algor_sk_type(sk:
        *mut StackStX509ALGOR) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_algor_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const X509AlgorSt,
            *const *const X509AlgorSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_algor_copyfunc_type(cpy:
        unsafe extern "C" fn(*const X509AlgorSt) -> *mut X509AlgorSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// Stacks for types not otherwise defined in this header */
////* clang-format off
pub(crate) extern "C" fn ossl_check_x509_algor_freefunc_type(fr:
        unsafe extern "C" fn(*mut X509AlgorSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

///ASN1_ENCODING structure: this is used to save the received encoding of an
///ASN1 type. This is useful to get round problems with invalid encodings
///which can break signatures.
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct ASN1ENCODINGSt {
    pub(crate) enc: *mut u8,
    pub(crate) len: i64,
    pub(crate) modified: i32,
}

///ASN1_ENCODING structure: this is used to save the received encoding of an
///ASN1 type. This is useful to get round problems with invalid encodings
///which can break signatures.
pub(crate) type ASN1ENCODING = ASN1ENCODINGSt;

/// clang-format off
pub(crate) type SkASN1STRINGTABLECompfunc =
    unsafe extern "C" fn(*const *const Asn1StringTableSt,
        *const *const Asn1StringTableSt) -> i32;

/// clang-format off
pub(crate) type SkASN1STRINGTABLEFreefunc =
    unsafe extern "C" fn(*mut Asn1StringTableSt) -> ();

/// clang-format off
pub(crate) type SkASN1STRINGTABLECopyfunc =
    unsafe extern "C" fn(*const Asn1StringTableSt) -> *mut Asn1StringTableSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_asn1_string_table_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Asn1StringTableSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Asn1StringTableSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut ASN1STRINGTABLE as
                *mut Asn1StringTableSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_string_table_type(ptr:
        *mut ASN1STRINGTABLE) -> *mut ASN1STRINGTABLE {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_asn1_string_table_sk_type(sk:
        *const StackStASN1STRINGTABLE) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_string_table_sk_type(sk:
        *mut StackStASN1STRINGTABLE) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_string_table_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Asn1StringTableSt,
            *const *const Asn1StringTableSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_string_table_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Asn1StringTableSt)
            -> *mut Asn1StringTableSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_string_table_freefunc_type(fr:
        unsafe extern "C" fn(*mut Asn1StringTableSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

///Declarations for template structures: for full definitions see asn1t.h
pub(crate) type ASN1TEMPLATE = ASN1TEMPLATESt;

pub(crate) type ASN1TLC = ASN1TLCSt;

pub(crate) type D2iOfVoid =
    unsafe extern "C" fn(*mut *mut (), *mut *const u8, i64) -> *mut ();

pub(crate) type I2dOfVoid =
    unsafe extern "C" fn(*const (), *mut *mut u8) -> i32;

pub(crate) type OSSLI2dOfVoidCtx =
    unsafe extern "C" fn(*const (), *mut *mut u8, *mut ()) -> i32;

/// ASN1_ITEM pointer exported type
pub(crate) type ASN1ITEMEXP = unsafe extern "C" fn() -> *const ASN1ITEMSt;

/// clang-format off
pub(crate) type SkASN1TYPECompfunc =
    unsafe extern "C" fn(*const *const Asn1TypeSt, *const *const Asn1TypeSt)
        -> i32;

/// clang-format off
pub(crate) type SkASN1TYPEFreefunc =
    unsafe extern "C" fn(*mut Asn1TypeSt) -> ();

/// clang-format off
pub(crate) type SkASN1TYPECopyfunc =
    unsafe extern "C" fn(*const Asn1TypeSt) -> *mut Asn1TypeSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_asn1_type_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Asn1TypeSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Asn1TypeSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut ASN1TYPE as *mut Asn1TypeSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_type_type(ptr: *mut ASN1TYPE)
    -> *mut ASN1TYPE {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_asn1_type_sk_type(sk:
        *const StackStASN1TYPE) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_type_sk_type(sk:
        *mut StackStASN1TYPE) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_type_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Asn1TypeSt,
            *const *const Asn1TypeSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_type_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Asn1TypeSt) -> *mut Asn1TypeSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_type_freefunc_type(fr:
        unsafe extern "C" fn(*mut Asn1TypeSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format on
pub(crate) type ASN1SEQUENCEANY = StackStASN1TYPE;

/// This is used to contain a list of bit names
#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct BITSTRINGBITNAMESt {
    pub(crate) bitnum: i32,
    pub(crate) lname: *const i8,
    pub(crate) sname: *const i8,
}

/// This is used to contain a list of bit names
pub(crate) type BITSTRINGBITNAME = BITSTRINGBITNAMESt;

/// clang-format off
pub(crate) type SkASN1OBJECTCompfunc =
    unsafe extern "C" fn(*const *const Asn1ObjectSt,
        *const *const Asn1ObjectSt) -> i32;

/// clang-format off
pub(crate) type SkASN1OBJECTFreefunc =
    unsafe extern "C" fn(*mut Asn1ObjectSt) -> ();

/// clang-format off
pub(crate) type SkASN1OBJECTCopyfunc =
    unsafe extern "C" fn(*const Asn1ObjectSt) -> *mut Asn1ObjectSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_asn1_object_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Asn1ObjectSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Asn1ObjectSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe { freefunc.unwrap()(ptr as *mut ASN1OBJECT as *mut Asn1ObjectSt) };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_object_type(ptr: *mut ASN1OBJECT)
    -> *mut ASN1OBJECT {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_asn1_object_sk_type(sk:
        *const StackStASN1OBJECT) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_object_sk_type(sk:
        *mut StackStASN1OBJECT) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_object_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Asn1ObjectSt,
            *const *const Asn1ObjectSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_object_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Asn1ObjectSt) -> *mut Asn1ObjectSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_object_freefunc_type(fr:
        unsafe extern "C" fn(*mut Asn1ObjectSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format off
pub(crate) type SkASN1INTEGERCompfunc =
    unsafe extern "C" fn(*const *const Asn1StringSt,
        *const *const Asn1StringSt) -> i32;

/// clang-format off
pub(crate) type SkASN1INTEGERFreefunc =
    unsafe extern "C" fn(*mut Asn1StringSt) -> ();

/// clang-format off
pub(crate) type SkASN1INTEGERCopyfunc =
    unsafe extern "C" fn(*const Asn1StringSt) -> *mut Asn1StringSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_asn1_integer_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Asn1StringSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Asn1StringSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut ASN1INTEGER as *mut Asn1StringSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_integer_type(ptr: *mut ASN1INTEGER)
    -> *mut ASN1INTEGER {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_asn1_integer_sk_type(sk:
        *const StackStASN1INTEGER) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_integer_sk_type(sk:
        *mut StackStASN1INTEGER) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_integer_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Asn1StringSt,
            *const *const Asn1StringSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_integer_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Asn1StringSt) -> *mut Asn1StringSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_integer_freefunc_type(fr:
        unsafe extern "C" fn(*mut Asn1StringSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format off
pub(crate) type SkASN1UTF8STRINGCompfunc =
    unsafe extern "C" fn(*const *const Asn1StringSt,
        *const *const Asn1StringSt) -> i32;

/// clang-format off
pub(crate) type SkASN1UTF8STRINGFreefunc =
    unsafe extern "C" fn(*mut Asn1StringSt) -> ();

/// clang-format off
pub(crate) type SkASN1UTF8STRINGCopyfunc =
    unsafe extern "C" fn(*const Asn1StringSt) -> *mut Asn1StringSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_asn1_utf8_string_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Asn1StringSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Asn1StringSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut ASN1UTF8STRING as *mut Asn1StringSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_utf8_string_type(ptr:
        *mut ASN1UTF8STRING) -> *mut ASN1UTF8STRING {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_asn1_utf8_string_sk_type(sk:
        *const StackStASN1UTF8STRING) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_utf8_string_sk_type(sk:
        *mut StackStASN1UTF8STRING) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_utf8_string_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Asn1StringSt,
            *const *const Asn1StringSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_utf8_string_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Asn1StringSt) -> *mut Asn1StringSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_utf8_string_freefunc_type(fr:
        unsafe extern "C" fn(*mut Asn1StringSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}

/// clang-format off
pub(crate) type SkASN1GENERALSTRINGCompfunc =
    unsafe extern "C" fn(*const *const Asn1StringSt,
        *const *const Asn1StringSt) -> i32;

/// clang-format off
pub(crate) type SkASN1GENERALSTRINGFreefunc =
    unsafe extern "C" fn(*mut Asn1StringSt) -> ();

/// clang-format off
pub(crate) type SkASN1GENERALSTRINGCopyfunc =
    unsafe extern "C" fn(*const Asn1StringSt) -> *mut Asn1StringSt;

#[inline]
/// clang-format off
pub(crate) extern "C" fn sk_asn1_generalstring_freefunc_thunk(freefunc_arg:
        unsafe extern "C" fn(*mut ()) -> (), ptr: *mut ()) -> () {
    let freefunc: Option<unsafe extern "C" fn(*mut Asn1StringSt) -> ()> =
        Some(unsafe {
                core::mem::transmute::<*const (),
                        unsafe extern "C" fn(*mut Asn1StringSt)
                            -> ()>(freefunc_arg as *const ())
            });
    unsafe {
        freefunc.unwrap()(ptr as *mut ASN1GENERALSTRING as *mut Asn1StringSt)
    };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_generalstring_type(ptr:
        *mut ASN1GENERALSTRING) -> *mut ASN1GENERALSTRING {
    return ptr;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_const_asn1_generalstring_sk_type(sk:
        *const StackStASN1GENERALSTRING) -> *const OPENSSLSTACK {
    return sk as *const OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_generalstring_sk_type(sk:
        *mut StackStASN1GENERALSTRING) -> *mut OPENSSLSTACK {
    return sk as *mut OPENSSLSTACK;
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_generalstring_compfunc_type(cmp:
        unsafe extern "C" fn(*const *const Asn1StringSt,
            *const *const Asn1StringSt) -> i32)
    -> unsafe extern "C" fn(*const (), *const ()) -> i32 {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const (), *const ())
                        -> i32>(cmp as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_generalstring_copyfunc_type(cpy:
        unsafe extern "C" fn(*const Asn1StringSt) -> *mut Asn1StringSt)
    -> unsafe extern "C" fn(*const ()) -> *mut () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*const ())
                        -> *mut ()>(cpy as *const ())
        };
}

#[inline]
/// clang-format off
pub(crate) extern "C" fn ossl_check_asn1_generalstring_freefunc_type(fr:
        unsafe extern "C" fn(*mut Asn1StringSt) -> ())
    -> unsafe extern "C" fn(*mut ()) -> () {
    return unsafe {
            core::mem::transmute::<*const (),
                    unsafe extern "C" fn(*mut ()) -> ()>(fr as *const ())
        };
}
