#![allow(dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unused_assignments, unused_mut)]
#![feature(extern_types, raw_ref_op)]
#[macro_use]
extern crate c2rust_bitfields;
#[allow(unused_imports)]
use ::standard127;
extern "C" {
    pub type __sFILEX;
    pub type __tamFile_t;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn getopt(
        __argc: ::core::ffi::c_int,
        _: *const *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static mut optarg: *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn atof(_: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn time(_: *mut time_t) -> time_t;
    fn crc32c_Init();
    fn call_pregraph(
        arc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn call_pregraph_sparse(
        arc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn call_heavygraph(
        arc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn call_scaffold(
        arc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn call_align(
        arc: ::core::ffi::c_int,
        argv: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
pub type __darwin_time_t = ::core::ffi::c_long;
pub type __darwin_off_t = __int64_t;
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
pub type time_t = __darwin_time_t;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub static mut visual: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut contig_index_array: *mut ::core::ffi::c_int = ::core::ptr::null::<
    ::core::ffi::c_int,
>() as *mut ::core::ffi::c_int;
#[no_mangle]
pub static mut scaffNum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut gapNum: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut fill: boolean = 0 as boolean;
#[no_mangle]
pub static mut overlaplen: ::core::ffi::c_int = 23 as ::core::ffi::c_int;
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
pub static mut rv_mem_manager: *mut MEM_MANAGER = ::core::ptr::null::<MEM_MANAGER>()
    as *mut MEM_MANAGER;
#[no_mangle]
pub static mut cn_mem_manager: *mut MEM_MANAGER = ::core::ptr::null::<MEM_MANAGER>()
    as *mut MEM_MANAGER;
#[no_mangle]
pub static mut arc_mem_manager: *mut MEM_MANAGER = ::core::ptr::null::<MEM_MANAGER>()
    as *mut MEM_MANAGER;
#[no_mangle]
pub static mut num_vt: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut new_num_vt: ::core::ffi::c_ulonglong = 0 as ::core::ffi::c_ulonglong;
#[no_mangle]
pub static mut found_routes: *mut *mut ::core::ffi::c_uint = ::core::ptr::null::<
    *mut ::core::ffi::c_uint,
>() as *mut *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut so_far: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut max_n_routes: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[no_mangle]
pub static mut num_trace: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut WORDFILTER: Kmer = kmer {
    high1: 0,
    low1: 0,
    high2: 0,
    low2: 0,
};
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
pub static mut index_array: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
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
pub static mut prearc_mem_manager: *mut MEM_MANAGER = ::core::ptr::null::<MEM_MANAGER>()
    as *mut MEM_MANAGER;
#[no_mangle]
pub static mut preArc_mem_managers: *mut *mut MEM_MANAGER = ::core::ptr::null::<
    *mut MEM_MANAGER,
>() as *mut *mut MEM_MANAGER;
#[no_mangle]
pub static mut maxReadLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut maxReadLen4all: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut minReadLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut maxNameLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut arcLookupTable: *mut *mut ARC = ::core::ptr::null::<*mut ARC>()
    as *mut *mut ARC;
#[no_mangle]
pub static mut markersArray: *mut ::core::ffi::c_longlong = ::core::ptr::null::<
    ::core::ffi::c_longlong,
>() as *mut ::core::ffi::c_longlong;
#[no_mangle]
pub static mut deLowKmer: boolean = 0 as boolean;
#[no_mangle]
pub static mut deLowEdge: boolean = 1 as boolean;
#[no_mangle]
pub static mut newCntCounter: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut discardCntCounter: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut repsTie: boolean = 0 as boolean;
#[no_mangle]
pub static mut cntLookupTable: *mut *mut CONNECT = ::core::ptr::null::<*mut CONNECT>()
    as *mut *mut CONNECT;
#[no_mangle]
pub static mut num_libs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut lib_array: *mut LIB_INFO = ::core::ptr::null::<LIB_INFO>()
    as *mut LIB_INFO;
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
pub static mut KmerSets: *mut *mut KmerSet = ::core::ptr::null::<*mut KmerSet>()
    as *mut *mut KmerSet;
#[no_mangle]
pub static mut KmerSetsPatch: *mut *mut KmerSet = ::core::ptr::null::<*mut KmerSet>()
    as *mut *mut KmerSet;
#[no_mangle]
pub static mut readSeqInGap: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
#[no_mangle]
pub static mut gapSeqDarray: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
#[no_mangle]
pub static mut darrayBuf: *mut *mut DARRAY = ::core::ptr::null::<*mut DARRAY>()
    as *mut *mut DARRAY;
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
pub static mut known_genome_size: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
#[no_mangle]
pub static mut smallKmer: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut deltaKmer: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut contigTotalLength: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
#[no_mangle]
pub static mut cvg_low: ::core::ffi::c_double = 0.1f64;
#[no_mangle]
pub static mut cvg_high: ::core::ffi::c_double = 2 as ::core::ffi::c_int
    as ::core::ffi::c_double;
#[no_mangle]
pub static mut len_times: ::core::ffi::c_double = 0 as ::core::ffi::c_int
    as ::core::ffi::c_double;
#[no_mangle]
pub static mut ins_var_idx: ::core::ffi::c_float = 1.5f32;
#[no_mangle]
pub static mut Insert_size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut score_mask: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut COMPATIBLE_MODE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut cvg4SNP: ::core::ffi::c_float = 0.6f32;
#[no_mangle]
pub static mut edgeid_mem_manager: *mut MEM_MANAGER = ::core::ptr::null::<MEM_MANAGER>()
    as *mut MEM_MANAGER;
#[no_mangle]
pub static mut num_vtnew: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut kmer_cnew: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut step: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut nowstep2: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut edge_id: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut vt_arraynew: *mut VERTEX = ::core::ptr::null::<VERTEX>() as *mut VERTEX;
#[no_mangle]
pub static mut KmerSetsNew: *mut KmerSet2 = ::core::ptr::null::<KmerSet2>()
    as *mut KmerSet2;
#[no_mangle]
pub static mut libfilename: [::core::ffi::c_char; 256] = [0; 256];
#[no_mangle]
pub static mut parse: boolean = 0 as boolean;
#[no_mangle]
pub static mut num_ed_temp: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut arcfilter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut outputContig: boolean = 0 as boolean;
#[no_mangle]
pub static mut pinCounter: ::core::ffi::c_longlong = 0;
#[no_mangle]
pub static mut clean: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut num_kmer_limit: ::core::ffi::c_uint = 0;
#[no_mangle]
pub static mut gLineLen: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
#[no_mangle]
pub static mut gStr: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    crc32c_Init();
    fprintf(
        __stderrp,
        b"\nVersion 2.04: released on July 13th, 2012\nCompile %s\t%s\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"Dec 28 2026\0" as *const u8 as *const ::core::ffi::c_char,
        b"18:06:55\0" as *const u8 as *const ::core::ffi::c_char,
    );
    argc -= 1;
    argv = argv.offset(1);
    if argc == 0 as ::core::ffi::c_int {
        display_usage();
        return 0 as ::core::ffi::c_int;
    }
    if strcmp(
        b"pregraph\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
    ) == 0 as ::core::ffi::c_int
    {
        call_pregraph(argc, argv);
    } else if strcmp(
        b"sparse_pregraph\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
    ) == 0 as ::core::ffi::c_int
    {
        call_pregraph_sparse(argc, argv);
    } else if strcmp(
        b"contig\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
    ) == 0 as ::core::ffi::c_int
    {
        call_heavygraph(argc, argv);
    } else if strcmp(
        b"map\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
    ) == 0 as ::core::ffi::c_int
    {
        call_align(argc, argv);
    } else if strcmp(
        b"scaff\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
    ) == 0 as ::core::ffi::c_int
    {
        call_scaffold(argc, argv);
    } else if strcmp(
        b"all\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
    ) == 0 as ::core::ffi::c_int
    {
        pipeline(argc, argv);
    } else {
        display_usage();
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn display_usage() {
    fprintf(
        __stderrp,
        b"\nUsage: SOAPdenovo <command> [option]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"    pregraph        construct kmer-graph\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"    sparse_pregraph construct sparse kmer-graph\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"    contig          eliminate errors and output contigs\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"    map             map reads to contigs\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"    scaff           construct scaffolds\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"    all             do pregraph-contig-map-scaff in turn\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn pipeline(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) {
    let mut options: [*mut ::core::ffi::c_char; 32] = [::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >(); 32];
    let mut getK: ::core::ffi::c_uchar = 0;
    let mut getRfile: ::core::ffi::c_uchar = 0;
    let mut getOfile: ::core::ffi::c_uchar = 0;
    let mut getD: ::core::ffi::c_uchar = 0;
    let mut getDD: ::core::ffi::c_uchar = 0;
    let mut getL: ::core::ffi::c_uchar = 0;
    let mut getR: ::core::ffi::c_uchar = 0;
    let mut getP: ::core::ffi::c_uchar = 0;
    let mut getF: ::core::ffi::c_uchar = 0;
    let mut getf: ::core::ffi::c_uchar = 0;
    let mut getk: ::core::ffi::c_uchar = 0;
    let mut getu: ::core::ffi::c_uchar = 0;
    let mut getG: ::core::ffi::c_uchar = 0;
    let mut getc: ::core::ffi::c_uchar = 0;
    let mut getC: ::core::ffi::c_uchar = 0;
    let mut getb: ::core::ffi::c_uchar = 0;
    let mut getB: ::core::ffi::c_uchar = 0;
    let mut getN: ::core::ffi::c_uchar = 0;
    let mut getw: ::core::ffi::c_uchar = 0;
    let mut getV: ::core::ffi::c_uchar = 0;
    let mut getm: ::core::ffi::c_uchar = 0;
    let mut getE: ::core::ffi::c_uchar = 0;
    let mut readfile: [::core::ffi::c_char; 256] = [0; 256];
    let mut outfile: [::core::ffi::c_char; 256] = [0; 256];
    let mut temp: [::core::ffi::c_char; 128] = [0; 128];
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut kmer: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cutoff_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ncpu: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lowK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lowC: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut kmer_small: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut gap_diff: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut genome_size: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut min_cvg: ::core::ffi::c_float = 0.0f32;
    let mut max_cvg: ::core::ffi::c_float = 0.0f32;
    let mut insert_size_bound: ::core::ffi::c_float = 0.0f32;
    let mut bubble_coverage: ::core::ffi::c_float = 0.0f32;
    let mut kmer_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut len_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut ncpu_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut M_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut lowK_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut lowC_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut kmer_small_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut gap_diff_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut min_cvg_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut max_cvg_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut insert_size_bound_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut bubble_coverage_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut genome_size_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut i: ::core::ffi::c_int = 0;
    let mut copt: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut maxk: ::core::ffi::c_int = 0;
    let mut maxk_s: [::core::ffi::c_char; 16] = [0; 16];
    let mut arcfilter_s: [::core::ffi::c_char; 16] = [0; 16];
    extern "C" {
        #[link_name = "optarg"]
        static mut optarg_0: *mut ::core::ffi::c_char;
    }
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    time(&raw mut start_t);
    getV = 0 as ::core::ffi::c_uchar;
    getE = getV;
    getm = getE;
    getw = getm;
    getN = getw;
    getB = getN;
    getb = getB;
    getC = getb;
    getc = getC;
    getG = getc;
    getu = getG;
    getk = getu;
    getf = getk;
    getF = getf;
    getP = getF;
    getR = getP;
    getL = getR;
    getDD = getL;
    getD = getDD;
    getOfile = getD;
    getRfile = getOfile;
    getK = getRfile;
    loop {
        copt = getopt(
            argc,
            argv as *const *mut ::core::ffi::c_char,
            b"a:s:o:K:M:L:p:G:d:D:RuFk:fc:C:b:B:N:wm:e:EV\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        if !(copt != EOF) {
            break;
        }
        match copt {
            115 => {
                getRfile = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut readfile as *mut ::core::ffi::c_char,
                );
            }
            111 => {
                getOfile = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut outfile as *mut ::core::ffi::c_char,
                );
            }
            75 => {
                getK = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                kmer = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            71 => {
                getG = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                gap_diff = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            77 => {
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                M = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            112 => {
                getP = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                ncpu = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            76 => {
                getL = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                cutoff_len = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            82 => {
                getR = 1 as ::core::ffi::c_uchar;
            }
            117 => {
                getu = 1 as ::core::ffi::c_uchar;
                maskRep = 0 as boolean;
            }
            100 => {
                getD = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                lowK = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            68 => {
                getDD = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                lowC = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            97 => {
                initKmerSetSize = atoi(optarg);
            }
            70 => {
                getF = 1 as ::core::ffi::c_uchar;
            }
            107 => {
                getk = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                kmer_small = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            102 => {
                getf = 1 as ::core::ffi::c_uchar;
            }
            99 => {
                getc = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                min_cvg = atof(&raw mut temp as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_float;
            }
            67 => {
                getC = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                max_cvg = atof(&raw mut temp as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_float;
            }
            98 => {
                getb = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                insert_size_bound = atof(&raw mut temp as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_float;
            }
            66 => {
                getB = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                bubble_coverage = atof(&raw mut temp as *mut ::core::ffi::c_char)
                    as ::core::ffi::c_float;
            }
            78 => {
                getN = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                genome_size = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            119 => {
                getw = 1 as ::core::ffi::c_uchar;
            }
            109 => {
                getm = 1 as ::core::ffi::c_uchar;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                maxk = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            101 => {
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                arcfilter = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            69 => {
                getE = 1 as ::core::ffi::c_uchar;
            }
            86 => {
                getV = 1 as ::core::ffi::c_uchar;
            }
            _ => {
                if getRfile as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    || getOfile as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                {
                    display_all_usage();
                    exit(-(1 as ::core::ffi::c_int));
                }
            }
        }
    }
    if getRfile as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        || getOfile as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        display_all_usage();
        exit(-(1 as ::core::ffi::c_int));
    }
    if thrd_num < 1 as ::core::ffi::c_int {
        thrd_num = 1 as ::core::ffi::c_int;
    }
    name = b"pregraph\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int;
    let fresh0 = index;
    index = index + 1;
    options[fresh0 as usize] = name;
    let fresh1 = index;
    index = index + 1;
    options[fresh1 as usize] = b"-s\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let fresh2 = index;
    index = index + 1;
    options[fresh2 as usize] = &raw mut readfile as *mut ::core::ffi::c_char;
    if getK != 0 {
        let fresh3 = index;
        index = index + 1;
        options[fresh3 as usize] = b"-K\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut kmer_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            kmer,
        );
        let fresh4 = index;
        index = index + 1;
        options[fresh4 as usize] = &raw mut kmer_s as *mut ::core::ffi::c_char;
    }
    if getP != 0 {
        let fresh5 = index;
        index = index + 1;
        options[fresh5 as usize] = b"-p\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut ncpu_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            ncpu,
        );
        let fresh6 = index;
        index = index + 1;
        options[fresh6 as usize] = &raw mut ncpu_s as *mut ::core::ffi::c_char;
    }
    if getD != 0 {
        let fresh7 = index;
        index = index + 1;
        options[fresh7 as usize] = b"-d\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut lowK_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            lowK,
        );
        let fresh8 = index;
        index = index + 1;
        options[fresh8 as usize] = &raw mut lowK_s as *mut ::core::ffi::c_char;
    }
    if getR != 0 {
        let fresh9 = index;
        index = index + 1;
        options[fresh9 as usize] = b"-R\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    let fresh10 = index;
    index = index + 1;
    options[fresh10 as usize] = b"-o\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let fresh11 = index;
    index = index + 1;
    options[fresh11 as usize] = &raw mut outfile as *mut ::core::ffi::c_char;
    call_pregraph(index, &raw mut options as *mut *mut ::core::ffi::c_char);
    name = b"contig\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int;
    let fresh12 = index;
    index = index + 1;
    options[fresh12 as usize] = name;
    let fresh13 = index;
    index = index + 1;
    options[fresh13 as usize] = b"-g\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let fresh14 = index;
    index = index + 1;
    options[fresh14 as usize] = &raw mut outfile as *mut ::core::ffi::c_char;
    let fresh15 = index;
    index = index + 1;
    options[fresh15 as usize] = b"-M\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    sprintf(
        &raw mut M_s as *mut ::core::ffi::c_char,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        M,
    );
    let fresh16 = index;
    index = index + 1;
    options[fresh16 as usize] = &raw mut M_s as *mut ::core::ffi::c_char;
    if getR != 0 {
        let fresh17 = index;
        index = index + 1;
        options[fresh17 as usize] = b"-R\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    if getDD != 0 {
        let fresh18 = index;
        index = index + 1;
        options[fresh18 as usize] = b"-D\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut lowC_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            lowC,
        );
        let fresh19 = index;
        index = index + 1;
        options[fresh19 as usize] = &raw mut lowC_s as *mut ::core::ffi::c_char;
    }
    if getRfile != 0 {
        let fresh20 = index;
        index = index + 1;
        options[fresh20 as usize] = b"-s\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        let fresh21 = index;
        index = index + 1;
        options[fresh21 as usize] = &raw mut readfile as *mut ::core::ffi::c_char;
    }
    if getP != 0 {
        let fresh22 = index;
        index = index + 1;
        options[fresh22 as usize] = b"-p\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut ncpu_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            ncpu,
        );
        let fresh23 = index;
        index = index + 1;
        options[fresh23 as usize] = &raw mut ncpu_s as *mut ::core::ffi::c_char;
    }
    if getm != 0 {
        let fresh24 = index;
        index = index + 1;
        options[fresh24 as usize] = b"-m\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut maxk_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            maxk,
        );
        let fresh25 = index;
        index = index + 1;
        options[fresh25 as usize] = &raw mut maxk_s as *mut ::core::ffi::c_char;
    }
    if getE != 0 {
        let fresh26 = index;
        index = index + 1;
        options[fresh26 as usize] = b"-E\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    if arcfilter != 0 {
        let fresh27 = index;
        index = index + 1;
        options[fresh27 as usize] = b"-e\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut arcfilter_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            arcfilter,
        );
        let fresh28 = index;
        index = index + 1;
        options[fresh28 as usize] = &raw mut arcfilter_s as *mut ::core::ffi::c_char;
    }
    call_heavygraph(index, &raw mut options as *mut *mut ::core::ffi::c_char);
    name = b"map\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int;
    let fresh29 = index;
    index = index + 1;
    options[fresh29 as usize] = name;
    let fresh30 = index;
    index = index + 1;
    options[fresh30 as usize] = b"-s\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let fresh31 = index;
    index = index + 1;
    options[fresh31 as usize] = &raw mut readfile as *mut ::core::ffi::c_char;
    let fresh32 = index;
    index = index + 1;
    options[fresh32 as usize] = b"-g\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let fresh33 = index;
    index = index + 1;
    options[fresh33 as usize] = &raw mut outfile as *mut ::core::ffi::c_char;
    if getP != 0 {
        let fresh34 = index;
        index = index + 1;
        options[fresh34 as usize] = b"-p\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut ncpu_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            ncpu,
        );
        let fresh35 = index;
        index = index + 1;
        options[fresh35 as usize] = &raw mut ncpu_s as *mut ::core::ffi::c_char;
    }
    if getK != 0 {
        let fresh36 = index;
        index = index + 1;
        options[fresh36 as usize] = b"-K\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut kmer_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            kmer,
        );
        let fresh37 = index;
        index = index + 1;
        options[fresh37 as usize] = &raw mut kmer_s as *mut ::core::ffi::c_char;
    }
    if getk != 0 {
        let fresh38 = index;
        index = index + 1;
        options[fresh38 as usize] = b"-k\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut kmer_small_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            kmer_small,
        );
        let fresh39 = index;
        index = index + 1;
        options[fresh39 as usize] = &raw mut kmer_small_s as *mut ::core::ffi::c_char;
    }
    if getf != 0 {
        let fresh40 = index;
        index = index + 1;
        options[fresh40 as usize] = b"-f\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    call_align(index, &raw mut options as *mut *mut ::core::ffi::c_char);
    name = b"scaff\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int;
    let fresh41 = index;
    index = index + 1;
    options[fresh41 as usize] = name;
    let fresh42 = index;
    index = index + 1;
    options[fresh42 as usize] = b"-g\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let fresh43 = index;
    index = index + 1;
    options[fresh43 as usize] = &raw mut outfile as *mut ::core::ffi::c_char;
    if getF != 0 {
        let fresh44 = index;
        index = index + 1;
        options[fresh44 as usize] = b"-F\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    if getP != 0 {
        let fresh45 = index;
        index = index + 1;
        options[fresh45 as usize] = b"-p\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut ncpu_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            ncpu,
        );
        let fresh46 = index;
        index = index + 1;
        options[fresh46 as usize] = &raw mut ncpu_s as *mut ::core::ffi::c_char;
    }
    if getL != 0 {
        let fresh47 = index;
        index = index + 1;
        options[fresh47 as usize] = b"-L\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut len_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            cutoff_len,
        );
        let fresh48 = index;
        index = index + 1;
        options[fresh48 as usize] = &raw mut len_s as *mut ::core::ffi::c_char;
    }
    if getG != 0 {
        let fresh49 = index;
        index = index + 1;
        options[fresh49 as usize] = b"-G\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut gap_diff_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            gap_diff,
        );
        let fresh50 = index;
        index = index + 1;
        options[fresh50 as usize] = &raw mut gap_diff_s as *mut ::core::ffi::c_char;
    }
    if getu != 0 {
        let fresh51 = index;
        index = index + 1;
        options[fresh51 as usize] = b"-u\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    if getc != 0 {
        let fresh52 = index;
        index = index + 1;
        options[fresh52 as usize] = b"-c\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut min_cvg_s as *mut ::core::ffi::c_char,
            b"%f\0" as *const u8 as *const ::core::ffi::c_char,
            min_cvg as ::core::ffi::c_double,
        );
        let fresh53 = index;
        index = index + 1;
        options[fresh53 as usize] = &raw mut min_cvg_s as *mut ::core::ffi::c_char;
    }
    if getC != 0 {
        let fresh54 = index;
        index = index + 1;
        options[fresh54 as usize] = b"-C\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut max_cvg_s as *mut ::core::ffi::c_char,
            b"%f\0" as *const u8 as *const ::core::ffi::c_char,
            max_cvg as ::core::ffi::c_double,
        );
        let fresh55 = index;
        index = index + 1;
        options[fresh55 as usize] = &raw mut max_cvg_s as *mut ::core::ffi::c_char;
    }
    if getb != 0 {
        let fresh56 = index;
        index = index + 1;
        options[fresh56 as usize] = b"-b\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut insert_size_bound_s as *mut ::core::ffi::c_char,
            b"%f\0" as *const u8 as *const ::core::ffi::c_char,
            insert_size_bound as ::core::ffi::c_double,
        );
        let fresh57 = index;
        index = index + 1;
        options[fresh57 as usize] = &raw mut insert_size_bound_s
            as *mut ::core::ffi::c_char;
    }
    if getB != 0 {
        let fresh58 = index;
        index = index + 1;
        options[fresh58 as usize] = b"-B\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut bubble_coverage_s as *mut ::core::ffi::c_char,
            b"%f\0" as *const u8 as *const ::core::ffi::c_char,
            bubble_coverage as ::core::ffi::c_double,
        );
        let fresh59 = index;
        index = index + 1;
        options[fresh59 as usize] = &raw mut bubble_coverage_s
            as *mut ::core::ffi::c_char;
    }
    if getN != 0 {
        let fresh60 = index;
        index = index + 1;
        options[fresh60 as usize] = b"-N\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
        sprintf(
            &raw mut genome_size_s as *mut ::core::ffi::c_char,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            genome_size,
        );
        let fresh61 = index;
        index = index + 1;
        options[fresh61 as usize] = &raw mut genome_size_s as *mut ::core::ffi::c_char;
    }
    if getw != 0 {
        let fresh62 = index;
        index = index + 1;
        options[fresh62 as usize] = b"-w\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    if getV != 0 {
        let fresh63 = index;
        index = index + 1;
        options[fresh63 as usize] = b"-V\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
    call_scaffold(index, &raw mut options as *mut *mut ::core::ffi::c_char);
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"Time for the whole pipeline: %dm.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int / 60 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn display_all_usage() {
    fprintf(
        __stderrp,
        b"\nSOAPdenovo all -s configFile -o outputGraph [-R -F -u -w] [-K kmer -p n_cpu -a initMemoryAssumption -d KmerFreqCutOff -D EdgeCovCutoff -M mergeLevel -k kmer_R2C, -G gapLenDiff -L minContigLen -c minContigCvg -C maxContigCvg -b insertSizeUpperBound -B bubbleCoverage -N genomeSize]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -s <string>    configFile: the config file of solexa reads\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -o <string>    outputGraph: prefix of output graph file name\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -K <int>       kmer(min 13, max 127): kmer size, [23]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -p <int>       n_cpu: number of cpu for use, [8]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -a <int>       initMemoryAssumption: memory assumption initialized to avoid further reallocation, unit G, [0]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -d <int>       kmerFreqCutoff: kmers with frequency no larger than KmerFreqCutoff will be deleted, [0]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -R (optional)  resolve repeats by reads, [NO]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -D <int>       edgeCovCutoff: edges with coverage no larger than EdgeCovCutoff will be deleted, [1]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -M <int>       mergeLevel(min 0, max 3): the strength of merging similar sequences during contiging, [1]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -e <int>       arcWeight: two edges, between which the arc's weight is larger than arcWeight, will be linerized, [0]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -m <int>       maxKmer (max 127): maximum kmer size used for multi-kmer, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -E (optional)  merge clean bubble before iterate, works only if -M is set when using multi-kmer, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -k <int>       kmer_R2C(min 13, max 127): kmer size used for mapping reads to contigs, [K]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -F (optional)  fill gaps in scaffolds, [NO]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -u (optional)  un-mask contigs with high/low coverage before scaffolding, [mask]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -w (optional)  keep contigs weakly connected to other contigs in scaffold, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -G <int>       gapLenDiff: allowed length difference between estimated and filled gap, [50]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -L <int>       minContigLen: shortest contig for scaffolding, [K+2]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -c <float>     minContigCvg: minimum contig coverage (c*avgCvg), contigs shorter than 100bp with coverage smaller than c*avgCvg will be masked before scaffolding unless -u is set, [0.1]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -C <float>     maxContigCvg: maximum contig coverage (C*avgCvg), contigs with coverage larger than C*avgCvg or contigs shorter than 100bp with coverage larger than 0.8*C*avgCvg will be masked before scaffolding unless -u is set, [2]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -b <float>     insertSizeUpperBound: (b*avg_ins) will be used as upper bound of insert size for large insert size ( > 1000) when handling pair-end connections between contigs if b is set to larger than 1, [1.5]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -B <float>     bubbleCoverage: remove contig with lower cvoerage in bubble structure if both contigs' coverage are smaller than bubbleCoverage*avgCvg, [0.6]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -N <int>       genomeSize: genome size for statistics, [0]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -V (optional)  output information for Hawkeye to visualize the assembly, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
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
        ::std::process::exit(
            main_0(
                (args_ptrs.len() - 1) as ::core::ffi::c_int,
                args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
            ) as i32,
        )
    }
}
