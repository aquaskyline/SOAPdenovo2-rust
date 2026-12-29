use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sqrt(_: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__count: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn abort() -> !;
}
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
pub type __darwin_off_t = __int64_t;
pub type size_t = __darwin_size_t;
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
pub type ubyte4 = ::core::ffi::c_uint;
pub type ubyte2 = ::core::ffi::c_ushort;
pub type ubyte = ::core::ffi::c_uchar;
pub type byte8 = ::core::ffi::c_longlong;
pub type Kmer = ::core::ffi::c_ulonglong;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct kmer_st {
    pub seq: Kmer,
    pub l_links: ubyte4,
    #[bitfield(name = "r_links", ty = "ubyte4", bits = "0..=23")]
    #[bitfield(name = "linear", ty = "ubyte4", bits = "24..=24")]
    #[bitfield(name = "deleted", ty = "ubyte4", bits = "25..=25")]
    #[bitfield(name = "checked", ty = "ubyte4", bits = "26..=26")]
    #[bitfield(name = "single", ty = "ubyte4", bits = "27..=27")]
    #[bitfield(name = "twin", ty = "ubyte4", bits = "28..=29")]
    #[bitfield(name = "inEdge", ty = "ubyte4", bits = "30..=31")]
    pub r_links_linear_deleted_checked_single_twin_inEdge: [u8; 4],
}
pub type kmer_t = kmer_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmerSet_st {
    pub array: *mut kmer_t,
    pub flags: *mut ubyte4,
    pub size: ubyte8,
    pub count: ubyte8,
    pub max: ubyte8,
    pub load_factor: ::core::ffi::c_double,
    pub iter_ptr: ubyte8,
    pub searchCnt: ubyte8,
    pub foundCnt: ubyte8,
    pub delCnt: ubyte8,
    pub searchSpcSeedCnt: ubyte8,
    pub getSpcSeedCnt: ubyte8,
    pub levelGet: [ubyte8; 3],
}
pub type KmerSet = kmerSet_st;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct spaced_base {
    #[bitfield(name = "spaced_bases", ty = "ubyte2", bits = "0..=13")]
    pub spaced_bases: [u8; 2],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 6],
    pub large_kmer: *mut kmer_t,
    pub next: *mut spaced_base,
}
pub type spcBase = spaced_base;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct spaced_kmer {
    pub seq: Kmer,
    pub start: *mut spaced_base,
    pub spaced_base_num: ubyte4,
}
pub type spcKmer = spaced_kmer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct spaced_kmer_set {
    pub array: *mut spcKmer,
    pub flags: *mut ubyte4,
    pub size: ubyte8,
    pub count: ubyte8,
    pub max: ubyte8,
    pub load_factor: ::core::ffi::c_double,
}
pub type spcKmerSet = spaced_kmer_set;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MAX_KMER_COV: ::core::ffi::c_int = 63 as ::core::ffi::c_int;
pub const EDGE_BIT_SIZE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const EDGE_XOR_MASK: ::core::ffi::c_uint = 0x3f as ::core::ffi::c_uint;
static mut empty_kmer: kmer_t = kmer_st {
    seq: 0,
    l_links: 0,
    r_links_linear_deleted_checked_single_twin_inEdge: [0; 4],
};
#[inline]
unsafe extern "C" fn update_kmer(mut mer: *mut kmer_t, mut left: ubyte, mut right: ubyte) {
    let mut cov: ubyte4 = 0;
    if (left as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
        cov = ((*mer).l_links as ::core::ffi::c_uint >> left as ::core::ffi::c_int * EDGE_BIT_SIZE
            & EDGE_XOR_MASK) as ubyte4;
        if cov < MAX_KMER_COV as ubyte4 {
            (*mer).l_links = ((*mer).l_links as ::core::ffi::c_uint
                & !(EDGE_XOR_MASK << left as ::core::ffi::c_int * EDGE_BIT_SIZE)
                | ((cov as ::core::ffi::c_uint).wrapping_add(1 as ::core::ffi::c_uint)
                    & EDGE_XOR_MASK)
                    << left as ::core::ffi::c_int * EDGE_BIT_SIZE)
                as ubyte4;
        }
    }
    if (right as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
        cov = (((*mer).r_links() as ::core::ffi::c_int
            >> right as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
            & EDGE_XOR_MASK) as ubyte4;
        if cov < MAX_KMER_COV as ubyte4 {
            (*mer).set_r_links(
                ((*mer).r_links() & !(EDGE_XOR_MASK << right as ::core::ffi::c_int * EDGE_BIT_SIZE)
                    | ((cov as ::core::ffi::c_uint).wrapping_add(1 as ::core::ffi::c_uint)
                        & EDGE_XOR_MASK)
                        << right as ::core::ffi::c_int * EDGE_BIT_SIZE) as ubyte4
                    as ubyte4,
            );
        }
    }
}
#[inline]
unsafe extern "C" fn set_new_kmer(
    mut mer: *mut kmer_t,
    mut seq: ubyte8,
    mut left: ubyte,
    mut right: ubyte,
) {
    *mer = empty_kmer;
    (*mer).seq = seq as Kmer;
    if (left as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
        (*mer).l_links = ((*mer).l_links as ::core::ffi::c_uint
            & !(EDGE_XOR_MASK << left as ::core::ffi::c_int * EDGE_BIT_SIZE)
            | (1 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                << left as ::core::ffi::c_int * EDGE_BIT_SIZE) as ubyte4;
    }
    if (right as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
        (*mer).set_r_links(
            ((*mer).r_links() & !(EDGE_XOR_MASK << right as ::core::ffi::c_int * EDGE_BIT_SIZE)
                | (1 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                    << right as ::core::ffi::c_int * EDGE_BIT_SIZE) as ubyte4 as ubyte4,
        );
    }
}
#[inline]
unsafe extern "C" fn is_prime_kh(mut num: ubyte8) -> ::core::ffi::c_int {
    let mut i: ubyte8 = 0;
    let mut max: ubyte8 = 0;
    if num < 4 as ubyte8 {
        return 1 as ::core::ffi::c_int;
    }
    if num.wrapping_rem(2 as ubyte8) == 0 as ubyte8 {
        return 0 as ::core::ffi::c_int;
    }
    max = sqrt(num as ::core::ffi::c_float as ::core::ffi::c_double) as ubyte8;
    i = 3 as ubyte8;
    while i < max {
        if num.wrapping_rem(i) == 0 as ubyte8 {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(2 as ubyte8);
    }
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn find_next_prime_kh(mut num: ubyte8) -> ubyte8 {
    if num.wrapping_rem(2 as ubyte8) == 0 as ubyte8 {
        num = num.wrapping_add(1);
    }
    loop {
        if is_prime_kh(num) != 0 {
            return num;
        }
        num = num.wrapping_add(2 as ubyte8);
    }
}
#[no_mangle]
pub unsafe extern "C" fn init_kmerset(
    mut init_size: ubyte8,
    mut load_factor: ::core::ffi::c_float,
) -> *mut KmerSet {
    let mut set: *mut KmerSet = ::core::ptr::null_mut::<KmerSet>();
    if init_size < 3 as ubyte8 {
        init_size = 3 as ubyte8;
    } else {
        init_size = find_next_prime_kh(init_size);
    }
    set = malloc(::core::mem::size_of::<KmerSet>() as size_t) as *mut KmerSet;
    (*set).size = init_size;
    (*set).count = 0 as ubyte8;
    (*set).searchCnt = 0 as ubyte8;
    (*set).foundCnt = 0 as ubyte8;
    (*set).delCnt = 0 as ubyte8;
    (*set).searchSpcSeedCnt = 0 as ubyte8;
    (*set).getSpcSeedCnt = 0 as ubyte8;
    (*set).levelGet[0 as ::core::ffi::c_int as usize] = 0 as ubyte8;
    (*set).levelGet[1 as ::core::ffi::c_int as usize] = 0 as ubyte8;
    (*set).levelGet[2 as ::core::ffi::c_int as usize] = 0 as ubyte8;
    (*set).max = ((*set).size as ::core::ffi::c_float * load_factor) as ubyte8;
    if load_factor <= 0 as ::core::ffi::c_int as ::core::ffi::c_float {
        load_factor = 0.25f32;
    } else if load_factor >= 1 as ::core::ffi::c_int as ::core::ffi::c_float {
        load_factor = 0.75f32;
    }
    (*set).load_factor = load_factor as ::core::ffi::c_double;
    (*set).iter_ptr = 0 as ubyte8;
    (*set).array = calloc(
        (*set).size as size_t,
        ::core::mem::size_of::<kmer_t>() as size_t,
    ) as *mut kmer_t;
    (*set).flags = malloc(
        (*set)
            .size
            .wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    ) as *mut ubyte4;
    memset(
        (*set).flags as *mut ::core::ffi::c_void,
        0x55 as ::core::ffi::c_int,
        (*set)
            .size
            .wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    );
    return set;
}
#[no_mangle]
pub unsafe extern "C" fn search_kmerset(
    mut set: *mut KmerSet,
    mut seq: ubyte8,
    mut rs: *mut *mut kmer_t,
) -> ::core::ffi::c_int {
    let mut hc: ubyte8 = 0;
    hc = seq.wrapping_rem((*set).size);
    loop {
        if *(*set)
            .flags
            .offset((hc >> 4 as ::core::ffi::c_int) as isize)
            >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4
            != 0
        {
            return 0 as ::core::ffi::c_int;
        } else if (*(*set).array.offset(hc as isize)).seq == seq {
            *rs = (*set).array.offset(hc as isize);
            return 1 as ::core::ffi::c_int;
        }
        hc = hc.wrapping_add(1);
        if hc == (*set).size {
            hc = 0 as ubyte8;
        }
    }
}
#[inline]
unsafe extern "C" fn encap_kmerset(mut set: *mut KmerSet, mut num: ubyte8) {
    let mut flags: *mut ubyte4 = ::core::ptr::null_mut::<ubyte4>();
    let mut f: *mut ubyte4 = ::core::ptr::null_mut::<ubyte4>();
    let mut i: ubyte8 = 0;
    let mut n: ubyte8 = 0;
    let mut size: ubyte8 = 0;
    let mut hc: ubyte8 = 0;
    let mut key: kmer_t = kmer_st {
        seq: 0,
        l_links: 0,
        r_links_linear_deleted_checked_single_twin_inEdge: [0; 4],
    };
    let mut tmp: kmer_t = kmer_st {
        seq: 0,
        l_links: 0,
        r_links_linear_deleted_checked_single_twin_inEdge: [0; 4],
    };
    if (*set).count.wrapping_add(num) <= (*set).max {
        return;
    }
    n = (*set).size;
    loop {
        if n < 0xfffffff as ubyte8 {
            n <<= 1 as ::core::ffi::c_int;
        } else {
            n = n.wrapping_add(0xffffff as ubyte8);
        }
        n = find_next_prime_kh(n);
        if !(n as ::core::ffi::c_double * (*set).load_factor
            < (*set).count.wrapping_add(num) as ::core::ffi::c_double)
        {
            break;
        }
    }
    (*set).array = realloc(
        (*set).array as *mut ::core::ffi::c_void,
        n.wrapping_mul(::core::mem::size_of::<kmer_t>() as ubyte8) as size_t,
    ) as *mut kmer_t;
    if (*set).array.is_null() {
        fprintf(
            __stderrp,
            b"-- Out of memory --\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        abort();
    }
    flags = malloc(
        n.wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    ) as *mut ubyte4;
    memset(
        flags as *mut ::core::ffi::c_void,
        0x55 as ::core::ffi::c_int,
        n.wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    );
    size = (*set).size;
    (*set).size = n;
    (*set).max = (n as ::core::ffi::c_double * (*set).load_factor) as ubyte8;
    f = (*set).flags;
    (*set).flags = flags;
    flags = f;
    i = 0 as ubyte8;
    while i < size {
        if !(*flags.offset((i >> 4 as ::core::ffi::c_int) as isize)
            >> ((i & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x3 as ubyte4
            != 0)
        {
            key = *(*set).array.offset(i as isize);
            let ref mut fresh6 = *flags.offset((i >> 4 as ::core::ffi::c_int) as isize);
            *fresh6 |=
                (0x2 as ::core::ffi::c_uint) << ((i & 0xf as ubyte8) << 1 as ::core::ffi::c_int);
            loop {
                hc = (key.seq as ubyte8).wrapping_rem((*set).size);
                while *(*set)
                    .flags
                    .offset((hc >> 4 as ::core::ffi::c_int) as isize)
                    >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                    & 0x1 as ubyte4
                    == 0
                {
                    hc = hc.wrapping_add(1);
                    if hc == (*set).size {
                        hc = 0 as ubyte8;
                    }
                }
                let ref mut fresh7 = *(*set)
                    .flags
                    .offset((hc >> 4 as ::core::ffi::c_int) as isize);
                *fresh7 &= !((0x1 as ::core::ffi::c_uint)
                    << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int));
                if hc < size
                    && *flags.offset((hc >> 4 as ::core::ffi::c_int) as isize)
                        >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                        & 0x3 as ubyte4
                        == 0
                {
                    tmp = key;
                    key = *(*set).array.offset(hc as isize);
                    *(*set).array.offset(hc as isize) = tmp;
                    let ref mut fresh8 = *flags.offset((hc >> 4 as ::core::ffi::c_int) as isize);
                    *fresh8 |= (0x2 as ::core::ffi::c_uint)
                        << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int);
                } else {
                    *(*set).array.offset(hc as isize) = key;
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    free(flags as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn put_kmerset(
    mut set: *mut KmerSet,
    mut seq: ubyte8,
    mut left: ubyte,
    mut right: ubyte,
    mut kmer_p: *mut *mut kmer_t,
) -> ::core::ffi::c_int {
    let mut hc: ubyte8 = 0;
    encap_kmerset(set, 1 as ubyte8);
    hc = seq.wrapping_rem((*set).size);
    loop {
        if *(*set)
            .flags
            .offset((hc >> 4 as ::core::ffi::c_int) as isize)
            >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4
            != 0
        {
            let ref mut fresh4 = *(*set)
                .flags
                .offset((hc >> 4 as ::core::ffi::c_int) as isize);
            *fresh4 &= !((0x1 as ::core::ffi::c_uint)
                << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int));
            set_new_kmer((*set).array.offset(hc as isize), seq, left, right);
            (*set).count = (*set).count.wrapping_add(1);
            *kmer_p = (*set).array.offset(hc as isize);
            return 0 as ::core::ffi::c_int;
        } else if (*(*set).array.offset(hc as isize)).seq == seq {
            update_kmer((*set).array.offset(hc as isize), left, right);
            let ref mut fresh5 = *(*set).array.offset(hc as isize);
            (*fresh5).set_single(0 as ubyte4 as ubyte4);
            *kmer_p = (*set).array.offset(hc as isize);
            return 1 as ::core::ffi::c_int;
        }
        hc = hc.wrapping_add(1);
        if hc == (*set).size {
            hc = 0 as ubyte8;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn count_kmerset(mut set: *mut KmerSet) -> byte8 {
    return (*set).count as byte8;
}
#[no_mangle]
pub unsafe extern "C" fn free_kmerset(mut set: *mut KmerSet) {
    free((*set).array as *mut ::core::ffi::c_void);
    free((*set).flags as *mut ::core::ffi::c_void);
    free(set as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn free_Sets(mut sets: *mut *mut KmerSet, mut num: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < num {
        free_kmerset(*sets.offset(i as isize));
        i += 1;
    }
    free(sets as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn count_branch2prev(mut node: *mut kmer_t) -> ::core::ffi::c_int {
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        if (*node).l_links as ::core::ffi::c_uint >> i * EDGE_BIT_SIZE & EDGE_XOR_MASK
            > 0 as ::core::ffi::c_uint
        {
            num += 1;
        }
        i += 1;
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn count_branch2next(mut node: *mut kmer_t) -> ::core::ffi::c_int {
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        if ((*node).r_links() as ::core::ffi::c_int >> i * EDGE_BIT_SIZE) as ::core::ffi::c_uint
            & EDGE_XOR_MASK
            > 0 as ::core::ffi::c_uint
        {
            num += 1;
        }
        i += 1;
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn dislink2prevUncertain(
    mut node: *mut kmer_t,
    mut ch: ::core::ffi::c_char,
    mut smaller: boolean,
) {
    if smaller != 0 {
        (*node).l_links = ((*node).l_links as ::core::ffi::c_uint
            & !(EDGE_XOR_MASK << ch as ::core::ffi::c_int * EDGE_BIT_SIZE)
            | (0 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                << ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ubyte4;
    } else {
        (*node).set_r_links(
            ((*node).r_links()
                & !(EDGE_XOR_MASK
                    << (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char
                        as ::core::ffi::c_int
                        * EDGE_BIT_SIZE)
                | (0 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                    << (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char
                        as ::core::ffi::c_int
                        * EDGE_BIT_SIZE) as ubyte4 as ubyte4,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn dislink2nextUncertain(
    mut node: *mut kmer_t,
    mut ch: ::core::ffi::c_char,
    mut smaller: boolean,
) {
    if smaller != 0 {
        (*node).set_r_links(
            ((*node).r_links() & !(EDGE_XOR_MASK << ch as ::core::ffi::c_int * EDGE_BIT_SIZE)
                | (0 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                    << ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ubyte4 as ubyte4,
        );
    } else {
        (*node).l_links = ((*node).l_links as ::core::ffi::c_uint
            & !(EDGE_XOR_MASK
                << (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char
                    as ::core::ffi::c_int
                    * EDGE_BIT_SIZE)
            | (0 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                << (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char
                    as ::core::ffi::c_int
                    * EDGE_BIT_SIZE) as ubyte4;
    };
}
static mut empty_spckmer: spcKmer = spaced_kmer {
    seq: 0 as Kmer,
    start: ::core::ptr::null::<spaced_base>() as *mut spaced_base,
    spaced_base_num: 1 as ubyte4,
};
#[inline]
unsafe extern "C" fn update_spckmer(
    mut mer: *mut spcKmer,
    mut s_bases: ubyte2,
    mut node: *mut kmer_t,
) -> ::core::ffi::c_int {
    let mut tmpBase: *mut spcBase = (*mer).start as *mut spcBase;
    let mut newSpcBase: *mut spcBase = ::core::ptr::null_mut::<spcBase>();
    newSpcBase = malloc(::core::mem::size_of::<spcBase>() as size_t) as *mut spcBase;
    (*newSpcBase).set_spaced_bases(s_bases as ubyte2);
    (*newSpcBase).large_kmer = node;
    (*newSpcBase).next = (*tmpBase).next;
    (*tmpBase).next = newSpcBase as *mut spaced_base;
    (*mer).spaced_base_num = (*mer).spaced_base_num.wrapping_add(1);
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn set_new_spckmer(
    mut mer: *mut spcKmer,
    mut spc_kmer: Kmer,
    mut s_bases: ubyte2,
    mut node: *mut kmer_t,
) {
    *mer = empty_spckmer;
    (*mer).seq = spc_kmer;
    let mut newSpcBase: *mut spcBase = ::core::ptr::null_mut::<spcBase>();
    newSpcBase = malloc(::core::mem::size_of::<spcBase>() as size_t) as *mut spcBase;
    (*newSpcBase).set_spaced_bases(s_bases as ubyte2);
    (*newSpcBase).large_kmer = node;
    (*newSpcBase).next = ::core::ptr::null_mut::<spaced_base>();
    (*mer).start = newSpcBase as *mut spaced_base;
}
#[no_mangle]
pub unsafe extern "C" fn init_spckmerset(
    mut init_size: ubyte8,
    mut load_factor: ::core::ffi::c_float,
) -> *mut spcKmerSet {
    let mut set: *mut spcKmerSet = ::core::ptr::null_mut::<spcKmerSet>();
    if init_size < 3 as ubyte8 {
        init_size = 3 as ubyte8;
    } else {
        init_size = find_next_prime_kh(init_size);
    }
    set = malloc(::core::mem::size_of::<spcKmerSet>() as size_t) as *mut spcKmerSet;
    (*set).size = init_size;
    (*set).count = 0 as ubyte8;
    (*set).max = ((*set).size as ::core::ffi::c_float * load_factor) as ubyte8;
    if load_factor <= 0 as ::core::ffi::c_int as ::core::ffi::c_float {
        load_factor = 0.25f32;
    } else if load_factor >= 1 as ::core::ffi::c_int as ::core::ffi::c_float {
        load_factor = 0.75f32;
    }
    (*set).load_factor = load_factor as ::core::ffi::c_double;
    (*set).array = calloc(
        (*set).size as size_t,
        ::core::mem::size_of::<spcKmer>() as size_t,
    ) as *mut spcKmer;
    (*set).flags = malloc(
        (*set)
            .size
            .wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    ) as *mut ubyte4;
    memset(
        (*set).flags as *mut ::core::ffi::c_void,
        0x55 as ::core::ffi::c_int,
        (*set)
            .size
            .wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    );
    return set;
}
#[no_mangle]
pub unsafe extern "C" fn search_spckmerset(
    mut set: *mut spcKmerSet,
    mut seq: ubyte8,
    mut rs: *mut *mut spcKmer,
) -> ::core::ffi::c_int {
    let mut hc: ubyte8 = 0;
    hc = seq.wrapping_rem((*set).size);
    loop {
        if *(*set)
            .flags
            .offset((hc >> 4 as ::core::ffi::c_int) as isize)
            >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4
            != 0
        {
            return 0 as ::core::ffi::c_int;
        } else if (*(*set).array.offset(hc as isize)).seq == seq {
            *rs = (*set).array.offset(hc as isize);
            return 1 as ::core::ffi::c_int;
        }
        hc = hc.wrapping_add(1);
        if hc == (*set).size {
            hc = 0 as ubyte8;
        }
    }
}
#[inline]
unsafe extern "C" fn encap_spckmerset(mut set: *mut spcKmerSet, mut num: ubyte8) {
    let mut flags: *mut ubyte4 = ::core::ptr::null_mut::<ubyte4>();
    let mut f: *mut ubyte4 = ::core::ptr::null_mut::<ubyte4>();
    let mut i: ubyte8 = 0;
    let mut n: ubyte8 = 0;
    let mut size: ubyte8 = 0;
    let mut hc: ubyte8 = 0;
    let mut key: spcKmer = spaced_kmer {
        seq: 0,
        start: ::core::ptr::null_mut::<spaced_base>(),
        spaced_base_num: 0,
    };
    let mut tmp: spcKmer = spaced_kmer {
        seq: 0,
        start: ::core::ptr::null_mut::<spaced_base>(),
        spaced_base_num: 0,
    };
    if (*set).count.wrapping_add(num) <= (*set).max {
        return;
    }
    n = (*set).size;
    loop {
        if n < 0xfffffff as ubyte8 {
            n <<= 1 as ::core::ffi::c_int;
        } else {
            n = n.wrapping_add(0xffffff as ubyte8);
        }
        n = find_next_prime_kh(n);
        if !(n as ::core::ffi::c_double * (*set).load_factor
            < (*set).count.wrapping_add(num) as ::core::ffi::c_double)
        {
            break;
        }
    }
    (*set).array = realloc(
        (*set).array as *mut ::core::ffi::c_void,
        n.wrapping_mul(::core::mem::size_of::<spcKmer>() as ubyte8) as size_t,
    ) as *mut spcKmer;
    if (*set).array.is_null() {
        fprintf(
            __stderrp,
            b"-- Out of memory --\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        abort();
    }
    flags = malloc(
        n.wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    ) as *mut ubyte4;
    memset(
        flags as *mut ::core::ffi::c_void,
        0x55 as ::core::ffi::c_int,
        n.wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    );
    size = (*set).size;
    (*set).size = n;
    (*set).max = (n as ::core::ffi::c_double * (*set).load_factor) as ubyte8;
    f = (*set).flags;
    (*set).flags = flags;
    flags = f;
    i = 0 as ubyte8;
    while i < size {
        if !(*flags.offset((i >> 4 as ::core::ffi::c_int) as isize)
            >> ((i & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x3 as ubyte4
            != 0)
        {
            key = *(*set).array.offset(i as isize);
            let ref mut fresh1 = *flags.offset((i >> 4 as ::core::ffi::c_int) as isize);
            *fresh1 |=
                (0x2 as ::core::ffi::c_uint) << ((i & 0xf as ubyte8) << 1 as ::core::ffi::c_int);
            loop {
                hc = (key.seq as ubyte8).wrapping_rem((*set).size);
                while *(*set)
                    .flags
                    .offset((hc >> 4 as ::core::ffi::c_int) as isize)
                    >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                    & 0x1 as ubyte4
                    == 0
                {
                    hc = hc.wrapping_add(1);
                    if hc == (*set).size {
                        hc = 0 as ubyte8;
                    }
                }
                let ref mut fresh2 = *(*set)
                    .flags
                    .offset((hc >> 4 as ::core::ffi::c_int) as isize);
                *fresh2 &= !((0x1 as ::core::ffi::c_uint)
                    << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int));
                if hc < size
                    && *flags.offset((hc >> 4 as ::core::ffi::c_int) as isize)
                        >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                        & 0x3 as ubyte4
                        == 0
                {
                    tmp = key;
                    key = *(*set).array.offset(hc as isize);
                    *(*set).array.offset(hc as isize) = tmp;
                    let ref mut fresh3 = *flags.offset((hc >> 4 as ::core::ffi::c_int) as isize);
                    *fresh3 |= (0x2 as ::core::ffi::c_uint)
                        << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int);
                } else {
                    *(*set).array.offset(hc as isize) = key;
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    free(flags as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn put_spckmerset(
    mut set: *mut spcKmerSet,
    mut spc_kmer: Kmer,
    mut spaced_bases: ubyte2,
    mut node: *mut kmer_t,
) -> ::core::ffi::c_int {
    let mut hc: ubyte8 = 0;
    encap_spckmerset(set, 1 as ubyte8);
    hc = (spc_kmer as ubyte8).wrapping_rem((*set).size);
    loop {
        if *(*set)
            .flags
            .offset((hc >> 4 as ::core::ffi::c_int) as isize)
            >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4
            != 0
        {
            let ref mut fresh0 = *(*set)
                .flags
                .offset((hc >> 4 as ::core::ffi::c_int) as isize);
            *fresh0 &= !((0x1 as ::core::ffi::c_uint)
                << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int));
            set_new_spckmer(
                (*set).array.offset(hc as isize),
                spc_kmer,
                spaced_bases,
                node,
            );
            (*set).count = (*set).count.wrapping_add(1);
            return 0 as ::core::ffi::c_int;
        } else if (*(*set).array.offset(hc as isize)).seq == spc_kmer {
            return update_spckmer((*set).array.offset(hc as isize), spaced_bases, node);
        }
        hc = hc.wrapping_add(1);
        if hc == (*set).size {
            hc = 0 as ubyte8;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn buildSpcKmerSet(mut set: *mut KmerSet, mut spaced_kset: *mut spcKmerSet) {
    let mut spcFlag: boolean = 0;
    let mut buff_kmer: Kmer = 0;
    let mut spc_kmer: Kmer = 0;
    let mut spc_bases: ubyte2 = 0;
    let mut i: ubyte8 = 0 as ubyte8;
    let mut j: ubyte8 = 0 as ubyte8;
    i = 0 as ubyte8;
    while i < (*set).size {
        if !(*(*set).flags.offset((i >> 4 as ::core::ffi::c_int) as isize)
            >> ((i & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4
            != 0)
        {
            if (*(*set).array.offset(i as isize)).deleted() as ::core::ffi::c_int
                != 1 as ::core::ffi::c_int
            {
                buff_kmer = (*(*set).array.offset(i as isize)).seq;
                spc_kmer = buff_kmer >> 14 as ::core::ffi::c_int & 0xfffffff00 as Kmer
                    | buff_kmer >> 12 as ::core::ffi::c_int & 0xc0 as Kmer
                    | buff_kmer >> 10 as ::core::ffi::c_int & 0x3c as Kmer
                    | buff_kmer >> 6 as ::core::ffi::c_int & 0x3 as Kmer;
                spc_bases = (buff_kmer >> 8 as ::core::ffi::c_int & 0x3000 as Kmer
                    | buff_kmer >> 6 as ::core::ffi::c_int & 0xc00 as Kmer
                    | buff_kmer >> 2 as ::core::ffi::c_int & 0x3c0 as Kmer
                    | buff_kmer & 0x3f as Kmer) as ubyte2;
                spcFlag = put_spckmerset(
                    spaced_kset,
                    spc_kmer,
                    spc_bases,
                    (*set).array.offset(i as isize),
                ) as boolean;
                if spcFlag as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
                    fprintf(
                        __stderrp,
                        b"flag error: %c\tkmer exists: %llu %hu\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spcFlag as ::core::ffi::c_int,
                        spc_kmer,
                        spc_bases as ::core::ffi::c_int,
                    );
                }
            }
        }
        i = i.wrapping_add(1);
    }
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
unsafe extern "C" fn run_static_initializers() {
    empty_kmer = {
        let mut init = kmer_st {
            r_links_linear_deleted_checked_single_twin_inEdge: [0; 4],
            seq: 0 as Kmer,
            l_links: 0 as ubyte4,
        };
        init.set_r_links(0 as ubyte4);
        init.set_linear(0 as ubyte4);
        init.set_deleted(0 as ubyte4);
        init.set_checked(0 as ubyte4);
        init.set_single(1 as ubyte4);
        init.set_twin(0 as ubyte4);
        init.set_inEdge(0 as ubyte4);
        init
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
