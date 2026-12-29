use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    pub type __tamFile_t;
    pub type iovec;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fileno(_: *mut FILE) -> ::core::ffi::c_int;
    fn read(
        _: ::core::ffi::c_int,
        _: *mut ::core::ffi::c_void,
        __nbyte: size_t,
    ) -> ssize_t;
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn memcpy(
        __dst: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dst: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn bzero(_: *mut ::core::ffi::c_void, __n: size_t);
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
    #[cfg_attr(target_os = "linux", link_name = "__errno_location")]
    fn __error() -> *mut ::core::ffi::c_int;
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
    fn nextValidIndex(
        libNo: ::core::ffi::c_int,
        pair: boolean,
        asm_ctg: ::core::ffi::c_uchar,
    ) -> ::core::ffi::c_int;
    fn openFileInLib(libNo: ::core::ffi::c_int);
    fn closeFp1InLab(libNo: ::core::ffi::c_int);
    fn closeFp2InLab(libNo: ::core::ffi::c_int);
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
    static mut deLowKmer: boolean;
    static mut KmerSets: *mut *mut KmerSet;
    static mut initKmerSetSize: ::core::ffi::c_int;
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
pub type __darwin_ssize_t = isize;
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
pub type ssize_t = __darwin_ssize_t;
pub type uint32_t = u32;
pub type useconds_t = __darwin_useconds_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __darwin_time_t,
    pub tv_nsec: ::core::ffi::c_long,
}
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
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
pub type ubyte = ::core::ffi::c_uchar;
pub type byte8 = ::core::ffi::c_longlong;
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
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const EAGAIN: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn soapdenovo_aio_read(mut cb: *mut aiocb) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn soapdenovo_aio_suspend(
    mut list: *const *const aiocb,
    mut n: ::core::ffi::c_int,
    mut timeout: *const timespec,
) -> ::core::ffi::c_int {
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn soapdenovo_aio_return(mut cb: *mut aiocb) -> ssize_t {
    let mut total: size_t = 0 as size_t;
    while total < (*cb).c2rust_unnamed_0.aio_nbytes {
        let mut count: ssize_t = read(
            (*cb).aio_fildes,
            ((*cb).c2rust_unnamed.aio_buf as *mut ::core::ffi::c_char)
                .offset(total as isize) as *mut ::core::ffi::c_void,
            (*cb).c2rust_unnamed_0.aio_nbytes.wrapping_sub(total),
        );
        if count > 0 as ssize_t {
            total = total.wrapping_add(count as size_t);
        } else {
            if count == 0 as ssize_t {
                break;
            }
            if *__error() != EINTR {
                return -(1 as ::core::ffi::c_int) as ssize_t;
            }
        }
    }
    return total as ssize_t;
}
pub const EDGE_BIT_SIZE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const EDGE_XOR_MASK: ::core::ffi::c_uint = 0x3f as ::core::ffi::c_uint;
static mut tips: *mut ::core::ffi::c_longlong = ::core::ptr::null::<
    ::core::ffi::c_longlong,
>() as *mut ::core::ffi::c_longlong;
static mut kmerCounter: *mut ::core::ffi::c_longlong = ::core::ptr::null::<
    ::core::ffi::c_longlong,
>() as *mut ::core::ffi::c_longlong;
static mut kmerFreq: *mut *mut ::core::ffi::c_longlong = ::core::ptr::null::<
    *mut ::core::ffi::c_longlong,
>() as *mut *mut ::core::ffi::c_longlong;
static mut read_c: ::core::ffi::c_int = 0;
static mut rcSeq: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut seqBuffer: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut lenBuffer: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut indexArray: *mut ::core::ffi::c_int = ::core::ptr::null::<
    ::core::ffi::c_int,
>() as *mut ::core::ffi::c_int;
static mut buffer_size: ::core::ffi::c_int = 100000000 as ::core::ffi::c_int;
static mut kmer_c: ::core::ffi::c_int = 0;
static mut kmerBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut hashBanBuffer: *mut ubyte8 = ::core::ptr::null::<ubyte8>() as *mut ubyte8;
static mut nextcBuffer: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
static mut prevcBuffer: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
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
unsafe extern "C" fn threadRoutine(mut para: *mut ::core::ffi::c_void) {
    let mut prm: *mut PARAMETER = ::core::ptr::null_mut::<PARAMETER>();
    let mut i: ::core::ffi::c_int = 0;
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
                    let ref mut fresh8 = *kmerCounter
                        .offset(
                            (id as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as isize,
                        );
                    *fresh8 += 1;
                    singleKmer(i, *KmerSets.offset(id as isize));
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
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
            break;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 4 as ::core::ffi::c_int {
            thread_mark(*KmerSets.offset(id as isize), id);
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 5 as ::core::ffi::c_int {
            thread_delow(*KmerSets.offset(id as isize), id);
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        }
        usleep(1 as useconds_t);
    };
}
unsafe extern "C" fn singleKmer(mut t: ::core::ffi::c_int, mut kset: *mut KmerSet) {
    let mut pos: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    put_kmerset(
        kset,
        *kmerBuffer.offset(t as isize),
        *prevcBuffer.offset(t as isize) as ubyte,
        *nextcBuffer.offset(t as isize) as ubyte,
        &raw mut pos,
    );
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
    let mut InvalidCh: ::core::ffi::c_char = 4 as ::core::ffi::c_char;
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
    bal_j = len_seq - overlaplen;
    index = *indexArray.offset(t as isize);
    if KmerSmaller(word, bal_word) != 0 {
        hash_ban = hash_kmer(word);
        *hashBanBuffer.offset(index as isize) = hash_ban;
        *kmerBuffer.offset(index as isize) = word;
        *prevcBuffer.offset(index as isize) = InvalidCh;
        let fresh12 = index;
        index = index + 1;
        *nextcBuffer.offset(fresh12 as isize) = *src_seq
            .offset((0 as ::core::ffi::c_int + overlaplen) as isize);
    } else {
        bal_hash_ban = hash_kmer(bal_word);
        *hashBanBuffer.offset(index as isize) = bal_hash_ban;
        *kmerBuffer.offset(index as isize) = bal_word;
        *prevcBuffer.offset(index as isize) = *bal_seq
            .offset((bal_j - 1 as ::core::ffi::c_int) as isize);
        let fresh13 = index;
        index = index + 1;
        *nextcBuffer.offset(fresh13 as isize) = InvalidCh;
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
            *hashBanBuffer.offset(index as isize) = hash_ban;
            *kmerBuffer.offset(index as isize) = word;
            *prevcBuffer.offset(index as isize) = *src_seq
                .offset((j - 1 as ::core::ffi::c_int) as isize);
            if j < len_seq - overlaplen {
                let fresh14 = index;
                index = index + 1;
                *nextcBuffer.offset(fresh14 as isize) = *src_seq
                    .offset((j + overlaplen) as isize);
            } else {
                let fresh15 = index;
                index = index + 1;
                *nextcBuffer.offset(fresh15 as isize) = InvalidCh;
            }
        } else {
            bal_hash_ban = hash_kmer(bal_word);
            *hashBanBuffer.offset(index as isize) = bal_hash_ban;
            *kmerBuffer.offset(index as isize) = bal_word;
            if bal_j > 0 as ::core::ffi::c_int {
                *prevcBuffer.offset(index as isize) = *bal_seq
                    .offset((bal_j - 1 as ::core::ffi::c_int) as isize);
            } else {
                *prevcBuffer.offset(index as isize) = InvalidCh;
            }
            let fresh16 = index;
            index = index + 1;
            *nextcBuffer.offset(fresh16 as isize) = *bal_seq
                .offset((bal_j + overlaplen) as isize);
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
#[no_mangle]
pub unsafe extern "C" fn prlRead2HashTable(
    mut libfile: *mut ::core::ffi::c_char,
    mut outfile: *mut ::core::ffi::c_char,
) -> boolean {
    let mut cach1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut cach2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut asm_ctg: ::core::ffi::c_uchar = 1 as ::core::ffi::c_uchar;
    let mut i: ::core::ffi::c_longlong = 0;
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut libNo: ::core::ffi::c_int = 0;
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
    let mut flag: boolean = 0;
    let mut pairs: boolean = 0 as boolean;
    WORDFILTER = createFilter(overlaplen);
    maxReadLen = 0 as ::core::ffi::c_int;
    maxNameLen = 256 as ::core::ffi::c_int;
    scan_libInfo(libfile);
    alloc_pe_mem(num_libs);
    if maxReadLen == 0 {
        maxReadLen = 100 as ::core::ffi::c_int;
    }
    if gLineLen < maxReadLen {
        gStr = ckalloc(
            ((maxReadLen + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
    }
    maxReadLen4all = maxReadLen;
    fprintf(
        __stderrp,
        b"In %s, %d lib(s), maximum read length %d, maximum name length %d.\n\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        libfile,
        num_libs,
        maxReadLen,
        maxNameLen,
    );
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
    prevcBuffer = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    nextcBuffer = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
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
        (maxReadNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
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
    kmerCounter = ckalloc(
        ((thrd_num + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_longlong>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_longlong;
    KmerSets = ckalloc(
        (thrd_num as usize).wrapping_mul(::core::mem::size_of::<*mut KmerSet>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut KmerSet;
    let mut init_size: ubyte8 = 1024 as ubyte8;
    let mut k: ubyte8 = 0 as ubyte8;
    if initKmerSetSize != 0 {
        init_size = (initKmerSetSize as ::core::ffi::c_double * 1024.0f64 * 1024.0f64
            * 1024.0f64 / thrd_num as ::core::ffi::c_double
            / 40 as ::core::ffi::c_int as ::core::ffi::c_double) as ubyte8;
        loop {
            k = k.wrapping_add(1);
            if !((k as ::core::ffi::c_ulonglong)
                .wrapping_mul(0xffffff as ::core::ffi::c_ulonglong) < init_size)
            {
                break;
            }
        }
    }
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        let ref mut fresh2 = *KmerSets.offset(i as isize);
        *fresh2 = init_kmerset(
            if initKmerSetSize != 0 {
                k.wrapping_mul(0xffffff as ubyte8)
            } else {
                init_size
            },
            0.77f32,
        );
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
        *kmerCounter.offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_longlong;
        let ref mut fresh5 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh5 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    let ref mut fresh6 = *kmerCounter.offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = 0 as ::core::ffi::c_longlong;
    *thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = *fresh6
        as ::core::ffi::c_uchar;
    time(&raw mut start_t);
    gradsCounter = 0 as ::core::ffi::c_int;
    readNumBack = gradsCounter as ::core::ffi::c_longlong;
    libNo = readNumBack as ::core::ffi::c_int;
    i = libNo as ::core::ffi::c_longlong;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    ::core::ptr::write_volatile(
        &mut kmer_c as *mut ::core::ffi::c_int,
        n_solexa as ::core::ffi::c_int,
    );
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
                        ::core::ptr::write_volatile(
                            &mut kmer_c as *mut ::core::ffi::c_int,
                            ::core::ptr::read_volatile::<
                                ::core::ffi::c_int,
                            >(&kmer_c as *const ::core::ffi::c_int)
                                - (*lenBuffer
                                    .offset((read_c - 1 as ::core::ffi::c_int) as isize)
                                    - overlaplen + 1 as ::core::ffi::c_int),
                        );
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
                    if *lenBuffer.offset(read_c as isize) < 0 as ::core::ffi::c_int {
                        fprintf(
                            __stderrp,
                            b"Read len %d.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *lenBuffer.offset(read_c as isize),
                        );
                    }
                    if *lenBuffer.offset(read_c as isize)
                        < overlaplen + 1 as ::core::ffi::c_int
                    {
                        continue;
                    }
                    *indexArray.offset(read_c as isize) = kmer_c;
                    ::core::ptr::write_volatile(
                        &mut kmer_c as *mut ::core::ffi::c_int,
                        ::core::ptr::read_volatile::<
                            ::core::ffi::c_int,
                        >(&kmer_c as *const ::core::ffi::c_int)
                            + (*lenBuffer.offset(read_c as isize) - overlaplen
                                + 1 as ::core::ffi::c_int),
                    );
                    read_c += 1;
                    if read_c == maxReadNum {
                        *kmerCounter.offset(0 as ::core::ffi::c_int as isize)
                            += kmer_c as ::core::ffi::c_longlong;
                        sendWorkSignal(
                            2 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                        sendWorkSignal(
                            1 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                        read_c = 0 as ::core::ffi::c_int;
                        ::core::ptr::write_volatile(
                            &mut kmer_c as *mut ::core::ffi::c_int,
                            read_c,
                        );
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
                        if *lenBuffer.offset(read_c as isize) < 0 as ::core::ffi::c_int {
                            fprintf(
                                __stderrp,
                                b"Read len %d.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                *lenBuffer.offset(read_c as isize),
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
                            ::core::ptr::write_volatile(
                                &mut kmer_c as *mut ::core::ffi::c_int,
                                ::core::ptr::read_volatile::<
                                    ::core::ffi::c_int,
                                >(&kmer_c as *const ::core::ffi::c_int)
                                    + (*lenBuffer.offset(read_c as isize) - overlaplen
                                        + 1 as ::core::ffi::c_int),
                            );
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
                                *kmerCounter.offset(0 as ::core::ffi::c_int as isize)
                                    += kmer_c as ::core::ffi::c_longlong;
                                sendWorkSignal(
                                    2 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                sendWorkSignal(
                                    1 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                read_c = 0 as ::core::ffi::c_int;
                                ::core::ptr::write_volatile(
                                    &mut kmer_c as *mut ::core::ffi::c_int,
                                    read_c,
                                );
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
                        if *lenBuffer.offset(read_c as isize) < 0 as ::core::ffi::c_int {
                            fprintf(
                                __stderrp,
                                b"Read len %d.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                *lenBuffer.offset(read_c as isize),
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
                            ::core::ptr::write_volatile(
                                &mut kmer_c as *mut ::core::ffi::c_int,
                                ::core::ptr::read_volatile::<
                                    ::core::ffi::c_int,
                                >(&kmer_c as *const ::core::ffi::c_int)
                                    + (*lenBuffer.offset(read_c as isize) - overlaplen
                                        + 1 as ::core::ffi::c_int),
                            );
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
                                *kmerCounter.offset(0 as ::core::ffi::c_int as isize)
                                    += kmer_c as ::core::ffi::c_longlong;
                                sendWorkSignal(
                                    2 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                sendWorkSignal(
                                    1 as ::core::ffi::c_uchar,
                                    thrdSignal.as_mut_ptr(),
                                );
                                read_c = 0 as ::core::ffi::c_int;
                                ::core::ptr::write_volatile(
                                    &mut kmer_c as *mut ::core::ffi::c_int,
                                    read_c,
                                );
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
                exit(-(1 as ::core::ffi::c_int));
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
                            b"readseqInLib return error! please make sure input file is correct fastq/fasta file \n\0"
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
                    if *lenBuffer.offset(read_c as isize) < 0 as ::core::ffi::c_int {
                        fprintf(
                            __stderrp,
                            b"Read len %d.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *lenBuffer.offset(read_c as isize),
                        );
                    }
                    if *lenBuffer.offset(read_c as isize)
                        < overlaplen + 1 as ::core::ffi::c_int
                    {
                        continue;
                    }
                    *indexArray.offset(read_c as isize) = kmer_c;
                    ::core::ptr::write_volatile(
                        &mut kmer_c as *mut ::core::ffi::c_int,
                        ::core::ptr::read_volatile::<
                            ::core::ffi::c_int,
                        >(&kmer_c as *const ::core::ffi::c_int)
                            + (*lenBuffer.offset(read_c as isize) - overlaplen
                                + 1 as ::core::ffi::c_int),
                    );
                    read_c += 1;
                }
                if read_c > maxReadNum - 1024 as ::core::ffi::c_int {
                    *kmerCounter.offset(0 as ::core::ffi::c_int as isize)
                        += kmer_c as ::core::ffi::c_longlong;
                    sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                    sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
                    read_c = 0 as ::core::ffi::c_int;
                    ::core::ptr::write_volatile(
                        &mut kmer_c as *mut ::core::ffi::c_int,
                        read_c,
                    );
                }
                if flag1_0 == 2 as ::core::ffi::c_int {
                    break;
                }
            }
        }
    }
    if read_c != 0 {
        *kmerCounter.offset(0 as ::core::ffi::c_int as isize)
            += kmer_c as ::core::ffi::c_longlong;
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    }
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"Time spent on hashing reads: %ds, %lld read(s) processed.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int,
        i,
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
            b"grads&num: %d\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
            gradsCounter,
            n_solexa,
        );
        i = 0 as ::core::ffi::c_longlong;
        while i < gradsCounter as ::core::ffi::c_longlong {
            fprintf(
                fo,
                b"%d\t%lld\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*pes.offset(i as isize)).insertS,
                (*pes.offset(i as isize)).PE_bound,
                (*pes.offset(i as isize)).rank,
            );
            i += 1;
        }
        fclose(fo);
    }
    free_pe_mem();
    free_libs();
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
        b"%lli node(s) allocated, %lli kmer(s) in reads, %lli kmer(s) processed.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        alloCounter,
        *kmerCounter.offset(0 as ::core::ffi::c_int as isize),
        allKmerCounter,
    );
    free(rcSeq as *mut ::core::ffi::c_void);
    free(kmerCounter as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(seqBuffer as *mut ::core::ffi::c_void);
    free(lenBuffer as *mut ::core::ffi::c_void);
    free(indexArray as *mut ::core::ffi::c_void);
    free(kmerBuffer as *mut ::core::ffi::c_void);
    free(hashBanBuffer as *mut ::core::ffi::c_void);
    free(nextcBuffer as *mut ::core::ffi::c_void);
    free(prevcBuffer as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    free(aioBuffer1 as *mut ::core::ffi::c_void);
    free(aioBuffer2 as *mut ::core::ffi::c_void);
    free(readBuffer1 as *mut ::core::ffi::c_void);
    free(readBuffer2 as *mut ::core::ffi::c_void);
    free(cach1 as *mut ::core::ffi::c_void);
    free(cach2 as *mut ::core::ffi::c_void);
    fprintf(
        __stderrp,
        b"done hashing nodes\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if deLowKmer != 0 {
        time(&raw mut start_t);
        deLowCov(thrdSignal.as_mut_ptr());
        time(&raw mut stop_t);
        fprintf(
            __stderrp,
            b"Time spent on delowcvgNode: %ds.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (stop_t - start_t) as ::core::ffi::c_int,
        );
    }
    time(&raw mut start_t);
    Mark1in1outNode(thrdSignal.as_mut_ptr());
    freqStat(outfile);
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"Time spent on marking linear nodes: %ds.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int,
    );
    sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    return 1 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn initAIO(
    mut aio: *mut aiocb,
    mut buf: *mut ::core::ffi::c_char,
    mut fd: ::core::ffi::c_int,
    mut size: ::core::ffi::c_int,
) {
    bzero(aio as *mut ::core::ffi::c_void, ::core::mem::size_of::<aiocb>() as size_t);
    (*aio).c2rust_unnamed.aio_buf = buf as *mut ::core::ffi::c_void
        as *mut ::core::ffi::c_void;
    (*aio).aio_fildes = fd;
    (*aio).c2rust_unnamed_0.aio_nbytes = size as size_t;
    (*aio).aio_offset = 0 as off_t;
}
#[no_mangle]
pub unsafe extern "C" fn AIORead(
    mut mycb: *mut aiocb,
    mut offset: *mut ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_char,
    mut cach: *mut ::core::ffi::c_char,
    mut rt: *mut ::core::ffi::c_int,
    mut curr_type: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut mode: size_t = 0;
    let mut get: size_t = 0;
    let mut max_list: size_t = 0;
    if *rt == 0 as ::core::ffi::c_int {
        let mut aiocb_list: [*mut aiocb; 1] = [::core::ptr::null_mut::<aiocb>(); 1];
        aiocb_list[0 as ::core::ffi::c_int as usize] = mycb;
        max_list = 1 as size_t;
        loop {
            mode = soapdenovo_aio_suspend(
                &raw mut aiocb_list as *mut *mut aiocb as *const *const aiocb,
                max_list as ::core::ffi::c_int,
                ::core::ptr::null::<timespec>(),
            ) as size_t;
            if mode == -(1 as ::core::ffi::c_int) as size_t {
                if !(*__error() != EAGAIN && *__error() != EINTR) {
                    continue;
                }
                fprintf(
                    __stderrp,
                    b"Error:%s.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *__error(),
                );
                return 0 as ::core::ffi::c_int;
            } else {
                get = soapdenovo_aio_return(mycb) as size_t;
                j = strlen(cach) as ::core::ffi::c_int;
                if get > 0 as size_t {
                    let mut temp: *mut ::core::ffi::c_char = (*mycb)
                        .c2rust_unnamed
                        .aio_buf as *mut ::core::ffi::c_char;
                    if get.wrapping_rem(32768 as size_t) != 0 as size_t {
                        strcpy(buf, cach);
                        memcpy(
                            buf.offset(j as isize) as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_void,
                            temp as *const ::core::ffi::c_void,
                            get,
                        );
                        memset(
                            cach as *mut ::core::ffi::c_void,
                            '\0' as i32,
                            j as size_t,
                        );
                        *offset = (j as size_t).wrapping_add(get) as ::core::ffi::c_int;
                        return 2 as ::core::ffi::c_int;
                    }
                    if curr_type == 2 as ::core::ffi::c_int
                        || curr_type == 6 as ::core::ffi::c_int
                    {
                        num = 0 as ::core::ffi::c_int;
                        i = get.wrapping_sub(1 as size_t) as ::core::ffi::c_int;
                        while *temp.offset(i as isize) as ::core::ffi::c_int
                            != '@' as i32
                            || *temp.offset((i - 1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_int != '\n' as i32
                        {
                            if *temp.offset(i as isize) as ::core::ffi::c_int
                                == '\n' as i32
                            {
                                num += 1;
                            }
                            i -= 1;
                        }
                        if num <= 1 as ::core::ffi::c_int {
                            i2 = i - 2 as ::core::ffi::c_int;
                            while *temp.offset(i2 as isize) as ::core::ffi::c_int
                                != '\n' as i32
                            {
                                i2 -= 1;
                            }
                            if *temp.offset((i2 + 1 as ::core::ffi::c_int) as isize)
                                as ::core::ffi::c_int == '+' as i32
                            {
                                i2 = i2 - 1 as ::core::ffi::c_int;
                                while *temp.offset(i2 as isize) as ::core::ffi::c_int
                                    != '\n' as i32
                                {
                                    i2 -= 1;
                                }
                                if *temp.offset((i2 + 1 as ::core::ffi::c_int) as isize)
                                    as ::core::ffi::c_int != '+' as i32
                                {
                                    i = i2 - 1 as ::core::ffi::c_int;
                                    while *temp.offset(i as isize) as ::core::ffi::c_int
                                        != '@' as i32
                                        || *temp.offset((i - 1 as ::core::ffi::c_int) as isize)
                                            as ::core::ffi::c_int != '\n' as i32
                                    {
                                        i -= 1;
                                    }
                                }
                            }
                        }
                    } else if curr_type == 1 as ::core::ffi::c_int
                        || curr_type == 3 as ::core::ffi::c_int
                        || curr_type == 5 as ::core::ffi::c_int
                    {
                        i = get.wrapping_sub(1 as size_t) as ::core::ffi::c_int;
                        while *temp.offset(i as isize) as ::core::ffi::c_int
                            != '>' as i32
                        {
                            i -= 1;
                        }
                    }
                    strcpy(buf, cach);
                    memcpy(
                        buf.offset(j as isize) as *mut ::core::ffi::c_char
                            as *mut ::core::ffi::c_void,
                        temp as *const ::core::ffi::c_void,
                        i as size_t,
                    );
                    *offset = i + j;
                    memset(cach as *mut ::core::ffi::c_void, '\0' as i32, j as size_t);
                    memcpy(
                        cach as *mut ::core::ffi::c_void,
                        temp.offset(i as isize) as *mut ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        get.wrapping_sub(i as size_t),
                    );
                    (*mycb).aio_offset = ((*mycb).aio_offset as ::core::ffi::c_ulonglong)
                        .wrapping_add(get as ::core::ffi::c_ulonglong) as off_t as off_t;
                    *rt = soapdenovo_aio_read(mycb);
                    return 1 as ::core::ffi::c_int;
                } else if 0 as size_t == get {
                    fprintf(
                        __stderrp,
                        b"Warning : aio_return zero, the size of input file must be N * 32768.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    return 2 as ::core::ffi::c_int;
                } else {
                    fprintf(
                        __stderrp,
                        b"Error: aio_return %d, error happened.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        get,
                    );
                    exit(-(1 as ::core::ffi::c_int));
                }
            }
        }
    } else {
        fprintf(
            __stderrp,
            b"Error: (*rt != 0) in AIORead.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn openNextFile(
    mut libNo: *mut ::core::ffi::c_int,
    mut pairs: boolean,
    mut asm_ctg: ::core::ffi::c_uchar,
) -> boolean {
    let mut i: ::core::ffi::c_int = *libNo;
    let mut prevLib: ::core::ffi::c_int = i;
    if !(*lib_array.offset(i as isize)).fp1.is_null() {
        closeFp1InLab(i);
    }
    if !(*lib_array.offset(i as isize)).fp2.is_null() {
        closeFp2InLab(i);
    }
    *libNo = nextValidIndex(i, pairs, asm_ctg);
    i = *libNo;
    if (*lib_array.offset(i as isize)).rd_len_cutoff > 0 as ::core::ffi::c_int {
        maxReadLen = if (*lib_array.offset(i as isize)).rd_len_cutoff < maxReadLen4all {
            (*lib_array.offset(i as isize)).rd_len_cutoff
        } else {
            maxReadLen4all
        };
    } else {
        maxReadLen = maxReadLen4all;
    }
    if pairs as ::core::ffi::c_int != 0 && i != prevLib {
        if readNumBack < n_solexa {
            (*pes.offset(gradsCounter as isize)).PE_bound = n_solexa;
            (*pes.offset(gradsCounter as isize)).rank = (*lib_array
                .offset(prevLib as isize))
                .rank;
            (*pes.offset(gradsCounter as isize)).pair_num_cut = (*lib_array
                .offset(prevLib as isize))
                .pair_num_cut;
            let fresh0 = gradsCounter;
            gradsCounter = gradsCounter + 1;
            (*pes.offset(fresh0 as isize)).insertS = (*lib_array
                .offset(prevLib as isize))
                .avg_ins;
            readNumBack = n_solexa;
        }
    }
    if i >= num_libs {
        return 0 as boolean;
    }
    openFileInLib(i);
    return 1 as boolean;
}
unsafe extern "C" fn thread_delow(
    mut set: *mut KmerSet,
    mut thrdID: ::core::ffi::c_uchar,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut in_num: ::core::ffi::c_int = 0;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut cvgSingle: ::core::ffi::c_int = 0;
    let mut l_cvg: ::core::ffi::c_int = 0;
    let mut r_cvg: ::core::ffi::c_int = 0;
    let mut rs: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    (*set).iter_ptr = 0 as ubyte8;
    while (*set).iter_ptr < (*set).size {
        if *(*set).flags.offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
            >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4 == 0
        {
            r_cvg = 0 as ::core::ffi::c_int;
            l_cvg = r_cvg;
            out_num = l_cvg;
            in_num = out_num;
            rs = (*set).array.offset((*set).iter_ptr as isize);
            i = 0 as ::core::ffi::c_int;
            while i < 4 as ::core::ffi::c_int {
                cvgSingle = (((*rs).l_links.l_links.l_links() as ::core::ffi::c_int
                    >> i * EDGE_BIT_SIZE) as ::core::ffi::c_uint & EDGE_XOR_MASK)
                    as ::core::ffi::c_int;
                if cvgSingle > 0 as ::core::ffi::c_int
                    && cvgSingle <= deLowKmer as ::core::ffi::c_int
                {
                    (*rs)
                        .l_links
                        .l_links
                        .set_l_links(
                            ((*rs).l_links.l_links.l_links()
                                & !(EDGE_XOR_MASK << i * EDGE_BIT_SIZE)
                                | (0 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                                    << i * EDGE_BIT_SIZE) as ubyte4 as ubyte4,
                        );
                }
                cvgSingle = (((*rs).r_links() as ::core::ffi::c_int >> i * EDGE_BIT_SIZE)
                    as ::core::ffi::c_uint & EDGE_XOR_MASK) as ::core::ffi::c_int;
                if cvgSingle > 0 as ::core::ffi::c_int
                    && cvgSingle <= deLowKmer as ::core::ffi::c_int
                {
                    (*rs)
                        .set_r_links(
                            ((*rs).r_links() & !(EDGE_XOR_MASK << i * EDGE_BIT_SIZE)
                                | (0 as ::core::ffi::c_uint & EDGE_XOR_MASK)
                                    << i * EDGE_BIT_SIZE) as ubyte4 as ubyte4,
                        );
                }
                i += 1;
            }
            if (((*rs).l_links.l_links.l_links() as ::core::ffi::c_int
                >> 0 as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK)
                .wrapping_add(
                    ((*rs).l_links.l_links.l_links() as ::core::ffi::c_int
                        >> 1 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                        as ::core::ffi::c_uint & EDGE_XOR_MASK,
                )
                .wrapping_add(
                    ((*rs).l_links.l_links.l_links() as ::core::ffi::c_int
                        >> 2 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                        as ::core::ffi::c_uint & EDGE_XOR_MASK,
                )
                .wrapping_add(
                    ((*rs).l_links.l_links.l_links() as ::core::ffi::c_int
                        >> 3 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                        as ::core::ffi::c_uint & EDGE_XOR_MASK,
                ) == 0 as ::core::ffi::c_uint
                && (((*rs).r_links() as ::core::ffi::c_int
                    >> 0 as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                    & EDGE_XOR_MASK)
                    .wrapping_add(
                        ((*rs).r_links() as ::core::ffi::c_int
                            >> 1 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                            as ::core::ffi::c_uint & EDGE_XOR_MASK,
                    )
                    .wrapping_add(
                        ((*rs).r_links() as ::core::ffi::c_int
                            >> 2 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                            as ::core::ffi::c_uint & EDGE_XOR_MASK,
                    )
                    .wrapping_add(
                        ((*rs).r_links() as ::core::ffi::c_int
                            >> 3 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                            as ::core::ffi::c_uint & EDGE_XOR_MASK,
                    ) == 0 as ::core::ffi::c_uint
            {
                (*rs).set_deleted(1 as ubyte4 as ubyte4);
                let ref mut fresh9 = *tips.offset(thrdID as isize);
                *fresh9 += 1;
            }
        }
        (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
    }
}
unsafe extern "C" fn deLowCov(mut thrdSignal: *mut ::core::ffi::c_uchar) {
    let mut i: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    tips = ckalloc(
        (thrd_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_longlong>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        *tips.offset(i as isize) = 0 as ::core::ffi::c_longlong;
        i += 1;
    }
    sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal);
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        counter += *tips.offset(i as isize);
        i += 1;
    }
    free(tips as *mut ::core::ffi::c_void);
    fprintf(
        __stderrp,
        b"%lld kmer(s) removed.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
    );
}
unsafe extern "C" fn thread_mark(
    mut set: *mut KmerSet,
    mut thrdID: ::core::ffi::c_uchar,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut in_num: ::core::ffi::c_int = 0;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut cvgSingle: ::core::ffi::c_int = 0;
    let mut l_cvg: ::core::ffi::c_int = 0;
    let mut r_cvg: ::core::ffi::c_int = 0;
    let mut rs: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    (*set).iter_ptr = 0 as ubyte8;
    while (*set).iter_ptr < (*set).size {
        if *(*set).flags.offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
            >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4 == 0
        {
            r_cvg = 0 as ::core::ffi::c_int;
            l_cvg = r_cvg;
            out_num = l_cvg;
            in_num = out_num;
            rs = (*set).array.offset((*set).iter_ptr as isize);
            i = 0 as ::core::ffi::c_int;
            while i < 4 as ::core::ffi::c_int {
                cvgSingle = (((*rs).l_links.l_links.l_links() as ::core::ffi::c_int
                    >> i * EDGE_BIT_SIZE) as ::core::ffi::c_uint & EDGE_XOR_MASK)
                    as ::core::ffi::c_int;
                if cvgSingle > 0 as ::core::ffi::c_int {
                    in_num += 1;
                    l_cvg += cvgSingle;
                }
                cvgSingle = (((*rs).r_links() as ::core::ffi::c_int >> i * EDGE_BIT_SIZE)
                    as ::core::ffi::c_uint & EDGE_XOR_MASK) as ::core::ffi::c_int;
                if cvgSingle > 0 as ::core::ffi::c_int {
                    out_num += 1;
                    r_cvg += cvgSingle;
                }
                i += 1;
            }
            if (*rs).single() != 0 {
                counter += 1;
            }
            let ref mut fresh10 = *(*kmerFreq.offset(thrdID as isize))
                .offset((*rs).l_links.l_links.covs() as isize);
            *fresh10 += 1;
            if in_num == 1 as ::core::ffi::c_int && out_num == 1 as ::core::ffi::c_int {
                (*rs).set_linear(1 as ubyte4 as ubyte4);
                let ref mut fresh11 = *tips.offset(thrdID as isize);
                *fresh11 += 1;
            }
        }
        (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
    }
}
unsafe extern "C" fn Mark1in1outNode(mut thrdSignal: *mut ::core::ffi::c_uchar) {
    let mut i: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    tips = ckalloc(
        (thrd_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_longlong>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_longlong;
    kmerFreq = ckalloc(
        (thrd_num as usize)
            .wrapping_mul(
                ::core::mem::size_of::<*mut ::core::ffi::c_longlong>() as usize,
            ) as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        let ref mut fresh7 = *kmerFreq.offset(i as isize);
        *fresh7 = ckalloc(
            (257 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_longlong>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_longlong;
        memset(
            *kmerFreq.offset(i as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (257 as size_t)
                .wrapping_mul(
                    ::core::mem::size_of::<::core::ffi::c_longlong>() as size_t,
                ),
        );
        *tips.offset(i as isize) = 0 as ::core::ffi::c_longlong;
        i += 1;
    }
    sendWorkSignal(4 as ::core::ffi::c_uchar, thrdSignal);
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        counter += *tips.offset(i as isize);
        i += 1;
    }
    free(tips as *mut ::core::ffi::c_void);
    fprintf(
        __stderrp,
        b"%lld linear node(s) marked.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
    );
}
unsafe extern "C" fn freqStat(mut outfile: *mut ::core::ffi::c_char) {
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_longlong = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.kmerFreq\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fo = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    i = 1 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        sum = 0 as ::core::ffi::c_longlong;
        j = 0 as ::core::ffi::c_int;
        while j < thrd_num {
            sum += *(*kmerFreq.offset(j as isize)).offset(i as isize);
            j += 1;
        }
        fprintf(fo, b"%lld\n\0" as *const u8 as *const ::core::ffi::c_char, sum);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        free(*kmerFreq.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(kmerFreq as *mut ::core::ffi::c_void);
    fclose(fo);
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
