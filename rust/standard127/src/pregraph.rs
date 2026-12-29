use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    static mut optind: ::core::ffi::c_int;
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn time(_: *mut time_t) -> time_t;
    fn free_Sets(KmerSets_0: *mut *mut KmerSet, num: ::core::ffi::c_int);
    fn prlRead2edge(
        libfile: *mut ::core::ffi::c_char,
        outfile: *mut ::core::ffi::c_char,
    );
    fn prlRead2HashTable(
        libfile: *mut ::core::ffi::c_char,
        outfile: *mut ::core::ffi::c_char,
    ) -> boolean;
    fn removeSingleTips();
    fn removeMinorTips();
    fn kmer2edges(outfile: *mut ::core::ffi::c_char);
    fn output_vertex(outfile: *mut ::core::ffi::c_char);
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut deLowKmer: boolean;
    static mut KmerSets: *mut *mut KmerSet;
    static mut KmerSetsPatch: *mut *mut KmerSet;
    static mut repsTie: boolean;
    static mut initKmerSetSize: ::core::ffi::c_int;
}
pub type __int64_t = i64;
pub type __darwin_time_t = ::core::ffi::c_long;
pub type __darwin_off_t = __int64_t;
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
pub type time_t = __darwin_time_t;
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
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut shortrdsfile: [::core::ffi::c_char; 256] = [0; 256];
static mut graphfile: [::core::ffi::c_char; 256] = [0; 256];
static mut cutTips: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn call_pregraph(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    let mut time_bef: time_t = 0;
    let mut time_aft: time_t = 0;
    time(&raw mut start_t);
    fprintf(
        __stderrp,
        b"\n********************\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(__stderrp, b"Pregraph\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        __stderrp,
        b"********************\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    initenv(argc, argv);
    if overlaplen % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        overlaplen += 1;
        fprintf(
            __stderrp,
            b"K should be an odd number.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if overlaplen < 13 as ::core::ffi::c_int {
        overlaplen = 13 as ::core::ffi::c_int;
        fprintf(
            __stderrp,
            b"K should not be less than 13.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    } else if overlaplen > 127 as ::core::ffi::c_int {
        overlaplen = 127 as ::core::ffi::c_int;
        fprintf(
            __stderrp,
            b"K should not be greater than 127.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    time(&raw mut time_bef);
    prlRead2HashTable(
        &raw mut shortrdsfile as *mut ::core::ffi::c_char,
        &raw mut graphfile as *mut ::core::ffi::c_char,
    );
    time(&raw mut time_aft);
    fprintf(
        __stderrp,
        b"Time spent on pre-graph construction: %ds.\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (time_aft - time_bef) as ::core::ffi::c_int,
    );
    if deLowKmer == 0 && cutTips != 0 {
        time(&raw mut time_bef);
        removeSingleTips();
        removeMinorTips();
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on removing tips: %ds.\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
    } else {
        time(&raw mut time_bef);
        removeMinorTips();
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on removing tips: %ds.\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
    }
    initKmerSetSize = 0 as ::core::ffi::c_int;
    time(&raw mut time_bef);
    kmer2edges(&raw mut graphfile as *mut ::core::ffi::c_char);
    time(&raw mut time_aft);
    fprintf(
        __stderrp,
        b"Time spent on constructing edges: %ds.\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (time_aft - time_bef) as ::core::ffi::c_int,
    );
    time(&raw mut time_bef);
    prlRead2edge(
        &raw mut shortrdsfile as *mut ::core::ffi::c_char,
        &raw mut graphfile as *mut ::core::ffi::c_char,
    );
    time(&raw mut time_aft);
    fprintf(
        __stderrp,
        b"Time spent on aligning reads: %ds.\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (time_aft - time_bef) as ::core::ffi::c_int,
    );
    output_vertex(&raw mut graphfile as *mut ::core::ffi::c_char);
    free_Sets(KmerSets, thrd_num);
    free_Sets(KmerSetsPatch, thrd_num);
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"Overall time spent on constructing pre-graph: %dm.\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int / 60 as ::core::ffi::c_int,
    );
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn initenv(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) {
    let mut copt: ::core::ffi::c_int = 0;
    let mut inpseq: ::core::ffi::c_int = 0;
    let mut outseq: ::core::ffi::c_int = 0;
    extern "C" {
        #[link_name = "optarg"]
        static mut optarg_0: *mut ::core::ffi::c_char;
    }
    let mut temp: [::core::ffi::c_char; 100] = [0; 100];
    optind = 1 as ::core::ffi::c_int;
    outseq = 0 as ::core::ffi::c_int;
    inpseq = outseq;
    fprintf(
        __stderrp,
        b"Parameters: pregraph \0" as *const u8 as *const ::core::ffi::c_char,
    );
    loop {
        copt = getopt(
            argc,
            argv as *const *mut ::core::ffi::c_char,
            b"a:s:o:K:p:d:R\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !(copt != EOF) {
            break;
        }
        match copt {
            115 => {
                fprintf(
                    __stderrp,
                    b"-s %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                inpseq = 1 as ::core::ffi::c_int;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut shortrdsfile as *mut ::core::ffi::c_char,
                );
            }
            111 => {
                fprintf(
                    __stderrp,
                    b"-o %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                outseq = 1 as ::core::ffi::c_int;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut graphfile as *mut ::core::ffi::c_char,
                );
            }
            75 => {
                fprintf(
                    __stderrp,
                    b"-K %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                overlaplen = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            112 => {
                fprintf(
                    __stderrp,
                    b"-p %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                thrd_num = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            82 => {
                repsTie = 1 as boolean;
                fprintf(__stderrp, b"-R \0" as *const u8 as *const ::core::ffi::c_char);
            }
            100 => {
                fprintf(
                    __stderrp,
                    b"-d %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                deLowKmer = (if atoi(&raw mut temp as *mut ::core::ffi::c_char)
                    >= 0 as ::core::ffi::c_int
                {
                    atoi(&raw mut temp as *mut ::core::ffi::c_char)
                } else {
                    0 as ::core::ffi::c_int
                }) as boolean;
            }
            97 => {
                fprintf(
                    __stderrp,
                    b"-a %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                initKmerSetSize = atoi(optarg);
            }
            _ => {
                if inpseq == 0 as ::core::ffi::c_int || outseq == 0 as ::core::ffi::c_int
                {
                    display_pregraph_usage();
                    exit(-(1 as ::core::ffi::c_int));
                }
            }
        }
    }
    fprintf(__stderrp, b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    if inpseq == 0 as ::core::ffi::c_int || outseq == 0 as ::core::ffi::c_int {
        display_pregraph_usage();
        exit(-(1 as ::core::ffi::c_int));
    }
}
unsafe extern "C" fn display_pregraph_usage() {
    fprintf(
        __stderrp,
        b"\npregraph -s configFile -o outputGraph [-R] [-K kmer -p n_cpu -a initMemoryAssumption -d KmerFreqCutoff]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -s <string>      configFile: the config file of solexa reads\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -o <string>      outputGraph: prefix of output graph file name\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -K <int>         kmer(min 13, max 127): kmer size, [23]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -p <int>         n_cpu: number of cpu for use, [8]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -a <int>         initMemoryAssumption: memory assumption initialized to avoid further reallocation, unit GB, [0]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -R (optional)    output extra information for resolving repeats in contig step, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -d <int>         KmerFreqCutoff: kmers with frequency no larger than KmerFreqCutoff will be deleted, [0]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
}
