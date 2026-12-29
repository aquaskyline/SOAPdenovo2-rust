use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn exit(_: ::core::ffi::c_int) -> !;
    fn pthread_create(
        _: *mut pthread_t,
        _: *const pthread_attr_t,
        _: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn pthread_join(_: pthread_t, _: *mut *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn search_kmerset(set: *mut KmerSet, seq: Kmer, rs: *mut *mut kmer_t) -> ::core::ffi::c_int;
    fn dislink2prevUncertain(node: *mut kmer_t, ch: ::core::ffi::c_char, smaller: boolean);
    fn count_branch2prev(node: *mut kmer_t) -> ::core::ffi::c_int;
    fn count_branch2next(node: *mut kmer_t) -> ::core::ffi::c_int;
    fn firstCharInKmer(kmer: Kmer) -> ::core::ffi::c_char;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn PrintKmer(fp: *mut FILE, kmer: Kmer);
    fn KmerLarger(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn hash_kmer(kmer: Kmer) -> ubyte8;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut KmerSets: *mut *mut KmerSet;
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __darwin_off_t = __int64_t;
pub type __darwin_useconds_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __darwin_pthread_handler_rec {
    pub __routine: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub __arg: *mut ::core::ffi::c_void,
    pub __next: *mut __darwin_pthread_handler_rec,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _opaque_pthread_attr_t {
    pub __sig: ::core::ffi::c_long,
    pub __opaque: [::core::ffi::c_char; 56],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _opaque_pthread_t {
    pub __sig: ::core::ffi::c_long,
    pub __cleanup_stack: *mut __darwin_pthread_handler_rec,
    pub __opaque: [::core::ffi::c_char; 8176],
}
pub type __darwin_pthread_attr_t = _opaque_pthread_attr_t;
pub type __darwin_pthread_t = *mut _opaque_pthread_t;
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
pub type useconds_t = __darwin_useconds_t;
pub type pthread_attr_t = __darwin_pthread_attr_t;
pub type pthread_t = __darwin_pthread_t;
pub type boolean = ::core::ffi::c_char;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer {
    pub high1: ::core::ffi::c_ulonglong,
    pub low1: ::core::ffi::c_ulonglong,
    pub high2: ::core::ffi::c_ulonglong,
    pub low2: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parameter {
    pub threadID: ::core::ffi::c_uchar,
    pub hash_table: *mut *mut ::core::ffi::c_void,
    pub mainSignal: *mut ::core::ffi::c_uchar,
    pub selfSignal: *mut ::core::ffi::c_uchar,
}
pub type PARAMETER = parameter;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct l_link_pack {
    #[bitfield(name = "l_links", ty = "ubyte4", bits = "0..=23")]
    #[bitfield(name = "covs", ty = "ubyte4", bits = "24..=31")]
    pub l_links_covs: [u8; 4],
}
pub type L_link_pack = l_link_pack;
#[derive(Copy, Clone)]
#[repr(C)]
pub union l_link_union {
    pub l_links: L_link_pack,
    pub edgeId: ubyte4,
    pub contigId: ubyte4,
}
pub type L_link_union = l_link_union;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct kmer_st {
    pub seq: Kmer,
    pub l_links: L_link_union,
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
    pub load_factor: ::core::ffi::c_float,
    pub iter_ptr: ubyte8,
}
pub type KmerSet = kmerSet_st;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EDGE_BIT_SIZE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const EDGE_XOR_MASK: ::core::ffi::c_uint = 0x3f as ::core::ffi::c_uint;
static mut tip_c: ::core::ffi::c_int = 0;
static mut linearCounter: *mut ::core::ffi::c_longlong =
    ::core::ptr::null::<::core::ffi::c_longlong>() as *mut ::core::ffi::c_longlong;
unsafe extern "C" fn clipTipFromNode(
    mut node1: *mut kmer_t,
    mut cut_len: ::core::ffi::c_int,
    mut THIN: boolean,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_uchar = 0 as ::core::ffi::c_uchar;
    let mut in_num: ::core::ffi::c_uchar = 0;
    let mut out_num: ::core::ffi::c_uchar = 0;
    let mut link: ::core::ffi::c_uchar = 0;
    let mut sum: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut out_node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut tempKmer: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut pre_word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut bal_word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut hash_ban: ubyte8 = 0;
    let mut ch1: ::core::ffi::c_char = 0;
    let mut ch: ::core::ffi::c_char = 0;
    let mut smaller: boolean = 0;
    let mut found: boolean = 0;
    let mut setPicker: ::core::ffi::c_int = 0;
    let mut max_links: ::core::ffi::c_uint = 0;
    let mut singleCvg: ::core::ffi::c_uint = 0;
    in_num = count_branch2prev(node1) as ::core::ffi::c_uchar;
    out_num = count_branch2next(node1) as ::core::ffi::c_uchar;
    if in_num as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        && out_num as ::core::ffi::c_int == 1 as ::core::ffi::c_int
    {
        pre_word = (*node1).seq;
        ch1 = 0 as ::core::ffi::c_char;
        while (ch1 as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
            link = (((*node1).r_links() as ::core::ffi::c_int
                >> ch1 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                as ::core::ffi::c_uint
                & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
            if link != 0 {
                break;
            }
            ch1 += 1;
        }
        word = nextKmer(pre_word, ch1);
    } else if in_num as ::core::ffi::c_int == 1 as ::core::ffi::c_int
        && out_num as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        pre_word = reverseComplement((*node1).seq, overlaplen);
        ch1 = 0 as ::core::ffi::c_char;
        while (ch1 as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
            link = (((*node1).l_links.l_links.l_links() as ::core::ffi::c_int
                >> ch1 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                as ::core::ffi::c_uint
                & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
            if link != 0 {
                break;
            }
            ch1 += 1;
        }
        word = nextKmer(
            pre_word,
            (ch1 as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char,
        );
    } else {
        return ret as ::core::ffi::c_int;
    }
    count = 1 as ::core::ffi::c_int;
    bal_word = reverseComplement(word, overlaplen);
    if KmerLarger(word, bal_word) != 0 {
        tempKmer = bal_word;
        bal_word = word;
        word = tempKmer;
        smaller = 0 as boolean;
    } else {
        smaller = 1 as boolean;
    }
    hash_ban = hash_kmer(word);
    setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
    found = search_kmerset(
        *KmerSets.offset(setPicker as isize),
        word,
        &raw mut out_node,
    ) as boolean;
    if found == 0 {
        fprintf(
            __stderrp,
            b"Kmer \0" as *const u8 as *const ::core::ffi::c_char,
        );
        PrintKmer(__stderrp, word);
        fprintf(
            __stderrp,
            b" is not found, node1 \0" as *const u8 as *const ::core::ffi::c_char,
        );
        PrintKmer(__stderrp, (*node1).seq);
        fprintf(
            __stderrp,
            b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exit(1 as ::core::ffi::c_int);
    }
    while (*out_node).linear() != 0 {
        count += 1;
        if THIN as ::core::ffi::c_int != 0 && (*out_node).single() == 0 {
            break;
        }
        if count > cut_len {
            return ret as ::core::ffi::c_int;
        }
        if smaller != 0 {
            pre_word = word;
            ch = 0 as ::core::ffi::c_char;
            while (ch as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
                link = (((*out_node).r_links() as ::core::ffi::c_int
                    >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE)
                    as ::core::ffi::c_uint
                    & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
                if link != 0 {
                    break;
                }
                ch += 1;
            }
            word = nextKmer(pre_word, ch);
            bal_word = reverseComplement(word, overlaplen);
            if KmerLarger(word, bal_word) != 0 {
                tempKmer = bal_word;
                bal_word = word;
                word = tempKmer;
                smaller = 0 as boolean;
            } else {
                smaller = 1 as boolean;
            }
            hash_ban = hash_kmer(word);
            setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
            found = search_kmerset(
                *KmerSets.offset(setPicker as isize),
                word,
                &raw mut out_node,
            ) as boolean;
            if found == 0 {
                fprintf(
                    __stderrp,
                    b"Kmer \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, word);
                fprintf(
                    __stderrp,
                    b" is not found, node1 \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, (*node1).seq);
                fprintf(
                    __stderrp,
                    b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    __stderrp,
                    b"Pre_word \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, pre_word);
                fprintf(
                    __stderrp,
                    b" with %d(smaller).\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ch as ::core::ffi::c_int,
                );
                exit(1 as ::core::ffi::c_int);
            }
        } else {
            pre_word = bal_word;
            ch = 0 as ::core::ffi::c_char;
            while (ch as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
                link = (((*out_node).l_links.l_links.l_links() as ::core::ffi::c_int
                    >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE)
                    as ::core::ffi::c_uint
                    & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
                if link != 0 {
                    break;
                }
                ch += 1;
            }
            word = nextKmer(
                pre_word,
                (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char,
            );
            bal_word = reverseComplement(word, overlaplen);
            if KmerLarger(word, bal_word) != 0 {
                tempKmer = bal_word;
                bal_word = word;
                word = tempKmer;
                smaller = 0 as boolean;
            } else {
                smaller = 1 as boolean;
            }
            hash_ban = hash_kmer(word);
            setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
            found = search_kmerset(
                *KmerSets.offset(setPicker as isize),
                word,
                &raw mut out_node,
            ) as boolean;
            if found == 0 {
                fprintf(
                    __stderrp,
                    b"Kmer \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, word);
                fprintf(
                    __stderrp,
                    b" is not found, node1 \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, (*node1).seq);
                fprintf(
                    __stderrp,
                    b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    __stderrp,
                    b"Pre_word \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, reverseComplement(pre_word, overlaplen));
                fprintf(
                    __stderrp,
                    b" with %d(larger).\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char
                        as ::core::ffi::c_int,
                );
                exit(1 as ::core::ffi::c_int);
            }
        }
    }
    sum = count_branch2next(out_node) + count_branch2prev(out_node);
    if sum == 1 as ::core::ffi::c_int {
        tip_c += 1;
        (*node1).set_deleted(1 as ubyte4 as ubyte4);
        (*out_node).set_deleted(1 as ubyte4 as ubyte4);
        return 1 as ::core::ffi::c_int;
    } else {
        ch = firstCharInKmer(pre_word);
        if THIN != 0 {
            tip_c += 1;
            (*node1).set_deleted(1 as ubyte4 as ubyte4);
            dislink2prevUncertain(out_node, ch, smaller);
            (*out_node).set_linear(0 as ubyte4 as ubyte4);
            return 1 as ::core::ffi::c_int;
        }
        max_links = 0 as ::core::ffi::c_uint;
        ch1 = 0 as ::core::ffi::c_char;
        while (ch1 as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
            if smaller != 0 {
                singleCvg = ((*out_node).l_links.l_links.l_links() as ::core::ffi::c_int
                    >> ch1 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                    as ::core::ffi::c_uint
                    & EDGE_XOR_MASK;
                if singleCvg > max_links {
                    max_links = singleCvg;
                }
            } else {
                singleCvg = ((*out_node).r_links() as ::core::ffi::c_int
                    >> ch1 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                    as ::core::ffi::c_uint
                    & EDGE_XOR_MASK;
                if singleCvg > max_links {
                    max_links = singleCvg;
                }
            }
            ch1 += 1;
        }
        if smaller as ::core::ffi::c_int != 0
            && ((*out_node).l_links.l_links.l_links() as ::core::ffi::c_int
                >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK
                < max_links
        {
            tip_c += 1;
            (*node1).set_deleted(1 as ubyte4 as ubyte4);
            dislink2prevUncertain(out_node, ch, smaller);
            if count_branch2prev(out_node) == 1 as ::core::ffi::c_int
                && count_branch2next(out_node) == 1 as ::core::ffi::c_int
            {
                (*out_node).set_linear(1 as ubyte4 as ubyte4);
            }
            return 1 as ::core::ffi::c_int;
        }
        if smaller == 0
            && ((*out_node).r_links() as ::core::ffi::c_int
                >> (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char
                    as ::core::ffi::c_int
                    * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK
                < max_links
        {
            tip_c += 1;
            (*node1).set_deleted(1 as ubyte4 as ubyte4);
            dislink2prevUncertain(out_node, ch, smaller);
            if count_branch2prev(out_node) == 1 as ::core::ffi::c_int
                && count_branch2next(out_node) == 1 as ::core::ffi::c_int
            {
                (*out_node).set_linear(1 as ubyte4 as ubyte4);
            }
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn removeSingleTips() {
    let mut i: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cut_len_tip: ::core::ffi::c_int = 0;
    let mut rs: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut set: *mut KmerSet = ::core::ptr::null_mut::<KmerSet>();
    cut_len_tip = 2 as ::core::ffi::c_int * overlaplen;
    fprintf(
        __stderrp,
        b"Start to remove frequency-one-kmer tips shorter than %d.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        cut_len_tip,
    );
    tip_c = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        set = *KmerSets.offset(i as isize);
        (*set).iter_ptr = 0 as ubyte8;
        while (*set).iter_ptr < (*set).size {
            if *(*set)
                .flags
                .offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
                >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                & 0x1 as ubyte4
                == 0
            {
                rs = (*set).array.offset((*set).iter_ptr as isize);
                if (*rs).linear() == 0
                    && (*rs).deleted() == 0
                    && (*rs).single() as ::core::ffi::c_int != 0
                {
                    flag += clipTipFromNode(rs, cut_len_tip, 1 as boolean);
                }
            }
            (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
        }
        i += 1;
    }
    fprintf(
        __stderrp,
        b"Total %d tip(s) removed.\n\0" as *const u8 as *const ::core::ffi::c_char,
        tip_c,
    );
    Mark1in1outNode();
}
#[no_mangle]
pub unsafe extern "C" fn removeMinorTips() {
    let mut i: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cut_len_tip: ::core::ffi::c_int = 0;
    let mut rs: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut set: *mut KmerSet = ::core::ptr::null_mut::<KmerSet>();
    cut_len_tip = 2 as ::core::ffi::c_int * overlaplen;
    fprintf(
        __stderrp,
        b"Start to remove tips with minority links.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    tip_c = 0 as ::core::ffi::c_int;
    flag = 1 as ::core::ffi::c_int;
    let mut round: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while flag != 0 {
        flag = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < thrd_num {
            set = *KmerSets.offset(i as isize);
            (*set).iter_ptr = 0 as ubyte8;
            while (*set).iter_ptr < (*set).size {
                if *(*set)
                    .flags
                    .offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
                    >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                    & 0x1 as ubyte4
                    == 0
                {
                    rs = (*set).array.offset((*set).iter_ptr as isize);
                    if (*rs).linear() == 0 && (*rs).deleted() == 0 {
                        flag += clipTipFromNode(rs, cut_len_tip, 0 as boolean);
                    }
                }
                (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
            }
            i += 1;
        }
        let fresh3 = round;
        round = round + 1;
        fprintf(
            __stderrp,
            b"%d tip(s) removed in cycle %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            flag,
            fresh3,
        );
    }
    fprintf(
        __stderrp,
        b"Total %d tip(s) removed.\n\0" as *const u8 as *const ::core::ffi::c_char,
        tip_c,
    );
    Mark1in1outNode();
}
unsafe extern "C" fn threadRoutine(mut para: *mut ::core::ffi::c_void) {
    let mut prm: *mut PARAMETER = ::core::ptr::null_mut::<PARAMETER>();
    let mut id: ::core::ffi::c_uchar = 0;
    prm = para as *mut PARAMETER;
    id = (*prm).threadID;
    loop {
        if *(*prm).selfSignal as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
            break;
        } else {
            if *(*prm).selfSignal as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                thread_mark(*KmerSets.offset(id as isize), id);
                *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
            }
            usleep(1 as useconds_t);
        }
    }
}
unsafe extern "C" fn creatThrds(mut threads: *mut pthread_t, mut paras: *mut PARAMETER) {
    let mut i: ::core::ffi::c_uchar = 0;
    let mut temp: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_uchar;
    while (i as ::core::ffi::c_int) < thrd_num {
        temp = pthread_create(
            threads.offset(i as isize) as *mut pthread_t,
            ::core::ptr::null::<pthread_attr_t>(),
            ::core::mem::transmute::<
                *mut ::core::ffi::c_void,
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>,
            >(::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                *mut ::core::ffi::c_void,
            >(Some(
                threadRoutine as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ))),
            paras.offset(i as isize) as *mut PARAMETER as *mut ::core::ffi::c_void,
        );
        if temp != 0 as ::core::ffi::c_int {
            fprintf(
                __stderrp,
                b"Create threads failed.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(1 as ::core::ffi::c_int);
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%d thread(s) initialized.\n\0" as *const u8 as *const ::core::ffi::c_char,
        thrd_num,
    );
}
unsafe extern "C" fn thread_mark(mut set: *mut KmerSet, mut thrdID: ::core::ffi::c_uchar) {
    let mut in_num: ::core::ffi::c_int = 0;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut rs: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    (*set).iter_ptr = 0 as ubyte8;
    while (*set).iter_ptr < (*set).size {
        if *(*set)
            .flags
            .offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
            >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4
            == 0
        {
            rs = (*set).array.offset((*set).iter_ptr as isize);
            if (*rs).deleted() as ::core::ffi::c_int != 0
                || (*rs).linear() as ::core::ffi::c_int != 0
            {
                (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
                continue;
            } else {
                in_num = count_branch2prev(rs);
                out_num = count_branch2next(rs);
                if in_num == 1 as ::core::ffi::c_int && out_num == 1 as ::core::ffi::c_int {
                    (*rs).set_linear(1 as ubyte4 as ubyte4);
                    let ref mut fresh2 = *linearCounter.offset(thrdID as isize);
                    *fresh2 += 1;
                }
            }
        }
        (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
    }
}
unsafe extern "C" fn thread_wait(mut threads: *mut pthread_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        if !(*threads.offset(i as isize)).is_null() {
            pthread_join(
                *threads.offset(i as isize) as pthread_t,
                ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            );
        }
        i += 1;
    }
}
unsafe extern "C" fn sendWorkSignal(
    mut SIG: ::core::ffi::c_uchar,
    mut thrdSignals: *mut ::core::ffi::c_uchar,
) {
    let mut t: ::core::ffi::c_int = 0;
    t = 0 as ::core::ffi::c_int;
    while t < thrd_num {
        *thrdSignals.offset((t + 1 as ::core::ffi::c_int) as isize) = SIG;
        t += 1;
    }
    loop {
        usleep(10 as useconds_t);
        t = 0 as ::core::ffi::c_int;
        while t < thrd_num {
            if *thrdSignals.offset((t + 1 as ::core::ffi::c_int) as isize) != 0 {
                break;
            }
            t += 1;
        }
        if t == thrd_num {
            break;
        }
    }
}
unsafe extern "C" fn Mark1in1outNode() {
    let mut i: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let vla = thrd_num as usize;
    let mut threads: Vec<pthread_t> =
        ::std::vec::from_elem(::core::ptr::null_mut::<_opaque_pthread_t>(), vla);
    let vla_0 = (thrd_num + 1 as ::core::ffi::c_int) as usize;
    let mut thrdSignal: Vec<::core::ffi::c_uchar> = ::std::vec::from_elem(0, vla_0);
    let vla_1 = thrd_num as usize;
    let mut paras: Vec<PARAMETER> = ::std::vec::from_elem(
        parameter {
            threadID: 0,
            hash_table: ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
            mainSignal: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
            selfSignal: ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
        },
        vla_1,
    );
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        *thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_int) as isize) = 0 as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh0 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh0 = thrdSignal
            .as_mut_ptr()
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh1 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh1 = thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_int) as isize)
            as *mut ::core::ffi::c_uchar;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    *thrdSignal
        .as_mut_ptr()
        .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uchar;
    linearCounter = ckalloc(
        (thrd_num as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_longlong>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        *linearCounter.offset(i as isize) = 0 as ::core::ffi::c_longlong;
        i += 1;
    }
    sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        counter += *linearCounter.offset(i as isize);
        i += 1;
    }
    free(linearCounter as *mut ::core::ffi::c_void);
    fprintf(
        __stderrp,
        b"%lld linear node(s) marked.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
    );
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
