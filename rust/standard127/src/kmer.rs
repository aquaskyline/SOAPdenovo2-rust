use core::ffi::{c_char, c_int, c_ulonglong, c_void};

extern "C" {
    pub type __sFILEX;
    fn fprintf(_: *mut FILE, _: *const c_char, ...) -> c_int;
    fn sprintf(_: *mut c_char, _: *const c_char, ...) -> c_int;
    fn gzprintf(file: gzFile, format: *const c_char, ...) -> c_int;
    static mut overlaplen: c_int;
    static mut WORDFILTER: Kmer;
}

pub type __int64_t = i64;
pub type __darwin_off_t = __int64_t;
pub type fpos_t = __darwin_off_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sbuf { pub _base: *mut u8, pub _size: c_int }
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __sFILE {
    pub _p: *mut u8, pub _r: c_int, pub _w: c_int, pub _flags: i16,
    pub _file: i16, pub _bf: __sbuf, pub _lbfsize: c_int, pub _cookie: *mut c_void,
    pub _close: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    pub _read: Option<unsafe extern "C" fn(*mut c_void, *mut c_char, c_int) -> c_int>,
    pub _seek: Option<unsafe extern "C" fn(*mut c_void, fpos_t, c_int) -> fpos_t>,
    pub _write: Option<unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_int>,
    pub _ub: __sbuf, pub _extra: *mut __sFILEX, pub _ur: c_int, pub _ubuf: [u8; 3],
    pub _nbuf: [u8; 1], pub _lb: __sbuf, pub _blksize: c_int, pub _offset: fpos_t,
}
pub type FILE = __sFILE;
pub type boolean = c_char;
pub type ubyte8 = c_ulonglong;
pub type voidp = *mut c_void;
pub type gzFile = voidp;
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct kmer { pub high1: u64, pub low1: u64, pub high2: u64, pub low2: u64 }
pub type Kmer = kmer;

#[no_mangle]
pub unsafe extern "C" fn PrintKmer(fp: *mut FILE, k: Kmer) {
    fprintf(fp, b"%llx %llx %llx %llx\0".as_ptr() as *const c_char, k.high1, k.low1, k.high2, k.low2);
}
fn parts(k: Kmer) -> [u64; 4] { [k.high1, k.low1, k.high2, k.low2] }
fn from_parts(a: [u64; 4]) -> Kmer { Kmer { high1: a[0], low1: a[1], high2: a[2], low2: a[3] } }
fn compare(a: Kmer, b: Kmer) -> i32 {
    for (x, y) in parts(a).iter().zip(parts(b).iter()) {
        if x < y { return -1; }
        if x > y { return 1; }
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn KmerSmaller(a: Kmer, b: Kmer) -> boolean { (compare(a, b) < 0) as boolean }
#[no_mangle]
pub unsafe extern "C" fn KmerLarger(a: Kmer, b: Kmer) -> boolean { (compare(a, b) > 0) as boolean }
#[no_mangle]
pub unsafe extern "C" fn KmerEqual(a: Kmer, b: Kmer) -> boolean { (compare(a, b) == 0) as boolean }
#[no_mangle]
pub unsafe extern "C" fn KmerAnd(mut a: Kmer, b: Kmer) -> Kmer {
    a.high1 &= b.high1; a.low1 &= b.low1; a.high2 &= b.high2; a.low2 &= b.low2; a
}
#[no_mangle]
pub unsafe extern "C" fn KmerLeftBitMoveBy2(mut w: Kmer) -> Kmer {
    w.high1 = (w.high1 << 2) | (w.low1 >> 62);
    w.low1 = (w.low1 << 2) | (w.high2 >> 62);
    w.high2 = (w.high2 << 2) | (w.low2 >> 62);
    w.low2 <<= 2; w
}
#[no_mangle]
pub unsafe extern "C" fn KmerRightBitMoveBy2(mut w: Kmer) -> Kmer {
    w.low2 = (w.low2 >> 2) | ((w.high2 & 3) << 62);
    w.high2 = (w.high2 >> 2) | ((w.low1 & 3) << 62);
    w.low1 = (w.low1 >> 2) | ((w.high1 & 3) << 62);
    w.high1 >>= 2; w
}
#[no_mangle]
pub unsafe extern "C" fn KmerPlus(prev: Kmer, ch: c_char) -> Kmer {
    let mut w = KmerLeftBitMoveBy2(prev); w.low2 |= ch as u64; w
}
#[no_mangle]
pub unsafe extern "C" fn nextKmer(prev: Kmer, ch: c_char) -> Kmer {
    let mut w = KmerAnd(KmerLeftBitMoveBy2(prev), WORDFILTER); w.low2 |= ch as u64; w
}
#[no_mangle]
pub unsafe extern "C" fn prevKmer(next: Kmer, ch: c_char) -> Kmer {
    let mut w = KmerRightBitMoveBy2(next);
    let shift = 2 * (overlaplen - 1);
    if overlaplen <= 32 { w.low2 |= (ch as u64) << shift; }
    else if overlaplen <= 64 { w.high2 |= (ch as u64) << (shift - 64); }
    else if overlaplen <= 96 { w.low1 |= (ch as u64) << (shift - 128); }
    else if overlaplen <= 128 { w.high1 |= (ch as u64) << (shift - 192); }
    w
}
#[no_mangle]
pub unsafe extern "C" fn lastCharInKmer(k: Kmer) -> c_char { (k.low2 & 3) as c_char }
#[no_mangle]
pub unsafe extern "C" fn firstCharInKmer(k: Kmer) -> c_char {
    let shift = 2 * (overlaplen - 1);
    if overlaplen <= 32 { (k.low2 >> shift) as c_char }
    else if overlaplen <= 64 { (k.high2 >> (shift - 64)) as c_char }
    else if overlaplen <= 96 { (k.low1 >> (shift - 128)) as c_char }
    else if overlaplen <= 128 { (k.high1 >> (shift - 192)) as c_char }
    else { 0 }
}
#[no_mangle]
pub unsafe extern "C" fn createFilter(n: c_int) -> Kmer {
    let mut w = Kmer::default();
    if n <= 31 { w.low2 = (1u64 << (2 * n)).wrapping_sub(1); }
    else if n <= 63 { w.low2 = u64::MAX; w.high2 = (1u64 << (2 * n - 64)).wrapping_sub(1); }
    else if n <= 95 { w.low2 = u64::MAX; w.high2 = u64::MAX; w.low1 = (1u64 << (2 * n - 128)).wrapping_sub(1); }
    else if n <= 127 { w.low2 = u64::MAX; w.high2 = u64::MAX; w.low1 = u64::MAX; w.high1 = (1u64 << (2 * n - 192)).wrapping_sub(1); }
    w
}
#[no_mangle]
pub unsafe extern "C" fn KmerRightBitMove(mut w: Kmer, dis: c_int) -> Kmer {
    if dis == 0 { return w; }
    if dis < 64 {
        let mask = (1u64 << dis).wrapping_sub(1);
        w.low2 = (w.low2 >> dis) | ((w.high2 & mask) << (64 - dis));
        w.high2 = (w.high2 >> dis) | ((w.low1 & mask) << (64 - dis));
        w.low1 = (w.low1 >> dis) | ((w.high1 & mask) << (64 - dis));
        w.high1 >>= dis;
    } else if dis < 128 {
        let mask = (1u64 << (dis - 64)).wrapping_sub(1);
        w.low2 = (w.high2 >> (dis - 64)) | ((w.low1 & mask) << (128 - dis));
        w.high2 = (w.low1 >> (dis - 64)) | ((w.high1 & mask) << (128 - dis));
        w.low1 = w.high1 >> (dis - 64); w.high1 = 0;
    } else if dis < 192 {
        let mask = (1u64 << (dis - 128)).wrapping_sub(1);
        w.low2 = (w.low1 >> (dis - 128)) | ((w.high1 & mask) << (192 - dis));
        w.high2 = w.high1 >> (dis - 128); w.high1 = 0; w.low1 = 0;
    } else if dis < 256 {
        w.low2 = w.high1 >> (dis - 192); w.high1 = 0; w.low1 = 0; w.high2 = 0;
    }
    w
}
#[no_mangle]
pub unsafe extern "C" fn printKmerSeq(fp: *mut FILE, k: Kmer) {
    let a = parts(k);
    let bits = [overlaplen.saturating_sub(96).min(32), overlaplen.saturating_sub(64).min(32), overlaplen.saturating_sub(32).min(32), overlaplen.min(32)];
    let mut sequence = [0u8; 128];
    let mut start = 0;
    for (word, count) in a.iter().zip(bits) {
        for i in (0..count.max(0) as usize).rev() {
            sequence[start + i] = ((word >> (2 * (count as usize - 1 - i))) & 3) as u8;
        }
        start += count.max(0) as usize;
    }
    for base in sequence.iter().take(overlaplen as usize) {
        fprintf(fp, b"%c\0".as_ptr() as *const c_char, b"ACTG"[*base as usize] as c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn print_kmer(fp: *mut FILE, k: Kmer, c: c_char) {
    PrintKmer(fp, k); fprintf(fp, b"%c\0".as_ptr() as *const c_char, c as c_int);
}
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn print_kmer_gz(fp: *mut gzFile, k: Kmer, c: c_char) {
    let mut text = [0 as c_char; 96];
    sprintf(text.as_mut_ptr(), b"%llx %llx %llx %llx%c\0".as_ptr() as *const c_char, k.high1, k.low1, k.high2, k.low2, c as c_int);
    gzprintf(fp as gzFile, b"%s\0".as_ptr() as *const c_char, text.as_ptr());
}
fn reverse_word(w: u64) -> u64 { (w ^ 0xaaaaaaaaaaaaaaaa).reverse_bits() }
unsafe fn fastReverseComp(seq: Kmer, size: c_char) -> Kmer {
    let n = size as usize;
    let input = parts(seq);
    let mut output = [0u64; 4];
    for i in 0..n {
        let source = 2 * i;
        let base = (input[3 - source / 64] >> (source % 64)) & 3;
        let target = 2 * (n - 1 - i);
        output[3 - target / 64] |= ((base + 2) & 3) << (target % 64);
    }
    from_parts(output)
}
#[no_mangle]
pub unsafe extern "C" fn reverseComplementVerbose(word: Kmer, overlap: c_int) -> Kmer { fastReverseComp(word, overlap as c_char) }
#[no_mangle]
pub unsafe extern "C" fn reverseComplement(word: Kmer, overlap: c_int) -> Kmer { fastReverseComp(word, overlap as c_char) }
