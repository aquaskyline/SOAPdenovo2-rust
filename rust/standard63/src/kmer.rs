extern "C" {
    pub type __sFILEX;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn gzprintf(file: gzFile, format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    static mut overlaplen: ::core::ffi::c_int;
    static mut WORDFILTER: Kmer;
}
pub type __uint128_t = u128;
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
pub type boolean = ::core::ffi::c_char;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type voidp = *mut ::core::ffi::c_void;
pub type gzFile = voidp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer {
    pub high: ::core::ffi::c_ulonglong,
    pub low: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
#[no_mangle]
pub unsafe extern "C" fn PrintKmer(mut fp: *mut FILE, mut kmer: Kmer) {
    fprintf(
        fp,
        b"%llx %llx\0" as *const u8 as *const ::core::ffi::c_char,
        kmer.high,
        kmer.low,
    );
}
#[no_mangle]
pub unsafe extern "C" fn Kmer2int128(mut seq: Kmer) -> __uint128_t {
    let mut temp: __uint128_t = 0;
    temp = seq.high as __uint128_t;
    temp <<= 64 as ::core::ffi::c_int;
    temp |= seq.low as __uint128_t;
    return temp;
}
#[no_mangle]
pub unsafe extern "C" fn KmerSmaller(mut kmer1: Kmer, mut kmer2: Kmer) -> boolean {
    if kmer1.high < kmer2.high {
        return 1 as boolean;
    } else if kmer1.high == kmer2.high {
        if kmer1.low < kmer2.low {
            return 1 as boolean;
        } else {
            return 0 as boolean;
        }
    } else {
        return 0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn KmerLarger(mut kmer1: Kmer, mut kmer2: Kmer) -> boolean {
    if kmer1.high > kmer2.high {
        return 1 as boolean;
    } else if kmer1.high == kmer2.high {
        if kmer1.low > kmer2.low {
            return 1 as boolean;
        } else {
            return 0 as boolean;
        }
    } else {
        return 0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn KmerEqual(mut kmer1: Kmer, mut kmer2: Kmer) -> boolean {
    if kmer1.high == kmer2.high && kmer1.low == kmer2.low {
        return 1 as boolean;
    } else {
        return 0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn KmerAnd(mut kmer1: Kmer, mut kmer2: Kmer) -> Kmer {
    kmer1.high &= kmer2.high;
    kmer1.low &= kmer2.low;
    return kmer1;
}
#[no_mangle]
pub unsafe extern "C" fn KmerLeftBitMoveBy2(mut word: Kmer) -> Kmer {
    let mut temp: ubyte8 = word.low as ubyte8 >> 62 as ::core::ffi::c_int;
    word.high <<= 2 as ::core::ffi::c_int;
    word.high |= temp as ::core::ffi::c_ulonglong;
    word.low <<= 2 as ::core::ffi::c_int;
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn KmerRightBitMoveBy2(mut word: Kmer) -> Kmer {
    let mut temp: ubyte8 = (word.high as ubyte8 & 0x3 as ubyte8) << 62 as ::core::ffi::c_int;
    word.high >>= 2 as ::core::ffi::c_int;
    word.low >>= 2 as ::core::ffi::c_int;
    word.low |= temp as ::core::ffi::c_ulonglong;
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn KmerPlus(mut prev: Kmer, mut ch: ::core::ffi::c_char) -> Kmer {
    let mut word: Kmer = KmerLeftBitMoveBy2(prev);
    word.low |= ch as ::core::ffi::c_ulonglong;
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn nextKmer(mut prev: Kmer, mut ch: ::core::ffi::c_char) -> Kmer {
    let mut word: Kmer = KmerLeftBitMoveBy2(prev);
    word = KmerAnd(word, WORDFILTER);
    word.low |= ch as ::core::ffi::c_ulonglong;
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn prevKmer(mut next: Kmer, mut ch: ::core::ffi::c_char) -> Kmer {
    let mut word: Kmer = KmerRightBitMoveBy2(next);
    if 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int) < 64 as ::core::ffi::c_int {
        word.low |= ((ch as ubyte8)
            << 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int))
            as ::core::ffi::c_ulonglong;
    } else {
        word.high |= ((ch as ubyte8)
            << 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int)
                - 64 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
    }
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn lastCharInKmer(mut kmer: Kmer) -> ::core::ffi::c_char {
    return (kmer.low & 0x3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn firstCharInKmer(mut kmer: Kmer) -> ::core::ffi::c_char {
    if 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int) < 64 as ::core::ffi::c_int {
        kmer.low >>= 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int);
        return kmer.low as ::core::ffi::c_char;
    } else {
        kmer.high >>= 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int)
            - 64 as ::core::ffi::c_int;
        return kmer.high as ::core::ffi::c_char;
    };
}
#[no_mangle]
pub unsafe extern "C" fn createFilter(mut overlaplen_0: ::core::ffi::c_int) -> Kmer {
    let mut word: Kmer = kmer { high: 0, low: 0 };
    word.low = 0 as ::core::ffi::c_ulonglong;
    word.high = word.low;
    if 2 as ::core::ffi::c_int * overlaplen_0 < 64 as ::core::ffi::c_int {
        word.low = ((1 as ::core::ffi::c_int as ubyte8) << 2 as ::core::ffi::c_int * overlaplen_0)
            .wrapping_sub(1 as ubyte8) as ::core::ffi::c_ulonglong;
    } else {
        word.low = !word.low;
        if 2 as ::core::ffi::c_int * overlaplen_0 > 64 as ::core::ffi::c_int {
            word.high = ((1 as ::core::ffi::c_int as ubyte8)
                << 2 as ::core::ffi::c_int * overlaplen_0 - 64 as ::core::ffi::c_int)
                .wrapping_sub(1 as ubyte8) as ::core::ffi::c_ulonglong;
        }
    }
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn KmerRightBitMove(mut word: Kmer, mut dis: ::core::ffi::c_int) -> Kmer {
    if dis == 0 {
        return word;
    }
    if dis < 64 as ::core::ffi::c_int {
        let mut mask: ubyte8 =
            ((1 as ::core::ffi::c_int as ubyte8) << dis).wrapping_sub(1 as ubyte8);
        let mut temp: ubyte8 = (word.high as ubyte8 & mask) << 64 as ::core::ffi::c_int - dis;
        word.high >>= dis;
        word.low >>= dis;
        word.low |= temp as ::core::ffi::c_ulonglong;
        return word;
    }
    word.high >>= dis - 64 as ::core::ffi::c_int;
    word.low = word.high;
    word.high = 0 as ::core::ffi::c_ulonglong;
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn printKmerSeq(mut fp: *mut FILE, mut kmer: Kmer) {
    let mut i: ::core::ffi::c_int = 0;
    let mut bit1: ::core::ffi::c_int = 0;
    let mut bit2: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_char = 0;
    let mut kmerSeq: [::core::ffi::c_char; 64] = [0; 64];
    bit2 = if overlaplen > 32 as ::core::ffi::c_int {
        32 as ::core::ffi::c_int
    } else {
        overlaplen
    };
    bit1 = if overlaplen > 32 as ::core::ffi::c_int {
        overlaplen - 32 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    i = bit1 - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        ch = (kmer.high & 0x3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
        kmer.high >>= 2 as ::core::ffi::c_int;
        kmerSeq[i as usize] = ch;
        i -= 1;
    }
    i = bit2 - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        ch = (kmer.low & 0x3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
        kmer.low >>= 2 as ::core::ffi::c_int;
        kmerSeq[(i + bit1) as usize] = ch;
        i -= 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < overlaplen {
        fprintf(
            fp,
            b"%c\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"ACTG\0")
                [kmerSeq[i as usize] as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn print_kmer(mut fp: *mut FILE, mut kmer: Kmer, mut c: ::core::ffi::c_char) {
    fprintf(
        fp,
        b"%llx %llx\0" as *const u8 as *const ::core::ffi::c_char,
        kmer.high,
        kmer.low,
    );
    fprintf(
        fp,
        b"%c\0" as *const u8 as *const ::core::ffi::c_char,
        c as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn print_kmer_gz(
    mut fp: *mut gzFile,
    mut kmer: Kmer,
    mut c: ::core::ffi::c_char,
) {
    gzprintf(
        fp as gzFile,
        b"%llx %llx\0" as *const u8 as *const ::core::ffi::c_char,
        kmer.high,
        kmer.low,
    );
    gzprintf(
        fp as gzFile,
        b"%c\0" as *const u8 as *const ::core::ffi::c_char,
        c as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn fastReverseComp(mut seq: Kmer, mut seq_size: ::core::ffi::c_char) -> Kmer {
    seq.low ^= 0xaaaaaaaaaaaaaaaa as ::core::ffi::c_ulonglong;
    seq.low = (seq.low & 0x3333333333333333 as ::core::ffi::c_ulonglong) << 2 as ::core::ffi::c_int
        | (seq.low & 0xcccccccccccccccc as ::core::ffi::c_ulonglong) >> 2 as ::core::ffi::c_int;
    seq.low = (seq.low & 0xf0f0f0f0f0f0f0f as ::core::ffi::c_ulonglong) << 4 as ::core::ffi::c_int
        | (seq.low & 0xf0f0f0f0f0f0f0f0 as ::core::ffi::c_ulonglong) >> 4 as ::core::ffi::c_int;
    seq.low = (seq.low & 0xff00ff00ff00ff as ::core::ffi::c_ulonglong) << 8 as ::core::ffi::c_int
        | (seq.low & 0xff00ff00ff00ff00 as ::core::ffi::c_ulonglong) >> 8 as ::core::ffi::c_int;
    seq.low = (seq.low & 0xffff0000ffff as ::core::ffi::c_ulonglong) << 16 as ::core::ffi::c_int
        | (seq.low & 0xffff0000ffff0000 as ::core::ffi::c_ulonglong) >> 16 as ::core::ffi::c_int;
    seq.low = (seq.low & 0xffffffff as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int
        | (seq.low & 0xffffffff00000000 as ::core::ffi::c_ulonglong) >> 32 as ::core::ffi::c_int;
    if (seq_size as ::core::ffi::c_int) < 32 as ::core::ffi::c_int {
        seq.low >>= 64 as ::core::ffi::c_int
            - ((seq_size as ::core::ffi::c_int) << 1 as ::core::ffi::c_int);
        return seq;
    }
    seq.high ^= 0xaaaaaaaaaaaaaaaa as ::core::ffi::c_ulonglong;
    seq.high = (seq.high & 0x3333333333333333 as ::core::ffi::c_ulonglong)
        << 2 as ::core::ffi::c_int
        | (seq.high & 0xcccccccccccccccc as ::core::ffi::c_ulonglong) >> 2 as ::core::ffi::c_int;
    seq.high = (seq.high & 0xf0f0f0f0f0f0f0f as ::core::ffi::c_ulonglong)
        << 4 as ::core::ffi::c_int
        | (seq.high & 0xf0f0f0f0f0f0f0f0 as ::core::ffi::c_ulonglong) >> 4 as ::core::ffi::c_int;
    seq.high = (seq.high & 0xff00ff00ff00ff as ::core::ffi::c_ulonglong) << 8 as ::core::ffi::c_int
        | (seq.high & 0xff00ff00ff00ff00 as ::core::ffi::c_ulonglong) >> 8 as ::core::ffi::c_int;
    seq.high = (seq.high & 0xffff0000ffff as ::core::ffi::c_ulonglong) << 16 as ::core::ffi::c_int
        | (seq.high & 0xffff0000ffff0000 as ::core::ffi::c_ulonglong) >> 16 as ::core::ffi::c_int;
    seq.high = (seq.high & 0xffffffff as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int
        | (seq.high & 0xffffffff00000000 as ::core::ffi::c_ulonglong) >> 32 as ::core::ffi::c_int;
    let mut temp: ubyte8 = seq.high as ubyte8;
    seq.high = seq.low;
    seq.low = temp as ::core::ffi::c_ulonglong;
    seq = KmerRightBitMove(seq, 128 as ::core::ffi::c_int - ((seq_size as ::core::ffi::c_int) << 1 as ::core::ffi::c_int));
    return seq;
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
