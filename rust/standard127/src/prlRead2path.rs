use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    pub type __tamFile_t;
    pub type iovec;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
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
    fn fileno(_: *mut FILE) -> ::core::ffi::c_int;
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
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
    fn createMem_manager(
        num_items: ::core::ffi::c_int,
        unit_size: size_t,
    ) -> *mut MEM_MANAGER;
    fn initAIO(
        aio: *mut aiocb,
        buf: *mut ::core::ffi::c_char,
        fd: ::core::ffi::c_int,
        size: ::core::ffi::c_int,
    );
    fn AIORead(
        mycb: *mut aiocb,
        offset: *mut ::core::ffi::c_int,
        buf: *mut ::core::ffi::c_char,
        cach: *mut ::core::ffi::c_char,
        rt: *mut ::core::ffi::c_int,
        curr_type: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn openNextFile(
        libNo: *mut ::core::ffi::c_int,
        pairs: boolean,
        asm_ctg: ::core::ffi::c_uchar,
    ) -> boolean;
    fn readseqInLib(
        src_seq: *mut ::core::ffi::c_char,
        src_name: *mut ::core::ffi::c_char,
        len_seq: *mut ::core::ffi::c_int,
        buf: *mut ::core::ffi::c_char,
        start: *mut ::core::ffi::c_int,
        offset: ::core::ffi::c_int,
        i: ::core::ffi::c_int,
    ) -> boolean;
    fn reverseComplementSeq(
        seq: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        bal_seq: *mut ::core::ffi::c_char,
    );
    fn scan_libInfo(libfile: *mut ::core::ffi::c_char);
    fn free_libs();
    fn PrintKmer(fp: *mut FILE, kmer: Kmer);
    fn read1seqInLibBam(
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
    fn prlDestroyPreArcMem();
    fn prlAllocatePreArc(
        edgeid: ::core::ffi::c_uint,
        manager: *mut MEM_MANAGER,
    ) -> *mut preARC;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerLeftBitMoveBy2(word: Kmer) -> Kmer;
    fn KmerPlus(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn prevKmer(next: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn hash_kmer(kmer: Kmer) -> ubyte8;
    fn lastCharInKmer(kmer: Kmer) -> ::core::ffi::c_char;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut gLineLen: ::core::ffi::c_int;
    static mut gStr: *mut ::core::ffi::c_char;
    static mut n_solexa: ::core::ffi::c_longlong;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut maxReadLen4all: ::core::ffi::c_int;
    static mut maxNameLen: ::core::ffi::c_int;
    static mut num_libs: ::core::ffi::c_int;
    static mut lib_array: *mut LIB_INFO;
    static mut readNumBack: ::core::ffi::c_longlong;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut preArc_mem_managers: *mut *mut MEM_MANAGER;
    static mut KmerSets: *mut *mut KmerSet;
    static mut KmerSetsPatch: *mut *mut KmerSet;
    static mut repsTie: boolean;
    static mut arcCounter: ::core::ffi::c_longlong;
    static mut num_ed: ::core::ffi::c_uint;
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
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
pub type off_t = __darwin_off_t;
pub type uint32_t = u32;
pub type useconds_t = __darwin_useconds_t;
pub type time_t = __darwin_time_t;
pub type pthread_attr_t = __darwin_pthread_attr_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union sigval {
    pub sival_int: ::core::ffi::c_int,
    pub sival_ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigevent {
    pub sigev_notify: ::core::ffi::c_int,
    pub sigev_signo: ::core::ffi::c_int,
    pub sigev_value: sigval,
    pub sigev_notify_function: Option<unsafe extern "C" fn(sigval) -> ()>,
    pub sigev_notify_attributes: *mut pthread_attr_t,
}
pub type pthread_t = __darwin_pthread_t;
pub type boolean = ::core::ffi::c_char;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct block_start {
    pub next: *mut block_start,
}
pub type BLOCK_START = block_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct recycle_mark {
    pub next: *mut recycle_mark,
}
pub type RECYCLE_MARK = recycle_mark;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mem_manager {
    pub block_list: *mut BLOCK_START,
    pub index_in_block: ::core::ffi::c_int,
    pub items_per_block: ::core::ffi::c_int,
    pub item_size: size_t,
    pub recycle_list: *mut RECYCLE_MARK,
    pub counter: ::core::ffi::c_ulonglong,
}
pub type MEM_MANAGER = mem_manager;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct prearc {
    pub to_ed: ::core::ffi::c_uint,
    pub multiplicity: ::core::ffi::c_uint,
    pub next: *mut prearc,
}
pub type preARC = prearc;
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
pub struct aiocb {
    pub aio_fildes: ::core::ffi::c_int,
    pub aio_offset: off_t,
    pub c2rust_unnamed: C2RustUnnamed_1,
    pub c2rust_unnamed_0: C2RustUnnamed_0,
    pub aio_reqprio: ::core::ffi::c_int,
    pub aio_sigevent: sigevent,
    pub aio_lio_opcode: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub aio_nbytes: size_t,
    pub aio_iovcnt: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub aio_buf: *mut ::core::ffi::c_void,
    pub aio_iov: *mut iovec,
}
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
#[inline]
unsafe extern "C" fn soapdenovo_aio_read(mut cb: *mut aiocb) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
pub const preARCBLOCKSIZE: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;
static mut kmerZero: Kmer = kmer {
    high1: 0 as ::core::ffi::c_ulonglong,
    low1: 0 as ::core::ffi::c_ulonglong,
    high2: 0 as ::core::ffi::c_ulonglong,
    low2: 0 as ::core::ffi::c_ulonglong,
};
static mut arcCounters: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
static mut buffer_size: ::core::ffi::c_int = 100000000 as ::core::ffi::c_int;
static mut markCounter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
static mut fwriteBuf: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
static mut markerOnEdge: *mut ::core::ffi::c_uchar = ::core::ptr::null::<
    ::core::ffi::c_uchar,
>() as *mut ::core::ffi::c_uchar;
static mut read_c: ::core::ffi::c_int = 0;
static mut rcSeq: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut seqBuffer: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut lenBuffer: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut preArc_array: *mut *mut preARC = ::core::ptr::null::<*mut preARC>()
    as *mut *mut preARC;
static mut mixBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut flagArray: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut flags: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut kmer_c: ::core::ffi::c_int = 0;
static mut kmerBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut hashBanBuffer: *mut ubyte8 = ::core::ptr::null::<ubyte8>() as *mut ubyte8;
static mut nodeBuffer: *mut *mut kmer_t = ::core::ptr::null::<*mut kmer_t>()
    as *mut *mut kmer_t;
static mut smallerBuffer: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut indexArray: *mut ::core::ffi::c_int = ::core::ptr::null::<
    ::core::ffi::c_int,
>() as *mut ::core::ffi::c_int;
static mut deletion: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut aio1: aiocb = aiocb {
    aio_fildes: 0,
    aio_offset: 0,
    c2rust_unnamed: C2RustUnnamed_1 {
        aio_buf: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    },
    c2rust_unnamed_0: C2RustUnnamed_0 { aio_nbytes: 0 },
    aio_reqprio: 0,
    aio_sigevent: sigevent {
        sigev_notify: 0,
        sigev_signo: 0,
        sigev_value: sigval { sival_int: 0 },
        sigev_notify_function: None,
        sigev_notify_attributes: ::core::ptr::null::<pthread_attr_t>()
            as *mut pthread_attr_t,
    },
    aio_lio_opcode: 0,
};
static mut aio2: aiocb = aiocb {
    aio_fildes: 0,
    aio_offset: 0,
    c2rust_unnamed: C2RustUnnamed_1 {
        aio_buf: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    },
    c2rust_unnamed_0: C2RustUnnamed_0 { aio_nbytes: 0 },
    aio_reqprio: 0,
    aio_sigevent: sigevent {
        sigev_notify: 0,
        sigev_signo: 0,
        sigev_value: sigval { sival_int: 0 },
        sigev_notify_function: None,
        sigev_notify_attributes: ::core::ptr::null::<pthread_attr_t>()
            as *mut pthread_attr_t,
    },
    aio_lio_opcode: 0,
};
static mut aioBuffer1: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut aioBuffer2: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut readBuffer1: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut readBuffer2: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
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
    let mut j: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut finish: ::core::ffi::c_int = 0;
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
                    parse1read(t, id as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
                }
                t += 1;
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 4 as ::core::ffi::c_int {
            t = 0 as ::core::ffi::c_int;
            while t < read_c {
                start = *indexArray.offset(t as isize);
                finish = *indexArray.offset((t + 1 as ::core::ffi::c_int) as isize);
                j = start;
                while j < finish {
                    if *flagArray.offset(j as isize) as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                    {
                        if (*mixBuffer.offset(j as isize)).low2
                            == 0 as ::core::ffi::c_ulonglong
                        {
                            break;
                        }
                    } else if (*hashBanBuffer.offset(j as isize))
                        .wrapping_rem(thrd_num as ubyte8) == id as ubyte8
                    {
                        search1kmerPlus(j, id);
                    }
                    j += 1;
                }
                t += 1;
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 6 as ::core::ffi::c_int {
            t = 0 as ::core::ffi::c_int;
            while t < read_c {
                start = *indexArray.offset(t as isize);
                finish = *indexArray.offset((t + 1 as ::core::ffi::c_int) as isize);
                j = start;
                while j < finish - 1 as ::core::ffi::c_int {
                    if (*mixBuffer.offset(j as isize)).low2
                        == 0 as ::core::ffi::c_ulonglong
                        || (*mixBuffer.offset((j + 1 as ::core::ffi::c_int) as isize))
                            .low2 == 0 as ::core::ffi::c_ulonglong
                    {
                        break;
                    }
                    if !((*mixBuffer.offset(j as isize))
                        .low2
                        .wrapping_rem(thrd_num as ::core::ffi::c_ulonglong)
                        != id as ::core::ffi::c_ulonglong)
                    {
                        thread_add1preArc(
                            (*mixBuffer.offset(j as isize)).low2 as ::core::ffi::c_uint,
                            (*mixBuffer.offset((j + 1 as ::core::ffi::c_int) as isize))
                                .low2 as ::core::ffi::c_uint,
                            id as ::core::ffi::c_uint,
                        );
                    }
                    j += 1;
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
    let mut src_seq: *mut ::core::ffi::c_char = *seqBuffer.offset(t as isize);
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
    word = kmerZero;
    index = 0 as ::core::ffi::c_int;
    while index < overlaplen {
        word = KmerLeftBitMoveBy2(word);
        word.low2 |= *src_seq.offset(index as isize) as ::core::ffi::c_ulonglong;
        index += 1;
    }
    reverseComplementSeq(src_seq, len_seq, bal_seq);
    bal_word = reverseComplement(word, overlaplen);
    bal_j = len_seq - 0 as ::core::ffi::c_int - overlaplen;
    index = *indexArray.offset(t as isize);
    if KmerSmaller(word, bal_word) != 0 {
        hash_ban = hash_kmer(word);
        *kmerBuffer.offset(index as isize) = word;
        *smallerBuffer.offset(index as isize) = 1 as boolean;
        let fresh16 = index;
        index = index + 1;
        *hashBanBuffer.offset(fresh16 as isize) = hash_ban;
    } else {
        bal_hash_ban = hash_kmer(bal_word);
        *kmerBuffer.offset(index as isize) = bal_word;
        *smallerBuffer.offset(index as isize) = 0 as boolean;
        let fresh17 = index;
        index = index + 1;
        *hashBanBuffer.offset(fresh17 as isize) = bal_hash_ban;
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
            let fresh18 = index;
            index = index + 1;
            *hashBanBuffer.offset(fresh18 as isize) = hash_ban;
        } else {
            bal_hash_ban = hash_kmer(bal_word);
            *kmerBuffer.offset(index as isize) = bal_word;
            *smallerBuffer.offset(index as isize) = 0 as boolean;
            let fresh19 = index;
            index = index + 1;
            *hashBanBuffer.offset(fresh19 as isize) = bal_hash_ban;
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
    if found == 0 {
        fprintf(
            __stderrp,
            b"SearchKmer: kmer \0" as *const u8 as *const ::core::ffi::c_char,
        );
        PrintKmer(__stderrp, *kmerBuffer.offset(t as isize));
        fprintf(
            __stderrp,
            b" is not found.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let ref mut fresh20 = *nodeBuffer.offset(t as isize);
    *fresh20 = node;
}
unsafe extern "C" fn getPreArcBetween(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
) -> *mut preARC {
    let mut parc: *mut preARC = ::core::ptr::null_mut::<preARC>();
    parc = *preArc_array.offset(from_ed as isize);
    while !parc.is_null() {
        if (*parc).to_ed == to_ed {
            return parc;
        }
        parc = (*parc).next as *mut preARC;
    }
    return parc;
}
unsafe extern "C" fn thread_add1preArc(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
    mut thrdID: ::core::ffi::c_uint,
) {
    let mut parc: *mut preARC = getPreArcBetween(from_ed, to_ed);
    if !parc.is_null() {
        (*parc).multiplicity = (*parc).multiplicity.wrapping_add(1);
    } else {
        parc = prlAllocatePreArc(to_ed, *preArc_mem_managers.offset(thrdID as isize));
        let ref mut fresh10 = *arcCounters.offset(thrdID as isize);
        *fresh10 = (*fresh10).wrapping_add(1);
        (*parc).next = *preArc_array.offset(from_ed as isize) as *mut prearc;
        let ref mut fresh11 = *preArc_array.offset(from_ed as isize);
        *fresh11 = parc;
    };
}
unsafe extern "C" fn memoAlloc4preArc() {
    let mut i: ::core::ffi::c_uint = 0;
    preArc_array = ckalloc(
        (num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut preARC>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut preARC;
    i = 0 as ::core::ffi::c_uint;
    while i <= num_ed {
        let ref mut fresh21 = *preArc_array.offset(i as isize);
        *fresh21 = ::core::ptr::null_mut::<preARC>();
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn memoFree4preArc() {
    prlDestroyPreArcMem();
    if !preArc_array.is_null() {
        free(preArc_array as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn output_arcs(mut outfile: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut outfp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut outfp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut parc: *mut preARC = ::core::ptr::null_mut::<preARC>();
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.preArc\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    outfp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if repsTie != 0 {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.markOnEdge\0" as *const u8 as *const ::core::ffi::c_char,
            outfile,
        );
        outfp2 = ckopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    markCounter = 0 as ::core::ffi::c_longlong;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if repsTie != 0 {
            markCounter += *markerOnEdge.offset(i as isize) as ::core::ffi::c_longlong;
            fprintf(
                outfp2,
                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                *markerOnEdge.offset(i as isize) as ::core::ffi::c_int,
            );
        }
        parc = *preArc_array.offset(i as isize);
        if !parc.is_null() {
            fprintf(outfp, b"%u\0" as *const u8 as *const ::core::ffi::c_char, i);
            while !parc.is_null() {
                fprintf(
                    outfp,
                    b" %u %u\0" as *const u8 as *const ::core::ffi::c_char,
                    (*parc).to_ed,
                    (*parc).multiplicity,
                );
                parc = (*parc).next as *mut preARC;
            }
            fprintf(outfp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
    fclose(outfp);
    if repsTie != 0 {
        fclose(outfp2);
    }
}
unsafe extern "C" fn recordPathBin(mut outfp: *mut FILE) {
    let mut t: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut finish: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_uchar = 0;
    t = 0 as ::core::ffi::c_int;
    while t < read_c {
        start = *indexArray.offset(t as isize);
        finish = *indexArray.offset((t + 1 as ::core::ffi::c_int) as isize);
        if !(finish - start < 3 as ::core::ffi::c_int
            || (*mixBuffer.offset(start as isize)).low2 == 0 as ::core::ffi::c_ulonglong
            || (*mixBuffer.offset((start + 1 as ::core::ffi::c_int) as isize)).low2
                == 0 as ::core::ffi::c_ulonglong
            || (*mixBuffer.offset((start + 2 as ::core::ffi::c_int) as isize)).low2
                == 0 as ::core::ffi::c_ulonglong)
        {
            counter = 0 as ::core::ffi::c_uchar;
            j = start;
            while j < finish {
                if (*mixBuffer.offset(j as isize)).low2 == 0 as ::core::ffi::c_ulonglong
                {
                    break;
                }
                let fresh8 = counter;
                counter = counter.wrapping_add(1);
                *fwriteBuf.offset(fresh8 as isize) = (*mixBuffer.offset(j as isize)).low2
                    as ::core::ffi::c_uint;
                if (*markerOnEdge.offset((*mixBuffer.offset(j as isize)).low2 as isize)
                    as ::core::ffi::c_int) < 255 as ::core::ffi::c_int
                {
                    let ref mut fresh9 = *markerOnEdge
                        .offset((*mixBuffer.offset(j as isize)).low2 as isize);
                    *fresh9 = (*fresh9).wrapping_add(1);
                }
                markCounter += 1;
                j += 1;
            }
            fwrite(
                &raw mut counter as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                1 as size_t,
                outfp,
            );
            fwrite(
                fwriteBuf as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
                counter as ::core::ffi::c_int as size_t,
                outfp,
            );
        }
        t += 1;
    }
}
unsafe extern "C" fn search1kmerPlus(
    mut j: ::core::ffi::c_int,
    mut thrdID: ::core::ffi::c_uchar,
) {
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = search_kmerset(
        *KmerSetsPatch.offset(thrdID as isize),
        *mixBuffer.offset(j as isize),
        &raw mut node,
    ) as boolean;
    if found == 0 {
        *mixBuffer.offset(j as isize) = kmerZero;
        return;
    }
    if *smallerBuffer.offset(j as isize) != 0 {
        (*mixBuffer.offset(j as isize)).low2 = (*node).l_links.contigId
            as ::core::ffi::c_ulonglong;
    } else {
        (*mixBuffer.offset(j as isize)).low2 = (*node)
            .l_links
            .contigId
            .wrapping_add((*node).twin())
            .wrapping_sub(1 as ubyte4) as ::core::ffi::c_ulonglong;
    };
}
unsafe extern "C" fn parse1read(
    mut t: ::core::ffi::c_int,
    mut threadID: ::core::ffi::c_int,
) {
    let mut j: ::core::ffi::c_uint = 0;
    let mut retain: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut edge_index: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut isSmaller: boolean = 0;
    let mut wordplus: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut bal_wordplus: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut start: ::core::ffi::c_uint = 0;
    let mut finish: ::core::ffi::c_uint = 0;
    let mut pos: ::core::ffi::c_uint = 0;
    let mut prevKmer_0: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut currentKmer: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut IsPrevKmer: boolean = 0 as boolean;
    start = *indexArray.offset(t as isize) as ::core::ffi::c_uint;
    finish = *indexArray.offset((t + 1 as ::core::ffi::c_int) as isize)
        as ::core::ffi::c_uint;
    pos = start;
    j = start;
    while j < finish {
        node = *nodeBuffer.offset(j as isize);
        if (*node).deleted() as ::core::ffi::c_int != 0
            || (*node).linear() as ::core::ffi::c_int != 0 && (*node).inEdge() == 0
        {
            if !(retain < 2 as ::core::ffi::c_uint) {
                break;
            }
            retain = 0 as ::core::ffi::c_uint;
            pos = start;
        } else {
            isSmaller = *smallerBuffer.offset(j as isize);
            if (*node).linear() != 0 {
                if isSmaller != 0 {
                    edge_index = (*node).l_links.contigId as ::core::ffi::c_uint;
                } else {
                    edge_index = (*node)
                        .l_links
                        .contigId
                        .wrapping_add((*node).twin())
                        .wrapping_sub(1 as ubyte4) as ::core::ffi::c_uint;
                }
                if retain == 0 as ::core::ffi::c_uint
                    || IsPrevKmer as ::core::ffi::c_int != 0
                {
                    retain = retain.wrapping_add(1);
                    (*mixBuffer.offset(pos as isize)).low2 = edge_index
                        as ::core::ffi::c_ulonglong;
                    let fresh12 = pos;
                    pos = pos.wrapping_add(1);
                    *flagArray.offset(fresh12 as isize) = 0 as boolean;
                    IsPrevKmer = 0 as boolean;
                } else if edge_index as ::core::ffi::c_ulonglong
                    != (*mixBuffer
                        .offset(pos.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
                        .low2
                {
                    retain = retain.wrapping_add(1);
                    (*mixBuffer.offset(pos as isize)).low2 = edge_index
                        as ::core::ffi::c_ulonglong;
                    let fresh13 = pos;
                    pos = pos.wrapping_add(1);
                    *flagArray.offset(fresh13 as isize) = 0 as boolean;
                }
            } else {
                if isSmaller != 0 {
                    currentKmer = (*node).seq;
                } else {
                    currentKmer = reverseComplement((*node).seq, overlaplen);
                }
                if IsPrevKmer != 0 {
                    retain = retain.wrapping_add(1);
                    wordplus = KmerPlus(prevKmer_0, lastCharInKmer(currentKmer));
                    bal_wordplus = reverseComplement(
                        wordplus,
                        overlaplen + 1 as ::core::ffi::c_int,
                    );
                    if KmerSmaller(wordplus, bal_wordplus) != 0 {
                        *smallerBuffer.offset(pos as isize) = 1 as boolean;
                        *hashBanBuffer.offset(pos as isize) = hash_kmer(wordplus);
                        *mixBuffer.offset(pos as isize) = wordplus;
                    } else {
                        *smallerBuffer.offset(pos as isize) = 0 as boolean;
                        *hashBanBuffer.offset(pos as isize) = hash_kmer(bal_wordplus);
                        *mixBuffer.offset(pos as isize) = bal_wordplus;
                    }
                    let fresh14 = pos;
                    pos = pos.wrapping_add(1);
                    *flagArray.offset(fresh14 as isize) = 1 as boolean;
                }
                IsPrevKmer = 1 as boolean;
                prevKmer_0 = currentKmer;
            }
        }
        j = j.wrapping_add(1);
    }
    if retain < 1 as ::core::ffi::c_uint {
        let ref mut fresh15 = *deletion.offset(threadID as isize);
        *fresh15 += 1;
    }
    if retain < 2 as ::core::ffi::c_uint {
        *flagArray.offset(start as isize) = 0 as boolean;
        *mixBuffer.offset(start as isize) = kmerZero;
        return;
    }
    if pos.wrapping_sub(start) != retain {
        fprintf(
            __stderrp,
            b"Read %d, %d vs %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            t,
            retain,
            edge_index.wrapping_sub(start),
        );
    }
    if pos < finish {
        *flagArray.offset(pos as isize) = 0 as boolean;
        *mixBuffer.offset(pos as isize) = kmerZero;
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
#[no_mangle]
pub unsafe extern "C" fn prlRead2edge(
    mut libfile: *mut ::core::ffi::c_char,
    mut outfile: *mut ::core::ffi::c_char,
) {
    let mut cach1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cach2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut asm_ctg: ::core::ffi::c_uchar = 1 as ::core::ffi::c_uchar;
    let mut i: ::core::ffi::c_longlong = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut src_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut outfp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut libNo: ::core::ffi::c_int = 0;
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
    alloc_pe_mem(num_libs);
    if maxReadLen == 0 {
        maxReadLen = 100 as ::core::ffi::c_int;
    }
    maxReadLen4all = maxReadLen;
    fprintf(
        __stderrp,
        b"In file: %s, max seq len %d, max name len %d.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        libfile,
        maxReadLen,
        maxNameLen,
    );
    if repsTie != 0 {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.path\0" as *const u8 as *const ::core::ffi::c_char,
            outfile,
        );
        outfp = ckopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"wb\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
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
    mixBuffer = ckalloc(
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
    flagArray = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    maxReadNum = buffer_size / (maxReadLen - overlaplen + 1 as ::core::ffi::c_int);
    let mut maxAIOSize: ::core::ffi::c_int = 32768 as ::core::ffi::c_int;
    aioBuffer1 = ckalloc(
        (maxAIOSize as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    aioBuffer2 = ckalloc(
        (maxAIOSize as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    readBuffer1 = ckalloc(
        ((maxAIOSize
            + (maxReadLen * 4 as ::core::ffi::c_int + 1024 as ::core::ffi::c_int))
            as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    readBuffer2 = ckalloc(
        ((maxAIOSize
            + (maxReadLen * 4 as ::core::ffi::c_int + 1024 as ::core::ffi::c_int))
            as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    cach1 = ckalloc(
        ((maxReadLen * 4 as ::core::ffi::c_int + 1024 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    cach2 = ckalloc(
        ((maxReadLen * 4 as ::core::ffi::c_int + 1024 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    memset(
        cach1 as *mut ::core::ffi::c_void,
        '\0' as i32,
        (maxReadLen * 4 as ::core::ffi::c_int + 1024 as ::core::ffi::c_int) as size_t,
    );
    memset(
        cach2 as *mut ::core::ffi::c_void,
        '\0' as i32,
        (maxReadLen * 4 as ::core::ffi::c_int + 1024 as ::core::ffi::c_int) as size_t,
    );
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
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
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
    memoAlloc4preArc();
    flags = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    deletion = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    rcSeq = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    if repsTie != 0 {
        markerOnEdge = ckalloc(
            (num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uchar>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_uchar;
        i = 1 as ::core::ffi::c_longlong;
        while i <= num_ed as ::core::ffi::c_longlong {
            *markerOnEdge.offset(i as isize) = 0 as ::core::ffi::c_uchar;
            i += 1;
        }
        fwriteBuf = ckalloc(
            ((maxReadLen - overlaplen + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_uint;
    }
    *thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = 0
        as ::core::ffi::c_uchar;
    preArc_mem_managers = ckalloc(
        (thrd_num as usize)
            .wrapping_mul(::core::mem::size_of::<*mut MEM_MANAGER>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut MEM_MANAGER;
    arcCounters = ckalloc(
        (thrd_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        *arcCounters.offset(i as isize) = 0 as ::core::ffi::c_uint;
        let ref mut fresh1 = *preArc_mem_managers.offset(i as isize);
        *fresh1 = createMem_manager(
            preARCBLOCKSIZE,
            ::core::mem::size_of::<preARC>() as size_t,
        );
        *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_int;
        let ref mut fresh2 = *flags.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh2 = ckalloc(
            ((2 as ::core::ffi::c_int * maxReadLen) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        let ref mut fresh3 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh3 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        *thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh4 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh4 = thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh5 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh5 = thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize)
            as *mut ::core::ffi::c_uchar;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    *deletion.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    let ref mut fresh6 = *flags.offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = ckalloc(
        ((2 as ::core::ffi::c_int * maxReadLen) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    let ref mut fresh7 = *rcSeq.offset(0 as ::core::ffi::c_int as isize);
    *fresh7 = ckalloc(
        (maxReadLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    gradsCounter = 0 as ::core::ffi::c_int;
    readNumBack = gradsCounter as ::core::ffi::c_longlong;
    libNo = readNumBack as ::core::ffi::c_int;
    i = libNo as ::core::ffi::c_longlong;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    kmer_c = n_solexa as ::core::ffi::c_int;
    let mut t0: ::core::ffi::c_int = 0;
    let mut t1: ::core::ffi::c_int = 0;
    let mut t2: ::core::ffi::c_int = 0;
    let mut t3: ::core::ffi::c_int = 0;
    let mut t4: ::core::ffi::c_int = 0;
    let mut t5: ::core::ffi::c_int = 0;
    let mut t6: ::core::ffi::c_int = 0;
    t6 = 0 as ::core::ffi::c_int;
    t5 = t6;
    t4 = t5;
    t3 = t4;
    t2 = t3;
    t1 = t2;
    t0 = t1;
    let mut read_start: time_t = 0;
    let mut read_end: time_t = 0;
    let mut time_bef: time_t = 0;
    let mut time_aft: time_t = 0;
    time(&raw mut read_start);
    while openNextFile(&raw mut libNo, pairs, asm_ctg) != 0 {
        if (*lib_array.offset(libNo as isize)).curr_type == 4 as ::core::ffi::c_int {
            let mut type_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            loop {
                flag = read1seqInLibBam(
                    *seqBuffer.offset(read_c as isize),
                    next_name,
                    lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
                    &raw mut libNo,
                    pairs,
                    1 as ::core::ffi::c_uchar,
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
                            -= *lenBuffer
                                .offset((read_c - 1 as ::core::ffi::c_int) as isize)
                                - overlaplen + 1 as ::core::ffi::c_int;
                        read_c -= 1;
                    }
                    n_solexa -= 2 as ::core::ffi::c_longlong;
                } else {
                    i += 1;
                    if i % 100000000 as ::core::ffi::c_longlong
                        == 0 as ::core::ffi::c_longlong
                    {
                        fprintf(
                            __stderrp,
                            b"--- %lldth reads.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                        );
                    }
                    if *lenBuffer.offset(read_c as isize)
                        < overlaplen + 1 as ::core::ffi::c_int
                    {
                        continue;
                    }
                    *indexArray.offset(read_c as isize) = kmer_c;
                    kmer_c
                        += *lenBuffer.offset(read_c as isize) - overlaplen
                            + 1 as ::core::ffi::c_int;
                    read_c += 1;
                    if read_c == maxReadNum {
                        *indexArray.offset(read_c as isize) = kmer_c;
                        time(&raw mut read_end);
                        t0 = (t0 as time_t + (read_end - read_start))
                            as ::core::ffi::c_int;
                        time(&raw mut time_bef);
                        sendWorkSignal(
                            2 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                        time(&raw mut time_aft);
                        t1 = (t1 as time_t + (time_aft - time_bef))
                            as ::core::ffi::c_int;
                        time(&raw mut time_bef);
                        sendWorkSignal(
                            1 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                        time(&raw mut time_aft);
                        t2 = (t2 as time_t + (time_aft - time_bef))
                            as ::core::ffi::c_int;
                        time(&raw mut time_bef);
                        sendWorkSignal(
                            3 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                        time(&raw mut time_aft);
                        t3 = (t3 as time_t + (time_aft - time_bef))
                            as ::core::ffi::c_int;
                        time(&raw mut time_bef);
                        sendWorkSignal(
                            4 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                        time(&raw mut time_aft);
                        t4 = (t4 as time_t + (time_aft - time_bef))
                            as ::core::ffi::c_int;
                        time(&raw mut time_bef);
                        sendWorkSignal(
                            6 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                        time(&raw mut time_aft);
                        t5 = (t5 as time_t + (time_aft - time_bef))
                            as ::core::ffi::c_int;
                        time(&raw mut time_bef);
                        if repsTie != 0 {
                            recordPathBin(outfp);
                        }
                        time(&raw mut time_aft);
                        t6 = (t6 as time_t + (time_aft - time_bef))
                            as ::core::ffi::c_int;
                        kmer_c = 0 as ::core::ffi::c_int;
                        read_c = 0 as ::core::ffi::c_int;
                        time(&raw mut read_start);
                    }
                }
            }
        } else if (*lib_array.offset(libNo as isize)).curr_type
            == 1 as ::core::ffi::c_int
            || (*lib_array.offset(libNo as isize)).curr_type == 2 as ::core::ffi::c_int
        {
            initAIO(
                &raw mut aio1,
                aioBuffer1,
                fileno((*lib_array.offset(libNo as isize)).fp1),
                maxAIOSize,
            );
            initAIO(
                &raw mut aio2,
                aioBuffer2,
                fileno((*lib_array.offset(libNo as isize)).fp2),
                maxAIOSize,
            );
            let mut offset1: ::core::ffi::c_int = 0;
            let mut offset2: ::core::ffi::c_int = 0;
            let mut flag1: ::core::ffi::c_int = 0;
            let mut flag2: ::core::ffi::c_int = 0;
            let mut rt1: ::core::ffi::c_int = 0;
            let mut rt2: ::core::ffi::c_int = 0;
            offset2 = 0 as ::core::ffi::c_int;
            offset1 = offset2;
            rt1 = soapdenovo_aio_read(&raw mut aio1);
            rt2 = soapdenovo_aio_read(&raw mut aio2);
            flag1 = AIORead(
                &raw mut aio1,
                &raw mut offset1,
                readBuffer1,
                cach1,
                &raw mut rt1,
                (*lib_array.offset(libNo as isize)).curr_type,
            );
            flag2 = AIORead(
                &raw mut aio2,
                &raw mut offset2,
                readBuffer2,
                cach2,
                &raw mut rt2,
                (*lib_array.offset(libNo as isize)).curr_type,
            );
            if flag1 != 0 && flag2 != 0 {
                let mut start1: ::core::ffi::c_int = 0;
                let mut start2: ::core::ffi::c_int = 0;
                let mut turn: ::core::ffi::c_int = 0;
                start2 = 0 as ::core::ffi::c_int;
                start1 = start2;
                turn = 1 as ::core::ffi::c_int;
                while start1 < offset1 || start2 < offset2 {
                    if turn == 1 as ::core::ffi::c_int {
                        turn = 2 as ::core::ffi::c_int;
                        if readseqInLib(
                            *seqBuffer.offset(read_c as isize),
                            next_name,
                            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
                            readBuffer1,
                            &raw mut start1,
                            offset1,
                            libNo,
                        ) == 0
                        {
                            fprintf(
                                __stderrp,
                                b"readseqInLib return error! please make sure input file is correct fastq/fasta file \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            *readBuffer1.offset(offset1 as isize) = '\0' as i32
                                as ::core::ffi::c_char;
                            fprintf(
                                __stderrp,
                                b"invalid data left in buffer:\n%s\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                readBuffer1.offset(start1 as isize),
                            );
                            exit(-(1 as ::core::ffi::c_int));
                        }
                        i += 1;
                        if i % 100000000 as ::core::ffi::c_longlong
                            == 0 as ::core::ffi::c_longlong
                        {
                            fprintf(
                                __stderrp,
                                b"--- %lldth reads.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i,
                            );
                        }
                        if *lenBuffer.offset(read_c as isize)
                            < overlaplen + 1 as ::core::ffi::c_int
                        {
                            if start1 >= offset1 {
                                start1 = 0 as ::core::ffi::c_int;
                                offset1 = 0 as ::core::ffi::c_int;
                                flag1 = AIORead(
                                    &raw mut aio1,
                                    &raw mut offset1,
                                    readBuffer1,
                                    cach1,
                                    &raw mut rt1,
                                    (*lib_array.offset(libNo as isize)).curr_type,
                                );
                            }
                        } else {
                            *indexArray.offset(read_c as isize) = kmer_c;
                            kmer_c
                                += *lenBuffer.offset(read_c as isize) - overlaplen
                                    + 1 as ::core::ffi::c_int;
                            read_c += 1;
                            if start1 >= offset1 {
                                start1 = 0 as ::core::ffi::c_int;
                                offset1 = 0 as ::core::ffi::c_int;
                                flag1 = AIORead(
                                    &raw mut aio1,
                                    &raw mut offset1,
                                    readBuffer1,
                                    cach1,
                                    &raw mut rt1,
                                    (*lib_array.offset(libNo as isize)).curr_type,
                                );
                            }
                            if read_c == maxReadNum {
                                *indexArray.offset(read_c as isize) = kmer_c;
                                time(&raw mut read_end);
                                t0 = (t0 as time_t + (read_end - read_start))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    2 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t1 = (t1 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    1 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t2 = (t2 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    3 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t3 = (t3 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    4 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t4 = (t4 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    6 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t5 = (t5 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                if repsTie != 0 {
                                    recordPathBin(outfp);
                                }
                                time(&raw mut time_aft);
                                t6 = (t6 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                kmer_c = 0 as ::core::ffi::c_int;
                                read_c = 0 as ::core::ffi::c_int;
                                time(&raw mut read_start);
                            }
                        }
                    } else {
                        if !(turn == 2 as ::core::ffi::c_int) {
                            continue;
                        }
                        turn = 1 as ::core::ffi::c_int;
                        if readseqInLib(
                            *seqBuffer.offset(read_c as isize),
                            next_name,
                            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
                            readBuffer2,
                            &raw mut start2,
                            offset2,
                            libNo,
                        ) == 0
                        {
                            fprintf(
                                __stderrp,
                                b"readseqInLib return error! please make sure input file is correct fastq/fasta file \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            *readBuffer2.offset(offset2 as isize) = '\0' as i32
                                as ::core::ffi::c_char;
                            fprintf(
                                __stderrp,
                                b"invalid data left in buffer:\n%s\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                readBuffer2.offset(start2 as isize),
                            );
                            exit(-(1 as ::core::ffi::c_int));
                        }
                        i += 1;
                        if i % 100000000 as ::core::ffi::c_longlong
                            == 0 as ::core::ffi::c_longlong
                        {
                            fprintf(
                                __stderrp,
                                b"--- %lldth reads.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i,
                            );
                        }
                        if *lenBuffer.offset(read_c as isize)
                            < overlaplen + 1 as ::core::ffi::c_int
                        {
                            if flag2 == 2 as ::core::ffi::c_int && start2 >= offset2 {
                                break;
                            }
                            if start2 >= offset2 {
                                start2 = 0 as ::core::ffi::c_int;
                                offset2 = 0 as ::core::ffi::c_int;
                                flag2 = AIORead(
                                    &raw mut aio2,
                                    &raw mut offset2,
                                    readBuffer2,
                                    cach2,
                                    &raw mut rt2,
                                    (*lib_array.offset(libNo as isize)).curr_type,
                                );
                            }
                        } else {
                            *indexArray.offset(read_c as isize) = kmer_c;
                            kmer_c
                                += *lenBuffer.offset(read_c as isize) - overlaplen
                                    + 1 as ::core::ffi::c_int;
                            read_c += 1;
                            if flag2 == 2 as ::core::ffi::c_int && start2 >= offset2 {
                                break;
                            }
                            if start2 >= offset2 {
                                start2 = 0 as ::core::ffi::c_int;
                                offset2 = 0 as ::core::ffi::c_int;
                                flag2 = AIORead(
                                    &raw mut aio2,
                                    &raw mut offset2,
                                    readBuffer2,
                                    cach2,
                                    &raw mut rt2,
                                    (*lib_array.offset(libNo as isize)).curr_type,
                                );
                            }
                            if read_c == maxReadNum {
                                *indexArray.offset(read_c as isize) = kmer_c;
                                time(&raw mut read_end);
                                t0 = (t0 as time_t + (read_end - read_start))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    2 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t1 = (t1 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    1 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t2 = (t2 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    3 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t3 = (t3 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    4 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t4 = (t4 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                sendWorkSignal(
                                    6 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                time(&raw mut time_aft);
                                t5 = (t5 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                time(&raw mut time_bef);
                                if repsTie != 0 {
                                    recordPathBin(outfp);
                                }
                                time(&raw mut time_aft);
                                t6 = (t6 as time_t + (time_aft - time_bef))
                                    as ::core::ffi::c_int;
                                kmer_c = 0 as ::core::ffi::c_int;
                                read_c = 0 as ::core::ffi::c_int;
                                time(&raw mut read_start);
                            }
                        }
                    }
                }
            } else {
                fprintf(
                    __stderrp,
                    b"Error: aio_read error.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else {
            initAIO(
                &raw mut aio1,
                aioBuffer1,
                fileno((*lib_array.offset(libNo as isize)).fp1),
                maxAIOSize,
            );
            let mut offset: ::core::ffi::c_int = 0;
            let mut flag1_0: ::core::ffi::c_int = 0;
            let mut rt: ::core::ffi::c_int = 0;
            offset = 0 as ::core::ffi::c_int;
            rt = soapdenovo_aio_read(&raw mut aio1);
            loop {
                flag1_0 = AIORead(
                    &raw mut aio1,
                    &raw mut offset,
                    readBuffer1,
                    cach1,
                    &raw mut rt,
                    (*lib_array.offset(libNo as isize)).curr_type,
                );
                if !(flag1_0 != 0) {
                    break;
                }
                let mut start: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while start < offset {
                    if readseqInLib(
                        *seqBuffer.offset(read_c as isize),
                        next_name,
                        lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
                        readBuffer1,
                        &raw mut start,
                        offset,
                        libNo,
                    ) == 0
                    {
                        fprintf(
                            __stderrp,
                            b"readseqInLib return error! please makesure input file is correct fastq/fasta file \n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        *readBuffer1.offset(offset as isize) = '\0' as i32
                            as ::core::ffi::c_char;
                        fprintf(
                            __stderrp,
                            b"invalid data left in buffer:\n%s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            readBuffer1.offset(start as isize),
                        );
                        exit(-(1 as ::core::ffi::c_int));
                    }
                    i += 1;
                    if i % 100000000 as ::core::ffi::c_longlong
                        == 0 as ::core::ffi::c_longlong
                    {
                        fprintf(
                            __stderrp,
                            b"--- %lldth reads.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                        );
                    }
                    if *lenBuffer.offset(read_c as isize)
                        < overlaplen + 1 as ::core::ffi::c_int
                    {
                        continue;
                    }
                    *indexArray.offset(read_c as isize) = kmer_c;
                    kmer_c
                        += *lenBuffer.offset(read_c as isize) - overlaplen
                            + 1 as ::core::ffi::c_int;
                    read_c += 1;
                }
                if read_c > maxReadNum - 1024 as ::core::ffi::c_int {
                    *indexArray.offset(read_c as isize) = kmer_c;
                    time(&raw mut read_end);
                    t0 = (t0 as time_t + (read_end - read_start)) as ::core::ffi::c_int;
                    time(&raw mut time_bef);
                    sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                    time(&raw mut time_aft);
                    t1 = (t1 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
                    time(&raw mut time_bef);
                    sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                    time(&raw mut time_aft);
                    t2 = (t2 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
                    time(&raw mut time_bef);
                    sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                    time(&raw mut time_aft);
                    t3 = (t3 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
                    time(&raw mut time_bef);
                    sendWorkSignal(4 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                    time(&raw mut time_aft);
                    t4 = (t4 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
                    time(&raw mut time_bef);
                    sendWorkSignal(6 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                    time(&raw mut time_aft);
                    t5 = (t5 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
                    time(&raw mut time_bef);
                    if repsTie != 0 {
                        recordPathBin(outfp);
                    }
                    time(&raw mut time_aft);
                    t6 = (t6 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
                    kmer_c = 0 as ::core::ffi::c_int;
                    read_c = 0 as ::core::ffi::c_int;
                    time(&raw mut read_start);
                }
                if flag1_0 == 2 as ::core::ffi::c_int {
                    break;
                }
            }
        }
    }
    fprintf(
        __stderrp,
        b"%lld read(s) processed.\n\0" as *const u8 as *const ::core::ffi::c_char,
        i,
    );
    fprintf(__stderrp, b"Time spent on:\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        __stderrp,
        b" importing reads: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t0,
    );
    fprintf(
        __stderrp,
        b" chopping reads to kmers: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t1,
    );
    fprintf(
        __stderrp,
        b" searching kmers: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t2,
    );
    fprintf(
        __stderrp,
        b" aligning reads to edges: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t3,
    );
    fprintf(
        __stderrp,
        b" searching (K+1)mers: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t4,
    );
    fprintf(
        __stderrp,
        b" adding pre-arcs: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t5,
    );
    fprintf(
        __stderrp,
        b" recording read paths: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
        t6,
    );
    if read_c != 0 {
        *indexArray.offset(read_c as isize) = kmer_c;
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(4 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(6 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        if repsTie != 0 {
            recordPathBin(outfp);
        }
    }
    fprintf(
        __stderrp,
        b"%lld marker(s) output.\n\0" as *const u8 as *const ::core::ffi::c_char,
        markCounter,
    );
    sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    output_arcs(outfile);
    memoFree4preArc();
    arcCounter = 0 as ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        arcCounter += *arcCounters.offset(i as isize) as ::core::ffi::c_longlong;
        free(
            *flags.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                as *mut ::core::ffi::c_void,
        );
        *deletion.offset(0 as ::core::ffi::c_int as isize)
            += *deletion.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        free(
            *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    free(*flags.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*rcSeq.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    fprintf(
        __stderrp,
        b"Reads alignment done, %d read(s) deleted, %lld pre-arc(s) added.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        *deletion.offset(0 as ::core::ffi::c_int as isize),
        arcCounter,
    );
    if repsTie != 0 {
        free(markerOnEdge as *mut ::core::ffi::c_void);
        free(fwriteBuf as *mut ::core::ffi::c_void);
    }
    free(arcCounters as *mut ::core::ffi::c_void);
    free(rcSeq as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(seqBuffer as *mut ::core::ffi::c_void);
    free(lenBuffer as *mut ::core::ffi::c_void);
    free(indexArray as *mut ::core::ffi::c_void);
    free(flags as *mut ::core::ffi::c_void);
    free(deletion as *mut ::core::ffi::c_void);
    free(kmerBuffer as *mut ::core::ffi::c_void);
    free(mixBuffer as *mut ::core::ffi::c_void);
    free(smallerBuffer as *mut ::core::ffi::c_void);
    free(flagArray as *mut ::core::ffi::c_void);
    free(hashBanBuffer as *mut ::core::ffi::c_void);
    free(nodeBuffer as *mut ::core::ffi::c_void);
    free(src_name as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    free(aioBuffer1 as *mut ::core::ffi::c_void);
    free(aioBuffer2 as *mut ::core::ffi::c_void);
    free(readBuffer1 as *mut ::core::ffi::c_void);
    free(readBuffer2 as *mut ::core::ffi::c_void);
    free(cach1 as *mut ::core::ffi::c_void);
    free(cach2 as *mut ::core::ffi::c_void);
    if gLineLen < maxReadLen {
        free(gStr as *mut ::core::ffi::c_void);
        gStr = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if repsTie != 0 {
        fclose(outfp);
    }
    free_pe_mem();
    free_libs();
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
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
