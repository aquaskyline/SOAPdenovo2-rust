#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(extern_types)]
#[macro_use]
extern crate c2rust_bitfields;
#[allow(unused_imports)]
use ::fusion;
extern "C" {
    pub type __sFILEX;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn getopt(
        __argc: ::core::ffi::c_int,
        _: *const *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static mut optarg: *mut ::core::ffi::c_char;
    fn strcpy(
        __dst: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn atof(_: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn potential();
    fn call_scaffold() -> ::core::ffi::c_int;
    fn call_align() -> ::core::ffi::c_int;
    fn call_bundle() -> ::core::ffi::c_int;
    fn data_prepare() -> ::core::ffi::c_int;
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
pub type ubyte2 = ::core::ffi::c_ushort;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dynamic_array {
    pub array: *mut ::core::ffi::c_void,
    pub array_size: ::core::ffi::c_longlong,
    pub item_size: size_t,
    pub item_c: ::core::ffi::c_longlong,
}
pub type DARRAY = dynamic_array;
pub type Kmer = ::core::ffi::c_ulonglong;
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
pub struct vertex {
    pub kmer: Kmer,
}
pub type VERTEX = vertex;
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
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub static mut overlaplen: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
#[no_mangle]
pub static mut verbosity: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub static mut verboseStr: [::core::ffi::c_char; 16384] = [0; 16384];
#[no_mangle]
pub static mut inGraph: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut n_ban: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut n_solexa: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
#[no_mangle]
pub static mut prevNum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
#[no_mangle]
pub static mut ins_size_var: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
#[no_mangle]
pub static mut pes: *mut PE_INFO = ::core::ptr::null::<PE_INFO>() as *mut PE_INFO;
#[no_mangle]
pub static mut rv_mem_manager: *mut MEM_MANAGER =
    ::core::ptr::null::<MEM_MANAGER>() as *mut MEM_MANAGER;
#[no_mangle]
pub static mut cn_mem_manager: *mut MEM_MANAGER =
    ::core::ptr::null::<MEM_MANAGER>() as *mut MEM_MANAGER;
#[no_mangle]
pub static mut arc_mem_manager: *mut MEM_MANAGER =
    ::core::ptr::null::<MEM_MANAGER>() as *mut MEM_MANAGER;
#[no_mangle]
pub static mut num_vt: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut found_routes: *mut *mut ::core::ffi::c_uint =
    ::core::ptr::null::<*mut ::core::ffi::c_uint>() as *mut *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut so_far: *mut ::core::ffi::c_uint =
    ::core::ptr::null::<::core::ffi::c_uint>() as *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut max_n_routes: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[no_mangle]
pub static mut num_trace: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut WORDFILTER: Kmer = 0;
#[no_mangle]
pub static mut num_ed: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut num_ctg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut num_ed_limit: ::core::ffi::c_uint = 0;
#[no_mangle]
pub static mut extraEdgeNum: ::core::ffi::c_uint = 0;
#[no_mangle]
pub static mut edge_array: *mut EDGE = ::core::ptr::null::<EDGE>() as *mut EDGE;
#[no_mangle]
pub static mut vt_array: *mut VERTEX = ::core::ptr::null::<VERTEX>() as *mut VERTEX;
#[no_mangle]
pub static mut index_array: *mut ::core::ffi::c_uint =
    ::core::ptr::null::<::core::ffi::c_uint>() as *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut contig_array: *mut CONTIG = ::core::ptr::null::<CONTIG>() as *mut CONTIG;
#[no_mangle]
pub static mut lineLen: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut len_bar: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
#[no_mangle]
pub static mut weakPE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub static mut fillGap: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut globalFlag: boolean = 0;
#[no_mangle]
pub static mut arcCounter: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut prearc_mem_manager: *mut MEM_MANAGER =
    ::core::ptr::null::<MEM_MANAGER>() as *mut MEM_MANAGER;
#[no_mangle]
pub static mut preArc_mem_managers: *mut *mut MEM_MANAGER =
    ::core::ptr::null::<*mut MEM_MANAGER>() as *mut *mut MEM_MANAGER;
#[no_mangle]
pub static mut maxReadLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut maxReadLen4all: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut minReadLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut maxNameLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut arcLookupTable: *mut *mut ARC = ::core::ptr::null::<*mut ARC>() as *mut *mut ARC;
#[no_mangle]
pub static mut markersArray: *mut ::core::ffi::c_longlong =
    ::core::ptr::null::<::core::ffi::c_longlong>() as *mut ::core::ffi::c_longlong;
#[no_mangle]
pub static mut deLowKmer: boolean = 0 as boolean;
#[no_mangle]
pub static mut deLowEdge: boolean = 1 as boolean;
#[no_mangle]
pub static mut newCntCounter: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut repsTie: boolean = 0 as boolean;
#[no_mangle]
pub static mut cntLookupTable: *mut *mut CONNECT =
    ::core::ptr::null::<*mut CONNECT>() as *mut *mut CONNECT;
#[no_mangle]
pub static mut num_libs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut lib_array: *mut LIB_INFO = ::core::ptr::null::<LIB_INFO>() as *mut LIB_INFO;
#[no_mangle]
pub static mut libNo: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut readNumBack: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut gradsCounter: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut ctg_short: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut thrd_num: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub static mut cvgAvg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut KmerSets: *mut *mut KmerSet =
    ::core::ptr::null::<*mut KmerSet>() as *mut *mut KmerSet;
#[no_mangle]
pub static mut KmerSetsPatch: *mut *mut KmerSet =
    ::core::ptr::null::<*mut KmerSet>() as *mut *mut KmerSet;
#[no_mangle]
pub static mut spcSet: *mut spcKmerSet = ::core::ptr::null::<spcKmerSet>() as *mut spcKmerSet;
#[no_mangle]
pub static mut readSeqInGap: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
#[no_mangle]
pub static mut gapSeqDarray: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
#[no_mangle]
pub static mut darrayBuf: *mut *mut DARRAY = ::core::ptr::null::<*mut DARRAY>() as *mut *mut DARRAY;
#[no_mangle]
pub static mut orig2new: boolean = 0;
#[no_mangle]
pub static mut maxSteps: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut maskRep: boolean = 1 as boolean;
#[no_mangle]
pub static mut GLDiff: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
#[no_mangle]
pub static mut initKmerSetSize: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut shortrdsfile: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut graphfile: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut OverlapPercent: ::core::ffi::c_double = 0.05f64;
#[no_mangle]
pub static mut ConflPercent: ::core::ffi::c_double = 0.05f64;
#[no_mangle]
pub static mut close_threshold: ::core::ffi::c_double = 0.1f64;
#[no_mangle]
pub static mut bund_threshold: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
#[no_mangle]
pub static mut ctg_file: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
pub const MAPPING: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SCAFF: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BUNDLE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PREPARE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const POTENT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    printf(b"Mapping & Scaffolding module.\n\0" as *const u8 as *const ::core::ffi::c_char);
    if argc == 1 as ::core::ffi::c_int {
        usage();
        return 0 as ::core::ffi::c_int;
    }
    let mut c: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut inpseq: ::core::ffi::c_int = 0;
    let mut outseq: ::core::ffi::c_int = 0;
    let mut mode: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    loop {
        c = getopt(
            argc,
            argv as *const *mut ::core::ffi::c_char,
            b"s:g:p:L:t:i:u:c:P:K:MSBDO\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !(c != EOF) {
            break;
        }
        match c {
            77 => {
                mode = MAPPING;
            }
            83 => {
                mode = SCAFF;
            }
            66 => {
                mode = BUNDLE;
            }
            68 => {
                mode = PREPARE;
            }
            79 => {
                mode = POTENT;
            }
            115 => {
                inpseq = 1 as ::core::ffi::c_int;
                shortrdsfile = ckalloc(
                    (256 as usize)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                        as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                strcpy(shortrdsfile, optarg);
            }
            103 => {
                outseq = 1 as ::core::ffi::c_int;
                graphfile = ckalloc(
                    (256 as usize)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                        as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                strcpy(graphfile, optarg);
            }
            112 => {
                thrd_num = atoi(optarg);
            }
            76 => {
                ctg_short = atoi(optarg) as ::core::ffi::c_uint;
            }
            80 => {
                OverlapPercent = atof(optarg);
            }
            116 => {
                close_threshold = atof(optarg);
            }
            105 => {
                ins_size_var = atoi(optarg);
            }
            117 => {
                bund_threshold = atoi(optarg);
            }
            99 => {
                ctg_file = ckalloc(
                    (256 as usize)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                        as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                strcpy(ctg_file, optarg);
            }
            75 => {
                overlaplen = atoi(optarg);
            }
            104 => {
                usage();
            }
            63 => {
                usage();
                exit(1 as ::core::ffi::c_int);
            }
            _ => {
                usage();
                exit(1 as ::core::ffi::c_int);
            }
        }
    }
    if mode == -(1 as ::core::ffi::c_int) {
        usage();
        exit(1 as ::core::ffi::c_int);
    } else if mode == MAPPING {
        printf(
            b"[%s]Mapping mode selected .\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"main\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if outseq == 0 as ::core::ffi::c_int || inpseq == 0 as ::core::ffi::c_int {
            usage();
            exit(1 as ::core::ffi::c_int);
        }
        call_align();
    } else if mode == SCAFF {
        printf(
            b"[%s]Scaffolding mode selected .\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"main\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if outseq == 0 as ::core::ffi::c_int {
            usage();
            exit(1 as ::core::ffi::c_int);
        }
        call_scaffold();
    } else if mode == BUNDLE {
        printf(
            b"[%s]Bundling mode selected .\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"main\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if outseq == 0 as ::core::ffi::c_int {
            usage();
            exit(1 as ::core::ffi::c_int);
        }
        call_bundle();
    } else if mode == PREPARE {
        printf(
            b"[%s]Data prepare mode selected .\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"main\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if outseq == 0 as ::core::ffi::c_int || ctg_file.is_null() {
            usage();
            exit(1 as ::core::ffi::c_int);
        }
        data_prepare();
    } else if mode == POTENT {
        printf(
            b"[%s]Potential analysis mode selected .\n\0" as *const u8
                as *const ::core::ffi::c_char,
            b"main\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if (outseq as *mut ::core::ffi::c_void).is_null() {
            usage();
            exit(1 as ::core::ffi::c_int);
        }
        potential();
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn usage() {
    printf(b"parameters:\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"global:\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-s\tLibrary file.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-g\tPrefix of input files.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-p\tThreads.\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"Data prepare mode:\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-D\tEnable this mode.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-K\tKmer.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"-c\tInput contig file.(can't be name prefix.contig)\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(b"Mapping mode:\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-M\tEnable this mode.\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"Bundling mode.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-B\tEnable this mode.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"-u\tWeight threshold for outputting bundle file.(default 3)\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(b"Potential analysis mode.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-O\tEnable this mode.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"Scaffolding mode:\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"-S\tEnable this mode.\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"-L\tthreshold for minimum length of contig(default K+2).\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"-P\tOverlap percent threshold for a subgraph(default 0.075).\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"-t\tOverlap percent threshold for a PE(default 0.2).\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"-i\tOverlap length threshold for remove transitive connect(default 20).\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
pub fn main() {
    let mut args_strings: Vec<Vec<u8>> = ::std::env::args()
        .map(|arg| {
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_bytes_with_nul()
        })
        .collect();
    let mut args_ptrs: Vec<*mut ::core::ffi::c_char> = args_strings
        .iter_mut()
        .map(|arg| arg.as_mut_ptr() as *mut ::core::ffi::c_char)
        .chain(::core::iter::once(::core::ptr::null_mut()))
        .collect();
    unsafe {
        ::std::process::exit(main_0(
            (args_ptrs.len() - 1) as ::core::ffi::c_int,
            args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
        ) as i32)
    }
}
