use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    pub type __tamFile_t;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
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
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn exit(_: ::core::ffi::c_int) -> !;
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
    fn gzopen(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> gzFile;
    fn gzwrite(
        file: gzFile,
        buf: voidpc,
        len: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn gzprintf(
        file: gzFile,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn gzclose(file: gzFile) -> ::core::ffi::c_int;
    fn search_kmerset(
        set: *mut KmerSet,
        seq: Kmer,
        rs: *mut *mut kmer_t,
    ) -> ::core::ffi::c_int;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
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
    fn free_libs();
    fn read1seqInLib(
        src_seq: *mut ::core::ffi::c_char,
        src_name: *mut ::core::ffi::c_char,
        len_seq: *mut ::core::ffi::c_int,
        libNo: *mut ::core::ffi::c_int,
        pair: boolean,
        asm_ctg: ::core::ffi::c_uchar,
        type_0: *mut ::core::ffi::c_int,
    ) -> boolean;
    fn free_pe_mem();
    fn alloc_pe_mem(gradsCounter_0: ::core::ffi::c_int);
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerLeftBitMoveBy2(word: Kmer) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn prevKmer(next: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn hash_kmer(kmer: Kmer) -> ubyte8;
    fn getMaxLongReadLen(num_libs_0: ::core::ffi::c_int) -> ::core::ffi::c_int;
    static mut fill: boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut gLineLen: ::core::ffi::c_int;
    static mut gStr: *mut ::core::ffi::c_char;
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
pub type int32_t = i32;
pub type int64_t = i64;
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
pub type uint32_t = u32;
pub type useconds_t = __darwin_useconds_t;
pub type pthread_attr_t = __darwin_pthread_attr_t;
pub type pthread_t = __darwin_pthread_t;
pub type boolean = ::core::ffi::c_char;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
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
pub type voidpc = *const ::core::ffi::c_void;
pub type voidp = *mut ::core::ffi::c_void;
pub type gzFile = voidp;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BGZF {
    pub file_descriptor: ::core::ffi::c_int,
    pub open_mode: ::core::ffi::c_char,
    pub owned_file: bool,
    pub is_uncompressed: bool,
    pub file: *mut FILE,
    pub uncompressed_block_size: ::core::ffi::c_int,
    pub compressed_block_size: ::core::ffi::c_int,
    pub uncompressed_block: *mut ::core::ffi::c_void,
    pub compressed_block: *mut ::core::ffi::c_void,
    pub block_address: int64_t,
    pub block_length: ::core::ffi::c_int,
    pub block_offset: ::core::ffi::c_int,
    pub cache_size: ::core::ffi::c_int,
    pub error: *const ::core::ffi::c_char,
    pub cache: *mut ::core::ffi::c_void,
}
pub type bamFile = *mut BGZF;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bam_header_t {
    pub n_targets: int32_t,
    pub target_name: *mut *mut ::core::ffi::c_char,
    pub target_len: *mut uint32_t,
    pub dict: *mut ::core::ffi::c_void,
    pub hash: *mut ::core::ffi::c_void,
    pub rg2lib: *mut ::core::ffi::c_void,
    pub l_text: ::core::ffi::c_int,
    pub text: *mut ::core::ffi::c_char,
}
pub type tamFile = *mut __tamFile_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct samfile_t {
    pub type_0: ::core::ffi::c_int,
    pub x: C2RustUnnamed,
    pub header: *mut bam_header_t,
    pub handle: *mut ::core::ffi::c_void,
    pub modern_header: *mut ::core::ffi::c_void,
    pub modern_record: *mut ::core::ffi::c_void,
    pub line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub tamr: tamFile,
    pub bam: bamFile,
    pub tamw: *mut FILE,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer {
    pub high1: ::core::ffi::c_ulonglong,
    pub low1: ::core::ffi::c_ulonglong,
    pub high2: ::core::ffi::c_ulonglong,
    pub low2: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct connection {
    pub contigID: ::core::ffi::c_uint,
    pub gapLen: ::core::ffi::c_int,
    pub maxGap: ::core::ffi::c_ushort,
    pub minGap: ::core::ffi::c_uchar,
    #[bitfield(name = "bySmall", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "weakPoint", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    #[bitfield(name = "smallIns", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    #[bitfield(name = "newIns", ty = "::core::ffi::c_uchar", bits = "3..=3")]
    pub bySmall_weakPoint_smallIns_newIns: [u8; 1],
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
    #[bitfield(name = "bubbleInScaff", ty = "::core::ffi::c_uchar", bits = "6..=6")]
    pub bal_edge_mask_flag_multi_inSubGraph_bubbleInScaff: [u8; 1],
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
    pub fp3: *mut samfile_t,
    pub b_fname: *mut *mut ::core::ffi::c_char,
    pub num_b_file: ::core::ffi::c_int,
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
static mut readsInGap: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
static mut buffer_size: ::core::ffi::c_int = 100000000 as ::core::ffi::c_int;
static mut readCounter: ::core::ffi::c_longlong = 0;
static mut mapCounter: ::core::ffi::c_longlong = 0;
static mut ALIGNLEN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut read_c: ::core::ffi::c_int = 0;
static mut rcSeq: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut seqBuffer: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut lenBuffer: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut ctgIdArray: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
static mut posArray: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut orienArray: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut footprint: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut read_name: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut kmer_c: ::core::ffi::c_int = 0;
static mut kmerBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut hashBanBuffer: *mut ubyte8 = ::core::ptr::null::<ubyte8>() as *mut ubyte8;
static mut nodeBuffer: *mut *mut kmer_t = ::core::ptr::null::<*mut kmer_t>()
    as *mut *mut kmer_t;
static mut smallerBuffer: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut indexArray: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
static mut insSizeArray: *mut ::core::ffi::c_int = ::core::ptr::null::<
    ::core::ffi::c_int,
>() as *mut ::core::ffi::c_int;
static mut deletion: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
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
                if !((*hashBanBuffer.offset(i as isize)).wrapping_rem(thrd_num as ubyte8)
                    != id as ubyte8)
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
                    parse1read(t);
                }
                t += 1;
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 5 as ::core::ffi::c_int {
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
            break;
        }
        usleep(1 as useconds_t);
    };
}
unsafe extern "C" fn chopKmer4read(
    mut t: ::core::ffi::c_int,
    mut threadID: ::core::ffi::c_int,
) {
    let mut len_seq: ::core::ffi::c_int = *lenBuffer.offset(t as isize);
    if len_seq < overlaplen + 1 as ::core::ffi::c_int {
        return;
    }
    let mut src_seq: *mut ::core::ffi::c_char = *seqBuffer.offset(t as isize);
    let mut bal_seq: *mut ::core::ffi::c_char = *rcSeq.offset(threadID as isize);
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
        *smallerBuffer.offset(index as isize) = 1 as boolean;
        let fresh8 = index;
        index = index + 1;
        *hashBanBuffer.offset(fresh8 as isize) = hash_ban;
    } else {
        bal_hash_ban = hash_kmer(bal_word);
        *kmerBuffer.offset(index as isize) = bal_word;
        *smallerBuffer.offset(index as isize) = 0 as boolean;
        let fresh9 = index;
        index = index + 1;
        *hashBanBuffer.offset(fresh9 as isize) = bal_hash_ban;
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
            *smallerBuffer.offset(index as isize) = 1 as boolean;
            let fresh10 = index;
            index = index + 1;
            *hashBanBuffer.offset(fresh10 as isize) = hash_ban;
        } else {
            bal_hash_ban = hash_kmer(bal_word);
            *kmerBuffer.offset(index as isize) = bal_word;
            *smallerBuffer.offset(index as isize) = 0 as boolean;
            let fresh11 = index;
            index = index + 1;
            *hashBanBuffer.offset(fresh11 as isize) = bal_hash_ban;
        }
        j += 1;
    }
}
unsafe extern "C" fn searchKmer(mut t: ::core::ffi::c_int, mut kset: *mut KmerSet) {
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = search_kmerset(
        kset,
        *kmerBuffer.offset(t as isize),
        &raw mut node,
    ) as boolean;
    if found as ::core::ffi::c_int != 0 && (*node).deleted() == 0 {
        let ref mut fresh12 = *nodeBuffer.offset(t as isize);
        *fresh12 = node;
    } else {
        let ref mut fresh13 = *nodeBuffer.offset(t as isize);
        *fresh13 = ::core::ptr::null_mut::<kmer_t>();
    };
}
unsafe extern "C" fn parse1read(mut t: ::core::ffi::c_int) {
    let mut j: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut s: ::core::ffi::c_uint = 0;
    let mut contigID: ::core::ffi::c_uint = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut counter2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ctgLen: ::core::ffi::c_uint = 0;
    let mut pos: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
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
    let mut multi: ::core::ffi::c_int = if (alldgnLen - overlaplen
        + 1 as ::core::ffi::c_int) < 2 as ::core::ffi::c_int
    {
        2 as ::core::ffi::c_int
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
        return;
    }
    j = start;
    while j < finish {
        node = *nodeBuffer.offset(j as isize);
        if !node.is_null() {
            flag = 1 as ::core::ffi::c_int;
            s = j.wrapping_add(1 as ::core::ffi::c_uint);
            while s < finish {
                if !(*nodeBuffer.offset(s as isize)).is_null() {
                    if (**nodeBuffer.offset(s as isize)).l_links.contigId
                        == (*node).l_links.contigId
                    {
                        flag += 1;
                        let ref mut fresh7 = *nodeBuffer.offset(s as isize);
                        *fresh7 = ::core::ptr::null_mut::<kmer_t>();
                    }
                }
                s = s.wrapping_add(1);
            }
            if overlaplen < 32 as ::core::ffi::c_int && flag >= 2 as ::core::ffi::c_int
                || overlaplen > 32 as ::core::ffi::c_int
            {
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
    i = pos.wrapping_sub(start).wrapping_add(1 as ::core::ffi::c_uint);
    node = *nodeBuffer.offset(j as isize);
    isSmaller = *smallerBuffer.offset(j as isize);
    contigID = (*node).l_links.contigId as ::core::ffi::c_uint;
    ctgLen = (*contig_array.offset(contigID as isize)).length;
    pos = (*node).r_links() as ::core::ffi::c_uint;
    if (*node).twin() as ::core::ffi::c_int == isSmaller as ::core::ffi::c_int {
        *orienArray.offset(t as isize) = '-' as i32 as ::core::ffi::c_char;
        *ctgIdArray.offset(t as isize) = getTwinCtg(contigID);
        *posArray.offset(t as isize) = ctgLen
            .wrapping_sub(pos)
            .wrapping_sub(overlaplen as ::core::ffi::c_uint)
            .wrapping_sub(i)
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    } else {
        *orienArray.offset(t as isize) = '+' as i32 as ::core::ffi::c_char;
        *ctgIdArray.offset(t as isize) = contigID;
        *posArray.offset(t as isize) = pos
            .wrapping_sub(i)
            .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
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
    };
}
unsafe extern "C" fn locate1read(mut t: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut finish: ::core::ffi::c_int = 0;
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut contigID: ::core::ffi::c_uint = 0;
    let mut pos: ::core::ffi::c_int = 0;
    let mut ctgLen: ::core::ffi::c_int = 0;
    let mut isSmaller: boolean = 0;
    start = *indexArray.offset(t as isize) as ::core::ffi::c_int;
    finish = *indexArray.offset((t + 1 as ::core::ffi::c_int) as isize)
        as ::core::ffi::c_int;
    j = start;
    while j < finish {
        node = *nodeBuffer.offset(j as isize);
        if !node.is_null() {
            i = j - start + 1 as ::core::ffi::c_int;
            isSmaller = *smallerBuffer.offset(j as isize);
            contigID = (*node).l_links.contigId as ::core::ffi::c_uint;
            ctgLen = (*contig_array.offset(contigID as isize)).length
                as ::core::ffi::c_int;
            pos = (*node).r_links() as ::core::ffi::c_int;
            if (*node).twin() as ::core::ffi::c_int == isSmaller as ::core::ffi::c_int {
                *ctgIdArray.offset(t as isize) = getTwinCtg(contigID);
                *posArray.offset(t as isize) = ctgLen - pos - overlaplen - i
                    + 1 as ::core::ffi::c_int;
            } else {
                *ctgIdArray.offset(t as isize) = contigID;
                *posArray.offset(t as isize) = pos - i + 1 as ::core::ffi::c_int;
            }
        }
        j += 1;
    }
}
unsafe extern "C" fn output1read_gz(
    mut t: ::core::ffi::c_int,
    mut outfp: *mut gzFile,
    mut outfp2: *mut gzFile,
    mut orien: ::core::ffi::c_char,
    mut dhflag: ::core::ffi::c_int,
) {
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
    gzwrite(
        outfp as gzFile,
        &raw mut len as voidpc,
        ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
    );
    gzwrite(
        outfp as gzFile,
        ctgIdArray.offset(t as isize) as *mut ::core::ffi::c_uint as voidpc,
        ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
    );
    gzwrite(
        outfp as gzFile,
        posArray.offset(t as isize) as *mut ::core::ffi::c_int as voidpc,
        ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
    );
    gzwrite(
        outfp as gzFile,
        *rcSeq.offset(1 as ::core::ffi::c_int as isize) as voidpc,
        (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
    );
    if fill as ::core::ffi::c_int != 0
        && *insSizeArray.offset(t as isize) < 2000 as ::core::ffi::c_int
        && len > 0 as ::core::ffi::c_int
    {
        gzprintf(
            outfp2 as gzFile,
            b">%d\t%d\t%d\t%c\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            len,
            *ctgIdArray.offset(t as isize),
            *posArray.offset(t as isize),
            orien as ::core::ffi::c_int,
            *insSizeArray.offset(t as isize),
            dhflag,
        );
        index = 0 as ::core::ffi::c_int;
        while index < len {
            gzprintf(
                outfp2 as gzFile,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"ACTG\0",
                )[*(*seqBuffer.offset(t as isize)).offset(index as isize)
                    as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            );
            index += 1;
        }
        gzprintf(outfp2 as gzFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
unsafe extern "C" fn output1read(
    mut t: ::core::ffi::c_int,
    mut outfp1: *mut FILE,
    mut outfp2: *mut FILE,
    mut orien: ::core::ffi::c_char,
    mut dhflag: ::core::ffi::c_int,
) {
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
        outfp1,
    );
    fwrite(
        ctgIdArray.offset(t as isize) as *mut ::core::ffi::c_uint
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        outfp1,
    );
    fwrite(
        posArray.offset(t as isize) as *mut ::core::ffi::c_int
            as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        outfp1,
    );
    fwrite(
        *rcSeq.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
        outfp1,
    );
    if fill as ::core::ffi::c_int != 0
        && *insSizeArray.offset(t as isize) < 2000 as ::core::ffi::c_int
        && len > 0 as ::core::ffi::c_int
    {
        fprintf(
            outfp2,
            b">%d\t%d\t%d\t%c\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            len,
            *ctgIdArray.offset(t as isize),
            *posArray.offset(t as isize),
            orien as ::core::ffi::c_int,
            *insSizeArray.offset(t as isize),
            dhflag,
        );
        index = 0 as ::core::ffi::c_int;
        while index < len {
            fprintf(
                outfp2,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"ACTG\0",
                )[*(*seqBuffer.offset(t as isize)).offset(index as isize)
                    as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            );
            index += 1;
        }
        fprintf(outfp2, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
unsafe extern "C" fn getPEreadOnContig(
    mut t: ::core::ffi::c_int,
    mut outfp: *mut gzFile,
) {
    let mut len1: ::core::ffi::c_int = 0;
    let mut len2: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut orien1: ::core::ffi::c_char = 0;
    let mut orien2: ::core::ffi::c_char = 0;
    len1 = *lenBuffer.offset((t - 1 as ::core::ffi::c_int) as isize);
    len2 = *lenBuffer.offset(t as isize);
    orien1 = *orienArray.offset((t - 1 as ::core::ffi::c_int) as isize);
    orien2 = *orienArray.offset(t as isize);
    if *insSizeArray.offset(t as isize) < 2000 as ::core::ffi::c_int
        && *insSizeArray.offset(t as isize)
            == *insSizeArray.offset((t - 1 as ::core::ffi::c_int) as isize)
    {
        gzwrite(
            outfp as gzFile,
            &raw mut len1 as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            ctgIdArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                as *mut ::core::ffi::c_uint as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            posArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                as *mut ::core::ffi::c_int as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            &raw mut orien1 as voidpc,
            ::core::mem::size_of::<::core::ffi::c_char>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            insSizeArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                as *mut ::core::ffi::c_int as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        index = 0 as ::core::ffi::c_int;
        while index < len1 {
            writeChar2tightString(
                *(*seqBuffer.offset((t - 1 as ::core::ffi::c_int) as isize))
                    .offset(index as isize),
                *rcSeq.offset(1 as ::core::ffi::c_int as isize),
                index,
            );
            index += 1;
        }
        gzwrite(
            outfp as gzFile,
            *rcSeq.offset(1 as ::core::ffi::c_int as isize) as voidpc,
            (len1 / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            &raw mut len2 as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            ctgIdArray.offset(t as isize) as *mut ::core::ffi::c_uint as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            posArray.offset(t as isize) as *mut ::core::ffi::c_int as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            &raw mut orien2 as voidpc,
            ::core::mem::size_of::<::core::ffi::c_char>() as ::core::ffi::c_uint,
        );
        gzwrite(
            outfp as gzFile,
            insSizeArray.offset(t as isize) as *mut ::core::ffi::c_int as voidpc,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        );
        index = 0 as ::core::ffi::c_int;
        while index < len2 {
            writeChar2tightString(
                *(*seqBuffer.offset(t as isize)).offset(index as isize),
                *rcSeq.offset(1 as ::core::ffi::c_int as isize),
                index,
            );
            index += 1;
        }
        gzwrite(
            outfp as gzFile,
            *rcSeq.offset(1 as ::core::ffi::c_int as isize) as voidpc,
            (len2 / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint,
        );
    }
}
unsafe extern "C" fn getReadIngap(
    mut t: ::core::ffi::c_int,
    mut insSize: ::core::ffi::c_int,
    mut outfp1: *mut gzFile,
    mut outfp2: *mut gzFile,
    mut readOne: boolean,
) {
    let mut read1: ::core::ffi::c_int = 0;
    let mut read2: ::core::ffi::c_int = 0;
    let mut orientation: ::core::ffi::c_char = 0;
    if readOne != 0 {
        read1 = t;
        read2 = t + 1 as ::core::ffi::c_int;
        if *orienArray.offset(read2 as isize) as ::core::ffi::c_int == '+' as i32 {
            orientation = '-' as i32 as ::core::ffi::c_char;
        } else {
            orientation = '+' as i32 as ::core::ffi::c_char;
        }
        *ctgIdArray.offset(read1 as isize) = *ctgIdArray.offset(read2 as isize);
        *posArray.offset(read1 as isize) = *posArray.offset(read2 as isize) + insSize
            - *lenBuffer.offset(read1 as isize);
        output1read_gz(read1, outfp1, outfp2, orientation, 1 as ::core::ffi::c_int);
    } else {
        read2 = t;
        read1 = t - 1 as ::core::ffi::c_int;
        if *orienArray.offset(read1 as isize) as ::core::ffi::c_int == '+' as i32 {
            orientation = '-' as i32 as ::core::ffi::c_char;
        } else {
            orientation = '+' as i32 as ::core::ffi::c_char;
        }
        *ctgIdArray.offset(read2 as isize) = *ctgIdArray.offset(read1 as isize);
        *posArray.offset(read2 as isize) = *posArray.offset(read1 as isize) + insSize
            - *lenBuffer.offset(read2 as isize);
        output1read_gz(read2, outfp1, outfp2, orientation, 2 as ::core::ffi::c_int);
    };
}
unsafe extern "C" fn recordLongRead(mut outfp1: *mut FILE, mut outfp2: *mut FILE) {
    let mut t: ::core::ffi::c_int = 0;
    t = 0 as ::core::ffi::c_int;
    while t < read_c {
        readCounter += 1;
        if *footprint.offset(t as isize) != 0 {
            output1read(
                t,
                outfp1,
                outfp2,
                *orienArray.offset(t as isize),
                0 as ::core::ffi::c_int,
            );
        }
        t += 1;
    }
}
unsafe extern "C" fn recordAlldgn(
    mut outfp: *mut gzFile,
    mut insSizeArr: *mut ::core::ffi::c_int,
    mut outfp1: *mut gzFile,
    mut outfp2: *mut gzFile,
    mut outfp4: *mut gzFile,
) {
    let mut t: ::core::ffi::c_int = 0;
    let mut ctgId: ::core::ffi::c_int = 0;
    let mut rd1gap: boolean = 0;
    let mut rd2gap: boolean = 0;
    let mut orientation: ::core::ffi::c_char = 0;
    t = 0 as ::core::ffi::c_int;
    while t < read_c {
        readCounter += 1;
        rd2gap = 0 as boolean;
        rd1gap = rd2gap;
        ctgId = *ctgIdArray.offset(t as isize) as ::core::ffi::c_int;
        if !outfp1.is_null() && t % 2 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
            if *ctgIdArray.offset(t as isize) < 1 as ::core::ffi::c_uint
                && *ctgIdArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                    > 0 as ::core::ffi::c_uint
            {
                getReadIngap(
                    t,
                    *insSizeArr.offset(t as isize),
                    outfp1,
                    outfp2,
                    0 as boolean,
                );
                rd2gap = 1 as boolean;
            } else if *ctgIdArray.offset(t as isize) > 0 as ::core::ffi::c_uint
                && *ctgIdArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                    < 1 as ::core::ffi::c_uint
            {
                getReadIngap(
                    t - 1 as ::core::ffi::c_int,
                    *insSizeArr.offset((t - 1 as ::core::ffi::c_int) as isize),
                    outfp1,
                    outfp2,
                    1 as boolean,
                );
                rd1gap = 1 as boolean;
            } else if *ctgIdArray.offset(t as isize) > 0 as ::core::ffi::c_uint
                && *ctgIdArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                    > 0 as ::core::ffi::c_uint
            {
                if fill != 0 {
                    getPEreadOnContig(t, outfp4);
                }
            }
        }
        if !(ctgId < 1 as ::core::ffi::c_int) {
            mapCounter += 1;
            gzprintf(
                outfp as gzFile,
                b"%lld\t%u\t%d\t%c\n\0" as *const u8 as *const ::core::ffi::c_char,
                readCounter,
                *ctgIdArray.offset(t as isize),
                *posArray.offset(t as isize),
                *orienArray.offset(t as isize) as ::core::ffi::c_int,
            );
            if !(t % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int) {
                if !outfp1.is_null()
                    && *footprint.offset((t - 1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int != 0 && rd1gap == 0
                {
                    if *ctgIdArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                        < 1 as ::core::ffi::c_uint
                    {
                        locate1read(t - 1 as ::core::ffi::c_int);
                    }
                    if *orienArray.offset(t as isize) as ::core::ffi::c_int == '+' as i32
                    {
                        orientation = '-' as i32 as ::core::ffi::c_char;
                    } else {
                        orientation = '+' as i32 as ::core::ffi::c_char;
                    }
                    output1read_gz(
                        t - 1 as ::core::ffi::c_int,
                        outfp1,
                        outfp2,
                        orientation,
                        1 as ::core::ffi::c_int,
                    );
                }
                if !outfp1.is_null()
                    && *footprint.offset(t as isize) as ::core::ffi::c_int != 0
                    && rd2gap == 0
                {
                    if *ctgIdArray.offset(t as isize) < 1 as ::core::ffi::c_uint {
                        locate1read(t);
                    }
                    if *orienArray.offset((t - 1 as ::core::ffi::c_int) as isize)
                        as ::core::ffi::c_int == '+' as i32
                    {
                        orientation = '-' as i32 as ::core::ffi::c_char;
                    } else {
                        orientation = '+' as i32 as ::core::ffi::c_char;
                    }
                    output1read_gz(
                        t,
                        outfp1,
                        outfp2,
                        orientation,
                        2 as ::core::ffi::c_int,
                    );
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
        (&raw mut lldne as *mut ::core::ffi::c_char)
            .offset(8 as ::core::ffi::c_int as isize),
        b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut num_all,
        &raw mut num_long,
    );
    fprintf(
        __stderrp,
        b"%d edge(s) in the graph.\n\0" as *const u8 as *const ::core::ffi::c_char,
        num_all,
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
        let ref mut fresh5 = *contig_array.offset(num_long as isize);
        (*fresh5)
            .set_bal_edge(
                (bal_ed + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar
                    as ::core::ffi::c_uchar,
            );
        if index != num_long {
            fprintf(
                __stderrp,
                b"BasicContigInfo: %d vs %d.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                index,
                num_long,
            );
        }
        if bal_ed == 0 as ::core::ffi::c_int {
            continue;
        }
        num_long += 1;
        (*contig_array.offset(num_long as isize)).length = length as ::core::ffi::c_uint;
        let ref mut fresh6 = *contig_array.offset(num_long as isize);
        (*fresh6)
            .set_bal_edge(
                (-bal_ed + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar
                    as ::core::ffi::c_uchar,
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
    let mut src_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut fo2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut outfp1: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut outfp2: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut outfp3: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut outfp4: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut libNo: ::core::ffi::c_int = 0;
    let mut prevLibNo: ::core::ffi::c_int = 0;
    let mut insSize: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag: boolean = 0;
    let mut pairs: boolean = 1 as boolean;
    let vla = thrd_num as usize;
    let mut threads: Vec<pthread_t> = ::std::vec::from_elem(
        ::core::ptr::null_mut::<_opaque_pthread_t>(),
        vla,
    );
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
    fprintf(
        __stderrp,
        b"In file: %s, max seq len %d, max name len %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        libfile,
        maxReadLen,
        maxNameLen,
    );
    if maxReadLen > maxReadLen4all {
        maxReadLen4all = maxReadLen;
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
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<ubyte8>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ubyte8;
    nodeBuffer = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<*mut kmer_t>() as usize)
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
        (maxReadNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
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
    insSizeArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    read_name = ckalloc(
        (maxReadNum as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    if gLineLen < maxReadLen {
        gStr = ckalloc(
            ((maxReadLen + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
    }
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        let ref mut fresh0 = *read_name.offset(i as isize);
        *fresh0 = ckalloc(
            ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i += 1;
    }
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        let ref mut fresh1 = *seqBuffer.offset(i as isize);
        *fresh1 = ckalloc(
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
    *thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = 0
        as ::core::ffi::c_uchar;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        let ref mut fresh2 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh2 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        *thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh3 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh3 = thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh4 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh4 = thrdSignal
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
        b"%s.readInGap.gz\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    outfp1 = gzopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut gzFile;
    if fill != 0 {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.shortreadInGap.gz\0" as *const u8 as *const ::core::ffi::c_char,
            outfile,
        );
        outfp2 = gzopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"w\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut gzFile;
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.readOnContig.gz\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fo = gzopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut gzFile;
    if fill != 0 {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.PEreadOnContig.gz\0" as *const u8 as *const ::core::ffi::c_char,
            outfile,
        );
        outfp4 = gzopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut gzFile;
    }
    gzprintf(
        fo as gzFile,
        b"read\tcontig\tpos\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    readsInGap = 0 as ::core::ffi::c_longlong;
    mapCounter = readsInGap;
    readCounter = mapCounter;
    gradsCounter = 0 as ::core::ffi::c_int;
    readNumBack = gradsCounter as ::core::ffi::c_longlong;
    libNo = readNumBack as ::core::ffi::c_int;
    i = libNo as ::core::ffi::c_longlong;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    kmer_c = n_solexa as ::core::ffi::c_int;
    prevLibNo = -(1 as ::core::ffi::c_int);
    let mut type_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        flag = read1seqInLib(
            *seqBuffer.offset(read_c as isize),
            *read_name.offset(read_c as isize),
            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
            &raw mut libNo,
            pairs,
            0 as ::core::ffi::c_uchar,
            &raw mut type_0,
        );
        if !(flag as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
            break;
        }
        if type_0 == -(1 as ::core::ffi::c_int) {
            i -= 1;
            if *lenBuffer.offset((read_c - 1 as ::core::ffi::c_int) as isize)
                >= overlaplen + 1 as ::core::ffi::c_int
            {
                kmer_c
                    -= *lenBuffer.offset((read_c - 1 as ::core::ffi::c_int) as isize)
                        - overlaplen + 1 as ::core::ffi::c_int;
            }
            read_c -= 1;
            n_solexa -= 2 as ::core::ffi::c_longlong;
        } else {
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
                fprintf(
                    __stderrp,
                    b"Current insert size is %d, map_len is %d.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    insSize,
                    ALIGNLEN,
                );
            }
            *insSizeArray.offset(read_c as isize) = insSize;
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
            i += 1;
            if i % 100000000 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
                fprintf(
                    __stderrp,
                    b"--- %lldth reads.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                );
            }
            *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
            if *lenBuffer.offset(read_c as isize) >= overlaplen + 1 as ::core::ffi::c_int
            {
                kmer_c
                    += *lenBuffer.offset(read_c as isize) - overlaplen
                        + 1 as ::core::ffi::c_int;
            }
            read_c += 1;
            if read_c == maxReadNum {
                *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
                sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                recordAlldgn(fo, insSizeArray, outfp1, outfp2, outfp4);
                kmer_c = 0 as ::core::ffi::c_int;
                read_c = 0 as ::core::ffi::c_int;
            }
        }
    }
    if read_c != 0 {
        *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        recordAlldgn(fo, insSizeArray, outfp1, outfp2, outfp4);
        fprintf(
            __stderrp,
            b"\nTotal reads         %lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            readCounter,
        );
        fprintf(
            __stderrp,
            b"Reads in gaps       %lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            readsInGap,
        );
        fprintf(
            __stderrp,
            b"Ratio               %.1f%%\n\0" as *const u8 as *const ::core::ffi::c_char,
            (readsInGap as ::core::ffi::c_float / readCounter as ::core::ffi::c_float
                * 100 as ::core::ffi::c_int as ::core::ffi::c_float)
                as ::core::ffi::c_double,
        );
    }
    fprintf(
        __stderrp,
        b"Reads on contigs    %lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        mapCounter,
    );
    fprintf(
        __stderrp,
        b"Ratio               %.1f%%\n\0" as *const u8 as *const ::core::ffi::c_char,
        (mapCounter as ::core::ffi::c_float / readCounter as ::core::ffi::c_float
            * 100 as ::core::ffi::c_int as ::core::ffi::c_float) as ::core::ffi::c_double,
    );
    sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    gzclose(fo as gzFile);
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.peGrads\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fo2 = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fo2,
        b"grads&num: %d\t%lld\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        gradsCounter,
        n_solexa,
        maxReadLen4all,
    );
    if pairs != 0 {
        if gradsCounter != 0 {
            fprintf(
                __stderrp,
                b"%d pe insert size, the largest boundary is %lld.\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                gradsCounter,
                (*pes.offset((gradsCounter - 1 as ::core::ffi::c_int) as isize)).PE_bound,
            );
        } else {
            fprintf(
                __stderrp,
                b"No paired reads found.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        i = 0 as ::core::ffi::c_longlong;
        while i < gradsCounter as ::core::ffi::c_longlong {
            fprintf(
                fo2,
                b"%d\t%lld\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*pes.offset(i as isize)).insertS,
                (*pes.offset(i as isize)).PE_bound,
                (*pes.offset(i as isize)).rank,
                (*pes.offset(i as isize)).pair_num_cut,
            );
            i += 1;
        }
        fclose(fo2);
    }
    gzclose(outfp1 as gzFile);
    if fill != 0 {
        gzclose(outfp2 as gzFile);
        gzclose(outfp4 as gzFile);
    }
    free_pe_mem();
    free_libs();
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        free(
            *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    free(rcSeq as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(seqBuffer as *mut ::core::ffi::c_void);
    free(lenBuffer as *mut ::core::ffi::c_void);
    free(indexArray as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*read_name.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(read_name as *mut ::core::ffi::c_void);
    free(kmerBuffer as *mut ::core::ffi::c_void);
    free(smallerBuffer as *mut ::core::ffi::c_void);
    free(hashBanBuffer as *mut ::core::ffi::c_void);
    free(nodeBuffer as *mut ::core::ffi::c_void);
    free(ctgIdArray as *mut ::core::ffi::c_void);
    free(posArray as *mut ::core::ffi::c_void);
    free(orienArray as *mut ::core::ffi::c_void);
    free(footprint as *mut ::core::ffi::c_void);
    free(insSizeArray as *mut ::core::ffi::c_void);
    free(src_name as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    if gLineLen < maxReadLen {
        free(gStr as *mut ::core::ffi::c_void);
        gStr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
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
    let mut src_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut outfp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut outfp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut outfp3: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut libNo: ::core::ffi::c_int = 0;
    let mut prevLibNo: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0;
    let mut pairs: boolean = 0 as boolean;
    let vla = thrd_num as usize;
    let mut threads: Vec<pthread_t> = ::std::vec::from_elem(
        ::core::ptr::null_mut::<_opaque_pthread_t>(),
        vla,
    );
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
    maxReadLen4all = if maxReadLen < longReadLen { longReadLen } else { maxReadLen };
    fprintf(
        __stderrp,
        b"In file: %s, long read len %d, max name len %d.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        libfile,
        longReadLen,
        maxNameLen,
    );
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
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<ubyte8>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ubyte8;
    nodeBuffer = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<*mut kmer_t>() as usize)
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
    read_name = ckalloc(
        (maxReadNum as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        let ref mut fresh14 = *read_name.offset(i as isize);
        *fresh14 = ckalloc(
            ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i += 1;
    }
    lenBuffer = ckalloc(
        (maxReadNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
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
    insSizeArray = ckalloc(
        ((maxReadNum + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    if gLineLen < maxReadLen {
        gStr = ckalloc(
            ((maxReadLen + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
    }
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        let ref mut fresh15 = *seqBuffer.offset(i as isize);
        *fresh15 = ckalloc(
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
    *thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = 0
        as ::core::ffi::c_uchar;
    *deletion.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        let ref mut fresh16 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh16 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_int;
        *thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh17 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh17 = thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh18 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh18 = thrdSignal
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
    outfp1 = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if fill != 0 {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.RlongReadInGap\0" as *const u8 as *const ::core::ffi::c_char,
            outfile,
        );
        outfp2 = ckopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    readCounter = 0 as ::core::ffi::c_longlong;
    libNo = 0 as ::core::ffi::c_int;
    i = libNo as ::core::ffi::c_longlong;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    kmer_c = n_solexa as ::core::ffi::c_int;
    prevLibNo = -(1 as ::core::ffi::c_int);
    let mut type_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        flag = read1seqInLib(
            *seqBuffer.offset(read_c as isize),
            *read_name.offset(read_c as isize),
            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
            &raw mut libNo,
            pairs,
            4 as ::core::ffi::c_uchar,
            &raw mut type_0,
        );
        if !(flag as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
            break;
        }
        if type_0 == -(1 as ::core::ffi::c_int) {
            i -= 1;
            if *lenBuffer.offset((read_c - 1 as ::core::ffi::c_int) as isize)
                >= overlaplen + 1 as ::core::ffi::c_int
            {
                kmer_c
                    -= *lenBuffer.offset((read_c - 1 as ::core::ffi::c_int) as isize)
                        - overlaplen + 1 as ::core::ffi::c_int;
            }
            read_c -= 1;
            n_solexa -= 2 as ::core::ffi::c_longlong;
        } else {
            if libNo != prevLibNo {
                prevLibNo = libNo;
                ALIGNLEN = (*lib_array.offset(libNo as isize)).map_len;
                ALIGNLEN = if ALIGNLEN < 35 as ::core::ffi::c_int {
                    35 as ::core::ffi::c_int
                } else {
                    ALIGNLEN
                };
                fprintf(
                    __stderrp,
                    b"Map_len %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ALIGNLEN,
                );
            }
            *insSizeArray.offset(read_c as isize) = 18 as ::core::ffi::c_int;
            i += 1;
            if i % 100000000 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
                fprintf(
                    __stderrp,
                    b"--- %lldth reads.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                );
            }
            *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
            if *lenBuffer.offset(read_c as isize) >= overlaplen + 1 as ::core::ffi::c_int
            {
                kmer_c
                    += *lenBuffer.offset(read_c as isize) - overlaplen
                        + 1 as ::core::ffi::c_int;
            }
            read_c += 1;
            if read_c == maxReadNum {
                *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
                sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                recordLongRead(outfp1, outfp2);
                kmer_c = 0 as ::core::ffi::c_int;
                read_c = 0 as ::core::ffi::c_int;
            }
        }
    }
    if read_c != 0 {
        *indexArray.offset(read_c as isize) = kmer_c as ::core::ffi::c_uint;
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        recordLongRead(outfp1, outfp2);
        fprintf(
            __stderrp,
            b"Output %lld out of %lld (%.1f)%% reads in gaps.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            readsInGap,
            readCounter,
            (readsInGap as ::core::ffi::c_float / readCounter as ::core::ffi::c_float
                * 100 as ::core::ffi::c_int as ::core::ffi::c_float)
                as ::core::ffi::c_double,
        );
    }
    sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    fclose(outfp1);
    if fill != 0 {
        fclose(outfp2);
    }
    free_libs();
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        *deletion.offset(0 as ::core::ffi::c_int as isize)
            += *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        free(
            *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    fprintf(
        __stderrp,
        b"%d reads deleted.\n\0" as *const u8 as *const ::core::ffi::c_char,
        *deletion.offset(0 as ::core::ffi::c_int as isize),
    );
    free(rcSeq as *mut ::core::ffi::c_void);
    free(deletion as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*read_name.offset(i as isize) as *mut ::core::ffi::c_void);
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
    free(insSizeArray as *mut ::core::ffi::c_void);
    free(src_name as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    if gLineLen < maxReadLen {
        free(gStr as *mut ::core::ffi::c_void);
        gStr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
