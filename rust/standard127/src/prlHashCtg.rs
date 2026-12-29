use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn feof(_: *mut FILE) -> ::core::ffi::c_int;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn time(_: *mut time_t) -> time_t;
    fn pthread_create(
        _: *mut pthread_t,
        _: *const pthread_attr_t,
        _: Option<
            unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn pthread_join(
        _: pthread_t,
        _: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn init_kmerset(
        init_size: ubyte8,
        load_factor: ::core::ffi::c_float,
    ) -> *mut KmerSet;
    fn put_kmerset(
        set: *mut KmerSet,
        seq: Kmer,
        left: ubyte,
        right: ubyte,
        kmer_p: *mut *mut kmer_t,
    ) -> ::core::ffi::c_int;
    fn count_kmerset(set: *mut KmerSet) -> byte8;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn readseq1by1(
        src_seq: *mut ::core::ffi::c_char,
        src_name: *mut ::core::ffi::c_char,
        len_seq: *mut ::core::ffi::c_int,
        fp: *mut FILE,
        num_seq: ::core::ffi::c_longlong,
    );
    fn readseqpar(
        max_len: *mut ::core::ffi::c_int,
        min_leg: *mut ::core::ffi::c_int,
        max_name_len: *mut ::core::ffi::c_int,
        fp: *mut FILE,
    ) -> ::core::ffi::c_longlong;
    fn reverseComplementSeq(
        seq: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        bal_seq: *mut ::core::ffi::c_char,
    );
    fn createFilter(overlaplen_0: ::core::ffi::c_int) -> Kmer;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerLeftBitMoveBy2(word: Kmer) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn prevKmer(next: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn hash_kmer(kmer: Kmer) -> ubyte8;
    static mut overlaplen: ::core::ffi::c_int;
    static mut WORDFILTER: Kmer;
    static mut thrd_num: ::core::ffi::c_int;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut maxNameLen: ::core::ffi::c_int;
    static mut KmerSets: *mut *mut KmerSet;
    static mut contigTotalLength: ::core::ffi::c_long;
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __darwin_time_t = ::core::ffi::c_long;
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
    pub _close: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ::core::ffi::c_int,
    >,
    pub _read: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut ::core::ffi::c_char,
            ::core::ffi::c_int,
        ) -> ::core::ffi::c_int,
    >,
    pub _seek: Option<
        unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            fpos_t,
            ::core::ffi::c_int,
        ) -> fpos_t,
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
pub type time_t = __darwin_time_t;
pub type pthread_attr_t = __darwin_pthread_attr_t;
pub type pthread_t = __darwin_pthread_t;
pub type boolean = ::core::ffi::c_char;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
pub type ubyte = ::core::ffi::c_uchar;
pub type byte8 = ::core::ffi::c_longlong;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
static mut kmerCounter: *mut ::core::ffi::c_longlong = ::core::ptr::null::<
    ::core::ffi::c_longlong,
>() as *mut ::core::ffi::c_longlong;
static mut read_c: ::core::ffi::c_uint = 0;
static mut rcSeq: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut seqBuffer: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut lenBuffer: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut indexArray: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
static mut seqBreakers: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
static mut ctgIdArray: *mut ::core::ffi::c_int = ::core::ptr::null::<
    ::core::ffi::c_int,
>() as *mut ::core::ffi::c_int;
static mut buffer_size: ::core::ffi::c_uint = 100000000 as ::core::ffi::c_int
    as ::core::ffi::c_uint;
static mut seq_buffer_size: ::core::ffi::c_uint = 0;
static mut max_read_c: ::core::ffi::c_uint = 0;
static mut kmer_c: ::core::ffi::c_uint = 0;
static mut kmerBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut hashBanBuffer: *mut ubyte8 = ::core::ptr::null::<ubyte8>() as *mut ubyte8;
static mut smallerBuffer: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
unsafe extern "C" fn threadRoutine(mut para: *mut ::core::ffi::c_void) {
    let mut prm: *mut PARAMETER = ::core::ptr::null_mut::<PARAMETER>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut id: ::core::ffi::c_uchar = 0;
    prm = para as *mut PARAMETER;
    id = (*prm).threadID;
    loop {
        if *(*prm).selfSignal as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            let mut seq_index: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            let mut pos: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            i = 0 as ::core::ffi::c_uint;
            while i < kmer_c {
                if seq_index < read_c
                    && *indexArray
                        .offset(
                            seq_index.wrapping_add(1 as ::core::ffi::c_uint) as isize,
                        ) == i
                {
                    seq_index = seq_index.wrapping_add(1);
                    pos = 0 as ::core::ffi::c_uint;
                }
                if (*hashBanBuffer.offset(i as isize)).wrapping_rem(thrd_num as ubyte8)
                    as ::core::ffi::c_uchar as ::core::ffi::c_int
                    != id as ::core::ffi::c_int
                {
                    pos = pos.wrapping_add(1);
                } else {
                    let ref mut fresh8 = *kmerCounter
                        .offset(
                            (id as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize,
                        );
                    *fresh8 += 1;
                    let fresh9 = pos;
                    pos = pos.wrapping_add(1);
                    singleKmer(
                        i as ::core::ffi::c_int,
                        *KmerSets.offset(id as isize),
                        seq_index,
                        fresh9,
                    );
                }
                i = i.wrapping_add(1);
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_uint;
            while i < read_c {
                if !(i.wrapping_rem(thrd_num as ::core::ffi::c_uint)
                    != id as ::core::ffi::c_uint)
                {
                    chopKmer4read(
                        i as ::core::ffi::c_int,
                        id as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
                    );
                }
                i = i.wrapping_add(1);
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 3 as ::core::ffi::c_int {
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
            break;
        }
        usleep(1 as useconds_t);
    };
}
unsafe extern "C" fn singleKmer(
    mut t: ::core::ffi::c_int,
    mut kset: *mut KmerSet,
    mut seq_index: ::core::ffi::c_uint,
    mut pos: ::core::ffi::c_uint,
) {
    let mut flag: boolean = 0;
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    flag = put_kmerset(
        kset,
        *kmerBuffer.offset(t as isize),
        4 as ubyte,
        4 as ubyte,
        &raw mut node,
    ) as boolean;
    if flag == 0 {
        if *smallerBuffer.offset(t as isize) != 0 {
            (*node).set_twin(0 as ubyte4 as ubyte4);
        } else {
            (*node).set_twin(1 as ubyte4 as ubyte4);
        }
        (*node).l_links.contigId = *ctgIdArray.offset(seq_index as isize) as ubyte4;
        (*node).set_r_links(pos as ubyte4 as ubyte4);
    } else {
        (*node).set_deleted(1 as ubyte4 as ubyte4);
    };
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
                Option<
                    unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                    ) -> *mut ::core::ffi::c_void,
                >,
            >(
                ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
                    *mut ::core::ffi::c_void,
                >(
                    Some(
                        threadRoutine
                            as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
                    ),
                ),
            ),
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
unsafe extern "C" fn chopKmer4read(
    mut t: ::core::ffi::c_int,
    mut threadID: ::core::ffi::c_int,
) {
    let mut src_seq: *mut ::core::ffi::c_char = seqBuffer
        .offset(*seqBreakers.offset(t as isize) as isize);
    let mut bal_seq: *mut ::core::ffi::c_char = *rcSeq.offset(threadID as isize);
    let mut len_seq: ::core::ffi::c_int = *lenBuffer.offset(t as isize);
    let mut j: ::core::ffi::c_int = 0;
    let mut bal_j: ::core::ffi::c_int = 0;
    let mut hash_ban: ubyte8 = 0;
    let mut bal_hash_ban: ubyte8 = 0;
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
    let mut index: ::core::ffi::c_int = 0;
    word.low2 = 0 as ::core::ffi::c_ulonglong;
    word.high2 = word.low2;
    word.low1 = word.high2;
    word.high1 = word.low1;
    index = 0 as ::core::ffi::c_int;
    while index < overlaplen {
        word = KmerLeftBitMoveBy2(word);
        word.low2 |= *src_seq.offset(index as isize) as ::core::ffi::c_ulonglong;
        index += 1;
    }
    reverseComplementSeq(src_seq, len_seq, bal_seq);
    bal_word = reverseComplement(word, overlaplen);
    bal_j = len_seq - 0 as ::core::ffi::c_int - overlaplen;
    index = *indexArray.offset(t as isize) as ::core::ffi::c_int;
    if KmerSmaller(word, bal_word) != 0 {
        hash_ban = hash_kmer(word);
        *kmerBuffer.offset(index as isize) = word;
        *hashBanBuffer.offset(index as isize) = hash_ban;
        let fresh10 = index;
        index = index + 1;
        *smallerBuffer.offset(fresh10 as isize) = 1 as boolean;
    } else {
        bal_hash_ban = hash_kmer(bal_word);
        *kmerBuffer.offset(index as isize) = bal_word;
        *hashBanBuffer.offset(index as isize) = bal_hash_ban;
        let fresh11 = index;
        index = index + 1;
        *smallerBuffer.offset(fresh11 as isize) = 0 as boolean;
    }
    j = 1 as ::core::ffi::c_int;
    while j <= len_seq - overlaplen {
        word = nextKmer(
            word,
            *src_seq.offset((j - 1 as ::core::ffi::c_int + overlaplen) as isize),
        );
        bal_j = len_seq - j - overlaplen;
        bal_word = prevKmer(bal_word, *bal_seq.offset(bal_j as isize));
        if KmerSmaller(word, bal_word) != 0 {
            hash_ban = hash_kmer(word);
            *kmerBuffer.offset(index as isize) = word;
            *hashBanBuffer.offset(index as isize) = hash_ban;
            let fresh12 = index;
            index = index + 1;
            *smallerBuffer.offset(fresh12 as isize) = 1 as boolean;
        } else {
            bal_hash_ban = hash_kmer(bal_word);
            *kmerBuffer.offset(index as isize) = bal_word;
            *hashBanBuffer.offset(index as isize) = bal_hash_ban;
            let fresh13 = index;
            index = index + 1;
            *smallerBuffer.offset(fresh13 as isize) = 0 as boolean;
        }
        j += 1;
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
    };
}
unsafe extern "C" fn getID(mut name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int >= '0' as i32
        && *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            <= '9' as i32
    {
        return atoi(
            name.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        )
    } else {
        return 0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn prlContig2nodes(
    mut grapfile: *mut ::core::ffi::c_char,
    mut len_cut: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_longlong = 0;
    let mut num_seq: ::core::ffi::c_longlong = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let vla = thrd_num as usize;
    let mut threads: Vec<pthread_t> = ::std::vec::from_elem(
        ::core::ptr::null_mut::<_opaque_pthread_t>(),
        vla,
    );
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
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
    let mut maxCtgLen: ::core::ffi::c_int = 0;
    let mut minCtgLen: ::core::ffi::c_int = 0;
    let mut nameLen: ::core::ffi::c_int = 0;
    let mut lenSum: ::core::ffi::c_uint = 0;
    let mut contigId: ::core::ffi::c_uint = 0;
    WORDFILTER = createFilter(overlaplen);
    time(&raw mut start_t);
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.contig\0" as *const u8 as *const ::core::ffi::c_char,
        grapfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    nameLen = 10 as ::core::ffi::c_int;
    maxCtgLen = nameLen;
    minCtgLen = 1000 as ::core::ffi::c_int;
    num_seq = readseqpar(&raw mut maxCtgLen, &raw mut minCtgLen, &raw mut nameLen, fp);
    fprintf(
        __stderrp,
        b"\n%lld contig(s), maximum sequence length %d, minimum sequence length %d, maximum name length %d.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        num_seq,
        maxCtgLen,
        minCtgLen,
        nameLen,
    );
    maxReadLen = maxCtgLen;
    fclose(fp);
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"Time spent on parsing contigs file: %ds.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int,
    );
    next_name = ckalloc(
        ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    seq_buffer_size = buffer_size.wrapping_mul(2 as ::core::ffi::c_uint);
    max_read_c = seq_buffer_size.wrapping_div(20 as ::core::ffi::c_uint);
    kmerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    hashBanBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<ubyte8>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ubyte8;
    smallerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    seqBuffer = ckalloc(
        (seq_buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    lenBuffer = ckalloc(
        (max_read_c as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    indexArray = ckalloc(
        (max_read_c.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    seqBreakers = ckalloc(
        (max_read_c.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    ctgIdArray = ckalloc(
        (max_read_c as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    rcSeq = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    kmerCounter = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_longlong>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_longlong;
    KmerSets = ckalloc(
        (thrd_num as usize).wrapping_mul(::core::mem::size_of::<*mut KmerSet>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut KmerSet;
    let mut initHashSize: ::core::ffi::c_long = 1024 as ::core::ffi::c_long;
    let mut loadFactor: ::core::ffi::c_float = 0.77f32;
    if contigTotalLength != 0 as ::core::ffi::c_long {
        initHashSize = ((contigTotalLength / thrd_num as ::core::ffi::c_long)
            as ::core::ffi::c_float / loadFactor) as ::core::ffi::c_long;
    }
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        let ref mut fresh0 = *KmerSets.offset(i as isize);
        *fresh0 = init_kmerset(initHashSize as ubyte8, loadFactor);
        *thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh1 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh1 = thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh2 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh2 = thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize)
            as *mut ::core::ffi::c_uchar;
        *kmerCounter.offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_longlong;
        let ref mut fresh3 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh3 = ckalloc(
            (maxCtgLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    let ref mut fresh4 = *kmerCounter.offset(0 as ::core::ffi::c_int as isize);
    *fresh4 = 0 as ::core::ffi::c_longlong;
    let ref mut fresh5 = *thrdSignal
        .as_mut_ptr()
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh5 = *fresh4 as ::core::ffi::c_uchar;
    ::core::ptr::write_volatile(
        &mut kmer_c as *mut ::core::ffi::c_uint,
        *fresh5 as ::core::ffi::c_uint,
    );
    time(&raw mut start_t);
    let ref mut fresh6 = *indexArray.offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = 0 as ::core::ffi::c_uint;
    let ref mut fresh7 = *seqBreakers.offset(0 as ::core::ffi::c_int as isize);
    *fresh7 = *fresh6;
    i = *fresh7 as ::core::ffi::c_longlong;
    lenSum = i as ::core::ffi::c_uint;
    read_c = lenSum;
    readseq1by1(
        seqBuffer.offset(*seqBreakers.offset(read_c as isize) as isize),
        next_name,
        lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
        fp,
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
    );
    while feof(fp) == 0 {
        contigId = getID(next_name) as ::core::ffi::c_uint;
        readseq1by1(
            seqBuffer.offset(*seqBreakers.offset(read_c as isize) as isize),
            next_name,
            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
            fp,
            1 as ::core::ffi::c_longlong,
        );
        i += 1;
        if i % 10000000 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
            fprintf(
                __stderrp,
                b"--- %lldth contig(s).\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
        }
        if *lenBuffer.offset(read_c as isize) < overlaplen + 1 as ::core::ffi::c_int
            || *lenBuffer.offset(read_c as isize) < len_cut
        {
            contigId = getID(next_name) as ::core::ffi::c_uint;
        } else {
            *ctgIdArray.offset(read_c as isize) = (if contigId > 0 as ::core::ffi::c_uint
            {
                contigId as ::core::ffi::c_longlong
            } else {
                i
            }) as ::core::ffi::c_int;
            lenSum = lenSum
                .wrapping_add(*lenBuffer.offset(read_c as isize) as ::core::ffi::c_uint);
            ::core::ptr::write_volatile(
                &mut kmer_c as *mut ::core::ffi::c_uint,
                ::core::ptr::read_volatile::<
                    ::core::ffi::c_uint,
                >(&kmer_c as *const ::core::ffi::c_uint)
                    .wrapping_add(
                        (*lenBuffer.offset(read_c as isize) - overlaplen
                            + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                    ),
            );
            read_c = read_c.wrapping_add(1);
            *seqBreakers.offset(read_c as isize) = lenSum;
            *indexArray.offset(read_c as isize) = kmer_c;
            if read_c == max_read_c
                || lenSum.wrapping_add(maxCtgLen as ::core::ffi::c_uint)
                    > seq_buffer_size
                || kmer_c
                    .wrapping_add(maxCtgLen as ::core::ffi::c_uint)
                    .wrapping_sub(overlaplen as ::core::ffi::c_uint)
                    .wrapping_add(1 as ::core::ffi::c_uint) > buffer_size
            {
                *kmerCounter.offset(0 as ::core::ffi::c_int as isize)
                    += kmer_c as ::core::ffi::c_longlong;
                sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                lenSum = 0 as ::core::ffi::c_uint;
                read_c = lenSum;
                ::core::ptr::write_volatile(
                    &mut kmer_c as *mut ::core::ffi::c_uint,
                    read_c,
                );
            }
        }
    }
    if read_c != 0 {
        *kmerCounter.offset(0 as ::core::ffi::c_int as isize)
            += kmer_c as ::core::ffi::c_longlong;
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    }
    sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"Time spent on hashing contigs: %ds.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int,
    );
    let mut alloCounter: ::core::ffi::c_ulonglong = 0 as ::core::ffi::c_ulonglong;
    let mut allKmerCounter: ::core::ffi::c_ulonglong = 0 as ::core::ffi::c_ulonglong;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        alloCounter = alloCounter
            .wrapping_add(
                count_kmerset(*KmerSets.offset(i as isize)) as ::core::ffi::c_ulonglong,
            );
        allKmerCounter = allKmerCounter
            .wrapping_add(
                *kmerCounter.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                    as ::core::ffi::c_ulonglong,
            );
        free(
            *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    fprintf(
        __stderrp,
        b"%lli node(s) allocated, %lli kmer(s) in contigs, %lli kmer(s) processed.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        alloCounter,
        *kmerCounter.offset(0 as ::core::ffi::c_int as isize),
        allKmerCounter,
    );
    free(rcSeq as *mut ::core::ffi::c_void);
    free(kmerCounter as *mut ::core::ffi::c_void);
    free(seqBuffer as *mut ::core::ffi::c_void);
    free(lenBuffer as *mut ::core::ffi::c_void);
    free(indexArray as *mut ::core::ffi::c_void);
    free(seqBreakers as *mut ::core::ffi::c_void);
    free(ctgIdArray as *mut ::core::ffi::c_void);
    free(kmerBuffer as *mut ::core::ffi::c_void);
    free(hashBanBuffer as *mut ::core::ffi::c_void);
    free(smallerBuffer as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    fclose(fp);
    return 1 as boolean;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
