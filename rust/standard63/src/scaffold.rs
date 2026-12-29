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
    fn atof(_: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn time(_: *mut time_t) -> time_t;
    fn checkFiles4Scaff(infile: *mut ::core::ffi::c_char) -> boolean;
    fn destroyConnectMem();
    fn loadUpdatedEdges(graphfile_0: *mut ::core::ffi::c_char);
    fn scaffolding(cut_len: ::core::ffi::c_uint, outfile: *mut ::core::ffi::c_char);
    fn loadPEgrads(infile: *mut ::core::ffi::c_char);
    fn destroyPreArcMem();
    fn freeContig_array();
    fn deleteCntLookupTable();
    fn ScafStat(len_cut: ::core::ffi::c_int, graphfile_0: *mut ::core::ffi::c_char);
    fn free_pe_mem();
    fn Links2Scaf(infile: *mut ::core::ffi::c_char);
    fn PE2Links(infile: *mut ::core::ffi::c_char);
    fn prlReadsCloseGap(graphfile_0: *mut ::core::ffi::c_char);
    static mut inGraph: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut ctg_short: ::core::ffi::c_uint;
    static mut score_mask: ::core::ffi::c_int;
    static mut COMPATIBLE_MODE: ::core::ffi::c_int;
    static mut cvg4SNP: ::core::ffi::c_float;
    static mut fillGap: ::core::ffi::c_int;
    static mut maskRep: boolean;
    static mut GLDiff: ::core::ffi::c_int;
    static mut known_genome_size: ::core::ffi::c_long;
    static mut cvg_low: ::core::ffi::c_double;
    static mut cvg_high: ::core::ffi::c_double;
    static mut ins_var_idx: ::core::ffi::c_float;
    static mut visual: ::core::ffi::c_int;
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
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut LINK: boolean = 0;
static mut SCAFF: boolean = 0;
static mut graphfile: [::core::ffi::c_char; 256] = [0; 256];
#[no_mangle]
pub unsafe extern "C" fn call_scaffold(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    let mut time_bef: time_t = 0;
    let mut time_aft: time_t = 0;
    fprintf(
        __stderrp,
        b"\n********************\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"Scaff\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"********************\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ctg_short = 0 as ::core::ffi::c_uint;
    time(&raw mut start_t);
    initenv(argc, argv);
    checkFiles4Scaff(&raw mut graphfile as *mut ::core::ffi::c_char);
    loadPEgrads(&raw mut graphfile as *mut ::core::ffi::c_char);
    time(&raw mut time_bef);
    loadUpdatedEdges(&raw mut graphfile as *mut ::core::ffi::c_char);
    time(&raw mut time_aft);
    fprintf(
        __stderrp,
        b"Time spent on loading updated edges: %ds.\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
        (time_aft - time_bef) as ::core::ffi::c_int,
    );
    if SCAFF == 0 {
        time(&raw mut time_bef);
        PE2Links(&raw mut graphfile as *mut ::core::ffi::c_char);
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on loading paired-end reads information: %ds.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
        time(&raw mut time_bef);
        fprintf(
            __stderrp,
            b"\n*****************************************************\nStart to construct scaffolds.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        Links2Scaf(&raw mut graphfile as *mut ::core::ffi::c_char);
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on constructing scaffolds: %ds.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
        scaffolding(
            100 as ::core::ffi::c_uint,
            &raw mut graphfile as *mut ::core::ffi::c_char,
        );
    }
    prlReadsCloseGap(&raw mut graphfile as *mut ::core::ffi::c_char);
    ScafStat(
        100 as ::core::ffi::c_int,
        &raw mut graphfile as *mut ::core::ffi::c_char,
    );
    free_pe_mem();
    if !index_array.is_null() {
        free(index_array as *mut ::core::ffi::c_void);
    }
    freeContig_array();
    destroyPreArcMem();
    destroyConnectMem();
    deleteCntLookupTable();
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"\nOverall time spent on constructing scaffolds: %dm.\n\0" as *const u8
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
    extern "C" {
        #[link_name = "optarg"]
        static mut optarg_0: *mut ::core::ffi::c_char;
    }
    let mut temp: [::core::ffi::c_char; 256] = [0; 256];
    inpseq = 0 as ::core::ffi::c_int;
    LINK = 0 as boolean;
    SCAFF = 0 as boolean;
    optind = 1 as ::core::ffi::c_int;
    fprintf(
        __stderrp,
        b"Parameters: scaff \0" as *const u8 as *const ::core::ffi::c_char,
    );
    loop {
        copt = getopt(
            argc,
            argv as *const *mut ::core::ffi::c_char,
            b"g:L:p:G:N:c:C:b:B:FzuSVw\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !(copt != EOF) {
            break;
        }
        match copt {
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
            71 => {
                fprintf(
                    __stderrp,
                    b"-G %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                GLDiff = atoi(&raw mut temp as *mut ::core::ffi::c_char);
            }
            76 => {
                fprintf(
                    __stderrp,
                    b"-L %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                ctg_short = atoi(&raw mut temp as *mut ::core::ffi::c_char) as ::core::ffi::c_uint;
            }
            78 => {
                fprintf(
                    __stderrp,
                    b"-N %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                known_genome_size =
                    atoi(&raw mut temp as *mut ::core::ffi::c_char) as ::core::ffi::c_long;
            }
            70 => {
                fillGap = 1 as ::core::ffi::c_int;
                fprintf(
                    __stderrp,
                    b"-F \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            117 => {
                maskRep = 0 as boolean;
                fprintf(
                    __stderrp,
                    b"-u \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            83 => {
                SCAFF = 1 as boolean;
                fprintf(
                    __stderrp,
                    b"-S \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            86 => {
                visual = 1 as ::core::ffi::c_int;
                fprintf(
                    __stderrp,
                    b"-V \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            119 => {
                score_mask = 0 as ::core::ffi::c_int;
                fprintf(
                    __stderrp,
                    b"-w \0" as *const u8 as *const ::core::ffi::c_char,
                );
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
            99 => {
                fprintf(
                    __stderrp,
                    b"-c %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                cvg_low = if atof(&raw mut temp as *mut ::core::ffi::c_char)
                    > 0 as ::core::ffi::c_int as ::core::ffi::c_double
                {
                    atof(&raw mut temp as *mut ::core::ffi::c_char)
                } else {
                    0.0f64
                };
            }
            67 => {
                fprintf(
                    __stderrp,
                    b"-C %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                cvg_high = if atof(&raw mut temp as *mut ::core::ffi::c_char)
                    > 0 as ::core::ffi::c_int as ::core::ffi::c_double
                {
                    atof(&raw mut temp as *mut ::core::ffi::c_char)
                } else {
                    0.0f64
                };
            }
            98 => {
                fprintf(
                    __stderrp,
                    b"-b %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                ins_var_idx = (if atof(&raw mut temp as *mut ::core::ffi::c_char) > 1.0f64 {
                    atof(&raw mut temp as *mut ::core::ffi::c_char)
                } else {
                    0.0f64
                }) as ::core::ffi::c_float;
            }
            66 => {
                fprintf(
                    __stderrp,
                    b"-B %s \0" as *const u8 as *const ::core::ffi::c_char,
                    optarg,
                );
                sscanf(
                    optarg,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut temp as *mut ::core::ffi::c_char,
                );
                cvg4SNP = (if atof(&raw mut temp as *mut ::core::ffi::c_char)
                    > 0 as ::core::ffi::c_int as ::core::ffi::c_double
                {
                    atof(&raw mut temp as *mut ::core::ffi::c_char)
                } else {
                    0.0f64
                }) as ::core::ffi::c_float;
            }
            122 => {
                COMPATIBLE_MODE = 1 as ::core::ffi::c_int;
                fprintf(
                    __stderrp,
                    b"-m \0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            _ => {
                if inGraph == 0 as ::core::ffi::c_int {
                    display_scaff_usage();
                    exit(-(1 as ::core::ffi::c_int));
                }
            }
        }
    }
    fprintf(
        __stderrp,
        b"\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if inGraph == 0 as ::core::ffi::c_int {
        display_scaff_usage();
        exit(-(1 as ::core::ffi::c_int));
    }
}
unsafe extern "C" fn display_scaff_usage() {
    fprintf(
        __stderrp,
        b"\nscaff -g inputGraph [-F -z -u -S -w] [-G gapLenDiff -L minContigLen -c minContigCvg -C maxContigCvg -b insertSizeUpperBound -B bubbleCoverage -N genomeSize -p n_cpu]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -g <string>        inputGraph: prefix of input graph file names\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -F (optional)      fill gaps in scaffold, [No]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -z (optional)      use compatible mode to build scaffold with contig produced by Version 1.05, [No]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -u (optional)      un-mask contigs with high/low coverage before scaffolding, [mask]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -S (optional)      if scaffold structure exists, do gapfilling only(-F), [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -w (optional)      keep contigs weakly connected to other contigs in scaffold, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -V (optional)      output information for Hawkeye to visualize the assembly, [NO]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -G <int>           gapLenDiff: allowed length difference between estimated and filled gap, [50]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -L <int>           minContigLen: shortest contig for scaffolding, [K+2]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -c <float>         minContigCvg: minimum contig coverage (c*avgCvg), contigs shorter than 100bp with coverage smaller than c*avgCvg will be masked before scaffolding unless -u is set, [0.1]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -C <float>         maxContigCvg: maximum contig coverage (C*avgCvg), contigs with coverage larger than C*avgCvg or contigs shorter than 100bp with coverage larger than 0.8*C*avgCvg will be masked before scaffolding unless -u is set, [2]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -b <float>         insertSizeUpperBound: (b*avg_ins) will be used as upper bound of insert size for large insert size ( > 1000) when handling pair-end connections between contigs if b is set to larger than 1, [1.5]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -B <float>         bubbleCoverage: remove contig with lower cvoerage in bubble structure if both contigs' coverage are smaller than bubbleCoverage*avgCvg, [0.6]\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -N <int>           genomeSize: genome size for statistics, [0]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"  -p <int>           n_cpu: number of cpu for use, [8]\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
