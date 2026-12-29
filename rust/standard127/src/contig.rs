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
    fn free(_: *mut ::core::ffi::c_void);
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn time(_: *mut time_t) -> time_t;
    fn free_edge_array(ed_array: *mut EDGE, ed_num: ::core::ffi::c_int);
    fn loadVertex(graphfile_0: *mut ::core::ffi::c_char);
    fn loadEdge(graphfile_0: *mut ::core::ffi::c_char);
    fn output_contig(
        ed_array: *mut EDGE,
        ed_num: ::core::ffi::c_uint,
        outfile: *mut ::core::ffi::c_char,
        cut_len: ::core::ffi::c_int,
    );
    fn output_updated_edges(outfile: *mut ::core::ffi::c_char);
    fn bubblePinch(
        simiCutoff: ::core::ffi::c_double,
        outfile: *mut ::core::ffi::c_char,
        M_0: ::core::ffi::c_int,
        isIter: boolean,
        last: boolean,
    );
    fn cutTipsInGraph(cutLen: ::core::ffi::c_int, strict: boolean, last: boolean);
    fn output_heavyArcs(outfile: *mut ::core::ffi::c_char);
    fn removeWeakEdges(lenCutoff: ::core::ffi::c_int, multiCutoff: ::core::ffi::c_uint);
    fn solveReps();
    fn destroyArcMem();
    fn loadPathBin(graphfile_0: *mut ::core::ffi::c_char) -> boolean;
    fn swapedge();
    fn sortedge();
    fn freshArc();
    fn freshpreGraphBasic(
        iterate: boolean,
        maxk_0: ::core::ffi::c_int,
        graph: *mut ::core::ffi::c_char,
    );
    fn Iterate(
        libfile: *mut ::core::ffi::c_char,
        graph: *mut ::core::ffi::c_char,
        maxk_0: ::core::ffi::c_int,
        M_0: ::core::ffi::c_int,
    );
    fn removeLowCovEdges(
        lenCutoff: ::core::ffi::c_int,
        covCutoff: ::core::ffi::c_ushort,
        last: boolean,
    );
    static mut overlaplen: ::core::ffi::c_int;
    static mut inGraph: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut deLowEdge: boolean;
    static mut num_ed: ::core::ffi::c_uint;
    static mut num_ed_limit: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut vt_array: *mut VERTEX;
    static mut arcfilter: ::core::ffi::c_int;
    static mut clean: ::core::ffi::c_int;
    static mut pinCounter: ::core::ffi::c_longlong;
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
pub type time_t = __darwin_time_t;
pub type boolean = ::core::ffi::c_char;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut shortrdsfile: [::core::ffi::c_char; 256] = [0; 256];
static mut graphfile: [::core::ffi::c_char; 256] = [0; 256];
static mut repeatSolve: boolean = 0;
static mut iter: boolean = 0 as boolean;
static mut cleanBubble: boolean = 0 as boolean;
static mut M: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut maxk: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn call_heavygraph(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    let mut time_bef: time_t = 0;
    let mut time_aft: time_t = 0;
    time(&raw mut start_t);
    let mut ret: boolean = 0;
    fprintf(
        __stderrp,
        b"\n********************\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"Contig\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"********************\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    initenv(argc, argv);
    loadVertex(&raw mut graphfile as *mut ::core::ffi::c_char);
    loadEdge(&raw mut graphfile as *mut ::core::ffi::c_char);
    if repeatSolve != 0 {
        ret = loadPathBin(&raw mut graphfile as *mut ::core::ffi::c_char);
    }
    swapedge();
    sortedge();
    freshArc();
    if repeatSolve != 0 {
        time(&raw mut time_bef);
        if ret != 0 {
            solveReps();
        } else {
            fprintf(
                __stderrp,
                b"Repeat solving can't be done...\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on solving repeat: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
    }
    if iter == 0 && M > 0 as ::core::ffi::c_int {
        time(&raw mut time_bef);
        bubblePinch(
            0.90f64,
            &raw mut graphfile as *mut ::core::ffi::c_char,
            M,
            0 as boolean,
            1 as boolean,
        );
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on pinching bubbles: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
    }
    if iter as ::core::ffi::c_int != 0
        && cleanBubble as ::core::ffi::c_int != 0
        && M > 0 as ::core::ffi::c_int
    {
        time(&raw mut time_bef);
        clean = 1 as ::core::ffi::c_int;
        let mut oldpinCounter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
        let mut min: ::core::ffi::c_longlong = 10 as ::core::ffi::c_longlong;
        let mut times: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while min >= 10 as ::core::ffi::c_longlong {
            times += 1;
            if times >= 4 as ::core::ffi::c_int {
                break;
            }
            bubblePinch(
                0.90f64,
                &raw mut graphfile as *mut ::core::ffi::c_char,
                M,
                1 as boolean,
                0 as boolean,
            );
            min = pinCounter;
            fprintf(
                __stderrp,
                b"%lld clean bubbles merged.\n\0" as *const u8 as *const ::core::ffi::c_char,
                pinCounter,
            );
        }
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on pinching clean bubbles: %ds.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
        clean = 0 as ::core::ffi::c_int;
    }
    if deLowEdge != 0 {
        removeWeakEdges(
            2 as ::core::ffi::c_int * overlaplen,
            1 as ::core::ffi::c_uint,
        );
        removeLowCovEdges(
            2 as ::core::ffi::c_int * overlaplen,
            deLowEdge as ::core::ffi::c_ushort,
            (iter == 0) as ::core::ffi::c_int as boolean,
        );
    }
    cutTipsInGraph(
        0 as ::core::ffi::c_int,
        0 as boolean,
        (iter == 0) as ::core::ffi::c_int as boolean,
    );
    if iter != 0 {
        Iterate(
            &raw mut shortrdsfile as *mut ::core::ffi::c_char,
            &raw mut graphfile as *mut ::core::ffi::c_char,
            maxk,
            M,
        );
        if M > 0 as ::core::ffi::c_int {
            time(&raw mut time_bef);
            bubblePinch(
                0.90f64,
                &raw mut graphfile as *mut ::core::ffi::c_char,
                M,
                1 as boolean,
                0 as boolean,
            );
            time(&raw mut time_aft);
            fprintf(
                __stderrp,
                b"Time spent on pinching bubbles: %ds.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (time_aft - time_bef) as ::core::ffi::c_int,
            );
        }
        freshpreGraphBasic(iter, maxk, &raw mut graphfile as *mut ::core::ffi::c_char);
    }
    output_contig(
        edge_array,
        num_ed,
        &raw mut graphfile as *mut ::core::ffi::c_char,
        overlaplen + 1 as ::core::ffi::c_int,
    );
    output_updated_edges(&raw mut graphfile as *mut ::core::ffi::c_char);
    output_heavyArcs(&raw mut graphfile as *mut ::core::ffi::c_char);
    if !vt_array.is_null() {
        free(vt_array as *mut ::core::ffi::c_void);
        vt_array = ::core::ptr::null_mut::<VERTEX>();
    }
    if !edge_array.is_null() {
        free_edge_array(edge_array, num_ed_limit as ::core::ffi::c_int);
        edge_array = ::core::ptr::null_mut::<EDGE>();
    }
    destroyArcMem();
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"\nTime spent on constructing contig: %dm.\n\n\0" as *const u8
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
    cleanBubble = 0 as boolean;
    iter = cleanBubble;
    repeatSolve = iter;
    outseq = repeatSolve as ::core::ffi::c_int;
    inpseq = outseq;
    optind = 1 as ::core::ffi::c_int;
    fprintf(
        __stderrp,
        b"Parameters: contig \0" as *const u8 as *const ::core::ffi::c_char,
    );
    loop {
        copt = getopt(
            argc,
            argv as *const *mut ::core::ffi::c_char,
            b"g:M:D:Rs:m:p:e:E\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !(copt != EOF) {
            break;
        }
        match copt {
            77 => {
                fprintf(
                    __stderrp,
                    b"-M %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                M = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            68 => {
                fprintf(
                    __stderrp,
                    b"-D %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                deLowEdge = (if atoi(&raw mut temp as *mut ::core::ffi::c_char)
                    >= 0 as ::core::ffi::c_int
                {
                    atoi(&raw mut temp as *mut ::core::ffi::c_char)
                } else {
                    0 as ::core::ffi::c_int
                }) as boolean;
            }
            103 => {
                fprintf(
                    __stderrp,
                    b"-g %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                inGraph = 1 as ::core::ffi::c_int;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut graphfile as *mut ::core::ffi::c_char,
                );
            }
            82 => {
                repeatSolve = 1 as boolean;
                fprintf(
                    __stderrp,
                    b"-R \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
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
            109 => {
                fprintf(
                    __stderrp,
                    b"-m %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                iter = 1 as boolean;
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                maxk = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            101 => {
                fprintf(
                    __stderrp,
                    b"-e %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                arcfilter = atoi(&raw mut temp as *mut ::core::ffi::c_char);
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
            69 => {
                cleanBubble = 1 as boolean;
                fprintf(
                    __stderrp,
                    b"-E \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {
                if iter as ::core::ffi::c_int != 0 && inpseq == 0 as ::core::ffi::c_int
                    || inGraph == 0 as ::core::ffi::c_int
                {
                    display_contig_usage();
                    exit(-(1 as ::core::ffi::c_int));
                }
            }
        }
    }
    fprintf(
        __stderrp,
        b"\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if iter != 0 {
        if maxk % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            maxk += 1;
            fprintf(
                __stderrp,
                b"Max K should be an odd number, change to %d.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                maxk,
            );
        }
        if maxk < 13 as ::core::ffi::c_int {
            maxk = 13 as ::core::ffi::c_int;
            fprintf(
                __stderrp,
                b"Max K should not be less than 13, change to %d.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                maxk,
            );
        } else if maxk > 127 as ::core::ffi::c_int {
            maxk = 127 as ::core::ffi::c_int;
            fprintf(
                __stderrp,
                b"Max K should not be greater than 127, change to %d.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                maxk,
            );
        }
        if maxk <= overlaplen {
            fprintf(
                __stderrp,
                b"Max K %d is not greater than overlaplen %d.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                maxk,
                overlaplen,
            );
            display_contig_usage();
            exit(-(1 as ::core::ffi::c_int));
        }
    }
    if iter as ::core::ffi::c_int != 0 && inpseq == 0 as ::core::ffi::c_int
        || inGraph == 0 as ::core::ffi::c_int
    {
        display_contig_usage();
        exit(-(1 as ::core::ffi::c_int));
    }
}
unsafe extern "C" fn display_contig_usage() {
    fprintf(
        __stderrp,
        b"\ncontig -g InputGraph [-R] [-M mergeLevel -D EdgeCovCutoff] [-s readsInfoFile -m maxkmer -p n_cpu -r]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -g <string>      inputGraph: prefix of input graph file names\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -R (optional)    resolve repeats using information generated in pregraph step, works only if -R is set in pregraph step too, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -M <int>         mergeLevel(min 0, max 3): the strength of merging similar sequences during contiging, [1]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -D <int>         EdgeCovCutoff: edges shorter than (2*K+1) with coverage no larger than EdgeCovCutoff will be deleted, [1]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -e <int>         arcWeight: two edges, between which the arc's weight is larger than arcWeight, will be linerized, [0]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -m <int>         max k when using multi-kmer, and the parameters below are used along with multi-kmer, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"      -s <string>      readsInfoFile:The file contains information of solexa reads(It's necessary when using multi-kmer)\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"      -p <int>         number of cpu, [8]\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"      -E (optional)    merge clean bubble before iterate, works only if -M is set when using multi-kmer, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
