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
    fn remove(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__count: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn abort() -> !;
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
    fn pthread_mutex_init(
        _: *mut pthread_mutex_t,
        _: *const pthread_mutexattr_t,
    ) -> ::core::ffi::c_int;
    fn pthread_mutex_lock(_: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn pthread_mutex_unlock(_: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn search_kmerset2(
        set: *mut KmerSet2,
        seq: Kmer,
        rs: *mut *mut kmer_t2,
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
    fn getArcBetween(
        from_ed: ::core::ffi::c_uint,
        to_ed: ::core::ffi::c_uint,
    ) -> *mut ARC;
    fn allocateArc(edgeid: ::core::ffi::c_uint) -> *mut ARC;
    fn scan_libInfo(libfile: *mut ::core::ffi::c_char);
    fn free_libs();
    fn read1seqInLibpos(
        src_seq: *mut ::core::ffi::c_char,
        src_name: *mut ::core::ffi::c_char,
        len_seq: *mut ::core::ffi::c_int,
        file_No: *mut ::core::ffi::c_int,
        file_num_0: ::core::ffi::c_int,
        fileName: *mut *mut ::core::ffi::c_char,
        fileType: *mut ::core::ffi::c_int,
        maxLen: *mut ::core::ffi::c_int,
        pos_seq: *mut ::core::ffi::c_long,
    ) -> boolean;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerLeftBitMoveBy2(word: Kmer) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn prevKmer(next: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut n_solexa: ::core::ffi::c_longlong;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut maxReadLen4all: ::core::ffi::c_int;
    static mut maxNameLen: ::core::ffi::c_int;
    static mut num_libs: ::core::ffi::c_int;
    static mut lib_array: *mut LIB_INFO;
    static mut readNumBack: ::core::ffi::c_longlong;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut num_ed: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static step: ::core::ffi::c_int;
    static mut KmerSetsNew: *mut KmerSet2;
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
pub struct _opaque_pthread_mutex_t {
    pub __sig: ::core::ffi::c_long,
    pub __opaque: [::core::ffi::c_char; 56],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _opaque_pthread_mutexattr_t {
    pub __sig: ::core::ffi::c_long,
    pub __opaque: [::core::ffi::c_char; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _opaque_pthread_t {
    pub __sig: ::core::ffi::c_long,
    pub __cleanup_stack: *mut __darwin_pthread_handler_rec,
    pub __opaque: [::core::ffi::c_char; 8176],
}
pub type __darwin_pthread_attr_t = _opaque_pthread_attr_t;
pub type __darwin_pthread_mutex_t = _opaque_pthread_mutex_t;
pub type __darwin_pthread_mutexattr_t = _opaque_pthread_mutexattr_t;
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
pub type time_t = __darwin_time_t;
pub type pthread_attr_t = __darwin_pthread_attr_t;
pub type pthread_mutex_t = __darwin_pthread_mutex_t;
pub type pthread_mutexattr_t = __darwin_pthread_mutexattr_t;
pub type pthread_t = __darwin_pthread_t;
pub type boolean = ::core::ffi::c_char;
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
pub struct readinterval {
    pub readid: ::core::ffi::c_int,
    pub edgeid: ::core::ffi::c_uint,
    pub start: ::core::ffi::c_int,
    pub bal_rv: *mut readinterval,
    pub nextOnEdge: *mut readinterval,
    pub prevOnEdge: *mut readinterval,
    pub nextInRead: *mut readinterval,
    pub prevInRead: *mut readinterval,
}
pub type READINTERVAL = readinterval;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct arc {
    pub to_ed: ::core::ffi::c_uint,
    pub multiplicity: ::core::ffi::c_uint,
    pub prev: *mut arc,
    pub next: *mut arc,
    pub bal_arc: *mut arc,
    pub nextInLookupTable: *mut arc,
}
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct edge {
    pub from_vt: ::core::ffi::c_uint,
    pub to_vt: ::core::ffi::c_uint,
    pub length: ::core::ffi::c_int,
    #[bitfield(name = "cvg", ty = "::core::ffi::c_ushort", bits = "0..=13")]
    #[bitfield(name = "bal_edge", ty = "::core::ffi::c_ushort", bits = "14..=15")]
    #[bitfield(name = "multi", ty = "::core::ffi::c_ushort", bits = "16..=29")]
    #[bitfield(name = "deleted", ty = "::core::ffi::c_ushort", bits = "30..=30")]
    #[bitfield(name = "flag", ty = "::core::ffi::c_ushort", bits = "31..=31")]
    pub cvg_bal_edge_multi_deleted_flag: [u8; 4],
    pub seq: *mut ::core::ffi::c_char,
    pub rv: *mut READINTERVAL,
    pub arcs: *mut arc,
    pub markers: *mut ::core::ffi::c_longlong,
}
pub type EDGE = edge;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parameter {
    pub threadID: ::core::ffi::c_uchar,
    pub hash_table: *mut *mut ::core::ffi::c_void,
    pub mainSignal: *mut ::core::ffi::c_uchar,
    pub selfSignal: *mut ::core::ffi::c_uchar,
}
pub type PARAMETER = parameter;
pub type ARC = arc;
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
pub struct edgeID {
    pub edge: ::core::ffi::c_uint,
    pub flag: ::core::ffi::c_char,
    pub next: *mut edgeID,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer_st2 {
    pub seq: Kmer,
    pub l_links: ubyte4,
    pub r_links: ubyte4,
    pub count: ::core::ffi::c_int,
    pub edgeId: *mut edgeID,
}
pub type kmer_t2 = kmer_st2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmerSet_st2 {
    pub array: *mut kmer_t2,
    pub flags: *mut ubyte4,
    pub size: ubyte8,
    pub count: ubyte8,
    pub max: ubyte8,
    pub load_factor: ::core::ffi::c_double,
    pub iter_ptr: ubyte8,
}
pub type KmerSet2 = kmerSet_st2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preArc {
    pub to_ed: ::core::ffi::c_uint,
    pub multiplicity: ::core::ffi::c_uint,
    pub next: *mut preArc,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preArc_array_t {
    pub store_pos: *mut *mut preArc,
    pub array_sz: ::core::ffi::c_uint,
}
pub type FILEREADSET = fileReadSet;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fileReadSet {
    pub offset: ::core::ffi::c_long,
    pub next: *mut fileReadSet,
}
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut mutex_arc: pthread_mutex_t = _opaque_pthread_mutex_t {
    __sig: 0,
    __opaque: [0; 56],
};
#[no_mangle]
pub static mut foundreadcount: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
static mut kmerZero: Kmer = kmer {
    high1: 0 as ::core::ffi::c_ulonglong,
    low1: 0 as ::core::ffi::c_ulonglong,
    high2: 0 as ::core::ffi::c_ulonglong,
    low2: 0 as ::core::ffi::c_ulonglong,
};
static mut buffer_size: ::core::ffi::c_int = 100000000 as ::core::ffi::c_int;
static mut read_c: ::core::ffi::c_int = 0;
static mut rcSeq: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut seqBuffer: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut lenBuffer: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut seqLine: *mut ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>()
    as *mut ::core::ffi::c_char;
static mut lLineLen: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
static mut kmer_c: ::core::ffi::c_int = 0;
static mut kmerBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut smallerBuffer: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut indexArray: *mut ::core::ffi::c_int = ::core::ptr::null::<
    ::core::ffi::c_int,
>() as *mut ::core::ffi::c_int;
#[no_mangle]
pub static mut nowstep: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut file_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut file_Name: *mut *mut ::core::ffi::c_char = ::core::ptr::null::<
    *mut ::core::ffi::c_char,
>() as *mut *mut ::core::ffi::c_char;
static mut file_type: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut file_maxReadLen: *mut ::core::ffi::c_int = ::core::ptr::null::<
    ::core::ffi::c_int,
>() as *mut ::core::ffi::c_int;
static mut nodeBuffer: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
#[no_mangle]
pub static mut readSeqFile: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
static mut writeFileNo: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut writeSeqFile: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
#[no_mangle]
pub static mut arc_arr: preArc_array_t = preArc_array_t {
    store_pos: ::core::ptr::null::<*mut preArc>() as *mut *mut preArc,
    array_sz: 0,
};
static mut locks: *mut pthread_mutex_t = ::core::ptr::null::<pthread_mutex_t>()
    as *mut pthread_mutex_t;
#[inline]
unsafe extern "C" fn put_preArc(
    mut arc_arr_0: *mut preArc_array_t,
    mut left_id: ::core::ffi::c_uint,
    mut right_id: ::core::ffi::c_uint,
    mut added_multi: ::core::ffi::c_uint,
) {
    let mut arc: *mut preArc = *(*arc_arr_0).store_pos.offset(left_id as isize);
    if arc.is_null() {
        let ref mut fresh45 = *(*arc_arr_0).store_pos.offset(left_id as isize);
        *fresh45 = malloc(::core::mem::size_of::<preArc>() as size_t) as *mut preArc;
        arc = *(*arc_arr_0).store_pos.offset(left_id as isize);
        (*arc).to_ed = right_id;
        (*arc).multiplicity = added_multi;
        (*arc).next = ::core::ptr::null_mut::<preArc>();
        return;
    }
    while !arc.is_null() {
        if (*arc).to_ed == right_id {
            (*arc).multiplicity = (*arc).multiplicity.wrapping_add(added_multi);
            return;
        }
        if (*arc).next.is_null() {
            break;
        }
        arc = (*arc).next;
    }
    (*arc).next = malloc(::core::mem::size_of::<preArc>() as size_t) as *mut preArc;
    (*(*arc).next).to_ed = right_id;
    (*(*arc).next).multiplicity = added_multi;
    (*(*arc).next).next = ::core::ptr::null_mut::<preArc>();
}
#[inline]
unsafe extern "C" fn put_preArc_threaded(
    mut arc_arr_0: *mut preArc_array_t,
    mut locks_0: *mut pthread_mutex_t,
    mut left_id: ::core::ffi::c_uint,
    mut right_id: ::core::ffi::c_uint,
    mut added_multi: ::core::ffi::c_uint,
) {
    pthread_mutex_lock(locks_0.offset(left_id as isize) as *mut pthread_mutex_t);
    put_preArc(arc_arr_0, left_id, right_id, added_multi);
    pthread_mutex_unlock(locks_0.offset(left_id as isize) as *mut pthread_mutex_t);
}
#[no_mangle]
pub unsafe extern "C" fn init_preArc_array(
    mut arc_array: *mut preArc_array_t,
    mut sz: ::core::ffi::c_uint,
) {
    (*arc_array).array_sz = sz;
    (*arc_array).store_pos = calloc(
        sz as size_t,
        ::core::mem::size_of::<*mut preArc>() as size_t,
    ) as *mut *mut preArc;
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
unsafe extern "C" fn threadRoutine(mut para: *mut ::core::ffi::c_void) {
    let mut prm: *mut PARAMETER = ::core::ptr::null_mut::<PARAMETER>();
    let mut i: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut finish: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_uchar = 0;
    prm = para as *mut PARAMETER;
    id = (*prm).threadID;
    loop {
        if *(*prm).selfSignal as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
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
        } else if *(*prm).selfSignal as ::core::ffi::c_int == 5 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_int;
            while i < read_c {
                if !(i % thrd_num != id as ::core::ffi::c_int) {
                    searchKmer1read(i, KmerSetsNew, id as ::core::ffi::c_int);
                }
                i += 1;
            }
            *(*prm).selfSignal = 0 as ::core::ffi::c_uchar;
        }
        usleep(1 as useconds_t);
    };
}
unsafe extern "C" fn searchKmer1read(
    mut i: ::core::ffi::c_int,
    mut kset: *mut KmerSet2,
    mut threadID: ::core::ffi::c_int,
) {
    let mut node1: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    let mut node2: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    let mut edge1: *mut edgeID = ::core::ptr::null_mut::<edgeID>();
    let mut edge2: *mut edgeID = ::core::ptr::null_mut::<edgeID>();
    let mut from_ed: ::core::ffi::c_uint = 0;
    let mut to_ed: ::core::ffi::c_uint = 0;
    let mut temp_from: ::core::ffi::c_uint = 0;
    let mut temp_to: ::core::ffi::c_uint = 0;
    let mut found: boolean = 0;
    let mut temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut last: boolean = false_0 as boolean;
    let mut t: ::core::ffi::c_int = 0;
    t = *indexArray.offset(i as isize);
    while t
        < *indexArray.offset((i + 1 as ::core::ffi::c_int) as isize)
            - 1 as ::core::ffi::c_int
    {
        if last == 0 {
            found = search_kmerset2(kset, *kmerBuffer.offset(t as isize), &raw mut node1)
                as boolean;
        } else {
            found = true_0 as boolean;
            node1 = node2;
        }
        if found != 0 {
            found = search_kmerset2(
                kset,
                *kmerBuffer.offset((t + step) as isize),
                &raw mut node2,
            ) as boolean;
            if found != 0 {
                edge1 = (*node1).edgeId;
                while !edge1.is_null() {
                    edge2 = (*node2).edgeId;
                    while !edge2.is_null() {
                        temp_from = (*edge1).edge;
                        temp_to = (*edge2).edge;
                        if *smallerBuffer.offset(t as isize) as ::core::ffi::c_int != 0
                            && *smallerBuffer.offset((t + step) as isize)
                                as ::core::ffi::c_int != 0
                        {
                            if ((*edge1).flag as ::core::ffi::c_int
                                == 2 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 4 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 8 as ::core::ffi::c_int)
                                && ((*edge2).flag as ::core::ffi::c_int
                                    == 3 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 4 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 6 as ::core::ffi::c_int)
                            {
                                if temp_from == temp_to || temp_from == getTwinEdge(temp_to)
                                {
                                    pthread_mutex_lock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh37 = *edge_array
                                        .offset(temp_from as isize);
                                    (*fresh37)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    pthread_mutex_lock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh38 = *edge_array
                                        .offset(getTwinEdge(temp_from) as isize);
                                    (*fresh38)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                } else if t == *indexArray.offset(i as isize)
                                    || t
                                        == *indexArray
                                            .offset((i + 1 as ::core::ffi::c_int) as isize)
                                            - 2 as ::core::ffi::c_int
                                {
                                    if t == *indexArray.offset(i as isize) {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    } else {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    }
                                } else {
                                    put_preArc_threaded(
                                        &raw mut arc_arr,
                                        locks,
                                        temp_from,
                                        temp_to,
                                        1 as ::core::ffi::c_uint,
                                    );
                                }
                            }
                        } else if *smallerBuffer.offset(t as isize) as ::core::ffi::c_int
                            != 0 && *smallerBuffer.offset((t + step) as isize) == 0
                        {
                            if ((*edge1).flag as ::core::ffi::c_int
                                == 2 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 4 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 8 as ::core::ffi::c_int)
                                && ((*edge2).flag as ::core::ffi::c_int
                                    == 1 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 5 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 7 as ::core::ffi::c_int)
                            {
                                if temp_from == temp_to || temp_from == getTwinEdge(temp_to)
                                {
                                    pthread_mutex_lock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh39 = *edge_array
                                        .offset(temp_from as isize);
                                    (*fresh39)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    pthread_mutex_lock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh40 = *edge_array
                                        .offset(getTwinEdge(temp_from) as isize);
                                    (*fresh40)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                } else if t == *indexArray.offset(i as isize)
                                    || t
                                        == *indexArray
                                            .offset((i + 1 as ::core::ffi::c_int) as isize)
                                            - 2 as ::core::ffi::c_int
                                {
                                    if t == *indexArray.offset(i as isize) {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    } else {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    }
                                } else {
                                    put_preArc_threaded(
                                        &raw mut arc_arr,
                                        locks,
                                        temp_from,
                                        temp_to,
                                        1 as ::core::ffi::c_uint,
                                    );
                                }
                            }
                        } else if *smallerBuffer.offset(t as isize) == 0
                            && *smallerBuffer.offset((t + step) as isize)
                                as ::core::ffi::c_int != 0
                        {
                            if ((*edge1).flag as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 5 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 9 as ::core::ffi::c_int)
                                && ((*edge2).flag as ::core::ffi::c_int
                                    == 3 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 4 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 6 as ::core::ffi::c_int)
                            {
                                if temp_from == temp_to || temp_from == getTwinEdge(temp_to)
                                {
                                    pthread_mutex_lock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh41 = *edge_array
                                        .offset(temp_from as isize);
                                    (*fresh41)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    pthread_mutex_lock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh42 = *edge_array
                                        .offset(getTwinEdge(temp_from) as isize);
                                    (*fresh42)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                } else if t == *indexArray.offset(i as isize)
                                    || t
                                        == *indexArray
                                            .offset((i + 1 as ::core::ffi::c_int) as isize)
                                            - 2 as ::core::ffi::c_int
                                {
                                    if t == *indexArray.offset(i as isize) {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    } else {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    }
                                } else {
                                    put_preArc_threaded(
                                        &raw mut arc_arr,
                                        locks,
                                        temp_from,
                                        temp_to,
                                        1 as ::core::ffi::c_uint,
                                    );
                                }
                            }
                        } else if *smallerBuffer.offset(t as isize) == 0
                            && *smallerBuffer.offset((t + step) as isize) == 0
                        {
                            if ((*edge1).flag as ::core::ffi::c_int
                                == 0 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 5 as ::core::ffi::c_int
                                || (*edge1).flag as ::core::ffi::c_int
                                    == 9 as ::core::ffi::c_int)
                                && ((*edge2).flag as ::core::ffi::c_int
                                    == 1 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 5 as ::core::ffi::c_int
                                    || (*edge2).flag as ::core::ffi::c_int
                                        == 7 as ::core::ffi::c_int)
                            {
                                if temp_from == temp_to || temp_from == getTwinEdge(temp_to)
                                {
                                    pthread_mutex_lock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh43 = *edge_array
                                        .offset(temp_from as isize);
                                    (*fresh43)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks.offset(temp_from as isize) as *mut pthread_mutex_t,
                                    );
                                    pthread_mutex_lock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                    let ref mut fresh44 = *edge_array
                                        .offset(getTwinEdge(temp_from) as isize);
                                    (*fresh44)
                                        .set_multi(
                                            1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                                        );
                                    pthread_mutex_unlock(
                                        locks
                                            .offset(
                                                (getTwinEdge
                                                    as unsafe extern "C" fn(
                                                        ::core::ffi::c_uint,
                                                    ) -> ::core::ffi::c_uint)(temp_from) as isize,
                                            ) as *mut pthread_mutex_t,
                                    );
                                } else if t == *indexArray.offset(i as isize)
                                    || t
                                        == *indexArray
                                            .offset((i + 1 as ::core::ffi::c_int) as isize)
                                            - 2 as ::core::ffi::c_int
                                {
                                    if t == *indexArray.offset(i as isize) {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    } else {
                                        put_preArc_threaded(
                                            &raw mut arc_arr,
                                            locks,
                                            temp_from,
                                            temp_to,
                                            1 as ::core::ffi::c_uint,
                                        );
                                    }
                                } else {
                                    put_preArc_threaded(
                                        &raw mut arc_arr,
                                        locks,
                                        temp_from,
                                        temp_to,
                                        1 as ::core::ffi::c_uint,
                                    );
                                }
                            }
                        }
                        edge2 = (*edge2).next;
                    }
                    edge1 = (*edge1).next;
                }
                if firsttime != 0 {
                    *nodeBuffer.offset((t + step) as isize) = 1 as boolean;
                }
                last = true_0 as boolean;
            } else {
                last = false_0 as boolean;
            }
            if firsttime != 0 {
                *nodeBuffer.offset(t as isize) = 1 as boolean;
            }
        }
        t += 1;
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
    if len_seq < overlaplen + 1 as ::core::ffi::c_int {
        return;
    }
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
        *kmerBuffer.offset(index as isize) = word;
        *smallerBuffer.offset(index as isize) = 1 as boolean;
        index += 1;
    } else {
        *kmerBuffer.offset(index as isize) = bal_word;
        *smallerBuffer.offset(index as isize) = 0 as boolean;
        index += 1;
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
            *kmerBuffer.offset(index as isize) = word;
            *smallerBuffer.offset(index as isize) = 1 as boolean;
            index += 1;
        } else {
            *kmerBuffer.offset(index as isize) = bal_word;
            *smallerBuffer.offset(index as isize) = 0 as boolean;
            index += 1;
        }
        j += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn getArcBetween2(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
) -> *mut ARC {
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    parc = (*edge_array.offset(from_ed as isize)).arcs as *mut ARC;
    while !parc.is_null() {
        if (*parc).to_ed == to_ed {
            return parc;
        }
        parc = (*parc).next as *mut ARC;
    }
    return parc;
}
unsafe extern "C" fn add1Arc2(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
    mut weight: ::core::ffi::c_uint,
) {
    let mut bal_fe: ::core::ffi::c_uint = getTwinEdge(from_ed);
    let mut bal_te: ::core::ffi::c_uint = getTwinEdge(to_ed);
    if from_ed > num_ed || to_ed > num_ed || bal_fe > num_ed || bal_te > num_ed {
        return;
    }
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut bal_parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    parc = getArcBetween(from_ed, to_ed);
    if !parc.is_null() {
        bal_parc = (*parc).bal_arc as *mut ARC;
        (*parc).multiplicity = (*parc).multiplicity.wrapping_add(weight);
        (*bal_parc).multiplicity = (*bal_parc).multiplicity.wrapping_add(weight);
        return;
    }
    parc = allocateArc(to_ed);
    (*parc).multiplicity = weight;
    (*parc).prev = ::core::ptr::null_mut::<arc>();
    if !(*edge_array.offset(from_ed as isize)).arcs.is_null() {
        let ref mut fresh33 = (*(*edge_array.offset(from_ed as isize)).arcs).prev;
        *fresh33 = parc as *mut arc;
    }
    (*parc).next = (*edge_array.offset(from_ed as isize)).arcs;
    let ref mut fresh34 = (*edge_array.offset(from_ed as isize)).arcs;
    *fresh34 = parc as *mut arc;
    if bal_te == from_ed {
        (*parc).bal_arc = parc as *mut arc;
        (*parc).multiplicity = (*parc).multiplicity.wrapping_add(weight);
        return;
    }
    bal_parc = allocateArc(bal_fe);
    (*bal_parc).multiplicity = weight;
    (*bal_parc).prev = ::core::ptr::null_mut::<arc>();
    if !(*edge_array.offset(bal_te as isize)).arcs.is_null() {
        let ref mut fresh35 = (*(*edge_array.offset(bal_te as isize)).arcs).prev;
        *fresh35 = bal_parc as *mut arc;
    }
    (*bal_parc).next = (*edge_array.offset(bal_te as isize)).arcs;
    let ref mut fresh36 = (*edge_array.offset(bal_te as isize)).arcs;
    *fresh36 = bal_parc as *mut arc;
    (*parc).bal_arc = bal_parc as *mut arc;
    (*bal_parc).bal_arc = parc as *mut arc;
}
unsafe extern "C" fn parse1readcheck(mut t: ::core::ffi::c_int) {
    let mut j: ::core::ffi::c_uint = 0;
    let mut start: ::core::ffi::c_uint = 0;
    let mut finish: ::core::ffi::c_uint = 0;
    let mut found: boolean = 0;
    start = *indexArray.offset(t as isize) as ::core::ffi::c_uint;
    finish = *indexArray.offset((t + 1 as ::core::ffi::c_int) as isize)
        as ::core::ffi::c_uint;
    let mut readfound: boolean = 0 as boolean;
    nowstep = 1 as ::core::ffi::c_int;
    let mut curr_fileNo: ::core::ffi::c_int = 0;
    let mut head: *mut FILEREADSET = ::core::ptr::null_mut::<FILEREADSET>();
    let mut next: *mut FILEREADSET = ::core::ptr::null_mut::<FILEREADSET>();
    let mut curr: *mut FILEREADSET = ::core::ptr::null_mut::<FILEREADSET>();
    j = start;
    while j < finish.wrapping_sub(nowstep as ::core::ffi::c_uint) {
        found = *nodeBuffer.offset(j as isize);
        if found != 0 {
            found = *nodeBuffer
                .offset(j.wrapping_add(nowstep as ::core::ffi::c_uint) as isize);
            if found != 0 {
                readfound = 1 as boolean;
                break;
            }
        }
        j = j.wrapping_add(1);
    }
    if readfound != 0 {
        foundreadcount += 1;
        if writeFileNo == 0 {
            let mut index: ::core::ffi::c_int = 0;
            let mut num_actg: ::core::ffi::c_int = 0;
            index = 0 as ::core::ffi::c_int;
            while index < *lenBuffer.offset(t as isize) {
                fprintf(
                    writeSeqFile,
                    b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::transmute::<
                        [u8; 5],
                        [::core::ffi::c_char; 5],
                    >(
                        *b"ACTG\0",
                    )[*(*seqBuffer.offset(t as isize)).offset(index as isize) as usize]
                        as ::core::ffi::c_int,
                );
                index += 1;
            }
            fprintf(writeSeqFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn free_new() {
    free_libs();
    free(file_Name as *mut ::core::ffi::c_void);
    free(file_type as *mut ::core::ffi::c_void);
    file_type = ::core::ptr::null_mut::<::core::ffi::c_int>();
    free(file_maxReadLen as *mut ::core::ffi::c_void);
    file_maxReadLen = ::core::ptr::null_mut::<::core::ffi::c_int>();
}
#[no_mangle]
pub unsafe extern "C" fn Read2edge(
    mut libfile: *mut ::core::ffi::c_char,
    mut graph: *mut ::core::ffi::c_char,
    mut maxk: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_longlong = 0;
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut fileNo: ::core::ffi::c_int = 0;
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
    if maxk > maxReadLen {
        fprintf(
            __stderrp,
            b"-- Max kmer %d larger than max read length %d, please define a smaller value. --\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            maxk,
            maxReadLen,
        );
        abort();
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
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    file_num = 0 as ::core::ffi::c_int;
    m = 0 as ::core::ffi::c_int;
    while m < num_libs {
        if (*lib_array.offset(m as isize)).asm_flag == 1 as ::core::ffi::c_int
            || (*lib_array.offset(m as isize)).asm_flag == 3 as ::core::ffi::c_int
        {
            file_num
                += (*lib_array.offset(m as isize)).num_a1_file
                    + (*lib_array.offset(m as isize)).num_a2_file
                    + (*lib_array.offset(m as isize)).num_p_file
                    + (*lib_array.offset(m as isize)).num_q1_file
                    + (*lib_array.offset(m as isize)).num_q2_file
                    + (*lib_array.offset(m as isize)).num_s_a_file
                    + (*lib_array.offset(m as isize)).num_s_q_file;
        }
        m += 1;
    }
    file_Name = ckalloc(
        (file_num as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    file_type = ckalloc(
        (file_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    file_maxReadLen = ckalloc(
        (file_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    index = 0 as ::core::ffi::c_int;
    let mut maxReadLenLocal: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    m = 0 as ::core::ffi::c_int;
    while m < num_libs {
        if !((*lib_array.offset(m as isize)).asm_flag != 1 as ::core::ffi::c_int
            && (*lib_array.offset(m as isize)).asm_flag != 3 as ::core::ffi::c_int)
        {
            if (*lib_array.offset(m as isize)).rd_len_cutoff > 0 as ::core::ffi::c_int {
                maxReadLenLocal = if (*lib_array.offset(m as isize)).rd_len_cutoff
                    < maxReadLen4all
                {
                    (*lib_array.offset(m as isize)).rd_len_cutoff
                } else {
                    maxReadLen4all
                };
            } else {
                maxReadLenLocal = maxReadLen4all;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_a1_file {
                if strlen(*(*lib_array.offset(m as isize)).a1_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).a1_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize)).a1_fname.offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh46 = index;
                    index = index + 1;
                    let ref mut fresh47 = *file_Name.offset(fresh46 as isize);
                    *fresh47 = *(*lib_array.offset(m as isize))
                        .a1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh48 = index;
                    index = index + 1;
                    let ref mut fresh49 = *file_Name.offset(fresh48 as isize);
                    *fresh49 = *(*lib_array.offset(m as isize))
                        .a2_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh50 = index;
                    index = index + 1;
                    let ref mut fresh51 = *file_Name.offset(fresh50 as isize);
                    *fresh51 = *(*lib_array.offset(m as isize))
                        .a1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh52 = index;
                    index = index + 1;
                    let ref mut fresh53 = *file_Name.offset(fresh52 as isize);
                    *fresh53 = *(*lib_array.offset(m as isize))
                        .a2_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_q1_file {
                if strlen(*(*lib_array.offset(m as isize)).q1_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).q1_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize)).q1_fname.offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 4 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh54 = index;
                    index = index + 1;
                    let ref mut fresh55 = *file_Name.offset(fresh54 as isize);
                    *fresh55 = *(*lib_array.offset(m as isize))
                        .q1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 4 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh56 = index;
                    index = index + 1;
                    let ref mut fresh57 = *file_Name.offset(fresh56 as isize);
                    *fresh57 = *(*lib_array.offset(m as isize))
                        .q2_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 2 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh58 = index;
                    index = index + 1;
                    let ref mut fresh59 = *file_Name.offset(fresh58 as isize);
                    *fresh59 = *(*lib_array.offset(m as isize))
                        .q1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 2 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh60 = index;
                    index = index + 1;
                    let ref mut fresh61 = *file_Name.offset(fresh60 as isize);
                    *fresh61 = *(*lib_array.offset(m as isize))
                        .q2_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_p_file {
                if strlen(*(*lib_array.offset(m as isize)).p_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).p_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize)).p_fname.offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh62 = index;
                    index = index + 1;
                    let ref mut fresh63 = *file_Name.offset(fresh62 as isize);
                    *fresh63 = *(*lib_array.offset(m as isize))
                        .p_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh64 = index;
                    index = index + 1;
                    let ref mut fresh65 = *file_Name.offset(fresh64 as isize);
                    *fresh65 = *(*lib_array.offset(m as isize))
                        .p_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_s_a_file {
                if strlen(*(*lib_array.offset(m as isize)).s_a_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).s_a_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize))
                                        .s_a_fname
                                        .offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh66 = index;
                    index = index + 1;
                    let ref mut fresh67 = *file_Name.offset(fresh66 as isize);
                    *fresh67 = *(*lib_array.offset(m as isize))
                        .s_a_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh68 = index;
                    index = index + 1;
                    let ref mut fresh69 = *file_Name.offset(fresh68 as isize);
                    *fresh69 = *(*lib_array.offset(m as isize))
                        .s_a_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_s_q_file {
                if strlen(*(*lib_array.offset(m as isize)).s_q_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).s_q_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize))
                                        .s_q_fname
                                        .offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 4 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh70 = index;
                    index = index + 1;
                    let ref mut fresh71 = *file_Name.offset(fresh70 as isize);
                    *fresh71 = *(*lib_array.offset(m as isize))
                        .s_q_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 2 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh72 = index;
                    index = index + 1;
                    let ref mut fresh73 = *file_Name.offset(fresh72 as isize);
                    *fresh73 = *(*lib_array.offset(m as isize))
                        .s_q_fname
                        .offset(n as isize);
                }
                n += 1;
            }
        }
        m += 1;
    }
    next_name = ckalloc(
        ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    kmerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    smallerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    pthread_mutex_init(&raw mut mutex_arc, ::core::ptr::null::<pthread_mutexattr_t>());
    nodeBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    maxReadNum = buffer_size / (maxReadLen - overlaplen + 1 as ::core::ffi::c_int);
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
    init_preArc_array(&raw mut arc_arr, num_ed.wrapping_add(2 as ::core::ffi::c_uint));
    locks = calloc(
        arc_arr.array_sz as size_t,
        ::core::mem::size_of::<pthread_mutex_t>() as size_t,
    ) as *mut pthread_mutex_t;
    let mut ii: ::core::ffi::c_uint = 0;
    ii = 0 as ::core::ffi::c_uint;
    while ii < arc_arr.array_sz {
        pthread_mutex_init(
            locks.offset(ii as isize) as *mut pthread_mutex_t,
            ::core::ptr::null::<pthread_mutexattr_t>(),
        );
        ii = ii.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        let ref mut fresh74 = *seqBuffer.offset(i as isize);
        *fresh74 = ckalloc(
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
        let ref mut fresh75 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh75 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        *thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh76 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh76 = thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh77 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh77 = thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize)
            as *mut ::core::ffi::c_uchar;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    let ref mut fresh78 = *rcSeq.offset(0 as ::core::ffi::c_int as isize);
    *fresh78 = ckalloc(
        (maxReadLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    gradsCounter = 0 as ::core::ffi::c_int;
    readNumBack = gradsCounter as ::core::ffi::c_longlong;
    i = readNumBack;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    kmer_c = n_solexa as ::core::ffi::c_int;
    fileNo = -(1 as ::core::ffi::c_int);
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
    let mut t: ::core::ffi::c_int = 0;
    let mut writeSeqName: [::core::ffi::c_char; 256] = [0; 256];
    writeFileNo = 0 as ::core::ffi::c_int;
    sprintf(
        &raw mut writeSeqName as *mut ::core::ffi::c_char,
        b"%s.read\0" as *const u8 as *const ::core::ffi::c_char,
        graph,
    );
    writeSeqFile = ckopen(
        &raw mut writeSeqName as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    let mut type_0: ::core::ffi::c_int = 0;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut pos_seq: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    loop {
        flag = read1seqInLibpos(
            *seqBuffer.offset(read_c as isize),
            next_name,
            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
            &raw mut fileNo,
            file_num,
            file_Name,
            file_type,
            file_maxReadLen,
            &raw mut pos_seq,
        );
        if !(flag as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
            break;
        }
        i += 1;
        if i % 100000000 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
            fprintf(
                __stderrp,
                b"--- %lldth reads.\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
        }
        if *lenBuffer.offset(read_c as isize) < overlaplen + 1 as ::core::ffi::c_int {
            continue;
        }
        *indexArray.offset(read_c as isize) = kmer_c;
        kmer_c
            += *lenBuffer.offset(read_c as isize) - overlaplen + 1 as ::core::ffi::c_int;
        read_c += 1;
        if read_c == maxReadNum {
            *indexArray.offset(read_c as isize) = kmer_c;
            time(&raw mut read_end);
            t0 = (t0 as time_t + (read_end - read_start)) as ::core::ffi::c_int;
            time(&raw mut time_bef);
            sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            time(&raw mut time_aft);
            t1 = (t1 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
            time(&raw mut time_bef);
            sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            time(&raw mut time_aft);
            t2 = (t2 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
            time(&raw mut time_bef);
            t = 0 as ::core::ffi::c_int;
            while t < read_c {
                parse1readcheck(t);
                t += 1;
            }
            memset(
                nodeBuffer as *mut ::core::ffi::c_void,
                '\0' as i32,
                (buffer_size as size_t)
                    .wrapping_mul(::core::mem::size_of::<boolean>() as size_t),
            );
            time(&raw mut time_aft);
            t3 = (t3 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
            kmer_c = 0 as ::core::ffi::c_int;
            read_c = 0 as ::core::ffi::c_int;
            time(&raw mut read_start);
        }
    }
    if read_c != 0 {
        *indexArray.offset(read_c as isize) = kmer_c;
        time(&raw mut read_end);
        t0 = (t0 as time_t + (read_end - read_start)) as ::core::ffi::c_int;
        time(&raw mut time_bef);
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        time(&raw mut time_aft);
        t1 = (t1 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
        time(&raw mut time_bef);
        sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        time(&raw mut time_aft);
        t2 = (t2 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
        time(&raw mut time_bef);
        let mut parc: *mut preArc = ::core::ptr::null_mut::<preArc>();
        let mut ii_0: ::core::ffi::c_uint = 0;
        ii_0 = 0 as ::core::ffi::c_uint;
        while ii_0 < arc_arr.array_sz {
            parc = *arc_arr.store_pos.offset(ii_0 as isize);
            if !parc.is_null() {
                while !parc.is_null() {
                    add1Arc2(ii_0, (*parc).to_ed, (*parc).multiplicity);
                    parc = (*parc).next;
                }
            }
            ii_0 = ii_0.wrapping_add(1);
        }
        t = 0 as ::core::ffi::c_int;
        while t < read_c {
            parse1readcheck(t);
            t += 1;
        }
        time(&raw mut time_aft);
        t3 = (t3 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
    } else {
        let mut parc_0: *mut preArc = ::core::ptr::null_mut::<preArc>();
        let mut ii_1: ::core::ffi::c_uint = 0;
        ii_1 = 0 as ::core::ffi::c_uint;
        while ii_1 < arc_arr.array_sz {
            parc_0 = *arc_arr.store_pos.offset(ii_1 as isize);
            if !parc_0.is_null() {
                while !parc_0.is_null() {
                    add1Arc2(ii_1, (*parc_0).to_ed, (*parc_0).multiplicity);
                    parc_0 = (*parc_0).next;
                }
            }
            ii_1 = ii_1.wrapping_add(1);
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
        b" searching kmers in hash: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t2,
    );
    fprintf(
        __stderrp,
        b" parsing reads: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
        t3,
    );
    if foundreadcount != 0 {
        fprintf(
            __stderrp,
            b"%lld reads available.\n\0" as *const u8 as *const ::core::ffi::c_char,
            foundreadcount,
        );
    }
    foundreadcount = 0 as ::core::ffi::c_longlong;
    sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        free(
            *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    free(*rcSeq.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(rcSeq as *mut ::core::ffi::c_void);
    rcSeq = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(seqBuffer as *mut ::core::ffi::c_void);
    seqBuffer = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    free(lenBuffer as *mut ::core::ffi::c_void);
    lenBuffer = ::core::ptr::null_mut::<::core::ffi::c_int>();
    free(indexArray as *mut ::core::ffi::c_void);
    indexArray = ::core::ptr::null_mut::<::core::ffi::c_int>();
    free(kmerBuffer as *mut ::core::ffi::c_void);
    kmerBuffer = ::core::ptr::null_mut::<Kmer>();
    free(smallerBuffer as *mut ::core::ffi::c_void);
    smallerBuffer = ::core::ptr::null_mut::<boolean>();
    free(nodeBuffer as *mut ::core::ffi::c_void);
    nodeBuffer = ::core::ptr::null_mut::<boolean>();
    free(locks as *mut ::core::ffi::c_void);
    let mut temp: *mut preArc = ::core::ptr::null_mut::<preArc>();
    let mut temp_next: *mut preArc = ::core::ptr::null_mut::<preArc>();
    i = 0 as ::core::ffi::c_longlong;
    while i < arc_arr.array_sz as ::core::ffi::c_longlong {
        temp = *arc_arr.store_pos.offset(i as isize);
        while !temp.is_null() {
            temp_next = (*temp).next;
            free(temp as *mut ::core::ffi::c_void);
            temp = temp_next;
        }
        i += 1;
    }
    free(arc_arr.store_pos as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    writeFileNo += 1;
    fclose(writeSeqFile);
    free_new();
}
#[no_mangle]
pub static mut temp_times: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn read1seqInNewFile(
    mut src_seq: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut pos_seq: *mut ::core::ffi::c_long,
) -> boolean {
    let mut c: ::core::ffi::c_char = 0;
    let mut str: *mut ::core::ffi::c_char = seqLine;
    let mut strLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    if !fgets(str, lLineLen, readSeqFile).is_null() {
        strLen = strlen(str) as ::core::ffi::c_int;
        *len_seq = strLen - 1 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < strLen - 1 as ::core::ffi::c_int {
            if *str.offset(i as isize) as ::core::ffi::c_int >= 'a' as i32
                && *str.offset(i as isize) as ::core::ffi::c_int <= 'z' as i32
            {
                c = ((*str.offset(i as isize) as ::core::ffi::c_int - 'a' as i32
                    + 'A' as i32 & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
                *src_seq.offset(i as isize) = c;
            } else if *str.offset(i as isize) as ::core::ffi::c_int >= 'A' as i32
                && *str.offset(i as isize) as ::core::ffi::c_int <= 'Z' as i32
            {
                c = ((*str.offset(i as isize) as ::core::ffi::c_int
                    & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
                *src_seq.offset(i as isize) = c;
            } else if *str.offset(i as isize) as ::core::ffi::c_int == '.' as i32 {
                c = (('A' as i32 & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_char;
                *src_seq.offset(i as isize) = c;
            }
            i += 1;
        }
    }
    if strLen == 0 as ::core::ffi::c_int {
        return 0 as boolean
    } else {
        return 1 as boolean
    };
}
#[no_mangle]
pub unsafe extern "C" fn Read2edge2(
    mut libfile: *mut ::core::ffi::c_char,
    mut graph: *mut ::core::ffi::c_char,
    mut lastTime: ::core::ffi::c_int,
    mut maxk: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_longlong = 0;
    let mut next_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut maxReadNum: ::core::ffi::c_int = 0;
    let mut fileNo: ::core::ffi::c_int = 0;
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
    if maxk > maxReadLen {
        fprintf(
            __stderrp,
            b"-- Max kmer %d larger than max read length %d, please define a smaller value. --\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            maxk,
            maxReadLen,
        );
        abort();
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
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    file_num = 0 as ::core::ffi::c_int;
    m = 0 as ::core::ffi::c_int;
    while m < num_libs {
        if (*lib_array.offset(m as isize)).asm_flag == 1 as ::core::ffi::c_int
            || (*lib_array.offset(m as isize)).asm_flag == 3 as ::core::ffi::c_int
        {
            file_num
                += (*lib_array.offset(m as isize)).num_a1_file
                    + (*lib_array.offset(m as isize)).num_a2_file
                    + (*lib_array.offset(m as isize)).num_p_file
                    + (*lib_array.offset(m as isize)).num_q1_file
                    + (*lib_array.offset(m as isize)).num_q2_file
                    + (*lib_array.offset(m as isize)).num_s_a_file
                    + (*lib_array.offset(m as isize)).num_s_q_file;
        }
        m += 1;
    }
    file_Name = ckalloc(
        (file_num as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    file_type = ckalloc(
        (file_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    file_maxReadLen = ckalloc(
        (file_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    index = 0 as ::core::ffi::c_int;
    let mut maxReadLenLocal: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    m = 0 as ::core::ffi::c_int;
    while m < num_libs {
        if !((*lib_array.offset(m as isize)).asm_flag != 1 as ::core::ffi::c_int
            && (*lib_array.offset(m as isize)).asm_flag != 3 as ::core::ffi::c_int)
        {
            if (*lib_array.offset(m as isize)).rd_len_cutoff > 0 as ::core::ffi::c_int {
                maxReadLenLocal = if (*lib_array.offset(m as isize)).rd_len_cutoff
                    < maxReadLen4all
                {
                    (*lib_array.offset(m as isize)).rd_len_cutoff
                } else {
                    maxReadLen4all
                };
            } else {
                maxReadLenLocal = maxReadLen4all;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_a1_file {
                if strlen(*(*lib_array.offset(m as isize)).a1_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).a1_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize)).a1_fname.offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh0 = index;
                    index = index + 1;
                    let ref mut fresh1 = *file_Name.offset(fresh0 as isize);
                    *fresh1 = *(*lib_array.offset(m as isize))
                        .a1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh2 = index;
                    index = index + 1;
                    let ref mut fresh3 = *file_Name.offset(fresh2 as isize);
                    *fresh3 = *(*lib_array.offset(m as isize))
                        .a2_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh4 = index;
                    index = index + 1;
                    let ref mut fresh5 = *file_Name.offset(fresh4 as isize);
                    *fresh5 = *(*lib_array.offset(m as isize))
                        .a1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh6 = index;
                    index = index + 1;
                    let ref mut fresh7 = *file_Name.offset(fresh6 as isize);
                    *fresh7 = *(*lib_array.offset(m as isize))
                        .a2_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_q1_file {
                if strlen(*(*lib_array.offset(m as isize)).q1_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).q1_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize)).q1_fname.offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 4 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh8 = index;
                    index = index + 1;
                    let ref mut fresh9 = *file_Name.offset(fresh8 as isize);
                    *fresh9 = *(*lib_array.offset(m as isize))
                        .q1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 4 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh10 = index;
                    index = index + 1;
                    let ref mut fresh11 = *file_Name.offset(fresh10 as isize);
                    *fresh11 = *(*lib_array.offset(m as isize))
                        .q2_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 2 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh12 = index;
                    index = index + 1;
                    let ref mut fresh13 = *file_Name.offset(fresh12 as isize);
                    *fresh13 = *(*lib_array.offset(m as isize))
                        .q1_fname
                        .offset(n as isize);
                    *file_type.offset(index as isize) = 2 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh14 = index;
                    index = index + 1;
                    let ref mut fresh15 = *file_Name.offset(fresh14 as isize);
                    *fresh15 = *(*lib_array.offset(m as isize))
                        .q2_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_p_file {
                if strlen(*(*lib_array.offset(m as isize)).p_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).p_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize)).p_fname.offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh16 = index;
                    index = index + 1;
                    let ref mut fresh17 = *file_Name.offset(fresh16 as isize);
                    *fresh17 = *(*lib_array.offset(m as isize))
                        .p_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh18 = index;
                    index = index + 1;
                    let ref mut fresh19 = *file_Name.offset(fresh18 as isize);
                    *fresh19 = *(*lib_array.offset(m as isize))
                        .p_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_s_a_file {
                if strlen(*(*lib_array.offset(m as isize)).s_a_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).s_a_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize))
                                        .s_a_fname
                                        .offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 3 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh20 = index;
                    index = index + 1;
                    let ref mut fresh21 = *file_Name.offset(fresh20 as isize);
                    *fresh21 = *(*lib_array.offset(m as isize))
                        .s_a_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 1 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh22 = index;
                    index = index + 1;
                    let ref mut fresh23 = *file_Name.offset(fresh22 as isize);
                    *fresh23 = *(*lib_array.offset(m as isize))
                        .s_a_fname
                        .offset(n as isize);
                }
                n += 1;
            }
            n = 0 as ::core::ffi::c_int;
            while n < (*lib_array.offset(m as isize)).num_s_q_file {
                if strlen(*(*lib_array.offset(m as isize)).s_q_fname.offset(n as isize))
                    > 3 as size_t
                    && strcmp(
                        (*(*lib_array.offset(m as isize)).s_q_fname.offset(n as isize))
                            .offset(
                                strlen(
                                    *(*lib_array.offset(m as isize))
                                        .s_q_fname
                                        .offset(n as isize),
                                ) as isize,
                            )
                            .offset(-(3 as ::core::ffi::c_int as isize)),
                        b".gz\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    *file_type.offset(index as isize) = 4 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh24 = index;
                    index = index + 1;
                    let ref mut fresh25 = *file_Name.offset(fresh24 as isize);
                    *fresh25 = *(*lib_array.offset(m as isize))
                        .s_q_fname
                        .offset(n as isize);
                } else {
                    *file_type.offset(index as isize) = 2 as ::core::ffi::c_int;
                    *file_maxReadLen.offset(index as isize) = maxReadLenLocal;
                    let fresh26 = index;
                    index = index + 1;
                    let ref mut fresh27 = *file_Name.offset(fresh26 as isize);
                    *fresh27 = *(*lib_array.offset(m as isize))
                        .s_q_fname
                        .offset(n as isize);
                }
                n += 1;
            }
        }
        m += 1;
    }
    next_name = ckalloc(
        ((maxNameLen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    kmerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    smallerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    init_preArc_array(&raw mut arc_arr, num_ed.wrapping_add(2 as ::core::ffi::c_uint));
    locks = calloc(
        arc_arr.array_sz as size_t,
        ::core::mem::size_of::<pthread_mutex_t>() as size_t,
    ) as *mut pthread_mutex_t;
    let mut ii: ::core::ffi::c_uint = 0;
    ii = 0 as ::core::ffi::c_uint;
    while ii < arc_arr.array_sz {
        pthread_mutex_init(
            locks.offset(ii as isize) as *mut pthread_mutex_t,
            ::core::ptr::null::<pthread_mutexattr_t>(),
        );
        ii = ii.wrapping_add(1);
    }
    pthread_mutex_init(&raw mut mutex_arc, ::core::ptr::null::<pthread_mutexattr_t>());
    firsttime = 0 as ::core::ffi::c_int;
    maxReadNum = buffer_size / (maxReadLen - overlaplen + 1 as ::core::ffi::c_int);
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
        let ref mut fresh28 = *seqBuffer.offset(i as isize);
        *fresh28 = ckalloc(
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
        let ref mut fresh29 = *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize);
        *fresh29 = ckalloc(
            (maxReadLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        *thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_longlong) as isize) = 0
            as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh30 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh30 = thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh31 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh31 = thrdSignal
            .as_mut_ptr()
            .offset((i + 1 as ::core::ffi::c_longlong) as isize)
            as *mut ::core::ffi::c_uchar;
        i += 1;
    }
    creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    let ref mut fresh32 = *rcSeq.offset(0 as ::core::ffi::c_int as isize);
    *fresh32 = ckalloc(
        (maxReadLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    gradsCounter = 0 as ::core::ffi::c_int;
    readNumBack = gradsCounter as ::core::ffi::c_longlong;
    i = readNumBack;
    read_c = i as ::core::ffi::c_int;
    n_solexa = read_c as ::core::ffi::c_longlong;
    kmer_c = n_solexa as ::core::ffi::c_int;
    fileNo = -(1 as ::core::ffi::c_int);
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
    let mut t: ::core::ffi::c_int = 0;
    let mut readSeqName: [::core::ffi::c_char; 256] = [0; 256];
    sprintf(
        &raw mut readSeqName as *mut ::core::ffi::c_char,
        b"%s.read\0" as *const u8 as *const ::core::ffi::c_char,
        graph,
    );
    readSeqFile = ckopen(
        &raw mut readSeqName as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut pos_seq: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let vla_2 = lLineLen as usize;
    let mut tmp: Vec<::core::ffi::c_char> = ::std::vec::from_elem(0, vla_2);
    if maxReadLen > lLineLen {
        lLineLen = maxReadLen + 1 as ::core::ffi::c_int;
        seqLine = ckalloc(
            (lLineLen as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
    } else {
        seqLine = tmp.as_mut_ptr();
    }
    loop {
        flag = read1seqInNewFile(
            *seqBuffer.offset(read_c as isize),
            lenBuffer.offset(read_c as isize) as *mut ::core::ffi::c_int,
            &raw mut pos_seq,
        );
        if !(flag != 0) {
            break;
        }
        i += 1;
        if i % 100000000 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
            fprintf(
                __stderrp,
                b"--- %lldth reads.\n\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
        }
        if *lenBuffer.offset(read_c as isize) < overlaplen + 1 as ::core::ffi::c_int {
            continue;
        }
        *indexArray.offset(read_c as isize) = kmer_c;
        kmer_c
            += *lenBuffer.offset(read_c as isize) - overlaplen + 1 as ::core::ffi::c_int;
        read_c += 1;
        if read_c == maxReadNum {
            *indexArray.offset(read_c as isize) = kmer_c;
            time(&raw mut read_end);
            t0 = (t0 as time_t + (read_end - read_start)) as ::core::ffi::c_int;
            time(&raw mut time_bef);
            sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            time(&raw mut time_aft);
            t1 = (t1 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
            time(&raw mut time_bef);
            sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
            time(&raw mut time_aft);
            t2 = (t2 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
            time(&raw mut time_bef);
            time(&raw mut time_aft);
            t3 = (t3 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
            kmer_c = 0 as ::core::ffi::c_int;
            read_c = 0 as ::core::ffi::c_int;
            time(&raw mut read_start);
        }
    }
    if read_c != 0 {
        *indexArray.offset(read_c as isize) = kmer_c;
        time(&raw mut read_end);
        t0 = (t0 as time_t + (read_end - read_start)) as ::core::ffi::c_int;
        time(&raw mut time_bef);
        sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        time(&raw mut time_aft);
        t1 = (t1 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
        time(&raw mut time_bef);
        sendWorkSignal(5 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        time(&raw mut time_aft);
        t2 = (t2 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
        time(&raw mut time_bef);
        let mut parc: *mut preArc = ::core::ptr::null_mut::<preArc>();
        let mut ii_0: ::core::ffi::c_uint = 0;
        ii_0 = 0 as ::core::ffi::c_uint;
        while ii_0 < arc_arr.array_sz {
            parc = *arc_arr.store_pos.offset(ii_0 as isize);
            if !parc.is_null() {
                while !parc.is_null() {
                    add1Arc2(ii_0, (*parc).to_ed, (*parc).multiplicity);
                    parc = (*parc).next;
                }
            }
            ii_0 = ii_0.wrapping_add(1);
        }
        time(&raw mut time_aft);
        t3 = (t3 as time_t + (time_aft - time_bef)) as ::core::ffi::c_int;
    } else {
        let mut parc_0: *mut preArc = ::core::ptr::null_mut::<preArc>();
        let mut ii_1: ::core::ffi::c_uint = 0;
        ii_1 = 0 as ::core::ffi::c_uint;
        while ii_1 < arc_arr.array_sz {
            parc_0 = *arc_arr.store_pos.offset(ii_1 as isize);
            if !parc_0.is_null() {
                while !parc_0.is_null() {
                    add1Arc2(ii_1, (*parc_0).to_ed, (*parc_0).multiplicity);
                    parc_0 = (*parc_0).next;
                }
            }
            ii_1 = ii_1.wrapping_add(1);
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
        b" searching kmers in hash: %ds,\n\0" as *const u8 as *const ::core::ffi::c_char,
        t2,
    );
    fprintf(
        __stderrp,
        b" parsing reads: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
        t3,
    );
    if foundreadcount != 0 {
        fprintf(
            __stderrp,
            b"%lld reads available.\n\0" as *const u8 as *const ::core::ffi::c_char,
            foundreadcount,
        );
    }
    foundreadcount = 0 as ::core::ffi::c_longlong;
    sendWorkSignal(3 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
    thread_wait(threads.as_mut_ptr());
    i = 0 as ::core::ffi::c_longlong;
    while i < thrd_num as ::core::ffi::c_longlong {
        free(
            *rcSeq.offset((i + 1 as ::core::ffi::c_longlong) as isize)
                as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
    free(*rcSeq.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(rcSeq as *mut ::core::ffi::c_void);
    rcSeq = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    i = 0 as ::core::ffi::c_longlong;
    while i < maxReadNum as ::core::ffi::c_longlong {
        free(*seqBuffer.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(seqBuffer as *mut ::core::ffi::c_void);
    seqBuffer = ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    free(lenBuffer as *mut ::core::ffi::c_void);
    lenBuffer = ::core::ptr::null_mut::<::core::ffi::c_int>();
    free(indexArray as *mut ::core::ffi::c_void);
    indexArray = ::core::ptr::null_mut::<::core::ffi::c_int>();
    free(kmerBuffer as *mut ::core::ffi::c_void);
    kmerBuffer = ::core::ptr::null_mut::<Kmer>();
    free(smallerBuffer as *mut ::core::ffi::c_void);
    smallerBuffer = ::core::ptr::null_mut::<boolean>();
    free(locks as *mut ::core::ffi::c_void);
    let mut temp: *mut preArc = ::core::ptr::null_mut::<preArc>();
    let mut temp_next: *mut preArc = ::core::ptr::null_mut::<preArc>();
    i = 0 as ::core::ffi::c_longlong;
    while i < arc_arr.array_sz as ::core::ffi::c_longlong {
        temp = *arc_arr.store_pos.offset(i as isize);
        while !temp.is_null() {
            temp_next = (*temp).next;
            free(temp as *mut ::core::ffi::c_void);
            temp = temp_next;
        }
        i += 1;
    }
    free(arc_arr.store_pos as *mut ::core::ffi::c_void);
    free(next_name as *mut ::core::ffi::c_void);
    fclose(readSeqFile);
    if lastTime == 0 {
        remove(&raw mut readSeqName as *mut ::core::ffi::c_char);
    }
    free_new();
    if maxReadLen > lLineLen {
        free(seqLine as *mut ::core::ffi::c_void);
    }
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
