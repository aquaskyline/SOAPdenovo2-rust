use ::c2rust_bitfields;
extern "C" {
    static mut overlaplen: ::core::ffi::c_int;
    static mut WORDFILTER: Kmer;
}
pub type Kmer = ::core::ffi::c_ulonglong;
pub type NODE = node;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct node {
    pub kmer: Kmer,
    pub links: ::core::ffi::c_uchar,
    pub linksB: ::core::ffi::c_uchar,
    pub cvg: ::core::ffi::c_uchar,
    #[bitfield(name = "linear", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "deleted", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    #[bitfield(name = "mark", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    pub linear_deleted_mark: [u8; 1],
    pub to_end: ::core::ffi::c_uint,
    pub left: *mut node,
    pub right: *mut node,
}
static mut filter_array: [::core::ffi::c_uchar; 8] = [
    1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ((1 as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int)
        << 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar,
    ((1 as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int)
        << 2 as ::core::ffi::c_int) as ::core::ffi::c_uchar,
    ((1 as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int)
        << 3 as ::core::ffi::c_int) as ::core::ffi::c_uchar,
    ((1 as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int)
        << 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar,
    ((1 as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int)
        << 5 as ::core::ffi::c_int) as ::core::ffi::c_uchar,
    ((1 as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int)
        << 6 as ::core::ffi::c_int) as ::core::ffi::c_uchar,
    ((1 as ::core::ffi::c_int as ::core::ffi::c_uchar as ::core::ffi::c_int)
        << 7 as ::core::ffi::c_int) as ::core::ffi::c_uchar,
];
#[no_mangle]
pub unsafe extern "C" fn link2next(mut node: *mut NODE, mut ch: ::core::ffi::c_char) {
    if (*node).links as ::core::ffi::c_int
        & filter_array[ch as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        != 0
    {
        (*node).linksB = ((*node).linksB as ::core::ffi::c_int
            | filter_array[ch as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    } else {
        (*node).links = ((*node).links as ::core::ffi::c_int
            | filter_array[ch as ::core::ffi::c_int as usize] as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    };
}
#[no_mangle]
pub unsafe extern "C" fn check_linkB2next(
    mut node: *mut NODE,
    mut ch: ::core::ffi::c_char,
) -> ::core::ffi::c_uchar {
    return (filter_array[ch as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        & (*node).linksB as ::core::ffi::c_int) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn check_link2next(
    mut node: *mut NODE,
    mut ch: ::core::ffi::c_char,
) -> ::core::ffi::c_uchar {
    return (filter_array[ch as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        & (*node).links as ::core::ffi::c_int) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn unlink2next(mut node: *mut NODE, mut ch: ::core::ffi::c_char) {
    (*node).links = ((*node).links as ::core::ffi::c_int
        & !(filter_array[ch as ::core::ffi::c_int as usize] as ::core::ffi::c_int))
        as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn link2prev(mut node: *mut NODE, mut ch: ::core::ffi::c_char) {
    if (*node).links as ::core::ffi::c_int
        & filter_array[(ch as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as usize]
            as ::core::ffi::c_int
        != 0
    {
        (*node).linksB = ((*node).linksB as ::core::ffi::c_int
            | filter_array[(ch as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    } else {
        (*node).links = ((*node).links as ::core::ffi::c_int
            | filter_array[(ch as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as usize]
                as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    };
}
#[no_mangle]
pub unsafe extern "C" fn check_linkB2prev(
    mut node: *mut NODE,
    mut ch: ::core::ffi::c_char,
) -> ::core::ffi::c_uchar {
    return (filter_array[(ch as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as usize]
        as ::core::ffi::c_int
        & (*node).linksB as ::core::ffi::c_int) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn check_link2prev(
    mut node: *mut NODE,
    mut ch: ::core::ffi::c_char,
) -> ::core::ffi::c_uchar {
    return (filter_array[(ch as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as usize]
        as ::core::ffi::c_int
        & (*node).links as ::core::ffi::c_int) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn unlink2prev(mut node: *mut NODE, mut ch: ::core::ffi::c_char) {
    (*node).links = ((*node).links as ::core::ffi::c_int
        & !(filter_array[(ch as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as usize]
            as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn count_link2next(mut node: *mut NODE) -> ::core::ffi::c_int {
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_uchar = (*node).links;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        num += ch as ::core::ffi::c_int & 0x1 as ::core::ffi::c_int;
        ch = (ch as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        i += 1;
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn count_link2nextB(mut node: *mut NODE) -> ::core::ffi::c_int {
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_uchar = (*node).linksB;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        num += ch as ::core::ffi::c_int & 0x1 as ::core::ffi::c_int;
        ch = (ch as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        i += 1;
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn count_link2prevB(mut node: *mut NODE) -> ::core::ffi::c_int {
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_uchar = (*node).linksB;
    ch = (ch as ::core::ffi::c_int >> 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        num += ch as ::core::ffi::c_int & 0x1 as ::core::ffi::c_int;
        ch = (ch as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        i += 1;
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn count_link2prev(mut node: *mut NODE) -> ::core::ffi::c_int {
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_uchar = (*node).links;
    ch = (ch as ::core::ffi::c_int >> 4 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        num += ch as ::core::ffi::c_int & 0x1 as ::core::ffi::c_int;
        ch = (ch as ::core::ffi::c_int >> 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
        i += 1;
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn KmerPlus(mut prev: Kmer, mut ch: ::core::ffi::c_char) -> Kmer {
    let mut word: Kmer = prev;
    word <<= 2 as ::core::ffi::c_int;
    word = word.wrapping_add(ch as Kmer);
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn nextKmer(mut prev: Kmer, mut ch: ::core::ffi::c_char) -> Kmer {
    let mut word: Kmer = prev;
    word <<= 2 as ::core::ffi::c_int;
    word &= WORDFILTER;
    word = word.wrapping_add(ch as Kmer);
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn prevKmer(mut next: Kmer, mut ch: ::core::ffi::c_char) -> Kmer {
    let mut word: Kmer = next;
    word >>= 2 as ::core::ffi::c_int;
    word = word.wrapping_add(
        (ch as Kmer) << 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int),
    );
    return word;
}
#[no_mangle]
pub unsafe extern "C" fn firstCharInKmer(mut kmer: Kmer) -> ::core::ffi::c_char {
    return (kmer >> 2 as ::core::ffi::c_int * (overlaplen - 1 as ::core::ffi::c_int))
        as ::core::ffi::c_char;
}
