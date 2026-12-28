use ::c2rust_bitfields;
extern "C" {
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn time(_: *mut time_t) -> time_t;
    fn free_Sets(KmerSets_0: *mut *mut KmerSet, num: ::core::ffi::c_int);
    fn prlRead2Ctg(seqfile: *mut ::core::ffi::c_char, outfile: *mut ::core::ffi::c_char);
    fn prlLongRead2Ctg(libfile: *mut ::core::ffi::c_char, outfile: *mut ::core::ffi::c_char);
    fn prlContig2nodes(grapfile: *mut ::core::ffi::c_char, len_cut: ::core::ffi::c_int) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut KmerSets: *mut *mut KmerSet;
    static mut ctg_short: ::core::ffi::c_uint;
    static mut shortrdsfile: *mut ::core::ffi::c_char;
    static mut graphfile: *mut ::core::ffi::c_char;
}
pub type __darwin_time_t = ::core::ffi::c_long;
pub type time_t = __darwin_time_t;
pub type boolean = ::core::ffi::c_char;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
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
#[no_mangle]
pub unsafe extern "C" fn call_align() -> ::core::ffi::c_int {
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    let mut time_bef: time_t = 0;
    let mut time_aft: time_t = 0;
    time(&raw mut start_t);
    time(&raw mut time_bef);
    ctg_short = (overlaplen + 2 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    prlContig2nodes(graphfile, ctg_short as ::core::ffi::c_int);
    time(&raw mut time_aft);
    time(&raw mut time_bef);
    prlLongRead2Ctg(shortrdsfile, graphfile);
    time(&raw mut time_aft);
    time(&raw mut time_bef);
    prlRead2Ctg(shortrdsfile, graphfile);
    time(&raw mut time_aft);
    free_Sets(KmerSets, thrd_num);
    time(&raw mut stop_t);
    printf(
        b"[%s]total time on mapping reads to contig :%dm\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"call_align\0" as *const u8 as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int / 60 as ::core::ffi::c_int,
    );
    return 0 as ::core::ffi::c_int;
}
