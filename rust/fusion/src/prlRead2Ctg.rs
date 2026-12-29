use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[cfg_attr(target_os = "linux", link_name = "stdout")]
    static mut __stdoutp: *mut FILE;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        _: *mut ::core::ffi::c_char,
        __size: ::core::ffi::c_int,
        _: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __nitems: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sscanf(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __str: *mut ::core::ffi::c_char,
        __size: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
    fn init_spckmerset(init_size: ubyte8, load_factor: ::core::ffi::c_float) -> *mut spcKmerSet;
    fn buildSpcKmerSet(set: *mut KmerSet, spaced_kset: *mut spcKmerSet);
    fn search_spckmerset(
        set: *mut spcKmerSet,
        seq: ubyte8,
        rs: *mut *mut spcKmer,
    ) -> ::core::ffi::c_int;
    fn search_kmerset(set: *mut KmerSet, seq: ubyte8, rs: *mut *mut kmer_t) -> ::core::ffi::c_int;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn hash_kmer(kmer: Kmer) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn prevKmer(next: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn reverseComplementSeq(
        seq: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        bal_seq: *mut ::core::ffi::c_char,
    );
    fn writeChar2tightString(
        nt: ::core::ffi::c_char,
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    );
    fn scan_libInfo(libfile: *mut ::core::ffi::c_char);
    fn getMaxLongReadLen(num_libs_0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn free_libs();
    fn read1seqInLib(
        src_seq: *mut ::core::ffi::c_char,
        src_name: *mut ::core::ffi::c_char,
        len_seq: *mut ::core::ffi::c_int,
        libNo: *mut ::core::ffi::c_int,
        pair: boolean,
        purpose: ::core::ffi::c_uchar,
    ) -> boolean;
    fn free_pe_mem();
    fn alloc_pe_mem(gradsCounter_0: ::core::ffi::c_int);
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut verbosity: ::core::ffi::c_int;
    static mut verboseStr: [::core::ffi::c_char; 16384];
    static mut n_solexa: ::core::ffi::c_longlong;
    static mut pes: *mut PE_INFO;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut maxReadLen4all: ::core::ffi::c_int;
    static mut maxNameLen: ::core::ffi::c_int;
    static mut num_libs: ::core::ffi::c_int;
    static mut lib_array: *mut LIB_INFO;
    static mut readNumBack: ::core::ffi::c_longlong;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut KmerSets: *mut *mut KmerSet;
    static mut spcSet: *mut spcKmerSet;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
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
pub type useconds_t = __darwin_useconds_t;
pub type pthread_attr_t = __darwin_pthread_attr_t;
pub type pthread_t = __darwin_pthread_t;
pub type boolean = ::core::ffi::c_char;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
pub type ubyte2 = ::core::ffi::c_ushort;
pub type ubyte = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct block_starter {
    pub prev: *mut block_starter,
    pub next: *mut block_starter,
}
pub type BLOCK_STARTER = block_starter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stack {
    pub block_list: *mut BLOCK_STARTER,
    pub index_in_block: ::core::ffi::c_int,
    pub items_per_block: ::core::ffi::c_int,
    pub item_c: ::core::ffi::c_int,
    pub item_size: size_t,
    pub block_backup: *mut BLOCK_STARTER,
    pub index_backup: ::core::ffi::c_int,
    pub item_c_backup: ::core::ffi::c_int,
}
pub type STACK = stack;
pub type Kmer = ::core::ffi::c_ulonglong;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct connection {
    pub contigID: ::core::ffi::c_uint,
    pub gapLen: ::core::ffi::c_int,
    pub maxGap: ::core::ffi::c_ushort,
    pub minGap: ::core::ffi::c_uchar,
    #[bitfield(name = "bySmall", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "weakPoint", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    pub bySmall_weakPoint: [u8; 1],
    pub weightNotInherit: ::core::ffi::c_uchar,
    pub weight: ::core::ffi::c_uchar,
    pub maxSingleWeight: ::core::ffi::c_uchar,
    #[bitfield(name = "mask", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "used", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    #[bitfield(name = "weak", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    #[bitfield(name = "deleted", ty = "::core::ffi::c_uchar", bits = "3..=3")]
    #[bitfield(name = "prevInScaf", ty = "::core::ffi::c_uchar", bits = "4..=4")]
    #[bitfield(name = "inherit", ty = "::core::ffi::c_uchar", bits = "5..=5")]
    #[bitfield(name = "checking", ty = "::core::ffi::c_uchar", bits = "6..=6")]
    #[bitfield(name = "singleInScaf", ty = "::core::ffi::c_uchar", bits = "7..=7")]
    pub mask_used_weak_deleted_prevInScaf_inherit_checking_singleInScaf: [u8; 1],
    pub nextInScaf: *mut connection,
    pub next: *mut connection,
    pub nextInLookupTable: *mut connection,
    pub PE: *mut ::core::ffi::c_int,
}
pub type CONNECT = connection;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct prearc {
    pub to_ed: ::core::ffi::c_uint,
    pub multiplicity: ::core::ffi::c_uint,
    pub next: *mut prearc,
}
pub type preARC = prearc;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct contig {
    pub from_vt: ::core::ffi::c_uint,
    pub to_vt: ::core::ffi::c_uint,
    pub length: ::core::ffi::c_uint,
    pub indexInScaf: ::core::ffi::c_ushort,
    pub cvg: ::core::ffi::c_uchar,
    #[bitfield(name = "bal_edge", ty = "::core::ffi::c_uchar", bits = "0..=1")]
    #[bitfield(name = "mask", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    #[bitfield(name = "flag", ty = "::core::ffi::c_uchar", bits = "3..=3")]
    #[bitfield(name = "multi", ty = "::core::ffi::c_uchar", bits = "4..=4")]
    #[bitfield(name = "inSubGraph", ty = "::core::ffi::c_uchar", bits = "5..=5")]
    pub bal_edge_mask_flag_multi_inSubGraph: [u8; 1],
    pub seq: *mut ::core::ffi::c_char,
    pub downwardConnect: *mut CONNECT,
    pub arcs: *mut preARC,
    pub closeReads: *mut STACK,
}
pub type CONTIG = contig;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parameter {
    pub threadID: ::core::ffi::c_uchar,
    pub hash_table: *mut *mut ::core::ffi::c_void,
    pub mainSignal: *mut ::core::ffi::c_uchar,
    pub selfSignal: *mut ::core::ffi::c_uchar,
}
pub type PARAMETER = parameter;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lib_info {
    pub min_ins: ::core::ffi::c_int,
    pub max_ins: ::core::ffi::c_int,
    pub avg_ins: ::core::ffi::c_int,
    pub rd_len_cutoff: ::core::ffi::c_int,
    pub reverse: ::core::ffi::c_int,
    pub asm_flag: ::core::ffi::c_int,
    pub map_len: ::core::ffi::c_int,
    pub pair_num_cut: ::core::ffi::c_int,
    pub rank: ::core::ffi::c_int,
    pub curr_type: ::core::ffi::c_int,
    pub curr_index: ::core::ffi::c_int,
    pub fp1: *mut FILE,
    pub fp2: *mut FILE,
    pub f1_start: boolean,
    pub f2_start: boolean,
    pub paired: ::core::ffi::c_int,
    pub a1_fname: *mut *mut ::core::ffi::c_char,
    pub a2_fname: *mut *mut ::core::ffi::c_char,
    pub num_a1_file: ::core::ffi::c_int,
    pub num_a2_file: ::core::ffi::c_int,
    pub q1_fname: *mut *mut ::core::ffi::c_char,
    pub q2_fname: *mut *mut ::core::ffi::c_char,
    pub num_q1_file: ::core::ffi::c_int,
    pub num_q2_file: ::core::ffi::c_int,
    pub p_fname: *mut *mut ::core::ffi::c_char,
    pub num_p_file: ::core::ffi::c_int,
    pub s_a_fname: *mut *mut ::core::ffi::c_char,
    pub num_s_a_file: ::core::ffi::c_int,
    pub s_q_fname: *mut *mut ::core::ffi::c_char,
    pub num_s_q_file: ::core::ffi::c_int,
}
pub type LIB_INFO = lib_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pe_info {
    pub insertS: ::core::ffi::c_int,
    pub PE_bound: ::core::ffi::c_longlong,
    pub rank: ::core::ffi::c_int,
    pub pair_num_cut: ::core::ffi::c_int,
}
pub type PE_INFO = pe_info;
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
pub const verboseBufSize: ::core::ffi::c_int = 16384 as ::core::ffi::c_int;
static mut binLight: [ubyte; 16384] = [0; 16384];
static mut probableMatrix: [[ubyte; 4]; 4] = [
    [
        7 as ::core::ffi::c_int as ubyte,
        2 as ::core::ffi::c_int as ubyte,
        1 as ::core::ffi::c_int as ubyte,
        3 as ::core::ffi::c_int as ubyte,
    ],
    [
        2 as ::core::ffi::c_int as ubyte,
        7 as ::core::ffi::c_int as ubyte,
        3 as ::core::ffi::c_int as ubyte,
        1 as ::core::ffi::c_int as ubyte,
    ],
    [
        1 as ::core::ffi::c_int as ubyte,
        3 as ::core::ffi::c_int as ubyte,
        7 as ::core::ffi::c_int as ubyte,
        2 as ::core::ffi::c_int as ubyte,
    ],
    [
        3 as ::core::ffi::c_int as ubyte,
        1 as ::core::ffi::c_int as ubyte,
        2 as ::core::ffi::c_int as ubyte,
        7 as ::core::ffi::c_int as ubyte,
    ],
];
static mut readsInGap: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
static mut buffer_size: ::core::ffi::c_int = 10000000 as ::core::ffi::c_int;
static mut readCounter: ::core::ffi::c_longlong = 0;
static mut mapCounter: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut single_count: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut single_map: ::core::ffi::c_longlong = 0;
static mut ALIGNLEN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut read_c: ::core::ffi::c_int = 0;
static mut rcSeq: *mut *mut ::core::ffi::c_char =
    ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
static mut seqBuffer: *mut *mut ::core::ffi::c_char =
    ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
static mut lenBuffer: *mut ::core::ffi::c_int =
    ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
static mut ctgIdArray: *mut ::core::ffi::c_uint =
    ::core::ptr::null::<::core::ffi::c_uint>() as *mut ::core::ffi::c_uint;
static mut posArray: *mut ::core::ffi::c_int =
    ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
static mut orienArray: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
static mut footprint: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
static mut kmer_c: ::core::ffi::c_int = 0;
static mut hashBanBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut kmerBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut nodeBuffer: *mut *mut kmer_t = ::core::ptr::null::<*mut kmer_t>() as *mut *mut kmer_t;
static mut smallerBuffer: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut indexArray: *mut ::core::ffi::c_uint =
    ::core::ptr::null::<::core::ffi::c_uint>() as *mut ::core::ffi::c_uint;
static mut deletion: *mut ::core::ffi::c_int =
    ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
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
            printf(b"create threads failed\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(1 as ::core::ffi::c_int);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn threadRoutine(mut para: *mut ::core::ffi::c_void) {
    let mut prm: *mut PARAMETER = ::core::ptr::null_mut::<PARAMETER>();
    let mut i: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_uchar = 0;
    prm = para as *mut PARAMETER;
    id = (*prm).threadID;
    loop {
        if *(*prm).selfSignal as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_int;
            while i < kmer_c {
                if !((*hashBanBuffer.offset(i as isize)).wrapping_rem(thrd_num as Kmer)
                    != id as Kmer)
                {
                    searchKmer(i, *KmerSets.offset(id as isize));
                }
                i += 1;
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 2 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_int;
            while i < read_c {
                if !(i % thrd_num != id as ::core::ffi::c_int) {
                    chopKmer4read(i, id as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
                }
                i += 1;
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 3 as ::core::ffi::c_int {
            t = 0 as ::core::ffi::c_int;
            while t < read_c {
                if !(t % thrd_num != id as ::core::ffi::c_int) {
                    parse1read(t, id as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
                }
                t += 1;
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 5 as ::core::ffi::c_int {
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
            break;
        }
        usleep(1 as useconds_t);
    }
}
unsafe extern "C" fn chopKmer4read(mut t: ::core::ffi::c_int, mut threadID: ::core::ffi::c_int) {
    let mut len_seq: ::core::ffi::c_int = *lenBuffer.offset(t as isize);
    if len_seq < overlaplen + 1 as ::core::ffi::c_int {
        return;
    }
    let mut src_seq: *mut ::core::ffi::c_char = *seqBuffer.offset(t as isize);
    let mut bal_seq: *mut ::core::ffi::c_char = *rcSeq.offset(threadID as isize);
    let mut j: ::core::ffi::c_int = 0;
    let mut bal_j: ::core::ffi::c_int = 0;
    let mut hash_ban: Kmer = 0;
    let mut bal_hash_ban: Kmer = 0;
    let mut word: Kmer = 0;
    let mut bal_word: Kmer = 0;
    let mut index: ::core::ffi::c_int = 0;
    word = 0 as Kmer;
    index = 0 as ::core::ffi::c_int;
    while index < overlaplen {
        word <<= 2 as ::core::ffi::c_int;
        word = word.wrapping_add(*src_seq.offset(index as isize) as Kmer);
        index += 1;
    }
    reverseComplementSeq(src_seq, len_seq, bal_seq);
    bal_word = reverseComplement(word, overlaplen);
    bal_j = len_seq - 0 as ::core::ffi::c_int - overlaplen;
    index = *indexArray.offset(t as isize) as ::core::ffi::c_int;
    if word < bal_word {
        hash_ban = hash_kmer(word);
        *kmerBuffer.offset(index as isize) = word;
        *smallerBuffer.offset(index as isize) = 1 as boolean;
        let fresh9 = index;
        index = index + 1;
        *hashBanBuffer.offset(fresh9 as isize) = hash_ban;
    } else {
        bal_hash_ban = hash_kmer(bal_word);
        *kmerBuffer.offset(index as isize) = bal_word;
        *smallerBuffer.offset(index as isize) = 0 as boolean;
        let fresh10 = index;
        index = index + 1;
        *hashBanBuffer.offset(fresh10 as isize) = bal_hash_ban;
    }
    j = 1 as ::core::ffi::c_int;
    while j <= len_seq - overlaplen {
        word = nextKmer(
            word,
            *src_seq.offset((j - 1 as ::core::ffi::c_int + overlaplen) as isize),
        );
        bal_j = len_seq - j - overlaplen;
        bal_word = prevKmer(bal_word, *bal_seq.offset(bal_j as isize));
        if word < bal_word {
            hash_ban = hash_kmer(word);
            *kmerBuffer.offset(index as isize) = word;
            *smallerBuffer.offset(index as isize) = 1 as boolean;
            let fresh11 = index;
            index = index + 1;
            *hashBanBuffer.offset(fresh11 as isize) = hash_ban;
        } else {
            bal_hash_ban = hash_kmer(bal_word);
            *kmerBuffer.offset(index as isize) = bal_word;
            *smallerBuffer.offset(index as isize) = 0 as boolean;
            let fresh12 = index;
            index = index + 1;
            *hashBanBuffer.offset(fresh12 as isize) = bal_hash_ban;
        }
        j += 1;
    }
}
unsafe extern "C" fn searchKmer(mut t: ::core::ffi::c_int, mut kset: *mut KmerSet) {
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = search_kmerset(
        kset,
        *kmerBuffer.offset(t as isize) as ubyte8,
        &raw mut node,
    ) as boolean;
    (*kset).searchCnt = (*kset).searchCnt.wrapping_add(1);
    if found != 0 {
        (*kset).foundCnt = (*kset).foundCnt.wrapping_add(1);
        if (*node).deleted() == 0 {
            let ref mut fresh13 = *nodeBuffer.offset(t as isize);
            *fresh13 = node;
        } else {
            (*kset).delCnt = (*kset).delCnt.wrapping_add(1);
            let ref mut fresh14 = *nodeBuffer.offset(t as isize);
            *fresh14 = ::core::ptr::null_mut::<kmer_t>();
        }
    } else {
        (*kset).searchSpcSeedCnt = (*kset).searchSpcSeedCnt.wrapping_add(1);
        let mut spcFlag: boolean = 0;
        let mut buff_kmer: Kmer = 0;
        let mut spc_kmer: Kmer = 0;
        let mut spc_bases: ubyte2 = 0;
        let mut rs: *mut spcKmer = ::core::ptr::null_mut::<spcKmer>();
        let mut tmpBase: *mut spcBase = ::core::ptr::null_mut::<spcBase>();
        buff_kmer = *kmerBuffer.offset(t as isize);
        spc_kmer = buff_kmer >> 14 as ::core::ffi::c_int & 0xfffffff00 as Kmer
            | buff_kmer >> 12 as ::core::ffi::c_int & 0xc0 as Kmer
            | buff_kmer >> 10 as ::core::ffi::c_int & 0x3c as Kmer
            | buff_kmer >> 6 as ::core::ffi::c_int & 0x3 as Kmer;
        spc_bases = (buff_kmer >> 8 as ::core::ffi::c_int & 0x3000 as Kmer
            | buff_kmer >> 6 as ::core::ffi::c_int & 0xc00 as Kmer
            | buff_kmer >> 2 as ::core::ffi::c_int & 0x3c0 as Kmer
            | buff_kmer & 0x3f as Kmer) as ubyte2;
        spcFlag = search_spckmerset(spcSet, spc_kmer as ubyte8, &raw mut rs) as boolean;
        if spcFlag != 0 {
            (*kset).getSpcSeedCnt = (*kset).getSpcSeedCnt.wrapping_add(1);
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut getFlag: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
            let mut mismatch: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut tmp: ubyte2 = 0;
            let mut mostLastBase: ubyte2 = 0;
            let mut bestSpcBases: ubyte2 = 0;
            let mut min_mis: ::core::ffi::c_int = 31 as ::core::ffi::c_int;
            let mut tmpSpcBase: ubyte2 = 0;
            tmpBase = (*rs).start as *mut spcBase;
            while !tmpBase.is_null() {
                tmpSpcBase = (*tmpBase).spaced_bases();
                tmp = ((spc_bases as ::core::ffi::c_int ^ tmpSpcBase as ::core::ffi::c_int)
                    & 0x5555 as ::core::ffi::c_int
                    | ((spc_bases as ::core::ffi::c_int ^ tmpSpcBase as ::core::ffi::c_int)
                        & 0xaaaa as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ubyte2;
                mismatch = binLight[tmp as usize] as ::core::ffi::c_int;
                if mismatch < min_mis {
                    min_mis = mismatch;
                    mostLastBase = tmp;
                    bestSpcBases = tmpSpcBase;
                    node = (*tmpBase).large_kmer;
                    getFlag = 0 as ::core::ffi::c_int;
                } else if mismatch == min_mis {
                    if (tmp as ::core::ffi::c_int) < mostLastBase as ::core::ffi::c_int {
                        mostLastBase = tmp;
                        bestSpcBases = tmpSpcBase;
                        node = (*tmpBase).large_kmer;
                        getFlag = 1 as ::core::ffi::c_int;
                    } else if tmp as ::core::ffi::c_int == mostLastBase as ::core::ffi::c_int {
                        getFlag = 2 as ::core::ffi::c_int;
                        let mut readBases: ubyte2 = spc_bases;
                        let mut loopBases: ubyte2 = tmpSpcBase;
                        let mut bestBases: ubyte2 = bestSpcBases;
                        let mut mismatchFlag: ubyte2 = tmp;
                        j = 0 as ::core::ffi::c_int;
                        while j < 7 as ::core::ffi::c_int {
                            if mismatchFlag as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int
                                > 0 as ::core::ffi::c_int
                            {
                                if probableMatrix[(readBases as ::core::ffi::c_int
                                    & 0x3 as ::core::ffi::c_int)
                                    as usize][(loopBases
                                    as ::core::ffi::c_int
                                    & 0x3 as ::core::ffi::c_int)
                                    as usize]
                                    as ::core::ffi::c_int
                                    > probableMatrix[(readBases as ::core::ffi::c_int
                                        & 0x3 as ::core::ffi::c_int)
                                        as usize][(bestBases
                                        as ::core::ffi::c_int
                                        & 0x3 as ::core::ffi::c_int)
                                        as usize]
                                        as ::core::ffi::c_int
                                {
                                    mostLastBase = tmp;
                                    bestSpcBases = tmpSpcBase;
                                    node = (*tmpBase).large_kmer;
                                    break;
                                } else if (probableMatrix[(readBases as ::core::ffi::c_int
                                    & 0x3 as ::core::ffi::c_int)
                                    as usize][(loopBases
                                    as ::core::ffi::c_int
                                    & 0x3 as ::core::ffi::c_int)
                                    as usize]
                                    as ::core::ffi::c_int)
                                    < probableMatrix[(readBases as ::core::ffi::c_int
                                        & 0x3 as ::core::ffi::c_int)
                                        as usize][(bestBases
                                        as ::core::ffi::c_int
                                        & 0x3 as ::core::ffi::c_int)
                                        as usize]
                                        as ::core::ffi::c_int
                                {
                                    break;
                                }
                            }
                            mismatchFlag = (mismatchFlag as ::core::ffi::c_int
                                >> 2 as ::core::ffi::c_int)
                                as ubyte2;
                            readBases = (readBases as ::core::ffi::c_int >> 2 as ::core::ffi::c_int)
                                as ubyte2;
                            loopBases = (loopBases as ::core::ffi::c_int >> 2 as ::core::ffi::c_int)
                                as ubyte2;
                            bestBases = (bestBases as ::core::ffi::c_int >> 2 as ::core::ffi::c_int)
                                as ubyte2;
                            j += 1;
                        }
                    }
                }
                tmpBase = (*tmpBase).next as *mut spcBase;
            }
            if getFlag < 0 as ::core::ffi::c_int {
                fprintf(
                    __stderrp,
                    b"getFlag error at %llu\0" as *const u8 as *const ::core::ffi::c_char,
                    *kmerBuffer.offset(t as isize),
                );
                exit(-(1 as ::core::ffi::c_int));
            }
            (*kset).levelGet[getFlag as usize] = (*kset).levelGet[getFlag as usize].wrapping_add(1);
            let ref mut fresh15 = *nodeBuffer.offset(t as isize);
            *fresh15 = node;
        } else {
            let ref mut fresh16 = *nodeBuffer.offset(t as isize);
            *fresh16 = ::core::ptr::null_mut::<kmer_t>();
        }
    };
}
unsafe extern "C" fn parse1read(mut t: ::core::ffi::c_int, mut threadID: ::core::ffi::c_int) {
    let mut j: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut s: ::core::ffi::c_uint = 0;
    let mut contigID: ::core::ffi::c_uint = 0;
    let mut counter2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut counter: ::core::ffi::c_int = 0;
    let mut ctgLen: ::core::ffi::c_uint = 0;
    let mut pos: ::core::ffi::c_uint = 0;
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut isSmaller: boolean = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut maxOcc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut maxNode: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut alldgnLen: ::core::ffi::c_int = if *lenBuffer.offset(t as isize) > ALIGNLEN {
        ALIGNLEN
    } else {
        *lenBuffer.offset(t as isize)
    };
    let mut multi: ::core::ffi::c_int =
        if (alldgnLen - overlaplen + 1 as ::core::ffi::c_int) < 5 as ::core::ffi::c_int {
            5 as ::core::ffi::c_int
        } else {
            alldgnLen - overlaplen + 1 as ::core::ffi::c_int
        };
    let mut start: ::core::ffi::c_uint = 0;
    let mut finish: ::core::ffi::c_uint = 0;
    *footprint.offset(t as isize) = 0 as ::core::ffi::c_char;
    start = *indexArray.offset(t as isize);
    finish = *indexArray.offset((t + 1 as ::core::ffi::c_int) as isize);
    if finish == start {
        *ctgIdArray.offset(t as isize) = 0 as ::core::ffi::c_uint;
        let ref mut fresh6 = *deletion.offset(threadID as isize);
        *fresh6 += 1;
        return;
    }
    j = start;
    while j < finish {
        if !(*nodeBuffer.offset(j as isize)).is_null() {
            counter2 += 1;
        }
        j = j.wrapping_add(1);
    }
    if counter2 < 2 as ::core::ffi::c_int {
        let ref mut fresh7 = *deletion.offset(threadID as isize);
        *fresh7 += 1;
    }
    counter2 = 0 as ::core::ffi::c_int;
    counter = counter2;
    j = start;
    while j < finish {
        node = *nodeBuffer.offset(j as isize);
        if !node.is_null() {
            flag = 1 as ::core::ffi::c_int;
            s = j.wrapping_add(1 as ::core::ffi::c_uint);
            while s < finish {
                if !(*nodeBuffer.offset(s as isize)).is_null() {
                    if (**nodeBuffer.offset(s as isize)).l_links == (*node).l_links {
                        flag += 1;
                        let ref mut fresh8 = *nodeBuffer.offset(s as isize);
                        *fresh8 = ::core::ptr::null_mut::<kmer_t>();
                    }
                }
                s = s.wrapping_add(1);
            }
            if flag >= 2 as ::core::ffi::c_int {
                counter2 += 1;
            }
            if flag >= multi {
                counter += 1;
                if flag > maxOcc {
                    pos = j;
                    maxOcc = flag;
                    maxNode = node;
                }
            }
        }
        j = j.wrapping_add(1);
    }
    if counter == 0 {
        *ctgIdArray.offset(t as isize) = 0 as ::core::ffi::c_uint;
        return;
    }
    if counter2 > 1 as ::core::ffi::c_int {
        *footprint.offset(t as isize) = 1 as ::core::ffi::c_char;
    }
    j = pos;
    i = pos
        .wrapping_sub(start)
        .wrapping_add(1 as ::core::ffi::c_uint);
    node = *nodeBuffer.offset(j as isize);
    isSmaller = *smallerBuffer.offset(j as isize);
    contigID = (*node).l_links as ::core::ffi::c_uint;
    ctgLen = (*contig_array.offset(contigID as isize)).length;
    pos = (*node).r_links() as ::core::ffi::c_uint;
    if (*node).twin() as ::core::ffi::c_int == isSmaller as ::core::ffi::c_int {
        *orienArray.offset(t as isize) = '-' as i32 as ::core::ffi::c_char;
        *ctgIdArray.offset(t as isize) = getTwinCtg(contigID);
        *posArray.offset(t as isize) = ctgLen
            .wrapping_sub(pos)
            .wrapping_sub(overlaplen as ::core::ffi::c_uint)
            .wrapping_sub(i)
            .wrapping_add(1 as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
    } else {
        *orienArray.offset(t as isize) = '+' as i32 as ::core::ffi::c_char;
        *ctgIdArray.offset(t as isize) = contigID;
        *posArray.offset(t as isize) =
            pos.wrapping_sub(i).wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    };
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
unsafe extern "C" fn output1read(mut t: ::core::ffi::c_int, mut outfp: *mut FILE) {
    let mut len: ::core::ffi::c_int = *lenBuffer.offset(t as isize);
    let mut index: ::core::ffi::c_int = 0;
    readsInGap += 1;
    index = 0 as ::core::ffi::c_int;
    while index < len {
        writeChar2tightString(
            *(*seqBuffer.offset(t as isize)).offset(index as isize),
            *rcSeq.offset(1 as ::core::ffi::c_int as isize),
            index,
        );
        index += 1;
    }
    fwrite(
        &raw mut len as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        outfp,
    );
    fwrite(
        ctgIdArray.offset(t as isize) as *mut ::core::ffi::c_uint as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        outfp,
    );
    fwrite(
        posArray.offset(t as isize) as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        outfp,
    );
    fwrite(
        *rcSeq.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
        outfp,
    );
}
unsafe extern "C" fn getReadIngap(
    mut t: ::core::ffi::c_int,
    mut insSize: ::core::ffi::c_int,
    mut outfp: *mut FILE,
    mut readOne: boolean,
) {
    let mut read1: ::core::ffi::c_int = 0;
    let mut read2: ::core::ffi::c_int = 0;
    if readOne != 0 {
        read1 = t;
        read2 = t + 1 as ::core::ffi::c_int;
        *ctgIdArray.offset(read1 as isize) = *ctgIdArray.offset(read2 as isize);
        *posArray.offset(read1 as isize) =
            *posArray.offset(read2 as isize) + insSize - *lenBuffer.offset(read1 as isize);
        output1read(read1, outfp);
    } else {
        read2 = t;
        read1 = t - 1 as ::core::ffi::c_int;
        *ctgIdArray.offset(read2 as isize) = *ctgIdArray.offset(read1 as isize);
        *posArray.offset(read2 as isize) =
            *posArray.offset(read1 as isize) + insSize - *lenBuffer.offset(read2 as isize);
        output1read(read2, outfp);
    };
}
unsafe extern "C" fn recordLongRead(mut outfp: *mut FILE) {
    let mut t: ::core::ffi::c_int = 0;
    t = 0 as ::core::ffi::c_int;
    while t < read_c {
        readCounter += 1;
        if *footprint.offset(t as isize) != 0 {
            output1read(t, outfp);
        }
        t += 1;
    }
}
unsafe extern "C" fn recordAlldgn(
    mut outfp: *mut FILE,
    mut insSize: ::core::ffi::c_int,
    mut outfp2: *mut FILE,
) {
    let mut t: ::core::ffi::c_int = 0;
    let mut ctgId: ::core::ffi::c_int = 0;
    let mut rd1gap: boolean = 0;
    let mut rd2gap: boolean = 0;
    t = 0 as ::core::ffi::c_int;
    while t < read_c {
        readCounter += 1;
        single_count += 1;
        rd2gap = 0 as boolean;
        rd1gap = rd2gap;
        ctgId = *ctgIdArray.offset(t as isize) as ::core::ffi::c_int;
        if !outfp2.is_null() && t % 2 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            if *ctgIdArray.offset(t as isize) < 1 as ::core::ffi::c_uint
                && *ctgIdArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                    > 0 as ::core::ffi::c_uint
            {
                getReadIngap(t, insSize, outfp2, 0 as boolean);
                rd2gap = 1 as boolean;
            } else if *ctgIdArray.offset(t as isize) > 0 as ::core::ffi::c_uint
                && *ctgIdArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                    < 1 as ::core::ffi::c_uint
            {
                getReadIngap(t - 1 as ::core::ffi::c_int, insSize, outfp2, 1 as boolean);
                rd1gap = 1 as boolean;
            }
        }
        if !(ctgId < 1 as ::core::ffi::c_int) {
            mapCounter += 1;
            single_map += 1;
            fprintf(
                outfp,
                b"%lld\t%u\t%d\t%c\n\0" as *const u8 as *const ::core::ffi::c_char,
                readCounter,
                *ctgIdArray.offset(t as isize),
                *posArray.offset(t as isize),
                *orienArray.offset(t as isize) as ::core::ffi::c_int,
            );
            if !(t % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int) {
                if !outfp2.is_null()
                    && *footprint.offset((t - 1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int
                        != 0
                    && rd1gap == 0
                {
                    output1read(t - 1 as ::core::ffi::c_int, outfp2);
                }
                if !outfp2.is_null()
                    && *footprint.offset(t as isize) as ::core::ffi::c_int != 0
                    && rd2gap == 0
                {
                    output1read(t, outfp2);
                }
            }
        }
        t += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn basicContigInfo(mut infile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut lldne: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut length: ::core::ffi::c_int = 0;
    let mut bal_ed: ::core::ffi::c_int = 0;
    let mut num_all: ::core::ffi::c_int = 0;
    let mut num_long: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.ContigIndex\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fgets(
        &raw mut lldne as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    );
    sscanf(
        (&raw mut lldne as *mut ::core::ffi::c_char).offset(8 as ::core::ffi::c_int as isize),
        b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut num_all,
        &raw mut num_long,
    );
    num_ctg = num_all as ::core::ffi::c_uint;
    contig_array = ckalloc(
        ((num_all + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<CONTIG>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut CONTIG;
    fgets(
        &raw mut lldne as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    );
    num_long = 0 as ::core::ffi::c_int;
    while !fgets(
        &raw mut lldne as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        sscanf(
            &raw mut lldne as *mut ::core::ffi::c_char,
            b"%d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut index,
            &raw mut length,
            &raw mut bal_ed,
        );
        num_long += 1;
        (*contig_array.offset(num_long as isize)).length = length as ::core::ffi::c_uint;
        let ref mut fresh4 = *contig_array.offset(num_long as isize);
        (*fresh4).set_bal_edge(
            (bal_ed + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
        );
        if index != num_long {
            printf(
                b"basicContigInfo: %d vs %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                index,
                num_long,
            );
        }
        if bal_ed == 0 as ::core::ffi::c_int {
            continue;
        }
        num_long += 1;
        (*contig_array.offset(num_long as isize)).length = length as ::core::ffi::c_uint;
        let ref mut fresh5 = *contig_array.offset(num_long as isize);
        (*fresh5).set_bal_edge(
            (-bal_ed + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
        );
    }
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn prlRead2Ctg(
    mut libfile: *mut ::core::ffi::c_char,
    mut outfile: *mut ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_longlong = 0;
    let mut src_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut outfp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut libNo: ::core::ffi::c_int = 0;
    let mut prevLibNo: ::core::ffi::c_int = 0;
    let mut insSize: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0;
    let mut pairs: boolean = 1 as boolean;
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
    maxReadLen = 0 as ::core::ffi::c_int;
    maxNameLen = 256 as ::core::ffi::c_int;
    scan_libInfo(libfile);
    alloc_pe_mem(num_libs);
    if maxReadLen == 0 {
        maxReadLen = 100 as ::core::ffi::c_int;
    }
    if maxReadLen > maxReadLen4all {
        maxReadLen4all = maxReadLen;
    }
    fflush(__stdoutp);
    let mut spc_i: ubyte2 = 0;
    let mut spc_j: ubyte2 = 0;
    spc_i = 0 as ubyte2;
    while (spc_i as ::core::ffi::c_int) < 16384 as ::core::ffi::c_int {
        binLight[spc_i as usize] = 0 as ubyte;
        spc_j = spc_i;
        while spc_j != 0 {
            binLight[spc_i as usize] = binLight[spc_i as usize].wrapping_add(1);
            spc_j = (spc_j as ::core::ffi::c_int
                & spc_j as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                as ubyte2;
        }
        spc_i = spc_i.wrapping_add(1);
    }
    spcSet = init_spckmerset(
        (**KmerSets.offset((thrd_num - 1 as ::core::ffi::c_int) as isize))
            .size
            .wrapping_mul(thrd_num as ubyte8),
        0.77f32,
    );
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        buildSpcKmerSet(*KmerSets.offset(i as isize), spcSet);
        if verbosity >> 0 as ::core::ffi::c_int != 0 {
            snprintf(
                &raw mut verboseStr as *mut ::core::ffi::c_char,
                verboseBufSize as size_t,
                b"%lldth spaced bases set build complete.\0" as *const u8
                    as *const ::core::ffi::c_char,
                i,
            );
            fprintf(
                __stderrp,
                b"[%s]:%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                b"prlRead2Ctg\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut verboseStr as *mut ::core::ffi::c_char,
            );
        }
        i += 1;
    }
    src_name = ckalloc(
        ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    next_name = ckalloc(
        ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    kmerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    hashBanBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    nodeBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<*mut kmer_t>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut kmer_t;
    smallerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    maxReadNum = buffer_size / (maxReadLen - overlaplen + 1 as ::core::ffi::c_int);
    maxReadNum = if maxReadNum % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        maxReadNum
    } else {
        maxReadNum - 1 as ::core::ffi::c_int
    };
    seqBuffer = ckalloc(
        (maxReadNum as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    lenBuffer = ckalloc(
        (maxReadNum as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    indexArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    ctgIdArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    posArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    orienArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    footprint = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        let ref mut fresh0 = *seqBuffer.offset(i as isize);
        *fresh0 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i += 1;
    }
    rcSeq = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    deletion = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    *thrdSignal
        .as_mut_ptr()
        .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uchar;
    *deletion.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        let ref mut fresh1 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh1 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0 as ::core::ffi::c_int;
        *thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0 as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh2 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh2 = thrdSignal
            .as_mut_ptr()
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh3 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh3 = thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize)
            as *mut ::core::ffi::c_uchar;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    if contig_array.is_null() {
        basicContigInfo(outfile);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.readInGap\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    outfp2 = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.readOnContig\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fo = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fo,
        b"read\tcontig\tpos\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    mapCounter = 0 as ::core::ffi::c_longlong;
    readCounter = mapCounter;
    single_count = 0 as ::core::ffi::c_longlong;
    single_map = single_count;
    readsInGap = 0 as ::core::ffi::c_longlong;
    gradsCounter = readsInGap as ::core::ffi::c_int;
    readNumBack = gradsCounter as ::core::ffi::c_longlong;
    libNo = readNumBack as ::core::ffi::c_int;
    i = libNo as ::core::ffi::c_longlong;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    kmer_c = n_solexa as ::core::ffi::c_int;
    prevLibNo = -(1 as ::core::ffi::c_int);
    loop {
        flag = read1seqInLib(
            *seqBuffer.offset(read_c as isize),
            next_name,
            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
            &raw mut libNo,
            pairs,
            0 as ::core::ffi::c_uchar,
        );
        if !(flag as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
            break;
        }
        if libNo != prevLibNo {
            prevLibNo = libNo;
            insSize = (*lib_array.offset(libNo as isize)).avg_ins;
            ALIGNLEN = (*lib_array.offset(libNo as isize)).map_len;
            if insSize > 1000 as ::core::ffi::c_int {
                ALIGNLEN = if ALIGNLEN < 35 as ::core::ffi::c_int {
                    35 as ::core::ffi::c_int
                } else {
                    ALIGNLEN
                };
            } else {
                ALIGNLEN = if ALIGNLEN < 32 as ::core::ffi::c_int {
                    32 as ::core::ffi::c_int
                } else {
                    ALIGNLEN
                };
            }
        }
        if insSize > 1000 as ::core::ffi::c_int {
            ALIGNLEN = if ALIGNLEN
                < *lenBuffer.offset(read_c as isize) / 2 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            {
                *lenBuffer.offset(read_c as isize) / 2 as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int
            } else {
                ALIGNLEN
            };
        }
        *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
        if *lenBuffer.offset(read_c as isize) >= overlaplen + 1 as ::core::ffi::c_int {
            kmer_c += *lenBuffer.offset(read_c as isize) - overlaplen + 1 as ::core::ffi::c_int;
        }
        read_c += 1;
        if read_c == maxReadNum {
            *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
            sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            recordAlldgn(fo, insSize, outfp2);
            kmer_c = 0 as ::core::ffi::c_int;
            read_c = 0 as ::core::ffi::c_int;
        }
    }
    if read_c != 0 {
        *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        recordAlldgn(fo, insSize, outfp2);
    }
    if readCounter != 0 {
        printf(
            b"[%s]total %llu reads , map-rate (%.1f)%%\n\0" as *const u8
                as *const ::core::ffi::c_char,
            b"prlRead2Ctg\0" as *const u8 as *const ::core::ffi::c_char,
            readCounter,
            (mapCounter as ::core::ffi::c_float / readCounter as ::core::ffi::c_float
                * 100 as ::core::ffi::c_int as ::core::ffi::c_float)
                as ::core::ffi::c_double,
        );
    }
    sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    fclose(fo);
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.peGrads\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fo = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fo,
        b"grads&num: %d\t%lld\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        gradsCounter,
        n_solexa,
        maxReadLen4all,
    );
    if pairs != 0 {
        if !(gradsCounter != 0) {
            printf(b"no paired reads found\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i = 0 as ::core::ffi::c_longlong;
        while i < gradsCounter as ::core::ffi::c_longlong {
            fprintf(
                fo,
                b"%d\t%lld\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*pes.offset(i as isize)).insertS,
                (*pes.offset(i as isize)).PE_bound,
                (*pes.offset(i as isize)).rank,
                (*pes.offset(i as isize)).pair_num_cut,
            );
            i += 1;
        }
    }
    fclose(fo);
    fclose(outfp2);
    free_pe_mem();
    free_libs();
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        *deletion.offset(0 as ::core::ffi::c_int as isize) +=
            *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        free(*rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    let mut searchCntTot: ubyte8 = 0 as ubyte8;
    let mut foundCntTot: ubyte8 = 0 as ubyte8;
    let mut delCntTot: ubyte8 = 0 as ubyte8;
    let mut searchSpcSeedCntTot: ubyte8 = 0 as ubyte8;
    let mut getSpcSeedCntTot: ubyte8 = 0 as ubyte8;
    let mut levelGet1: ubyte8 = 0 as ubyte8;
    let mut levelGet2: ubyte8 = 0 as ubyte8;
    let mut levelGet3: ubyte8 = 0 as ubyte8;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        searchCntTot = searchCntTot.wrapping_add((**KmerSets.offset(i as isize)).searchCnt);
        foundCntTot = foundCntTot.wrapping_add((**KmerSets.offset(i as isize)).foundCnt);
        delCntTot = delCntTot.wrapping_add((**KmerSets.offset(i as isize)).delCnt);
        searchSpcSeedCntTot =
            searchSpcSeedCntTot.wrapping_add((**KmerSets.offset(i as isize)).searchSpcSeedCnt);
        getSpcSeedCntTot =
            getSpcSeedCntTot.wrapping_add((**KmerSets.offset(i as isize)).getSpcSeedCnt);
        levelGet1 = levelGet1.wrapping_add(
            (**KmerSets.offset(i as isize)).levelGet[0 as ::core::ffi::c_int as usize],
        );
        levelGet2 = levelGet2.wrapping_add(
            (**KmerSets.offset(i as isize)).levelGet[1 as ::core::ffi::c_int as usize],
        );
        levelGet3 = levelGet3.wrapping_add(
            (**KmerSets.offset(i as isize)).levelGet[2 as ::core::ffi::c_int as usize],
        );
        i += 1;
    }
    fprintf(
        __stderrp,
        b"SEARCH: Search %llu, get %llu, deleted %llu\n\0" as *const u8
            as *const ::core::ffi::c_char,
        searchCntTot,
        foundCntTot,
        delCntTot,
    );
    fprintf(
        __stderrp,
        b"SPACED SEED: Search %llu, get %llu, LVnum %llu, LVpos %llu, LVpro %llu\n\0" as *const u8
            as *const ::core::ffi::c_char,
        searchSpcSeedCntTot,
        getSpcSeedCntTot,
        levelGet1,
        levelGet2,
        levelGet3,
    );
    free(rcSeq as *mut ::core::ffi::c_void);
    free(deletion as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(seqBuffer as *mut ::core::ffi::c_void);
    free(lenBuffer as *mut ::core::ffi::c_void);
    free(indexArray as *mut ::core::ffi::c_void);
    free(kmerBuffer as *mut ::core::ffi::c_void);
    free(smallerBuffer as *mut ::core::ffi::c_void);
    free(hashBanBuffer as *mut ::core::ffi::c_void);
    free(nodeBuffer as *mut ::core::ffi::c_void);
    free(ctgIdArray as *mut ::core::ffi::c_void);
    free(posArray as *mut ::core::ffi::c_void);
    free(orienArray as *mut ::core::ffi::c_void);
    free(footprint as *mut ::core::ffi::c_void);
    free(src_name as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    if !contig_array.is_null() {
        free(contig_array as *mut ::core::ffi::c_void);
        contig_array = ::core::ptr::null_mut::<CONTIG>();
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
#[no_mangle]
pub unsafe extern "C" fn prlLongRead2Ctg(
    mut libfile: *mut ::core::ffi::c_char,
    mut outfile: *mut ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_longlong = 0;
    let mut src_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut outfp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut libNo: ::core::ffi::c_int = 0;
    let mut prevLibNo: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0;
    let mut pairs: boolean = 0 as boolean;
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
    maxReadLen = 0 as ::core::ffi::c_int;
    maxNameLen = 256 as ::core::ffi::c_int;
    scan_libInfo(libfile);
    if maxReadLen == 0 {
        maxReadLen = 100 as ::core::ffi::c_int;
    }
    let mut longReadLen: ::core::ffi::c_int = getMaxLongReadLen(num_libs);
    if longReadLen < 1 as ::core::ffi::c_int {
        return;
    }
    maxReadLen4all = if maxReadLen < longReadLen {
        longReadLen
    } else {
        maxReadLen
    };
    maxReadLen = longReadLen;
    src_name = ckalloc(
        ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    next_name = ckalloc(
        ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    kmerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    hashBanBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    nodeBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<*mut kmer_t>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut kmer_t;
    smallerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    maxReadNum = buffer_size / (maxReadLen - overlaplen + 1 as ::core::ffi::c_int);
    maxReadNum = if maxReadNum % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        maxReadNum
    } else {
        maxReadNum - 1 as ::core::ffi::c_int
    };
    seqBuffer = ckalloc(
        (maxReadNum as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    lenBuffer = ckalloc(
        (maxReadNum as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    indexArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    ctgIdArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    posArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    orienArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    footprint = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        let ref mut fresh17 = *seqBuffer.offset(i as isize);
        *fresh17 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i += 1;
    }
    rcSeq = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    deletion = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    *thrdSignal
        .as_mut_ptr()
        .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uchar;
    *deletion.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        let ref mut fresh18 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh18 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0 as ::core::ffi::c_int;
        *thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0 as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh19 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh19 = thrdSignal
            .as_mut_ptr()
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh20 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh20 = thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize)
            as *mut ::core::ffi::c_uchar;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    if contig_array.is_null() {
        basicContigInfo(outfile);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.longReadInGap\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    outfp2 = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    readCounter = 0 as ::core::ffi::c_longlong;
    i = libNo as ::core::ffi::c_longlong;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    kmer_c = n_solexa as ::core::ffi::c_int;
    prevLibNo = -(1 as ::core::ffi::c_int);
    loop {
        flag = read1seqInLib(
            *seqBuffer.offset(read_c as isize),
            next_name,
            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
            &raw mut libNo,
            pairs,
            4 as ::core::ffi::c_uchar,
        );
        if !(flag as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
            break;
        }
        if libNo != prevLibNo {
            prevLibNo = libNo;
            ALIGNLEN = (*lib_array.offset(libNo as isize)).map_len;
            ALIGNLEN = if ALIGNLEN < 35 as ::core::ffi::c_int {
                35 as ::core::ffi::c_int
            } else {
                ALIGNLEN
            };
        }
        *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
        if *lenBuffer.offset(read_c as isize) >= overlaplen + 1 as ::core::ffi::c_int {
            kmer_c += *lenBuffer.offset(read_c as isize) - overlaplen + 1 as ::core::ffi::c_int;
        }
        read_c += 1;
        if read_c == maxReadNum {
            *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
            sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            recordLongRead(outfp2);
            kmer_c = 0 as ::core::ffi::c_int;
            read_c = 0 as ::core::ffi::c_int;
        }
    }
    if read_c != 0 {
        *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        recordLongRead(outfp2);
    }
    sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    fclose(outfp2);
    free_libs();
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        *deletion.offset(0 as ::core::ffi::c_int as isize) +=
            *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        free(*rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(rcSeq as *mut ::core::ffi::c_void);
    free(deletion as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(seqBuffer as *mut ::core::ffi::c_void);
    free(lenBuffer as *mut ::core::ffi::c_void);
    free(indexArray as *mut ::core::ffi::c_void);
    free(kmerBuffer as *mut ::core::ffi::c_void);
    free(smallerBuffer as *mut ::core::ffi::c_void);
    free(hashBanBuffer as *mut ::core::ffi::c_void);
    free(nodeBuffer as *mut ::core::ffi::c_void);
    free(ctgIdArray as *mut ::core::ffi::c_void);
    free(posArray as *mut ::core::ffi::c_void);
    free(orienArray as *mut ::core::ffi::c_void);
    free(footprint as *mut ::core::ffi::c_void);
    free(src_name as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
