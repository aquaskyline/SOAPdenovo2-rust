extern "C" {
    pub type __sFILEX;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    static mut overlaplen: ::core::ffi::c_int;
}
pub type __int64_t = i64;
pub type __darwin_off_t = __int64_t;
pub type fpos_t = __darwin_off_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sbuf {
    pub _base: *mut ::core::ffi::c_uchar,
    pub _size: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sFILE {
    pub _p: *mut ::core::ffi::c_uchar,
    pub _r: ::core::ffi::c_int,
    pub _w: ::core::ffi::c_int,
    pub _flags: ::core::ffi::c_short,
    pub _file: ::core::ffi::c_short,
    pub _bf: __sbuf,
    pub _lbfsize: ::core::ffi::c_int,
    pub _cookie: *mut ::core::ffi::c_void,
    pub _close: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int>,
    pub _read: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub _seek: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, fpos_t, ::core::ffi::c_int) -> fpos_t,
    >,
    pub _write: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *const ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub _ub: __sbuf,
    pub _extra: *mut __sFILEX,
    pub _ur: ::core::ffi::c_int,
    pub _ubuf: [::core::ffi::c_uchar; 3],
    pub _nbuf: [::core::ffi::c_uchar; 1],
    pub _lb: __sbuf,
    pub _blksize: ::core::ffi::c_int,
    pub _offset: fpos_t,
}
pub type FILE = __sFILE;
pub type Kmer = ::core::ffi::c_ulonglong;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn print_kmer(mut fp: *mut FILE, mut kmer: Kmer, mut c: ::core::ffi::c_char) {
    if kmer != 0 {
        fprintf(
            fp,
            b"%llx\0" as *const u8 as *const ::core::ffi::c_char,
            kmer,
        );
    } else {
        fprintf(fp, b"0x0\0" as *const u8 as *const ::core::ffi::c_char);
    }
    fprintf(
        fp,
        b"%c\0" as *const u8 as *const ::core::ffi::c_char,
        c as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn printTightString(
    mut tightSeq: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < len {
        printf(
            b"%c\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"ACTG\0")
                [getCharInTightString(tightSeq, i) as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int,
        );
        if (i + 1 as ::core::ffi::c_int) % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i += 1;
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn fastReverseComp(mut seq: Kmer, mut seq_size: ::core::ffi::c_char) -> Kmer {
    seq ^= 0xaaaaaaaaaaaaaaaa as ::core::ffi::c_ulonglong;
    seq = ((seq as ::core::ffi::c_ulonglong & 0x3333333333333333 as ::core::ffi::c_ulonglong)
        << 2 as ::core::ffi::c_int
        | (seq as ::core::ffi::c_ulonglong & 0xcccccccccccccccc as ::core::ffi::c_ulonglong)
            >> 2 as ::core::ffi::c_int) as Kmer;
    seq = ((seq as ::core::ffi::c_ulonglong & 0xf0f0f0f0f0f0f0f as ::core::ffi::c_ulonglong)
        << 4 as ::core::ffi::c_int
        | (seq as ::core::ffi::c_ulonglong & 0xf0f0f0f0f0f0f0f0 as ::core::ffi::c_ulonglong)
            >> 4 as ::core::ffi::c_int) as Kmer;
    seq = ((seq as ::core::ffi::c_ulonglong & 0xff00ff00ff00ff as ::core::ffi::c_ulonglong)
        << 8 as ::core::ffi::c_int
        | (seq as ::core::ffi::c_ulonglong & 0xff00ff00ff00ff00 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int) as Kmer;
    seq = ((seq as ::core::ffi::c_ulonglong & 0xffff0000ffff as ::core::ffi::c_ulonglong)
        << 16 as ::core::ffi::c_int
        | (seq as ::core::ffi::c_ulonglong & 0xffff0000ffff0000 as ::core::ffi::c_ulonglong)
            >> 16 as ::core::ffi::c_int) as Kmer;
    seq = ((seq as ::core::ffi::c_ulonglong & 0xffffffff as ::core::ffi::c_ulonglong)
        << 32 as ::core::ffi::c_int
        | (seq as ::core::ffi::c_ulonglong & 0xffffffff00000000 as ::core::ffi::c_ulonglong)
            >> 32 as ::core::ffi::c_int) as Kmer;
    return seq
        >> 64 as ::core::ffi::c_int
            - ((seq_size as ::core::ffi::c_int) << 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn reverseComplementVerbose(
    mut word: Kmer,
    mut overlap: ::core::ffi::c_int,
) -> Kmer {
    return fastReverseComp(word, overlap as ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn reverseComplement(
    mut word: Kmer,
    mut overlap: ::core::ffi::c_int,
) -> Kmer {
    return fastReverseComp(word, overlap as ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn writeChar2tightString(
    mut nt: ::core::ffi::c_char,
    mut tightSeq: *mut ::core::ffi::c_char,
    mut pos: ::core::ffi::c_int,
) {
    let mut byte: *mut ::core::ffi::c_char =
        tightSeq.offset((pos / 4 as ::core::ffi::c_int) as isize);
    match pos % 4 as ::core::ffi::c_int {
        0 => {
            *byte = (*byte as ::core::ffi::c_int & 63 as ::core::ffi::c_int) as ::core::ffi::c_char;
            *byte = (*byte as ::core::ffi::c_int
                + ((nt as ::core::ffi::c_int) << 6 as ::core::ffi::c_int))
                as ::core::ffi::c_char;
            return;
        }
        1 => {
            *byte =
                (*byte as ::core::ffi::c_int & 207 as ::core::ffi::c_int) as ::core::ffi::c_char;
            *byte = (*byte as ::core::ffi::c_int
                + ((nt as ::core::ffi::c_int) << 4 as ::core::ffi::c_int))
                as ::core::ffi::c_char;
            return;
        }
        2 => {
            *byte =
                (*byte as ::core::ffi::c_int & 243 as ::core::ffi::c_int) as ::core::ffi::c_char;
            *byte = (*byte as ::core::ffi::c_int
                + ((nt as ::core::ffi::c_int) << 2 as ::core::ffi::c_int))
                as ::core::ffi::c_char;
            return;
        }
        3 => {
            *byte =
                (*byte as ::core::ffi::c_int & 252 as ::core::ffi::c_int) as ::core::ffi::c_char;
            *byte = (*byte as ::core::ffi::c_int + nt as ::core::ffi::c_int) as ::core::ffi::c_char;
            return;
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn getCharInTightString(
    mut tightSeq: *mut ::core::ffi::c_char,
    mut pos: ::core::ffi::c_int,
) -> ::core::ffi::c_char {
    let mut byte: *mut ::core::ffi::c_char =
        tightSeq.offset((pos / 4 as ::core::ffi::c_int) as isize);
    match pos % 4 as ::core::ffi::c_int {
        3 => {
            return (*byte as ::core::ffi::c_int & 3 as ::core::ffi::c_int) as ::core::ffi::c_char;
        }
        2 => {
            return ((*byte as ::core::ffi::c_int & 12 as ::core::ffi::c_int)
                >> 2 as ::core::ffi::c_int) as ::core::ffi::c_char;
        }
        1 => {
            return ((*byte as ::core::ffi::c_int & 48 as ::core::ffi::c_int)
                >> 4 as ::core::ffi::c_int) as ::core::ffi::c_char;
        }
        0 => {
            return ((*byte as ::core::ffi::c_int & 192 as ::core::ffi::c_int)
                >> 6 as ::core::ffi::c_int) as ::core::ffi::c_char;
        }
        _ => {}
    }
    return 0 as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn reverseComplementSeq(
    mut seq: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
    mut bal_seq: *mut ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if len < 1 as ::core::ffi::c_int {
        return;
    }
    i = len - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        let fresh0 = index;
        index = index + 1;
        *bal_seq.offset(fresh0 as isize) = (*seq.offset(i as isize) as ::core::ffi::c_int
            ^ 0x2 as ::core::ffi::c_int)
            as ::core::ffi::c_char;
        i -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn compl_int_seq(
    mut seq: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut bal_seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_char = 0;
    let mut bal_c: ::core::ffi::c_char = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    if len < 1 as ::core::ffi::c_int {
        return bal_seq;
    }
    bal_seq = ckalloc(
        (len as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int;
    i = len - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        c = *seq.offset(i as isize);
        if (c as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
            bal_c = (c as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char;
        } else {
            bal_c = c;
        }
        let fresh1 = index;
        index = index + 1;
        *bal_seq.offset(fresh1 as isize) = bal_c;
        i -= 1;
    }
    return bal_seq;
}
#[no_mangle]
pub unsafe extern "C" fn trans_seq(
    mut seq: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> ::core::ffi::c_longlong {
    let mut i: ::core::ffi::c_int = 0;
    let mut res: ::core::ffi::c_longlong = 0;
    res = 0 as ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_int;
    while i < len {
        res =
            res * 4 as ::core::ffi::c_longlong + *seq.offset(i as isize) as ::core::ffi::c_longlong;
        i += 1;
    }
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn kmer2seq(mut word: Kmer) -> *mut ::core::ffi::c_char {
    let mut i: ::core::ffi::c_int = 0;
    let mut seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut charMask: Kmer = 3 as Kmer;
    seq = ckalloc(
        (overlaplen as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    i = overlaplen - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        *seq.offset(i as isize) = (charMask & word) as ::core::ffi::c_char;
        word >>= 2 as ::core::ffi::c_int;
        i -= 1;
    }
    return seq;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
