use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    pub type fibheap;
    pub type fibheap_el;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[cfg_attr(target_os = "linux", link_name = "stdout")]
    static mut __stdoutp: *mut FILE;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgetc(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        _: *mut ::core::ffi::c_char,
        __size: ::core::ffi::c_int,
        _: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn abs(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nel: size_t,
        __width: size_t,
        __compar: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_void,
                *const ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
    );
    fn stackBackup(astack: *mut STACK);
    fn stackRecover(astack: *mut STACK);
    fn stackPush(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn stackPop(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn freeStack(astack: *mut STACK);
    fn emptyStack(astack: *mut STACK);
    fn createStack(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut STACK;
    fn darrayPut(
        darray: *mut DARRAY,
        index: ::core::ffi::c_longlong,
    ) -> *mut ::core::ffi::c_void;
    fn darrayGet(
        darray: *mut DARRAY,
        index: ::core::ffi::c_longlong,
    ) -> *mut ::core::ffi::c_void;
    fn createDarray(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut DARRAY;
    fn freeDarray(darray: *mut DARRAY);
    fn gzopen(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> gzFile;
    fn gzgets(
        file: gzFile,
        buf: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn gzclose(file: gzFile) -> ::core::ffi::c_int;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn check_file(name: *mut ::core::ffi::c_char) -> boolean;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn destroyConnectMem();
    fn cmp_int(
        a: *const ::core::ffi::c_void,
        b: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn allocateCN(
        contigId: ::core::ffi::c_uint,
        gap: ::core::ffi::c_int,
    ) -> *mut CONNECT;
    fn loadPEgrads(infile: *mut ::core::ffi::c_char);
    fn connectByPE_grad(
        fp: *mut FILE,
        peGrad: ::core::ffi::c_int,
        line: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn connectByPE_grad_gz(
        fp: *mut gzFile,
        peGrad: ::core::ffi::c_int,
        line: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn traceAlongArc(
        destE: ::core::ffi::c_uint,
        currE: ::core::ffi::c_uint,
        max_steps: ::core::ffi::c_int,
        min: ::core::ffi::c_int,
        max: ::core::ffi::c_int,
        index: ::core::ffi::c_int,
        len: ::core::ffi::c_int,
        num_route: *mut ::core::ffi::c_int,
    );
    fn add1Connect(
        e1: ::core::ffi::c_uint,
        e2: ::core::ffi::c_uint,
        gap: ::core::ffi::c_int,
        weight: ::core::ffi::c_int,
        inherit: boolean,
    ) -> *mut CONNECT;
    fn traceAlongMaskedCnt(
        destE: ::core::ffi::c_uint,
        currE: ::core::ffi::c_uint,
        max_steps: ::core::ffi::c_int,
        min: ::core::ffi::c_int,
        max: ::core::ffi::c_int,
        index: ::core::ffi::c_int,
        len: ::core::ffi::c_int,
        num_route: *mut ::core::ffi::c_int,
    );
    fn getCntBetween(
        from_ed: ::core::ffi::c_uint,
        to_ed: ::core::ffi::c_uint,
    ) -> *mut CONNECT;
    fn createCntMemManager();
    fn createCntLookupTable();
    fn deleteCntLookupTable();
    fn putCnt2LookupTable(from_c: ::core::ffi::c_uint, cnt: *mut CONNECT);
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn isSmallerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    fn isLargerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    fn isSameAsTwin(ctg: ::core::ffi::c_uint) -> boolean;
    fn outputTightStr(
        fp: *mut FILE,
        tightStr: *mut ::core::ffi::c_char,
        start: ::core::ffi::c_int,
        length: ::core::ffi::c_int,
        outputlen: ::core::ffi::c_int,
        revS: ::core::ffi::c_int,
        col: *mut ::core::ffi::c_int,
    );
    static mut overlaplen: ::core::ffi::c_int;
    static mut ins_size_var: ::core::ffi::c_int;
    static mut pes: *mut PE_INFO;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut lineLen: ::core::ffi::c_int;
    static mut weakPE: ::core::ffi::c_int;
    static mut newCntCounter: ::core::ffi::c_longlong;
    static mut cntLookupTable: *mut *mut CONNECT;
    static mut cvgAvg: ::core::ffi::c_int;
    static mut orig2new: boolean;
    static mut Insert_size: ::core::ffi::c_int;
    static mut score_mask: ::core::ffi::c_int;
    static mut discardCntCounter: ::core::ffi::c_longlong;
    static mut COMPATIBLE_MODE: ::core::ffi::c_int;
    static mut cvg4SNP: ::core::ffi::c_float;
    static mut num_trace: ::core::ffi::c_int;
    static mut found_routes: *mut *mut ::core::ffi::c_uint;
    static mut so_far: *mut ::core::ffi::c_uint;
    static mut max_n_routes: ::core::ffi::c_int;
    static mut known_genome_size: ::core::ffi::c_long;
    static mut ins_var_idx: ::core::ffi::c_float;
    fn newFibHeap() -> *mut FibHeap;
    fn insertNodeIntoHeap(
        heap: *mut FibHeap,
        key: Coordinate,
        node: ::core::ffi::c_uint,
    ) -> *mut FibHeapNode;
    fn removeNextNodeFromHeap(heap: *mut FibHeap) -> ::core::ffi::c_uint;
    fn destroyHeap(heap: *mut FibHeap);
    fn IsHeapEmpty(heap: *mut FibHeap) -> boolean;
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
pub type boolean = ::core::ffi::c_char;
pub type Coordinate = ::core::ffi::c_longlong;
pub type FibHeap = fibheap;
pub type FibHeapNode = fibheap_el;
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
pub type voidp = *mut ::core::ffi::c_void;
pub type gzFile = voidp;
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
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct ctg4heap {
    pub ctgID: ::core::ffi::c_uint,
    pub dis: ::core::ffi::c_int,
    #[bitfield(name = "ds_shut4dheap", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "us_shut4dheap", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    #[bitfield(name = "ds_shut4uheap", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    #[bitfield(name = "us_shut4uheap", ty = "::core::ffi::c_uchar", bits = "3..=3")]
    pub ds_shut4dheap_us_shut4dheap_ds_shut4uheap_us_shut4uheap: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 3],
}
pub type CTGinHEAP = ctg4heap;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pe_info {
    pub insertS: ::core::ffi::c_int,
    pub PE_bound: ::core::ffi::c_longlong,
    pub rank: ::core::ffi::c_int,
    pub pair_num_cut: ::core::ffi::c_int,
}
pub type PE_INFO = pe_info;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const MAXCinBetween: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const MaxNodeInSub: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
pub const GapLowerBound: ::core::ffi::c_int = -(2000 as ::core::ffi::c_int);
pub const MaxCntNode: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
static mut bySmall: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
static mut OverlapPercent: ::core::ffi::c_double = 0.05f64;
static mut ConflPercent: ::core::ffi::c_double = 0.05f64;
static mut MinWeakCut: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
static mut gapCounter: ::core::ffi::c_int = 0;
static mut orienCounter: ::core::ffi::c_int = 0;
static mut orienCounter2: ::core::ffi::c_int = 0;
static mut throughCounter: ::core::ffi::c_int = 0;
static mut snp_fp: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
static mut solidArray: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
static mut tempArray: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
static mut solidCounter: ::core::ffi::c_int = 0;
static mut ctg4heapArray: [CTGinHEAP; 10001] = [ctg4heap {
    ctgID: 0,
    dis: 0,
    ds_shut4dheap_us_shut4dheap_ds_shut4uheap_us_shut4uheap: [0; 1],
    c2rust_padding: [0; 3],
}; 10001];
static mut nodesInSub: [::core::ffi::c_uint; 10000] = [0; 10000];
static mut nodeDistance: [::core::ffi::c_int; 10000] = [0; 10000];
static mut nodeCounter: ::core::ffi::c_int = 0;
static mut dCntCounter1: ::core::ffi::c_int = 0;
static mut uCntCounter1: ::core::ffi::c_int = 0;
static mut dCntCounter2: ::core::ffi::c_int = 0;
static mut uCntCounter2: ::core::ffi::c_int = 0;
static mut dCntNodeArr1: [::core::ffi::c_uint; 1000] = [0; 1000];
static mut uCntNodeArr1: [::core::ffi::c_uint; 1000] = [0; 1000];
static mut dCntGapArr1: [::core::ffi::c_int; 1000] = [0; 1000];
static mut uCntGapArr1: [::core::ffi::c_int; 1000] = [0; 1000];
static mut dCntNodeArr2: [::core::ffi::c_uint; 1000] = [0; 1000];
static mut uCntNodeArr2: [::core::ffi::c_uint; 1000] = [0; 1000];
static mut dCntGapArr2: [::core::ffi::c_int; 1000] = [0; 1000];
static mut uCntGapArr2: [::core::ffi::c_int; 1000] = [0; 1000];
static mut cntNodeArr: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
static mut cntGapArr: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut nodesInSubInOrder: [::core::ffi::c_uint; 10000] = [0; 10000];
static mut nodeDistanceInOrder: [::core::ffi::c_int; 10000] = [0; 10000];
static mut scaf5: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
static mut scaf3: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
static mut gap5: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
static mut gap3: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
static mut downstreamCTG: [::core::ffi::c_uint; 200] = [0; 200];
static mut upstreamCTG: [::core::ffi::c_uint; 200] = [0; 200];
static mut dsCtgCounter: ::core::ffi::c_int = 0;
static mut usCtgCounter: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn checkFiles4Scaff(
    mut infile: *mut ::core::ffi::c_char,
) -> boolean {
    let mut name: [[::core::ffi::c_char; 256]; 7] = [[0; 256]; 7];
    let mut filesOK: boolean = 1 as boolean;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    sprintf(
        &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.Arc\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    sprintf(
        &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.contig\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    sprintf(
        &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.peGrads\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    sprintf(
        &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.preGraphBasic\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    sprintf(
        &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
            .offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.updated.edge\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    sprintf(
        &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
            .offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.readOnContig.gz\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    while i < 6 as ::core::ffi::c_int {
        filesOK = check_file(
            &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
                .offset(i as isize) as *mut ::core::ffi::c_char,
        );
        if filesOK == 0 {
            fprintf(
                __stderrp,
                b"%s: no such file or empty file!\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 256])
                    .offset(i as isize) as *mut ::core::ffi::c_char,
            );
            return filesOK;
        }
        i += 1;
    }
    fprintf(
        __stderrp,
        b"Files for scaffold construction are OK.\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return filesOK;
}
unsafe extern "C" fn getBindCnt(mut ctg: ::core::ffi::c_uint) -> *mut CONNECT {
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bindCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp3_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count3: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    ite_cnt = (*contig_array.offset(ctg as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if !(*ite_cnt).nextInScaf.is_null() {
            count += 1;
            bindCnt = ite_cnt;
        }
        if (*ite_cnt).prevInScaf() != 0 {
            temp_cnt = ite_cnt;
            count2 += 1;
        }
        if (*ite_cnt).singleInScaf() != 0 {
            temp3_cnt = ite_cnt;
            count3 += 1;
        }
        ite_cnt = (*ite_cnt).next as *mut CONNECT;
    }
    if count == 1 as ::core::ffi::c_int {
        return bindCnt;
    }
    if count == 0 as ::core::ffi::c_int && count2 == 1 as ::core::ffi::c_int {
        return temp_cnt;
    }
    if count == 0 as ::core::ffi::c_int && count2 == 0 as ::core::ffi::c_int
        && count3 == 1 as ::core::ffi::c_int
    {
        return temp3_cnt;
    }
    return ::core::ptr::null_mut::<CONNECT>();
}
unsafe extern "C" fn createAnalogousCnt(
    mut sourceStart: ::core::ffi::c_uint,
    mut originCnt: *mut CONNECT,
    mut gap: ::core::ffi::c_int,
    mut targetStart: ::core::ffi::c_uint,
    mut targetStop: ::core::ffi::c_uint,
) -> boolean {
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut balTargetStart: ::core::ffi::c_uint = getTwinCtg(targetStart);
    let mut balTargetStop: ::core::ffi::c_uint = getTwinCtg(targetStop);
    let mut balSourceStart: ::core::ffi::c_uint = getTwinCtg(sourceStart);
    let mut balSourceStop: ::core::ffi::c_uint = getTwinCtg((*originCnt).contigID);
    let mut change_flag: boolean = 0 as boolean;
    let mut add_weight: ::core::ffi::c_int = (*originCnt).weight as ::core::ffi::c_int;
    if gap < GapLowerBound {
        gapCounter += 1;
        (*originCnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        temp_cnt = getCntBetween(balSourceStop, balSourceStart);
        (*temp_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        return change_flag;
    }
    let mut startLen: ::core::ffi::c_int = (*contig_array.offset(targetStart as isize))
        .length as ::core::ffi::c_int;
    let mut stopLen: ::core::ffi::c_int = (*contig_array.offset(targetStop as isize))
        .length as ::core::ffi::c_int;
    if gap < -overlaplen {
        if (*contig_array.offset(targetStart as isize)).length as ::core::ffi::c_int
            - overlaplen <= -gap
            && (*contig_array.offset(targetStart as isize)).length as ::core::ffi::c_int
                > 5 as ::core::ffi::c_int * overlaplen
        {
            let mut tmp_id: ::core::ffi::c_uint = targetStart;
            targetStart = targetStop;
            targetStop = tmp_id;
            tmp_id = balTargetStart;
            balTargetStart = balTargetStop;
            balTargetStop = tmp_id;
            gap = -gap;
            change_flag = 1 as boolean;
        } else {
            gapCounter += 1;
            return change_flag;
        }
    }
    (*originCnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    temp_cnt = getCntBetween(balSourceStop, balSourceStart);
    (*temp_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    temp_cnt = add1Connect(targetStart, targetStop, gap, add_weight, 1 as boolean);
    if !temp_cnt.is_null() {
        (*temp_cnt).set_inherit(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
    temp_cnt = add1Connect(balTargetStop, balTargetStart, gap, add_weight, 1 as boolean);
    if !temp_cnt.is_null() {
        (*temp_cnt).set_inherit(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
    return change_flag;
}
unsafe extern "C" fn add1LongPEcov(
    mut fromCtg: ::core::ffi::c_uint,
    mut toCtg: ::core::ffi::c_uint,
    mut weight: ::core::ffi::c_int,
) {
    if (*contig_array.offset(fromCtg as isize)).from_vt
        != (*contig_array.offset(toCtg as isize)).from_vt
        || (*contig_array.offset(fromCtg as isize)).to_vt
            != (*contig_array.offset(toCtg as isize)).to_vt
    {
        fprintf(
            __stderrp,
            b"Warning from add1LongPEcov: contig %d and %d not on the same scaffold\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            fromCtg,
            toCtg,
        );
        return;
    }
    if (*contig_array.offset(fromCtg as isize)).indexInScaf as ::core::ffi::c_int
        >= (*contig_array.offset(toCtg as isize)).indexInScaf as ::core::ffi::c_int
    {
        fprintf(
            __stderrp,
            b"Warning from add1LongPEcov: wrong about order between contig %d and %d\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            fromCtg,
            toCtg,
        );
        return;
    }
    let mut bindCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prevCtg: ::core::ffi::c_uint = fromCtg;
    bindCnt = getBindCnt(fromCtg);
    while !bindCnt.is_null() {
        if (*bindCnt).maxGap as ::core::ffi::c_int + weight <= 1000 as ::core::ffi::c_int
        {
            (*bindCnt).maxGap = ((*bindCnt).maxGap as ::core::ffi::c_int + weight)
                as ::core::ffi::c_ushort;
        } else {
            (*bindCnt).maxGap = 1000 as ::core::ffi::c_ushort;
        }
        if fromCtg == 0 as ::core::ffi::c_uint && toCtg == 0 as ::core::ffi::c_uint {
            fprintf(
                __stderrp,
                b"link (%d %d ) covered by link (%d %d), wt %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                prevCtg,
                (*bindCnt).contigID,
                fromCtg,
                toCtg,
                weight,
            );
        }
        if (*bindCnt).contigID == toCtg {
            break;
        }
        prevCtg = (*bindCnt).contigID;
        bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
    }
    let mut bal_fc: ::core::ffi::c_uint = getTwinCtg(fromCtg);
    let mut bal_tc: ::core::ffi::c_uint = getTwinCtg(toCtg);
    bindCnt = getBindCnt(bal_tc);
    prevCtg = bal_tc;
    while !bindCnt.is_null() {
        if (*bindCnt).maxGap as ::core::ffi::c_int + weight <= 1000 as ::core::ffi::c_int
        {
            (*bindCnt).maxGap = ((*bindCnt).maxGap as ::core::ffi::c_int + weight)
                as ::core::ffi::c_ushort;
        } else {
            (*bindCnt).maxGap = 1000 as ::core::ffi::c_ushort;
        }
        if fromCtg == 0 as ::core::ffi::c_uint && toCtg == 0 as ::core::ffi::c_uint {
            fprintf(
                __stderrp,
                b"link (%d %d ) covered by link (%d %d), wt %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                prevCtg,
                (*bindCnt).contigID,
                fromCtg,
                toCtg,
                weight,
            );
        }
        if (*bindCnt).contigID == bal_fc {
            return;
        }
        prevCtg = (*bindCnt).contigID;
        bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
    }
}
unsafe extern "C" fn downSlide() {
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut gap: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bindCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bottomCtg: ::core::ffi::c_uint = 0;
    let mut topCtg: ::core::ffi::c_uint = 0;
    let mut bal_i: ::core::ffi::c_uint = 0;
    let mut targetCtg: ::core::ffi::c_uint = 0;
    let mut bal_target: ::core::ffi::c_uint = 0;
    let mut getThrough: boolean = 0;
    let mut orienConflict: boolean = 0;
    let mut slideLen: ::core::ffi::c_int = 0;
    let mut slideLen2: ::core::ffi::c_int = 0;
    let mut slideexchange1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut slideexchange2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    throughCounter = 0 as ::core::ffi::c_int;
    orienCounter = throughCounter;
    orienCounter2 = 0 as ::core::ffi::c_int;
    let mut slidebreak1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut slidebreak2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut slidebreak: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut recoverCnt: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).downwardConnect.is_null())
        {
            bindCnt = getBindCnt(i);
            if !bindCnt.is_null() {
                bal_i = getTwinCtg(i);
                slideLen = 0 as ::core::ffi::c_int;
                len = slideLen;
                bottomCtg = i;
                while !(*bindCnt).nextInScaf.is_null() {
                    len = (len as ::core::ffi::c_uint)
                        .wrapping_add(
                            ((*bindCnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add(
                                    (*contig_array.offset((*bindCnt).contigID as isize)).length,
                                ),
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    if (*contig_array.offset((*bindCnt).contigID as isize)).mask()
                        as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    {
                        bottomCtg = (*bindCnt).contigID;
                        slideLen = len;
                    }
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                len = (len as ::core::ffi::c_uint)
                    .wrapping_add(
                        ((*bindCnt).gapLen as ::core::ffi::c_uint)
                            .wrapping_add(
                                (*contig_array.offset((*bindCnt).contigID as isize)).length,
                            ),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                if (*contig_array.offset((*bindCnt).contigID as isize)).mask()
                    as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    || bottomCtg == 0 as ::core::ffi::c_uint
                {
                    bottomCtg = (*bindCnt).contigID;
                    slideLen = len;
                }
                ite_cnt = (*contig_array.offset(i as isize)).downwardConnect;
                while !ite_cnt.is_null() {
                    if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
                        || (*ite_cnt).mask() as ::core::ffi::c_int != 0
                        || (*ite_cnt).singleInScaf() as ::core::ffi::c_int != 0
                        || !(*ite_cnt).nextInScaf.is_null()
                        || (*ite_cnt).prevInScaf() as ::core::ffi::c_int != 0
                        || (*ite_cnt).inherit() as ::core::ffi::c_int != 0
                    {
                        ite_cnt = (*ite_cnt).next as *mut CONNECT;
                    } else {
                        targetCtg = (*ite_cnt).contigID;
                        if (*contig_array.offset(i as isize)).from_vt
                            == (*contig_array.offset(targetCtg as isize)).from_vt
                        {
                            if (*contig_array.offset(i as isize)).indexInScaf
                                as ::core::ffi::c_int
                                > (*contig_array.offset(targetCtg as isize)).indexInScaf
                                    as ::core::ffi::c_int
                            {
                                orienCounter += 1;
                            } else {
                                throughCounter += 1;
                            }
                            setConnectDelete(
                                i,
                                (*ite_cnt).contigID,
                                1 as ::core::ffi::c_char,
                                0 as boolean,
                            );
                            ite_cnt = (*ite_cnt).next as *mut CONNECT;
                        } else if ins_var_idx
                            > 0 as ::core::ffi::c_int as ::core::ffi::c_float
                            && slideLen as ::core::ffi::c_float
                                > Insert_size as ::core::ffi::c_float * ins_var_idx
                        {
                            setConnectDelete(
                                i,
                                (*ite_cnt).contigID,
                                1 as ::core::ffi::c_char,
                                0 as boolean,
                            );
                            ite_cnt = (*ite_cnt).next as *mut CONNECT;
                            slidebreak1 += 1;
                        } else {
                            temp_cnt = getBindCnt(targetCtg);
                            orienConflict = 0 as boolean;
                            if !temp_cnt.is_null() {
                                while !(*temp_cnt).nextInScaf.is_null() {
                                    if (*temp_cnt).contigID == i {
                                        orienConflict = 1 as boolean;
                                        fprintf(
                                            __stderrp,
                                            b"Warning from downSlide: still on the same scaff: %d and %d\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            i,
                                            targetCtg,
                                        );
                                        fprintf(
                                            __stderrp,
                                            b"on scaff %d and %d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (*contig_array.offset(i as isize)).from_vt,
                                            (*contig_array.offset(targetCtg as isize)).from_vt,
                                        );
                                        fprintf(
                                            __stderrp,
                                            b"on bal_scaff %d and %d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (*contig_array.offset(bal_target as isize)).to_vt,
                                            (*contig_array.offset(bal_i as isize)).to_vt,
                                        );
                                        break;
                                    } else {
                                        temp_cnt = (*temp_cnt).nextInScaf as *mut CONNECT;
                                    }
                                }
                                if (*temp_cnt).contigID == i {
                                    orienConflict = 1 as boolean;
                                }
                            }
                            if orienConflict != 0 {
                                orienCounter += 1;
                                orienCounter2 += 1;
                                setConnectDelete(
                                    i,
                                    (*ite_cnt).contigID,
                                    1 as ::core::ffi::c_char,
                                    0 as boolean,
                                );
                                ite_cnt = (*ite_cnt).next as *mut CONNECT;
                            } else {
                                bal_target = getTwinCtg(targetCtg);
                                slideLen2 = 0 as ::core::ffi::c_int;
                                if (*contig_array.offset(targetCtg as isize)).mask()
                                    as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                                {
                                    topCtg = bal_target;
                                } else {
                                    topCtg = 0 as ::core::ffi::c_uint;
                                }
                                temp_cnt = getBindCnt(bal_target);
                                len = 0 as ::core::ffi::c_int;
                                getThrough = len as boolean;
                                let mut slidebreak_0: ::core::ffi::c_int = 0
                                    as ::core::ffi::c_int;
                                if !temp_cnt.is_null() {
                                    while !(*temp_cnt).nextInScaf.is_null() {
                                        if (*temp_cnt).contigID == bal_i {
                                            fprintf(
                                                __stderrp,
                                                b"Warning from downSlide: (B) still on the same scaff: %d and %d (%d and %d)\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                i,
                                                targetCtg,
                                                bal_target,
                                                bal_i,
                                            );
                                            fprintf(
                                                __stderrp,
                                                b"on scaff %d and %d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (*contig_array.offset(i as isize)).from_vt,
                                                (*contig_array.offset(targetCtg as isize)).from_vt,
                                            );
                                            fprintf(
                                                __stderrp,
                                                b"on bal_scaff %d and %d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (*contig_array.offset(bal_target as isize)).to_vt,
                                                (*contig_array.offset(bal_i as isize)).to_vt,
                                            );
                                            getThrough = 1 as boolean;
                                            break;
                                        } else {
                                            len = (len as ::core::ffi::c_uint)
                                                .wrapping_add(
                                                    ((*temp_cnt).gapLen as ::core::ffi::c_uint)
                                                        .wrapping_add(
                                                            (*contig_array.offset((*temp_cnt).contigID as isize)).length,
                                                        ),
                                                ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                            if (*contig_array.offset((*temp_cnt).contigID as isize))
                                                .mask() as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                                            {
                                                topCtg = (*temp_cnt).contigID;
                                                slideLen2 = len;
                                            }
                                            if ins_var_idx
                                                > 0 as ::core::ffi::c_int as ::core::ffi::c_float
                                                && len as ::core::ffi::c_float
                                                    > ins_var_idx * Insert_size as ::core::ffi::c_float
                                            {
                                                slidebreak_0 = 1 as ::core::ffi::c_int;
                                                break;
                                            } else {
                                                temp_cnt = (*temp_cnt).nextInScaf as *mut CONNECT;
                                            }
                                        }
                                    }
                                    len = (len as ::core::ffi::c_uint)
                                        .wrapping_add(
                                            ((*temp_cnt).gapLen as ::core::ffi::c_uint)
                                                .wrapping_add(
                                                    (*contig_array.offset((*temp_cnt).contigID as isize)).length,
                                                ),
                                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                    if (*contig_array.offset((*temp_cnt).contigID as isize))
                                        .mask() as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                                        || topCtg == 0 as ::core::ffi::c_uint
                                    {
                                        topCtg = (*temp_cnt).contigID;
                                        slideLen2 = len;
                                    }
                                    if slidebreak_0 == 1 as ::core::ffi::c_int {
                                        setConnectDelete(
                                            i,
                                            (*ite_cnt).contigID,
                                            1 as ::core::ffi::c_char,
                                            0 as boolean,
                                        );
                                        ite_cnt = (*ite_cnt).next as *mut CONNECT;
                                        slidebreak2 += 1;
                                        continue;
                                    } else if (*temp_cnt).contigID == bal_i {
                                        getThrough = 1 as boolean;
                                    } else {
                                        topCtg = getTwinCtg(topCtg);
                                    }
                                } else {
                                    topCtg = targetCtg;
                                }
                                if getThrough != 0 {
                                    throughCounter += 1;
                                    setConnectDelete(
                                        i,
                                        (*ite_cnt).contigID,
                                        1 as ::core::ffi::c_char,
                                        0 as boolean,
                                    );
                                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                                } else {
                                    let mut dh_cnt: *mut CONNECT = ::core::ptr::null_mut::<
                                        CONNECT,
                                    >();
                                    gap = (*ite_cnt).gapLen - slideLen - slideLen2;
                                    dh_cnt = getCntBetween(topCtg, bottomCtg);
                                    if !dh_cnt.is_null()
                                        && (*dh_cnt).weight as ::core::ffi::c_int >= MinWeakCut
                                    {
                                        slideexchange1 += 1;
                                        setConnectDelete(
                                            topCtg,
                                            bottomCtg,
                                            0 as ::core::ffi::c_char,
                                            0 as boolean,
                                        );
                                        setConnectMask(topCtg, bottomCtg, 0 as ::core::ffi::c_char);
                                        ite_cnt = (*ite_cnt).next as *mut CONNECT;
                                    } else {
                                        if bottomCtg != topCtg
                                            && !(i == bottomCtg && targetCtg == topCtg)
                                        {
                                            let mut creat_flag: boolean = createAnalogousCnt(
                                                i,
                                                ite_cnt,
                                                gap,
                                                bottomCtg,
                                                topCtg,
                                            );
                                            if creat_flag != 0 {
                                                slideexchange2 += 1;
                                            }
                                            if (*contig_array.offset(bottomCtg as isize)).mask()
                                                as ::core::ffi::c_int != 0
                                                || (*contig_array.offset(topCtg as isize)).mask()
                                                    as ::core::ffi::c_int != 0
                                            {
                                                fprintf(
                                                    __stderrp,
                                                    b"downSlide to masked contig, bottomCtg %u[mask %d], topCtg %u[mask %d]\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    bottomCtg,
                                                    (*contig_array.offset(bottomCtg as isize)).mask()
                                                        as ::core::ffi::c_int,
                                                    topCtg,
                                                    (*contig_array.offset(topCtg as isize)).mask()
                                                        as ::core::ffi::c_int,
                                                );
                                            }
                                        }
                                        ite_cnt = (*ite_cnt).next as *mut CONNECT;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"Add large insert size PE links: %d orientation-conflict links, %d contigs acrossed by normal links.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        orienCounter,
        throughCounter,
    );
}
unsafe extern "C" fn setNextInScaf(
    mut cnt: *mut CONNECT,
    mut nextCnt: *mut CONNECT,
) -> boolean {
    if cnt.is_null() {
        fprintf(
            __stderrp,
            b"setNextInScaf: empty pointer\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as boolean;
    }
    if nextCnt.is_null() {
        (*cnt).nextInScaf = nextCnt as *mut connection;
        return 1 as boolean;
    }
    if (*cnt).mask() as ::core::ffi::c_int != 0
        || (*cnt).deleted() as ::core::ffi::c_int != 0
    {
        fprintf(
            __stderrp,
            b"setNextInScaf: cnt is masked or deleted\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as boolean;
    }
    if (*nextCnt).deleted() as ::core::ffi::c_int != 0
        || (*nextCnt).mask() as ::core::ffi::c_int != 0
    {
        fprintf(
            __stderrp,
            b"setNextInScaf: nextCnt is masked or deleted\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as boolean;
    }
    (*cnt).nextInScaf = nextCnt as *mut connection;
    return 1 as boolean;
}
unsafe extern "C" fn setPrevInScaf(mut cnt: *mut CONNECT, mut flag: boolean) -> boolean {
    if cnt.is_null() {
        fprintf(
            __stderrp,
            b"setPrevInScaf: empty pointer\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as boolean;
    }
    if flag == 0 {
        (*cnt).set_prevInScaf(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        return 1 as boolean;
    }
    if (*cnt).mask() as ::core::ffi::c_int != 0
        || (*cnt).deleted() as ::core::ffi::c_int != 0
    {
        fprintf(
            __stderrp,
            b"setPrevInScaf: cnt is masked or deleted\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as boolean;
    }
    (*cnt).set_prevInScaf(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    return 1 as boolean;
}
unsafe extern "C" fn substitueUSinScaf(
    mut origin: *mut CONNECT,
    mut from_c_new: ::core::ffi::c_uint,
) {
    if origin.is_null() || (*origin).nextInScaf.is_null() {
        return;
    }
    let mut branch_c: ::core::ffi::c_uint = 0;
    let mut to_c: ::core::ffi::c_uint = 0;
    let mut bal_branch_c: ::core::ffi::c_uint = 0;
    let mut bal_to_c: ::core::ffi::c_uint = 0;
    let mut bal_from_c_new: ::core::ffi::c_uint = getTwinCtg(from_c_new);
    let mut bal_origin: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_nextCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    branch_c = (*origin).contigID;
    to_c = (*(*origin).nextInScaf).contigID;
    bal_branch_c = getTwinCtg(branch_c);
    bal_to_c = getTwinCtg(to_c);
    prevCNT = checkConnect(from_c_new, branch_c);
    bal_nextCNT = checkConnect(bal_to_c, bal_branch_c);
    if bal_nextCNT.is_null() {
        fprintf(
            __stderrp,
            b"substitueUSinScaf: no connect between %d and %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            bal_to_c,
            bal_branch_c,
        );
        return;
    }
    bal_origin = (*bal_nextCNT).nextInScaf as *mut CONNECT;
    bal_prevCNT = checkConnect(bal_branch_c, bal_from_c_new);
    setPrevInScaf((*bal_nextCNT).nextInScaf as *mut CONNECT, 0 as boolean);
    setNextInScaf(prevCNT, (*origin).nextInScaf as *mut CONNECT);
    setNextInScaf(bal_nextCNT, bal_prevCNT);
    setPrevInScaf(bal_prevCNT, 1 as boolean);
    setNextInScaf(origin, ::core::ptr::null_mut::<CONNECT>());
    setPrevInScaf(bal_origin, 0 as boolean);
}
unsafe extern "C" fn substitueDSinScaf(
    mut origin: *mut CONNECT,
    mut branch_c: ::core::ffi::c_uint,
    mut to_c_new: ::core::ffi::c_uint,
) {
    if origin.is_null() || (*origin).prevInScaf() == 0 {
        return;
    }
    let mut to_c: ::core::ffi::c_uint = 0;
    let mut bal_branch_c: ::core::ffi::c_uint = 0;
    let mut bal_to_c: ::core::ffi::c_uint = 0;
    let mut bal_to_c_new: ::core::ffi::c_uint = 0;
    let mut from_c: ::core::ffi::c_uint = 0;
    let mut bal_from_c: ::core::ffi::c_uint = 0;
    let mut bal_origin: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut nextCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_nextCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    to_c = (*origin).contigID;
    bal_branch_c = getTwinCtg(branch_c);
    bal_to_c = getTwinCtg(to_c);
    bal_origin = getCntBetween(bal_to_c, bal_branch_c);
    if bal_origin.is_null() {
        fprintf(
            __stderrp,
            b"substitueDSinScaf: no connect between %d and %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            bal_to_c,
            bal_branch_c,
        );
        return;
    }
    if !(*bal_origin).nextInScaf.is_null() {
        bal_from_c = (*(*bal_origin).nextInScaf).contigID;
    } else {
        fprintf(
            __stderrp,
            b"next null! %d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            bal_to_c,
            bal_branch_c,
        );
        exit(3 as ::core::ffi::c_int);
    }
    bal_from_c = (*(*bal_origin).nextInScaf).contigID;
    from_c = getTwinCtg(bal_from_c);
    bal_to_c_new = getTwinCtg(to_c_new);
    prevCNT = checkConnect(from_c, branch_c);
    nextCNT = checkConnect(branch_c, to_c_new);
    setNextInScaf(prevCNT, nextCNT);
    setPrevInScaf(nextCNT, 1 as boolean);
    bal_nextCNT = checkConnect(bal_to_c_new, bal_branch_c);
    bal_prevCNT = checkConnect(bal_branch_c, bal_from_c);
    setNextInScaf(bal_nextCNT, bal_prevCNT);
    setPrevInScaf(origin, 0 as boolean);
    setNextInScaf(bal_origin, ::core::ptr::null_mut::<CONNECT>());
}
unsafe extern "C" fn validConnect(
    mut ctg: ::core::ffi::c_uint,
    mut preCNT: *mut CONNECT,
) -> ::core::ffi::c_int {
    if !preCNT.is_null() && !(*preCNT).nextInScaf.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*contig_array.offset(ctg as isize)).downwardConnect.is_null() {
        return count;
    }
    cn_temp = (*contig_array.offset(ctg as isize)).downwardConnect;
    while !cn_temp.is_null() {
        if (*cn_temp).deleted() == 0 && (*cn_temp).mask() == 0 {
            count += 1;
        }
        cn_temp = (*cn_temp).next as *mut CONNECT;
    }
    return count;
}
unsafe extern "C" fn getNextContig(
    mut ctg: ::core::ffi::c_uint,
    mut preCNT: *mut CONNECT,
    mut exception: *mut boolean,
) -> *mut CONNECT {
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut retCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut dh_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut valid_in: ::core::ffi::c_int = 0;
    let mut nextCtg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    *exception = 0 as boolean;
    if !preCNT.is_null() && !(*preCNT).nextInScaf.is_null() {
        if (*preCNT).contigID != ctg {
            fprintf(
                __stderrp,
                b"pre cnt does not lead to %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                ctg,
            );
        }
        nextCtg = (*(*preCNT).nextInScaf).contigID;
        cn_temp = getCntBetween(ctg, nextCtg);
        dh_cnt = getCntBetween(getTwinCtg(nextCtg), getTwinCtg(ctg));
        if !cn_temp.is_null()
            && ((*cn_temp).mask() as ::core::ffi::c_int != 0
                || (*cn_temp).deleted() as ::core::ffi::c_int != 0)
        {
            let mut id1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut id2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if !(*dh_cnt).nextInScaf.is_null() {
                id1 = (*(*dh_cnt).nextInScaf).contigID as ::core::ffi::c_int;
                id2 = getTwinCtg((*(*dh_cnt).nextInScaf).contigID) as ::core::ffi::c_int;
            }
            if (*cn_temp).prevInScaf() == 0 {
                fprintf(
                    __stderrp,
                    b"not even has a prevInScaf %d and %d, %d and %d with before %d with twin %d\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    ctg,
                    nextCtg,
                    getTwinCtg(nextCtg),
                    getTwinCtg(ctg),
                    id1,
                    id2,
                );
            }
            cn_temp = getCntBetween(getTwinCtg(nextCtg), getTwinCtg(ctg));
            if (*cn_temp).nextInScaf.is_null() {
                fprintf(
                    __stderrp,
                    b"its twin cnt not  has a nextInScaf\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            fflush(__stdoutp);
            *exception = 1 as boolean;
        } else {
            return (*preCNT).nextInScaf as *mut CONNECT
        }
    }
    bal_ctg = getTwinCtg(ctg);
    valid_in = validConnect(bal_ctg, ::core::ptr::null_mut::<CONNECT>());
    if valid_in > 1 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<CONNECT>();
    }
    if (*contig_array.offset(ctg as isize)).downwardConnect.is_null() {
        return ::core::ptr::null_mut::<CONNECT>();
    }
    cn_temp = (*contig_array.offset(ctg as isize)).downwardConnect;
    while !cn_temp.is_null() {
        if (*cn_temp).mask() as ::core::ffi::c_int != 0
            || (*cn_temp).deleted() as ::core::ffi::c_int != 0
        {
            cn_temp = (*cn_temp).next as *mut CONNECT;
        } else {
            count += 1;
            if count == 1 as ::core::ffi::c_int {
                retCNT = cn_temp;
            } else if count == 2 as ::core::ffi::c_int {
                return ::core::ptr::null_mut::<CONNECT>()
            }
            cn_temp = (*cn_temp).next as *mut CONNECT;
        }
    }
    return retCNT;
}
unsafe extern "C" fn checkConnect(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
) -> *mut CONNECT {
    let mut cn_temp: *mut CONNECT = getCntBetween(from_c, to_c);
    if cn_temp.is_null() {
        return ::core::ptr::null_mut::<CONNECT>();
    }
    if (*cn_temp).mask() == 0 && (*cn_temp).deleted() == 0 {
        return cn_temp;
    }
    return ::core::ptr::null_mut::<CONNECT>();
}
unsafe extern "C" fn setConnectMask(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
    mut mask: ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn_bal: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn_ds: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn_us: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_fc: ::core::ffi::c_uint = getTwinCtg(from_c);
    let mut bal_tc: ::core::ffi::c_uint = getTwinCtg(to_c);
    let mut ctg3: ::core::ffi::c_uint = 0;
    let mut bal_ctg3: ::core::ffi::c_uint = 0;
    cn_temp = getCntBetween(from_c, to_c);
    cn_bal = getCntBetween(bal_tc, bal_fc);
    if cn_temp.is_null() || cn_bal.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    (*cn_temp).set_mask(mask as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*cn_bal).set_mask(mask as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    if mask == 0 {
        return 1 as ::core::ffi::c_int;
    }
    if !(*cn_temp).nextInScaf.is_null() {
        setPrevInScaf((*cn_temp).nextInScaf as *mut CONNECT, 0 as boolean);
        ctg3 = (*(*cn_temp).nextInScaf).contigID;
        setNextInScaf(cn_temp, ::core::ptr::null_mut::<CONNECT>());
        bal_ctg3 = getTwinCtg(ctg3);
        cn_ds = getCntBetween(bal_ctg3, bal_tc);
        setNextInScaf(cn_ds, ::core::ptr::null_mut::<CONNECT>());
        setPrevInScaf(cn_bal, 0 as boolean);
    }
    if !(*cn_bal).nextInScaf.is_null() {
        setPrevInScaf((*cn_bal).nextInScaf as *mut CONNECT, 0 as boolean);
        bal_ctg3 = (*(*cn_bal).nextInScaf).contigID;
        setNextInScaf(cn_bal, ::core::ptr::null_mut::<CONNECT>());
        ctg3 = getTwinCtg(bal_ctg3);
        cn_us = getCntBetween(ctg3, from_c);
        setNextInScaf(cn_us, ::core::ptr::null_mut::<CONNECT>());
        setPrevInScaf(cn_temp, 0 as boolean);
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn setConnectUsed(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
    mut flag: ::core::ffi::c_char,
) -> boolean {
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn_bal: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_fc: ::core::ffi::c_uint = getTwinCtg(from_c);
    let mut bal_tc: ::core::ffi::c_uint = getTwinCtg(to_c);
    cn_temp = getCntBetween(from_c, to_c);
    cn_bal = getCntBetween(bal_tc, bal_fc);
    if cn_temp.is_null() || cn_bal.is_null() {
        return 0 as boolean;
    }
    (*cn_temp).set_used(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*cn_bal).set_used(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    return 1 as boolean;
}
unsafe extern "C" fn setConnectWP(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
    mut flag: ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn_bal: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_fc: ::core::ffi::c_uint = getTwinCtg(from_c);
    let mut bal_tc: ::core::ffi::c_uint = getTwinCtg(to_c);
    cn_temp = getCntBetween(from_c, to_c);
    cn_bal = getCntBetween(bal_tc, bal_fc);
    if cn_temp.is_null() || cn_bal.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    (*cn_temp).set_weakPoint(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*cn_bal).set_weakPoint(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn setConnectDelete(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
    mut flag: ::core::ffi::c_char,
    mut cleanBinding: boolean,
) -> ::core::ffi::c_int {
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn_bal: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_fc: ::core::ffi::c_uint = getTwinCtg(from_c);
    let mut bal_tc: ::core::ffi::c_uint = getTwinCtg(to_c);
    cn_temp = getCntBetween(from_c, to_c);
    cn_bal = getCntBetween(bal_tc, bal_fc);
    if cn_temp.is_null() || cn_bal.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    (*cn_temp).set_deleted(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*cn_bal).set_deleted(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    if flag == 0 {
        return 1 as ::core::ffi::c_int;
    }
    if cleanBinding != 0 {
        (*cn_temp).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        (*cn_temp).nextInScaf = ::core::ptr::null_mut::<connection>();
        (*cn_bal).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        (*cn_bal).nextInScaf = ::core::ptr::null_mut::<connection>();
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn maskContig(mut ctg: ::core::ffi::c_uint, mut flag: boolean) {
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut ctg2: ::core::ffi::c_uint = 0;
    let mut bal_ctg2: ::core::ffi::c_uint = 0;
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    bal_ctg = getTwinCtg(ctg);
    cn_temp = (*contig_array.offset(ctg as isize)).downwardConnect;
    while !cn_temp.is_null() {
        if (*cn_temp).mask() as ::core::ffi::c_int != 0
            || (*cn_temp).prevInScaf() as ::core::ffi::c_int != 0
            || !(*cn_temp).nextInScaf.is_null()
            || (*cn_temp).singleInScaf() as ::core::ffi::c_int != 0
        {
            cn_temp = (*cn_temp).next as *mut CONNECT;
        } else {
            ctg2 = (*cn_temp).contigID;
            setConnectMask(ctg, ctg2, flag as ::core::ffi::c_char);
            cn_temp = (*cn_temp).next as *mut CONNECT;
        }
    }
    cn_temp = (*contig_array.offset(bal_ctg as isize)).downwardConnect;
    while !cn_temp.is_null() {
        if (*cn_temp).mask() as ::core::ffi::c_int != 0
            || (*cn_temp).prevInScaf() as ::core::ffi::c_int != 0
            || !(*cn_temp).nextInScaf.is_null()
            || (*cn_temp).singleInScaf() as ::core::ffi::c_int != 0
        {
            cn_temp = (*cn_temp).next as *mut CONNECT;
        } else {
            bal_ctg2 = (*cn_temp).contigID;
            setConnectMask(bal_ctg, bal_ctg2, flag as ::core::ffi::c_char);
            cn_temp = (*cn_temp).next as *mut CONNECT;
        }
    }
    let ref mut fresh109 = *contig_array.offset(ctg as isize);
    (*fresh109).set_mask(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh110 = *contig_array.offset(bal_ctg as isize);
    (*fresh110).set_mask(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
}
unsafe extern "C" fn maskPuzzle(
    mut num_connect: ::core::ffi::c_int,
    mut contigLen: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut in_num: ::core::ffi::c_int = 0;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut puzzleCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_i: ::core::ffi::c_uint = 0;
    fprintf(
        __stderrp,
        b"Start to mask puzzles.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if contigLen != 0 && (*contig_array.offset(i as isize)).length > contigLen {
            break;
        }
        if !((*contig_array.offset(i as isize)).mask() != 0) {
            bal_i = getTwinCtg(i);
            in_num = validConnect(bal_i, ::core::ptr::null_mut::<CONNECT>());
            out_num = validConnect(i, ::core::ptr::null_mut::<CONNECT>());
            if (in_num > 1 as ::core::ffi::c_int || out_num > 1 as ::core::ffi::c_int)
                && in_num + out_num >= num_connect
            {
                flag += 1;
                maskContig(i, 1 as boolean);
            }
            in_num = validConnect(bal_i, ::core::ptr::null_mut::<CONNECT>());
            out_num = validConnect(i, ::core::ptr::null_mut::<CONNECT>());
            if in_num > 1 as ::core::ffi::c_int || out_num > 1 as ::core::ffi::c_int {
                puzzleCounter += 1;
            }
            if isSmallerThanTwin(i) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b" Masked contigs      %d\n Remained puzzles    %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        flag,
        puzzleCounter,
    );
    return flag;
}
unsafe extern "C" fn deleteWeakCnt(mut cut_off: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut cn_temp1: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut weaks: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        cn_temp1 = (*contig_array.offset(i as isize)).downwardConnect;
        while !cn_temp1.is_null() {
            if (*cn_temp1).mask() == 0 && (*cn_temp1).deleted() == 0
                && (*cn_temp1).nextInScaf.is_null() && (*cn_temp1).singleInScaf() == 0
                && (*cn_temp1).prevInScaf() == 0
            {
                counter += 1;
            }
            if (*cn_temp1).weak() as ::core::ffi::c_int != 0
                && (*cn_temp1).deleted() as ::core::ffi::c_int != 0
                && (*cn_temp1).weight as ::core::ffi::c_int >= cut_off
            {
                (*cn_temp1)
                    .set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                (*cn_temp1).set_weak(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            } else if (*cn_temp1).deleted() == 0
                && (*cn_temp1).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                && ((*cn_temp1).weight as ::core::ffi::c_int) < cut_off
                && (*cn_temp1).nextInScaf.is_null() && (*cn_temp1).prevInScaf() == 0
            {
                (*cn_temp1)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                (*cn_temp1).set_weak(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                if (*cn_temp1).singleInScaf() != 0 {
                    (*cn_temp1)
                        .set_singleInScaf(
                            0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                        );
                }
                if (*cn_temp1).mask() == 0 {
                    weaks += 1;
                }
            }
            cn_temp1 = (*cn_temp1).next as *mut CONNECT;
        }
        i = i.wrapping_add(1);
    }
    if counter > 0 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b" Active connections    %d\n Weak connections      %d\n Weak ratio            %.1f%%\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            counter,
            weaks,
            (weaks as ::core::ffi::c_float / counter as ::core::ffi::c_float
                * 100 as ::core::ffi::c_int as ::core::ffi::c_float)
                as ::core::ffi::c_double,
        );
    }
    checkCircle();
}
unsafe extern "C" fn linearC2C(
    mut starter: ::core::ffi::c_uint,
    mut cnt2c1: *mut CONNECT,
    mut c2: ::core::ffi::c_uint,
    mut min_dis: ::core::ffi::c_int,
    mut max_dis: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut out_num: ::core::ffi::c_int = 0;
    let mut in_num: ::core::ffi::c_int = 0;
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut c1: ::core::ffi::c_uint = 0;
    let mut bal_c1: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_c2: ::core::ffi::c_uint = 0;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut bal_start: ::core::ffi::c_uint = getTwinCtg(starter);
    let mut excep: boolean = 0;
    c1 = (*cnt2c1).contigID;
    if c1 == c2 {
        fprintf(
            __stderrp,
            b"linearC2C: c1(%d) and c2(%d) are the same contig.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            c1,
            c2,
        );
        return -(1 as ::core::ffi::c_int);
    }
    bal_c1 = getTwinCtg(c1);
    dsCtgCounter = 1 as ::core::ffi::c_int;
    usCtgCounter = 0 as ::core::ffi::c_int;
    let fresh138 = dsCtgCounter;
    dsCtgCounter = dsCtgCounter + 1;
    downstreamCTG[fresh138 as usize] = c1;
    bal_c2 = getTwinCtg(c2);
    let fresh139 = usCtgCounter;
    usCtgCounter = usCtgCounter + 1;
    upstreamCTG[fresh139 as usize] = bal_c2;
    prevCNT = cnt2c1;
    cnt = prevCNT;
    loop {
        cnt = getNextContig(c1, prevCNT, &raw mut excep);
        if cnt.is_null() {
            break;
        }
        c1 = (*cnt).contigID;
        len = (len as ::core::ffi::c_uint)
            .wrapping_add(
                ((*cnt).gapLen as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(c1 as isize)).length),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        if c1 == c2 {
            usCtgCounter -= 1;
            return 1 as ::core::ffi::c_int;
        }
        if len > max_dis || c1 == starter || c1 == bal_start {
            return 0 as ::core::ffi::c_int;
        }
        let fresh140 = dsCtgCounter;
        dsCtgCounter = dsCtgCounter + 1;
        downstreamCTG[fresh140 as usize] = c1;
        if dsCtgCounter >= MAXCinBetween {
            fprintf(
                __stderrp,
                b"%d downstream contigs, start at %d, max_dis %d, current dis %d\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                dsCtgCounter,
                starter,
                max_dis,
                len,
            );
            return 0 as ::core::ffi::c_int;
        }
        prevCNT = cnt;
    }
    out_num = validConnect(c1, ::core::ptr::null_mut::<CONNECT>());
    if out_num != 0 {
        return 0 as ::core::ffi::c_int;
    }
    prevCNT = ::core::ptr::null_mut::<CONNECT>();
    cnt = prevCNT;
    ctg = bal_c2;
    loop {
        cnt = getNextContig(ctg, prevCNT, &raw mut excep);
        if cnt.is_null() {
            break;
        }
        ctg = (*cnt).contigID;
        len = (len as ::core::ffi::c_uint)
            .wrapping_add(
                ((*cnt).gapLen as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(ctg as isize)).length),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        if len > max_dis || ctg == starter || ctg == bal_start {
            return 0 as ::core::ffi::c_int;
        }
        prevCNT = cnt;
        let fresh141 = usCtgCounter;
        usCtgCounter = usCtgCounter + 1;
        upstreamCTG[fresh141 as usize] = ctg;
        if usCtgCounter >= MAXCinBetween {
            fprintf(
                __stderrp,
                b"%d upstream contigs, start at %d, max_dis %d, current dis %d\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                usCtgCounter,
                starter,
                max_dis,
                len,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    if dsCtgCounter + usCtgCounter > MAXCinBetween {
        fprintf(
            __stderrp,
            b"%d downstream and %d upstream contigs.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            dsCtgCounter,
            usCtgCounter,
        );
        return 0 as ::core::ffi::c_int;
    }
    out_num = validConnect(ctg, ::core::ptr::null_mut::<CONNECT>());
    if out_num != 0 {
        return 0 as ::core::ffi::c_int;
    }
    c2 = getTwinCtg(ctg);
    min_dis -= len;
    max_dis -= len;
    if c1 == c2 || c1 == ctg || max_dis < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    usCtgCounter -= 1;
    cn_temp = getCntBetween(c1, c2);
    if !cn_temp.is_null() {
        setConnectMask(c1, c2, 0 as ::core::ffi::c_char);
        setConnectDelete(c1, c2, 0 as ::core::ffi::c_char, 0 as boolean);
        return 1 as ::core::ffi::c_int;
    }
    let mut oldsize: ::core::ffi::c_int = usCtgCounter;
    while !getCntBetween(c2, c1).is_null() && usCtgCounter > 1 as ::core::ffi::c_int {
        usCtgCounter -= 1;
        c2 = getTwinCtg(upstreamCTG[usCtgCounter as usize]);
    }
    if usCtgCounter != oldsize {
        let mut prev_c2: ::core::ffi::c_uint = upstreamCTG[(usCtgCounter
            + 1 as ::core::ffi::c_int) as usize];
        let mut bal_prev_c2: ::core::ffi::c_uint = getTwinCtg(prev_c2);
        setConnectMask(bal_prev_c2, c2, 1 as ::core::ffi::c_char);
        setConnectMask(bal_prev_c2, c2, 0 as ::core::ffi::c_char);
        let mut i: ::core::ffi::c_int = usCtgCounter + 1 as ::core::ffi::c_int;
        while i <= oldsize {
            (*contig_array.offset(upstreamCTG[i as usize] as isize)).from_vt = prev_c2;
            (*contig_array.offset(getTwinCtg(upstreamCTG[i as usize]) as isize)).to_vt = bal_prev_c2;
            i += 1;
        }
        cn_temp = getCntBetween(c1, c2);
        if !cn_temp.is_null() {
            setConnectMask(c1, c2, 0 as ::core::ffi::c_char);
            setConnectDelete(c1, c2, 0 as ::core::ffi::c_char, 0 as boolean);
            return 1 as ::core::ffi::c_int;
        }
    }
    len = if (min_dis + max_dis) / 2 as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
        (min_dis + max_dis) / 2 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    cn_temp = allocateCN(c2, len);
    if !cntLookupTable.is_null() {
        putCnt2LookupTable(c1, cn_temp);
    }
    (*cn_temp).weight = 0 as ::core::ffi::c_uchar;
    (*cn_temp).next = (*contig_array.offset(c1 as isize)).downwardConnect
        as *mut connection;
    let ref mut fresh142 = (*contig_array.offset(c1 as isize)).downwardConnect;
    *fresh142 = cn_temp;
    bal_c1 = getTwinCtg(c1);
    bal_c2 = getTwinCtg(c2);
    cn_temp = allocateCN(bal_c1, len);
    if !cntLookupTable.is_null() {
        putCnt2LookupTable(bal_c2, cn_temp);
    }
    (*cn_temp).weight = 0 as ::core::ffi::c_uchar;
    (*cn_temp).next = (*contig_array.offset(bal_c2 as isize)).downwardConnect
        as *mut connection;
    let ref mut fresh143 = (*contig_array.offset(bal_c2 as isize)).downwardConnect;
    *fresh143 = cn_temp;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn catUsDsContig() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < dsCtgCounter {
        *(darrayPut(solidArray, i as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint) = downstreamCTG[i as usize];
        i += 1;
    }
    i = usCtgCounter;
    while i >= 0 as ::core::ffi::c_int {
        let fresh137 = dsCtgCounter;
        dsCtgCounter = dsCtgCounter + 1;
        *(darrayPut(solidArray, fresh137 as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint) = getTwinCtg(upstreamCTG[i as usize]);
        i -= 1;
    }
    solidCounter = dsCtgCounter;
}
unsafe extern "C" fn consolidate() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut to_ctg: ::core::ffi::c_uint = 0;
    let mut from_ctg: ::core::ffi::c_uint = *(darrayGet(
        solidArray,
        0 as ::core::ffi::c_longlong,
    ) as *mut ::core::ffi::c_uint);
    i = 1 as ::core::ffi::c_int;
    while i < solidCounter {
        to_ctg = *(darrayGet(solidArray, i as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint);
        cnt = checkConnect(from_ctg, to_ctg);
        if cnt.is_null() {
            fprintf(
                __stderrp,
                b"consolidate A: no connect from %d to %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                from_ctg,
                to_ctg,
            );
            j = 0 as ::core::ffi::c_int;
            while j < solidCounter {
                fprintf(
                    __stderrp,
                    b"%d-->\0" as *const u8 as *const ::core::ffi::c_char,
                    *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint),
                );
                j += 1;
            }
            fprintf(__stderrp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            return;
        }
        (*cnt)
            .set_singleInScaf(
                (if solidCounter == 2 as ::core::ffi::c_int {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
            );
        if !prevCNT.is_null() {
            setNextInScaf(prevCNT, cnt);
            setPrevInScaf(cnt, 1 as boolean);
        }
        prevCNT = cnt;
        from_ctg = to_ctg;
        i += 1;
    }
    from_ctg = getTwinCtg(
        *(darrayGet(
            solidArray,
            (solidCounter - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
        ) as *mut ::core::ffi::c_uint),
    );
    prevCNT = ::core::ptr::null_mut::<CONNECT>();
    i = solidCounter - 2 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        to_ctg = getTwinCtg(
            *(darrayGet(solidArray, i as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_uint),
        );
        cnt = checkConnect(from_ctg, to_ctg);
        if cnt.is_null() {
            fprintf(
                __stderrp,
                b"consolidate B: no connect from %d to %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                from_ctg,
                to_ctg,
            );
            return;
        }
        (*cnt)
            .set_singleInScaf(
                (if solidCounter == 2 as ::core::ffi::c_int {
                    1 as ::core::ffi::c_int
                } else {
                    0 as ::core::ffi::c_int
                }) as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
            );
        if !prevCNT.is_null() {
            setNextInScaf(prevCNT, cnt);
            setPrevInScaf(cnt, 1 as boolean);
        }
        prevCNT = cnt;
        from_ctg = to_ctg;
        i -= 1;
    }
}
unsafe extern "C" fn debugging1(
    mut ctg1: ::core::ffi::c_uint,
    mut ctg2: ::core::ffi::c_uint,
) {
    let mut cn1: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    cn1 = getCntBetween(ctg1, ctg2);
    if !cn1.is_null() {
        fprintf(
            __stderrp,
            b"(%d,%d) mask %d deleted %d w %d,singleInScaf %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            ctg1,
            ctg2,
            (*cn1).mask() as ::core::ffi::c_int,
            (*cn1).deleted() as ::core::ffi::c_int,
            (*cn1).weight as ::core::ffi::c_int,
            (*cn1).singleInScaf() as ::core::ffi::c_int,
        );
        if !(*cn1).nextInScaf.is_null() {
            fprintf(
                __stderrp,
                b"%d->%d->%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ctg1,
                ctg2,
                (*(*cn1).nextInScaf).contigID,
            );
        }
        if (*cn1).prevInScaf() != 0 {
            fprintf(
                __stderrp,
                b"*->%d->%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ctg1,
                ctg2,
            );
        } else if (*cn1).nextInScaf.is_null() {
            fprintf(
                __stderrp,
                b"NULL->%d->%d->NULL\n\0" as *const u8 as *const ::core::ffi::c_char,
                ctg1,
                ctg2,
            );
        }
    } else {
        fprintf(
            __stderrp,
            b"%d -X- %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            ctg1,
            ctg2,
        );
    };
}
unsafe extern "C" fn removeTransitive() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut flag: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut in_num: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 0;
    let mut max: ::core::ffi::c_int = 0;
    let mut linear: ::core::ffi::c_int = 0;
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn1: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cn2: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut multi_out: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut single_out: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut two_out: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut may_transitive: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut not_transitive: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cycle_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mask_ctg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut no_out: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    fprintf(
        __stderrp,
        b"Start to remove transitive connection.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    while flag != 0 {
        flag = 0 as ::core::ffi::c_int;
        two_out = 0 as ::core::ffi::c_int;
        not_transitive = 0 as ::core::ffi::c_int;
        may_transitive = 0 as ::core::ffi::c_int;
        cycle_num += 1;
        i = 1 as ::core::ffi::c_uint;
        while i <= num_ctg {
            if (*contig_array.offset(i as isize)).mask() != 0 {
                if cycle_num == 1 as ::core::ffi::c_int {
                    mask_ctg += 1;
                }
            } else {
                out_num = validConnect(i, ::core::ptr::null_mut::<CONNECT>());
                if out_num != 2 as ::core::ffi::c_int {
                    if out_num == 1 as ::core::ffi::c_int
                        && cycle_num == 1 as ::core::ffi::c_int
                    {
                        single_out += 1;
                    }
                    if out_num > 2 as ::core::ffi::c_int
                        && cycle_num == 1 as ::core::ffi::c_int
                    {
                        multi_out += 1;
                    }
                    if out_num == 0 as ::core::ffi::c_int
                        && cycle_num == 1 as ::core::ffi::c_int
                    {
                        no_out += 1;
                    }
                } else {
                    two_out += 1;
                    cn_temp = (*contig_array.offset(i as isize)).downwardConnect;
                    count = 0 as ::core::ffi::c_int;
                    while !cn_temp.is_null() {
                        if (*cn_temp).deleted() as ::core::ffi::c_int != 0
                            || (*cn_temp).mask() as ::core::ffi::c_int != 0
                        {
                            cn_temp = (*cn_temp).next as *mut CONNECT;
                        } else {
                            count += 1;
                            if count == 1 as ::core::ffi::c_int {
                                cn1 = cn_temp;
                            } else {
                                if !(count == 2 as ::core::ffi::c_int) {
                                    break;
                                }
                                cn2 = cn_temp;
                            }
                            cn_temp = (*cn_temp).next as *mut CONNECT;
                        }
                    }
                    if count > 2 as ::core::ffi::c_int {
                        fprintf(
                            __stderrp,
                            b"%d valid connections from ctg %d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            count,
                            i,
                        );
                    } else {
                        if (*cn1).gapLen > (*cn2).gapLen {
                            cn_temp = cn1;
                            cn1 = cn2;
                            cn2 = cn_temp;
                        }
                        if !((*cn1).prevInScaf() as ::core::ffi::c_int != 0
                            && (*cn2).prevInScaf() as ::core::ffi::c_int != 0)
                        {
                            bal_ctg = getTwinCtg((*cn2).contigID);
                            in_num = validConnect(
                                bal_ctg,
                                ::core::ptr::null_mut::<CONNECT>(),
                            );
                            if !(in_num > 2 as ::core::ffi::c_int) {
                                let mut bal_c1: ::core::ffi::c_int = getTwinCtg(
                                    (*cn1).contigID,
                                ) as ::core::ffi::c_int;
                                in_num = validConnect(
                                    bal_c1 as ::core::ffi::c_uint,
                                    ::core::ptr::null_mut::<CONNECT>(),
                                );
                                if !(in_num > 1 as ::core::ffi::c_int) {
                                    min = (((*cn2).gapLen - (*cn1).gapLen)
                                        as ::core::ffi::c_uint)
                                        .wrapping_sub(
                                            (*contig_array.offset((*cn1).contigID as isize)).length,
                                        )
                                        .wrapping_sub(
                                            (ins_size_var / 2 as ::core::ffi::c_int)
                                                as ::core::ffi::c_uint,
                                        ) as ::core::ffi::c_int;
                                    max = (((*cn2).gapLen - (*cn1).gapLen)
                                        as ::core::ffi::c_uint)
                                        .wrapping_sub(
                                            (*contig_array.offset((*cn1).contigID as isize)).length,
                                        )
                                        .wrapping_add(
                                            (ins_size_var / 2 as ::core::ffi::c_int)
                                                as ::core::ffi::c_uint,
                                        ) as ::core::ffi::c_int;
                                    if !(max < 0 as ::core::ffi::c_int) {
                                        may_transitive += 1;
                                        setConnectDelete(
                                            i,
                                            (*cn2).contigID,
                                            1 as ::core::ffi::c_char,
                                            0 as boolean,
                                        );
                                        let mut oldc2: ::core::ffi::c_int = (*cn2).contigID
                                            as ::core::ffi::c_int;
                                        linear = linearC2C(i, cn1, (*cn2).contigID, min, max);
                                        if linear != 1 as ::core::ffi::c_int {
                                            not_transitive += 1;
                                            setConnectDelete(
                                                i,
                                                (*cn2).contigID,
                                                0 as ::core::ffi::c_char,
                                                0 as boolean,
                                            );
                                        } else {
                                            downstreamCTG[0 as ::core::ffi::c_int as usize] = i;
                                            catUsDsContig();
                                            if !(checkSimple(solidArray, solidCounter) == 0) {
                                                cn1 = getCntBetween(
                                                    *(darrayGet(
                                                        solidArray,
                                                        (solidCounter - 2 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_longlong,
                                                    ) as *mut ::core::ffi::c_uint),
                                                    *(darrayGet(
                                                        solidArray,
                                                        (solidCounter - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_longlong,
                                                    ) as *mut ::core::ffi::c_uint),
                                                );
                                                if !cn1.is_null() && !(*cn1).nextInScaf.is_null()
                                                    && !(*cn2).nextInScaf.is_null()
                                                {
                                                    setConnectDelete(
                                                        i,
                                                        (*cn2).contigID,
                                                        0 as ::core::ffi::c_char,
                                                        0 as boolean,
                                                    );
                                                } else {
                                                    consolidate();
                                                    if (*cn2).prevInScaf() != 0 {
                                                        substitueDSinScaf(
                                                            cn2,
                                                            *(darrayGet(solidArray, 0 as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_uint),
                                                            *(darrayGet(solidArray, 1 as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_uint),
                                                        );
                                                    }
                                                    if !(*cn2).nextInScaf.is_null() {
                                                        substitueUSinScaf(
                                                            cn2,
                                                            *(darrayGet(
                                                                solidArray,
                                                                (solidCounter - 2 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_longlong,
                                                            ) as *mut ::core::ffi::c_uint),
                                                        );
                                                    }
                                                    flag += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        if cycle_num == 1 as ::core::ffi::c_int {
            fprintf(
                __stderrp,
                b"Total contigs                         %u\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                num_ctg,
            );
            fprintf(
                __stderrp,
                b"Masked contigs                        %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                mask_ctg,
            );
            fprintf(
                __stderrp,
                b"Remained contigs                      %u\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                num_ctg.wrapping_sub(mask_ctg as ::core::ffi::c_uint),
            );
            fprintf(
                __stderrp,
                b"None-outgoing-connection contigs      %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                no_out,
            );
            if num_ctg.wrapping_sub(mask_ctg as ::core::ffi::c_uint)
                > 0 as ::core::ffi::c_uint
            {
                fprintf(
                    __stderrp,
                    b" (%1f%%)\0" as *const u8 as *const ::core::ffi::c_char,
                    (no_out as ::core::ffi::c_float
                        / num_ctg.wrapping_sub(mask_ctg as ::core::ffi::c_uint)
                            as ::core::ffi::c_float
                        * 100 as ::core::ffi::c_int as ::core::ffi::c_float)
                        as ::core::ffi::c_double,
                );
            }
            fprintf(
                __stderrp,
                b"\nSingle-outgoing-connection contigs    %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                single_out,
            );
            fprintf(
                __stderrp,
                b"Multi-outgoing-connection contigs     %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                multi_out,
            );
        }
        fprintf(
            __stderrp,
            b"Cycle %d\n Two-outgoing-connection contigs     %d\n Potential transitive connections    %d\n Transitive connections              %d\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            cycle_num,
            two_out,
            may_transitive,
            flag,
        );
        if two_out > 0 as ::core::ffi::c_int {
            fprintf(
                __stderrp,
                b" Transitive ratio                    %.1f%%\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (flag as ::core::ffi::c_float / two_out as ::core::ffi::c_float
                    * 100 as ::core::ffi::c_int as ::core::ffi::c_float)
                    as ::core::ffi::c_double,
            );
        }
        if flag == 0 as ::core::ffi::c_int {
            break;
        }
    }
}
unsafe extern "C" fn debugging() {}
unsafe extern "C" fn simplifyCnt() {
    removeTransitive();
    debugging();
    general_linearization(1 as boolean);
    debugging();
}
unsafe extern "C" fn getIndexInArray(
    mut node: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut index: ::core::ffi::c_int = 0;
    index = 0 as ::core::ffi::c_int;
    while index < nodeCounter {
        if nodesInSub[index as usize] == node {
            return index;
        }
        index += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn putNodeIntoSubgraph(
    mut heap: *mut FibHeap,
    mut distance: ::core::ffi::c_int,
    mut node: ::core::ffi::c_uint,
    mut index: ::core::ffi::c_int,
) -> boolean {
    let mut pos: ::core::ffi::c_int = getIndexInArray(node);
    if pos > 0 as ::core::ffi::c_int {
        return 0 as boolean;
    }
    if index >= MaxNodeInSub {
        return -(1 as ::core::ffi::c_int) as boolean;
    }
    insertNodeIntoHeap(heap, distance as Coordinate, node);
    nodesInSub[index as usize] = node;
    nodeDistance[index as usize] = distance;
    return 1 as boolean;
}
unsafe extern "C" fn putChainIntoSubgraph(
    mut heap: *mut FibHeap,
    mut distance: ::core::ffi::c_int,
    mut node: ::core::ffi::c_uint,
    mut index: *mut ::core::ffi::c_int,
    mut prevC: *mut CONNECT,
) -> boolean {
    let mut ctg: ::core::ffi::c_uint = node;
    let mut nextCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut excep: boolean = 0;
    let mut flag: boolean = 0;
    let mut counter: ::core::ffi::c_int = *index;
    loop {
        nextCnt = getNextContig(ctg, prevC, &raw mut excep);
        if excep as ::core::ffi::c_int != 0 || nextCnt.is_null() {
            *index = counter;
            return 1 as boolean;
        }
        ctg = (*nextCnt).contigID;
        distance = (distance as ::core::ffi::c_uint)
            .wrapping_add(
                ((*nextCnt).gapLen as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(ctg as isize)).length),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        flag = putNodeIntoSubgraph(heap, distance, ctg, counter);
        if (flag as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
            return 0 as boolean;
        }
        if flag as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            counter += 1;
        }
        prevC = nextCnt;
    };
}
unsafe extern "C" fn checkUnique(
    mut node: ::core::ffi::c_uint,
    mut tolerance: ::core::ffi::c_double,
) -> boolean {
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut currNode: ::core::ffi::c_uint = 0;
    let mut distance: ::core::ffi::c_int = 0;
    let mut popCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag: boolean = 0;
    currNode = node;
    let mut heap: *mut FibHeap = newFibHeap();
    putNodeIntoSubgraph(
        heap,
        0 as ::core::ffi::c_int,
        currNode,
        0 as ::core::ffi::c_int,
    );
    nodeCounter = 1 as ::core::ffi::c_int;
    ite_cnt = (*contig_array.offset(currNode as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*ite_cnt).mask() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            currNode = (*ite_cnt).contigID;
            distance = ((*ite_cnt).gapLen as ::core::ffi::c_uint)
                .wrapping_add((*contig_array.offset(currNode as isize)).length)
                as ::core::ffi::c_int;
            flag = putNodeIntoSubgraph(heap, distance, currNode, nodeCounter);
            if (flag as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                destroyHeap(heap);
                return 0 as boolean;
            }
            if flag as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                nodeCounter += 1;
            }
            flag = putChainIntoSubgraph(
                heap,
                distance,
                currNode,
                &raw mut nodeCounter,
                ite_cnt,
            );
            if flag == 0 {
                destroyHeap(heap);
                return 0 as boolean;
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    if nodeCounter <= 2 as ::core::ffi::c_int {
        destroyHeap(heap);
        return 1 as boolean;
    }
    loop {
        currNode = removeNextNodeFromHeap(heap);
        if !(currNode != 0 as ::core::ffi::c_uint) {
            break;
        }
        let fresh144 = popCounter;
        popCounter = popCounter + 1;
        nodesInSubInOrder[fresh144 as usize] = currNode;
    }
    destroyHeap(heap);
    flag = checkOverlapInBetween(tolerance);
    return flag;
}
unsafe extern "C" fn maskRepeat() {
    let mut in_num: ::core::ffi::c_int = 0;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut flagA: ::core::ffi::c_int = 0;
    let mut flagB: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut puzzleCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_i: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).mask() != 0) {
            bal_i = getTwinCtg(i);
            in_num = validConnect(bal_i, ::core::ptr::null_mut::<CONNECT>());
            out_num = validConnect(i, ::core::ptr::null_mut::<CONNECT>());
            if in_num > 1 as ::core::ffi::c_int || out_num > 1 as ::core::ffi::c_int {
                puzzleCounter += 1;
                if (*contig_array.offset(i as isize)).cvg as ::core::ffi::c_int
                    as ::core::ffi::c_double > 1.4f64 * cvgAvg as ::core::ffi::c_double
                {
                    counter += 1;
                    maskContig(i, 1 as boolean);
                    if isSmallerThanTwin(i) != 0 {
                        i = i.wrapping_add(1);
                    }
                } else {
                    if in_num > 1 as ::core::ffi::c_int {
                        flagA = checkUnique(bal_i, OverlapPercent) as ::core::ffi::c_int;
                    } else {
                        flagA = 1 as ::core::ffi::c_int;
                    }
                    if out_num > 1 as ::core::ffi::c_int {
                        flagB = checkUnique(i, OverlapPercent) as ::core::ffi::c_int;
                    } else {
                        flagB = 1 as ::core::ffi::c_int;
                    }
                    if flagA == 0 || flagB == 0 {
                        counter += 1;
                        maskContig(i, 1 as boolean);
                    }
                    if isSmallerThanTwin(i) != 0 {
                        i = i.wrapping_add(1);
                    }
                }
            } else if isSmallerThanTwin(i) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"Mask repeats:\n Puzzles           %d\n Masked contigs    %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        puzzleCounter,
        counter,
    );
}
unsafe extern "C" fn ordering(
    mut deWeak: boolean,
    mut downS: boolean,
    mut nonlinear: boolean,
    mut infile: *mut ::core::ffi::c_char,
) {
    let mut conf0: ::core::ffi::c_int = 0;
    let mut conf1: ::core::ffi::c_int = 0;
    let mut conf2: ::core::ffi::c_int = 0;
    let mut conf3: ::core::ffi::c_int = 0;
    let mut conf4: ::core::ffi::c_int = 0;
    let mut conf5: ::core::ffi::c_int = 0;
    debugging();
    if downS != 0 {
        downSlide();
        debugging();
        if deWeak != 0 {
            deleteWeakCnt(weakPE);
        }
    } else if deWeak != 0 {
        deleteWeakCnt(weakPE);
    }
    debugging();
    simplifyCnt();
    debugging();
    maskRepeat();
    debugging();
    simplifyCnt();
    debugging();
    if nonlinear != 0 {
        fprintf(
            __stderrp,
            b"Non-strict linearization.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        general_linearization(0 as boolean);
    }
    maskPuzzle(2 as ::core::ffi::c_int, 0 as ::core::ffi::c_uint);
    debugging();
    freezing();
    debugging();
}
unsafe extern "C" fn checkOverlapInBetween(
    mut tolerance: ::core::ffi::c_double,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_uint = 0;
    let mut lenSum: ::core::ffi::c_int = 0;
    let mut lenOlp: ::core::ffi::c_int = 0;
    lenOlp = 0 as ::core::ffi::c_int;
    lenSum = lenOlp;
    i = 0 as ::core::ffi::c_int;
    while i < nodeCounter {
        node = nodesInSubInOrder[i as usize];
        lenSum = (lenSum as ::core::ffi::c_uint)
            .wrapping_add((*contig_array.offset(node as isize)).length)
            as ::core::ffi::c_int as ::core::ffi::c_int;
        index = getIndexInArray(node);
        if index < 0 as ::core::ffi::c_int {
            return 0 as boolean;
        }
        nodeDistanceInOrder[i as usize] = nodeDistance[index as usize];
        i += 1;
    }
    if lenSum < 1 as ::core::ffi::c_int {
        return 1 as boolean;
    }
    i = 0 as ::core::ffi::c_int;
    while i < nodeCounter - 1 as ::core::ffi::c_int {
        gap = ((nodeDistanceInOrder[(i + 1 as ::core::ffi::c_int) as usize]
            - nodeDistanceInOrder[i as usize]) as ::core::ffi::c_uint)
            .wrapping_sub(
                (*contig_array
                    .offset(
                        nodesInSubInOrder[(i + 1 as ::core::ffi::c_int) as usize]
                            as isize,
                    ))
                    .length,
            ) as ::core::ffi::c_int;
        if -gap > 0 as ::core::ffi::c_int {
            lenOlp += -gap;
        }
        if lenOlp as ::core::ffi::c_double / lenSum as ::core::ffi::c_double > tolerance
        {
            return 0 as boolean;
        }
        i += 1;
    }
    return 1 as boolean;
}
unsafe extern "C" fn setUsed(
    mut start: ::core::ffi::c_uint,
    mut array: *mut ::core::ffi::c_uint,
    mut max_steps: ::core::ffi::c_int,
    mut flag: boolean,
) -> boolean {
    let mut prevCtg: ::core::ffi::c_uint = start;
    let mut twinA: ::core::ffi::c_uint = 0;
    let mut twinB: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut usedFlag: boolean = 0 as boolean;
    prevCtg = start;
    j = 0 as ::core::ffi::c_int;
    while j < max_steps {
        if *array.offset(j as isize) == 0 as ::core::ffi::c_uint {
            break;
        }
        cnt = getCntBetween(prevCtg, *array.offset(j as isize));
        if cnt.is_null() {
            fprintf(
                __stderrp,
                b"setUsed: no connect between %d and %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                prevCtg,
                *array.offset(j as isize),
            );
            prevCtg = *array.offset(j as isize);
        } else {
            if (*cnt).used() as ::core::ffi::c_int == flag as ::core::ffi::c_int
                || !(*cnt).nextInScaf.is_null()
                || (*cnt).prevInScaf() as ::core::ffi::c_int != 0
                || (*cnt).singleInScaf() as ::core::ffi::c_int != 0
            {
                return 1 as boolean;
            }
            (*cnt).set_checking((*cnt).used() as ::core::ffi::c_uchar);
            twinA = getTwinCtg(prevCtg);
            twinB = getTwinCtg(*array.offset(j as isize));
            cnt = getCntBetween(twinB, twinA);
            if !cnt.is_null() {
                (*cnt).set_checking((*cnt).used() as ::core::ffi::c_uchar);
            }
            prevCtg = *array.offset(j as isize);
        }
        j += 1;
    }
    prevCtg = start;
    j = 0 as ::core::ffi::c_int;
    while j < max_steps {
        if *array.offset(j as isize) == 0 as ::core::ffi::c_uint {
            break;
        }
        cnt = getCntBetween(prevCtg, *array.offset(j as isize));
        if cnt.is_null() {
            prevCtg = *array.offset(j as isize);
        } else if (*cnt).used() as ::core::ffi::c_int == flag as ::core::ffi::c_int {
            usedFlag = 1 as boolean;
            break;
        } else {
            (*cnt).set_used(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            twinA = getTwinCtg(prevCtg);
            twinB = getTwinCtg(*array.offset(j as isize));
            cnt = getCntBetween(twinB, twinA);
            if !cnt.is_null() {
                (*cnt).set_used(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            }
            prevCtg = *array.offset(j as isize);
        }
        j += 1;
    }
    prevCtg = start;
    j = 0 as ::core::ffi::c_int;
    while j < max_steps {
        if *array.offset(j as isize) == 0 as ::core::ffi::c_uint {
            break;
        }
        cnt = getCntBetween(prevCtg, *array.offset(j as isize));
        if cnt.is_null() {
            prevCtg = *array.offset(j as isize);
        } else {
            if usedFlag == 0 {
                (*cnt)
                    .set_mask(
                        (1 as ::core::ffi::c_int - flag as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                    );
            } else {
                (*cnt).set_used((*cnt).checking() as ::core::ffi::c_uchar);
            }
            twinA = getTwinCtg(prevCtg);
            twinB = getTwinCtg(*array.offset(j as isize));
            cnt = getCntBetween(twinB, twinA);
            (*cnt)
                .set_used(
                    (1 as ::core::ffi::c_int - flag as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                );
            if usedFlag == 0 {
                (*cnt)
                    .set_mask(
                        (1 as ::core::ffi::c_int - flag as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                    );
            } else {
                (*cnt).set_used((*cnt).checking() as ::core::ffi::c_uchar);
            }
            prevCtg = *array.offset(j as isize);
        }
        j += 1;
    }
    return usedFlag;
}
#[no_mangle]
pub unsafe extern "C" fn score_pass(
    mut array: *mut DARRAY,
    mut Counter: ::core::ffi::c_int,
    mut beforep: ::core::ffi::c_int,
    mut afterp: ::core::ffi::c_int,
    mut id: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut outnum: ::core::ffi::c_int = allConnect(
        id as ::core::ffi::c_uint,
        ::core::ptr::null_mut::<CONNECT>(),
    );
    let mut innum: ::core::ffi::c_int = allConnect(
        getTwinCtg(id as ::core::ffi::c_uint),
        ::core::ptr::null_mut::<CONNECT>(),
    );
    let mut start: ::core::ffi::c_int = if beforep - 2 as ::core::ffi::c_int * innum
        > 0 as ::core::ffi::c_int
    {
        beforep - 2 as ::core::ffi::c_int * innum
    } else {
        0 as ::core::ffi::c_int
    };
    let mut end: ::core::ffi::c_int = if afterp + 2 as ::core::ffi::c_int * outnum
        < Counter
    {
        afterp + 2 as ::core::ffi::c_int * outnum
    } else {
        Counter
    };
    let mut i: ::core::ffi::c_int = 0;
    let mut inc: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut outc: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut dh_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    i = start;
    while i < end {
        if i < beforep {
            dh_cnt = getCntBetween(
                *(darrayGet(array, i as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint),
                id as ::core::ffi::c_uint,
            );
            if !dh_cnt.is_null() {
                inc += 1;
            }
        }
        if i > afterp {
            dh_cnt = getCntBetween(
                id as ::core::ffi::c_uint,
                *(darrayGet(array, i as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint),
            );
            if !dh_cnt.is_null() {
                outc += 1;
            }
        }
        i += 1;
    }
    if inc == innum || outc == outnum {
        return 1 as ::core::ffi::c_int;
    }
    if inc == 1 as ::core::ffi::c_int && innum > 2 as ::core::ffi::c_int
        || outc == 1 as ::core::ffi::c_int && outnum > 2 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut score: ::core::ffi::c_int = ((inc * outc) as ::core::ffi::c_double
        / (innum * outnum) as ::core::ffi::c_double
        * 100 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    if score > 30 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn recoverMask() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut start: ::core::ffi::c_uint = 0;
    let mut finish: ::core::ffi::c_uint = 0;
    let mut num3: ::core::ffi::c_int = 0;
    let mut num5: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut bindCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut min: ::core::ffi::c_int = 0;
    let mut max: ::core::ffi::c_int = 0;
    let mut max_steps: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
    let mut num_route: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut tempCounter: ::core::ffi::c_int = 0;
    let mut recoverCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut multiUSE: boolean = 0;
    let mut change: boolean = 0;
    let mut stat: [::core::ffi::c_int; 7] = [
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ];
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let ref mut fresh73 = *contig_array.offset(i as isize);
        (*fresh73).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i = i.wrapping_add(1);
    }
    so_far = ckalloc(
        (max_n_routes as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    found_routes = ckalloc(
        (max_n_routes as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_int;
    while j < max_n_routes {
        let ref mut fresh74 = *found_routes.offset(j as isize);
        *fresh74 = ckalloc(
            (max_steps as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_uint;
        j += 1;
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).downwardConnect.is_null())
        {
            bindCnt = getBindCnt(i);
            if !bindCnt.is_null() {
                num3 = 0 as ::core::ffi::c_int;
                num5 = num3;
                ctg = i;
                let fresh75 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5, fresh75 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh76 = *contig_array.offset(i as isize);
                (*fresh76).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh77 = *contig_array.offset(getTwinCtg(i) as isize);
                (*fresh77).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                while !bindCnt.is_null() {
                    if (*bindCnt).used() != 0 {
                        break;
                    }
                    setConnectUsed(ctg, (*bindCnt).contigID, 1 as ::core::ffi::c_char);
                    ctg = (*bindCnt).contigID;
                    let fresh78 = num5;
                    num5 = num5 + 1;
                    *(darrayPut(scaf5, fresh78 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = ctg;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh79 = *contig_array.offset(ctg as isize);
                    (*fresh79)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh80 = *contig_array.offset(bal_ctg as isize);
                    (*fresh80)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                ctg = getTwinCtg(i);
                bindCnt = getBindCnt(ctg);
                while !bindCnt.is_null() {
                    if (*bindCnt).used() != 0 {
                        break;
                    }
                    setConnectUsed(ctg, (*bindCnt).contigID, 1 as ::core::ffi::c_char);
                    ctg = (*bindCnt).contigID;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh81 = *contig_array.offset(ctg as isize);
                    (*fresh81)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh82 = *contig_array.offset(bal_ctg as isize);
                    (*fresh82)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let fresh83 = num3;
                    num3 = num3 + 1;
                    *(darrayPut(scaf3, fresh83 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = bal_ctg;
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                if !(num5 + num3 < 2 as ::core::ffi::c_int) {
                    solidCounter = 0 as ::core::ffi::c_int;
                    tempCounter = solidCounter;
                    j = num3 - 1 as ::core::ffi::c_int;
                    while j >= 0 as ::core::ffi::c_int {
                        let fresh84 = tempCounter;
                        tempCounter = tempCounter + 1;
                        *(darrayPut(tempArray, fresh84 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = *(darrayGet(
                            scaf3,
                            j as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_uint);
                        j -= 1;
                    }
                    j = 0 as ::core::ffi::c_int;
                    while j < num5 {
                        let fresh85 = tempCounter;
                        tempCounter = tempCounter + 1;
                        *(darrayPut(tempArray, fresh85 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = *(darrayGet(
                            scaf5,
                            j as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_uint);
                        j += 1;
                    }
                    change = 0 as boolean;
                    let mut current_block_117: u64;
                    t = 0 as ::core::ffi::c_int;
                    while t < tempCounter - 1 as ::core::ffi::c_int {
                        let fresh86 = solidCounter;
                        solidCounter = solidCounter + 1;
                        *(darrayPut(solidArray, fresh86 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = *(darrayGet(
                            tempArray,
                            t as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_uint);
                        start = *(darrayGet(tempArray, t as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint);
                        finish = *(darrayGet(
                            tempArray,
                            (t + 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_uint);
                        num_trace = 0 as ::core::ffi::c_int;
                        num_route = num_trace;
                        cnt = checkConnect(start, finish);
                        if cnt.is_null() {
                            fprintf(
                                __stderrp,
                                b"Warning from recoverMask: no connection (%d %d), start at %d\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                start,
                                finish,
                                i,
                            );
                            cnt = getCntBetween(start, finish);
                            if !cnt.is_null() {
                                debugging1(start, finish);
                            }
                        } else {
                            length = ((*cnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add(
                                    (*contig_array.offset(finish as isize)).length,
                                ) as ::core::ffi::c_int;
                            min = (length as ::core::ffi::c_double
                                - 1.5f64 * ins_size_var as ::core::ffi::c_double)
                                as ::core::ffi::c_int;
                            max = (length as ::core::ffi::c_double
                                + 1.5f64 * ins_size_var as ::core::ffi::c_double)
                                as ::core::ffi::c_int;
                            traceAlongMaskedCnt(
                                finish,
                                start,
                                max_steps,
                                min,
                                max,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                &raw mut num_route,
                            );
                            if finish == start {
                                j = 0 as ::core::ffi::c_int;
                                while j < tempCounter {
                                    fprintf(
                                        __stderrp,
                                        b"->%d\0" as *const u8 as *const ::core::ffi::c_char,
                                        *(darrayGet(tempArray, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_uint),
                                    );
                                    j += 1;
                                }
                                fprintf(
                                    __stderrp,
                                    b": start at %d\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    i,
                                );
                            }
                            if num_route == 1 as ::core::ffi::c_int {
                                j = 0 as ::core::ffi::c_int;
                                while j < max_steps {
                                    if *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize) == 0 as ::core::ffi::c_uint
                                    {
                                        break;
                                    }
                                    j += 1;
                                }
                                if !(j < 1 as ::core::ffi::c_int) {
                                    multiUSE = setUsed(
                                        start,
                                        *found_routes.offset(0 as ::core::ffi::c_int as isize),
                                        max_steps,
                                        1 as boolean,
                                    );
                                    if !(multiUSE != 0) {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < max_steps {
                                            if j + 1 as ::core::ffi::c_int == max_steps
                                                || *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((j + 1 as ::core::ffi::c_int) as isize)
                                                    == 0 as ::core::ffi::c_uint
                                            {
                                                break;
                                            }
                                            let fresh87 = solidCounter;
                                            solidCounter = solidCounter + 1;
                                            *(darrayPut(solidArray, fresh87 as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint) = *(*found_routes
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(j as isize);
                                            let ref mut fresh88 = *contig_array
                                                .offset(
                                                    *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(j as isize) as isize,
                                                );
                                            (*fresh88)
                                                .set_flag(
                                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            let ref mut fresh89 = *contig_array
                                                .offset(
                                                    getTwinCtg(
                                                        *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize),
                                                    ) as isize,
                                                );
                                            (*fresh89)
                                                .set_flag(
                                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            j += 1;
                                        }
                                        recoverCounter += j;
                                        setConnectDelete(
                                            start,
                                            finish,
                                            1 as ::core::ffi::c_char,
                                            1 as boolean,
                                        );
                                        change = 1 as boolean;
                                        stat[0 as ::core::ffi::c_int as usize] += 1;
                                    }
                                }
                            } else if num_route > 1 as ::core::ffi::c_int {
                                let mut k: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut num: ::core::ffi::c_int = 0;
                                let mut longest: ::core::ffi::c_int = 0
                                    as ::core::ffi::c_int;
                                let mut longestid: ::core::ffi::c_int = 0
                                    as ::core::ffi::c_int;
                                let mut merg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                let mut quality: ::core::ffi::c_int = 0
                                    as ::core::ffi::c_int;
                                k = 0 as ::core::ffi::c_int;
                                while k < num_route {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < max_steps {
                                        if j + 1 as ::core::ffi::c_int == max_steps
                                            || *(*found_routes.offset(k as isize))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize)
                                                == 0 as ::core::ffi::c_uint
                                        {
                                            if j > longest {
                                                longest = j;
                                                longestid = k;
                                            }
                                            break;
                                        } else {
                                            j += 1;
                                        }
                                    }
                                    k += 1;
                                }
                                stat[1 as ::core::ffi::c_int as usize] += 1;
                                if longest == 1 as ::core::ffi::c_int {
                                    stat[2 as ::core::ffi::c_int as usize] += 1;
                                    k = 0 as ::core::ffi::c_int;
                                    while k < num_route {
                                        if score_pass(
                                            tempArray,
                                            tempCounter,
                                            t,
                                            t + 1 as ::core::ffi::c_int,
                                            *(*found_routes.offset(k as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as ::core::ffi::c_int,
                                        ) != 0
                                        {
                                            longestid = k;
                                            quality = 1 as ::core::ffi::c_int;
                                            stat[3 as ::core::ffi::c_int as usize] += 1;
                                            break;
                                        } else {
                                            k += 1;
                                        }
                                    }
                                    if quality == 0 as ::core::ffi::c_int {
                                        current_block_117 = 3938820862080741272;
                                    } else {
                                        current_block_117 = 3951782611973701285;
                                    }
                                } else {
                                    stat[4 as ::core::ffi::c_int as usize] += 1;
                                    k = 0 as ::core::ffi::c_int;
                                    while k < num_route {
                                        if !(k == longestid) {
                                            let mut merg_num: ::core::ffi::c_int = 0
                                                as ::core::ffi::c_int;
                                            let mut total: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                            j = 0 as ::core::ffi::c_int;
                                            while j < max_steps {
                                                if j + 1 as ::core::ffi::c_int == max_steps
                                                    || *(*found_routes.offset(k as isize))
                                                        .offset((j + 1 as ::core::ffi::c_int) as isize)
                                                        == 0 as ::core::ffi::c_uint
                                                {
                                                    total = j;
                                                    break;
                                                } else {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < longest {
                                                        if *(*found_routes.offset(k as isize)).offset(j as isize)
                                                            == *(*found_routes.offset(longestid as isize))
                                                                .offset(l as isize)
                                                        {
                                                            merg_num += 1;
                                                            break;
                                                        } else {
                                                            l += 1;
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            if merg_num == total {
                                                merg += 1;
                                            }
                                        }
                                        k += 1;
                                    }
                                    current_block_117 = 3951782611973701285;
                                }
                                match current_block_117 {
                                    3938820862080741272 => {}
                                    _ => {
                                        if merg == num_route - 1 as ::core::ffi::c_int
                                            || quality == 1 as ::core::ffi::c_int || merg >= longest
                                        {
                                            multiUSE = setUsed(
                                                start,
                                                *found_routes.offset(longestid as isize),
                                                max_steps,
                                                1 as boolean,
                                            );
                                            if !(multiUSE != 0) {
                                                stat[5 as ::core::ffi::c_int as usize] += 1;
                                                j = 0 as ::core::ffi::c_int;
                                                while j < longest {
                                                    let fresh90 = solidCounter;
                                                    solidCounter = solidCounter + 1;
                                                    *(darrayPut(solidArray, fresh90 as ::core::ffi::c_longlong)
                                                        as *mut ::core::ffi::c_uint) = *(*found_routes
                                                        .offset(longestid as isize))
                                                        .offset(j as isize);
                                                    let ref mut fresh91 = *contig_array
                                                        .offset(
                                                            *(*found_routes.offset(longestid as isize))
                                                                .offset(j as isize) as isize,
                                                        );
                                                    (*fresh91)
                                                        .set_flag(
                                                            1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                        );
                                                    let ref mut fresh92 = *contig_array
                                                        .offset(
                                                            getTwinCtg(
                                                                *(*found_routes.offset(longestid as isize))
                                                                    .offset(j as isize),
                                                            ) as isize,
                                                        );
                                                    (*fresh92)
                                                        .set_flag(
                                                            1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                        );
                                                    j += 1;
                                                }
                                                stat[6 as ::core::ffi::c_int as usize] += j;
                                                recoverCounter += j;
                                                setConnectDelete(
                                                    start,
                                                    finish,
                                                    1 as ::core::ffi::c_char,
                                                    1 as boolean,
                                                );
                                                change = 1 as boolean;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        t += 1;
                    }
                    let fresh93 = solidCounter;
                    solidCounter = solidCounter + 1;
                    *(darrayPut(solidArray, fresh93 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = *(darrayGet(
                        tempArray,
                        (tempCounter - 1 as ::core::ffi::c_int)
                            as ::core::ffi::c_longlong,
                    ) as *mut ::core::ffi::c_uint);
                    if change != 0 {
                        consolidate();
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"\nRecover contigs.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b" Total recovered contigs    %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        recoverCounter,
    );
    fprintf(
        __stderrp,
        b" Single-route cases         %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        stat[0 as ::core::ffi::c_int as usize],
    );
    fprintf(
        __stderrp,
        b" Multi-route cases          %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        stat[1 as ::core::ffi::c_int as usize],
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        cnt = (*contig_array.offset(i as isize)).downwardConnect;
        while !cnt.is_null() {
            (*cnt).set_used(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*cnt).set_checking(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            cnt = (*cnt).next as *mut CONNECT;
        }
        i = i.wrapping_add(1);
    }
    j = 0 as ::core::ffi::c_int;
    while j < max_n_routes {
        free(*found_routes.offset(j as isize) as *mut ::core::ffi::c_void);
        j += 1;
    }
    free(found_routes as *mut ::core::ffi::c_void);
    free(so_far as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn unBindLink(
    mut CB: ::core::ffi::c_uint,
    mut CC: ::core::ffi::c_uint,
) {
    let mut cnt1: *mut CONNECT = getCntBetween(CB, CC);
    if cnt1.is_null() {
        return;
    }
    if (*cnt1).singleInScaf() != 0 {
        (*cnt1).set_singleInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
    let mut cnt2: *mut CONNECT = getCntBetween(getTwinCtg(CC), getTwinCtg(CB));
    if cnt2.is_null() {
        return;
    }
    if (*cnt2).singleInScaf() != 0 {
        (*cnt2).set_singleInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
    if !(*cnt1).nextInScaf.is_null() {
        let mut CD: ::core::ffi::c_uint = (*(*cnt1).nextInScaf).contigID;
        (*(*cnt1).nextInScaf)
            .set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        (*cnt1).nextInScaf = ::core::ptr::null_mut::<connection>();
        let mut cnt3: *mut CONNECT = getCntBetween(getTwinCtg(CD), getTwinCtg(CC));
        if !cnt3.is_null() {
            (*cnt3).nextInScaf = ::core::ptr::null_mut::<connection>();
        }
        (*cnt2).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
    if !(*cnt2).nextInScaf.is_null() {
        let mut bal_CA: ::core::ffi::c_uint = (*(*cnt2).nextInScaf).contigID;
        (*(*cnt2).nextInScaf)
            .set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        (*cnt2).nextInScaf = ::core::ptr::null_mut::<connection>();
        let mut cnt4: *mut CONNECT = getCntBetween(getTwinCtg(bal_CA), CB);
        if !cnt4.is_null() {
            (*cnt4).nextInScaf = ::core::ptr::null_mut::<connection>();
        }
        (*cnt1).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
}
unsafe extern "C" fn freezing() {
    let mut num5: ::core::ffi::c_int = 0;
    let mut num3: ::core::ffi::c_int = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut nextCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut excep: boolean = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let ref mut fresh94 = *contig_array.offset(i as isize);
        (*fresh94).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        (*contig_array.offset(i as isize)).from_vt = 0 as ::core::ffi::c_uint;
        (*contig_array.offset(i as isize)).to_vt = 0 as ::core::ffi::c_uint;
        cnt = (*contig_array.offset(i as isize)).downwardConnect;
        while !cnt.is_null() {
            (*cnt).set_used(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*cnt).set_checking(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*cnt).set_singleInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            cnt = (*cnt).next as *mut CONNECT;
        }
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).mask() as ::core::ffi::c_int != 0)
        {
            if !((*contig_array.offset(i as isize)).downwardConnect.is_null()
                || validConnect(i, ::core::ptr::null_mut::<CONNECT>()) == 0)
            {
                num3 = 0 as ::core::ffi::c_int;
                num5 = num3;
                ctg = i;
                let fresh95 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5, fresh95 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh96 = *contig_array.offset(i as isize);
                (*fresh96).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh97 = *contig_array.offset(getTwinCtg(i) as isize);
                (*fresh97).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                prevCNT = ::core::ptr::null_mut::<CONNECT>();
                cnt = getNextContig(ctg, prevCNT, &raw mut excep);
                while !cnt.is_null() {
                    if (*contig_array.offset((*cnt).contigID as isize)).flag() != 0 {
                        unBindLink(ctg, (*cnt).contigID);
                        break;
                    } else {
                        nextCnt = getNextContig((*cnt).contigID, cnt, &raw mut excep);
                        setConnectUsed(ctg, (*cnt).contigID, 1 as ::core::ffi::c_char);
                        ctg = (*cnt).contigID;
                        let fresh98 = num5;
                        num5 = num5 + 1;
                        *(darrayPut(scaf5, fresh98 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = ctg;
                        bal_ctg = getTwinCtg(ctg);
                        let ref mut fresh99 = *contig_array.offset(ctg as isize);
                        (*fresh99)
                            .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                        let ref mut fresh100 = *contig_array.offset(bal_ctg as isize);
                        (*fresh100)
                            .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                        prevCNT = cnt;
                        cnt = nextCnt;
                    }
                }
                ctg = getTwinCtg(i);
                if num5 >= 2 as ::core::ffi::c_int {
                    prevCNT = checkConnect(
                        getTwinCtg(
                            *(darrayGet(scaf5, 1 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint),
                        ),
                        ctg,
                    );
                } else {
                    prevCNT = ::core::ptr::null_mut::<CONNECT>();
                }
                cnt = getNextContig(ctg, prevCNT, &raw mut excep);
                while !cnt.is_null() {
                    if (*contig_array.offset((*cnt).contigID as isize)).flag() != 0 {
                        unBindLink(ctg, (*cnt).contigID);
                        break;
                    } else {
                        nextCnt = getNextContig((*cnt).contigID, cnt, &raw mut excep);
                        setConnectUsed(ctg, (*cnt).contigID, 1 as ::core::ffi::c_char);
                        ctg = (*cnt).contigID;
                        bal_ctg = getTwinCtg(ctg);
                        let ref mut fresh101 = *contig_array.offset(ctg as isize);
                        (*fresh101)
                            .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                        let ref mut fresh102 = *contig_array.offset(bal_ctg as isize);
                        (*fresh102)
                            .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                        let fresh103 = num3;
                        num3 = num3 + 1;
                        *(darrayPut(scaf3, fresh103 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = bal_ctg;
                        prevCNT = cnt;
                        cnt = nextCnt;
                    }
                }
                if !(num5 + num3 < 2 as ::core::ffi::c_int) {
                    solidCounter = 0 as ::core::ffi::c_int;
                    j = num3 - 1 as ::core::ffi::c_int;
                    while j >= 0 as ::core::ffi::c_int {
                        let fresh104 = solidCounter;
                        solidCounter = solidCounter + 1;
                        *(darrayPut(solidArray, fresh104 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = *(darrayGet(
                            scaf3,
                            j as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_uint);
                        j -= 1;
                    }
                    j = 0 as ::core::ffi::c_int;
                    while j < num5 {
                        let fresh105 = solidCounter;
                        solidCounter = solidCounter + 1;
                        *(darrayPut(solidArray, fresh105 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = *(darrayGet(
                            scaf5,
                            j as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_uint);
                        j += 1;
                    }
                    let mut firstCtg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    let mut lastCtg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    let mut firstTwin: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    let mut lastTwin: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    t = 0 as ::core::ffi::c_int;
                    while t < solidCounter {
                        if (*contig_array
                            .offset(
                                *(darrayGet(solidArray, t as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint) as isize,
                            ))
                            .mask() == 0
                        {
                            firstCtg = *(darrayGet(
                                solidArray,
                                t as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            break;
                        } else {
                            t += 1;
                        }
                    }
                    t = solidCounter - 1 as ::core::ffi::c_int;
                    while t >= 0 as ::core::ffi::c_int {
                        if (*contig_array
                            .offset(
                                *(darrayGet(solidArray, t as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint) as isize,
                            ))
                            .mask() == 0
                        {
                            lastCtg = *(darrayGet(
                                solidArray,
                                t as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            break;
                        } else {
                            t -= 1;
                        }
                    }
                    if firstCtg == 0 as ::core::ffi::c_uint
                        || lastCtg == 0 as ::core::ffi::c_uint
                    {
                        fprintf(
                            __stderrp,
                            b"scaffold start at %d, stop at %d, freezing began with %d\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            firstCtg,
                            lastCtg,
                            i,
                        );
                        j = 0 as ::core::ffi::c_int;
                        while j < solidCounter {
                            fprintf(
                                __stderrp,
                                b"->%d(%d %d)\0" as *const u8 as *const ::core::ffi::c_char,
                                *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint),
                                (*contig_array
                                    .offset(
                                        *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_uint) as isize,
                                    ))
                                    .mask() as ::core::ffi::c_int,
                                (*contig_array
                                    .offset(
                                        *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_uint) as isize,
                                    ))
                                    .flag() as ::core::ffi::c_int,
                            );
                            j += 1;
                        }
                        fprintf(
                            __stderrp,
                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                    } else {
                        firstTwin = getTwinCtg(firstCtg);
                        lastTwin = getTwinCtg(lastCtg);
                    }
                    t = 0 as ::core::ffi::c_int;
                    while t < solidCounter {
                        let mut ctg_0: ::core::ffi::c_uint = *(darrayGet(
                            solidArray,
                            t as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_uint);
                        if (*contig_array.offset(ctg_0 as isize)).from_vt
                            > 0 as ::core::ffi::c_uint
                        {
                            let ref mut fresh106 = *contig_array.offset(ctg_0 as isize);
                            (*fresh106)
                                .set_mask(
                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                );
                            let ref mut fresh107 = *contig_array
                                .offset(getTwinCtg(ctg_0) as isize);
                            (*fresh107)
                                .set_mask(
                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                );
                            fprintf(
                                __stderrp,
                                b"Repeat: contig %d (%d) appears more than once\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                ctg_0,
                                getTwinCtg(ctg_0),
                            );
                        } else {
                            (*contig_array.offset(ctg_0 as isize)).from_vt = firstCtg;
                            (*contig_array.offset(ctg_0 as isize)).to_vt = lastCtg;
                            (*contig_array.offset(ctg_0 as isize)).indexInScaf = (t
                                + 1 as ::core::ffi::c_int) as ::core::ffi::c_ushort;
                            (*contig_array.offset(getTwinCtg(ctg_0) as isize)).from_vt = lastTwin;
                            (*contig_array.offset(getTwinCtg(ctg_0) as isize)).to_vt = firstTwin;
                            (*contig_array.offset(getTwinCtg(ctg_0) as isize))
                                .indexInScaf = (solidCounter - t) as ::core::ffi::c_ushort;
                        }
                        t += 1;
                    }
                    consolidate();
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(__stderrp, b"Freezing done.\n\0" as *const u8 as *const ::core::ffi::c_char);
    fflush(__stdoutp);
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if (*contig_array.offset(i as isize)).flag() != 0 {
            let ref mut fresh108 = *contig_array.offset(i as isize);
            (*fresh108).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        }
        if (*contig_array.offset(i as isize)).from_vt == 0 as ::core::ffi::c_uint {
            (*contig_array.offset(i as isize)).from_vt = i;
            (*contig_array.offset(i as isize)).to_vt = i;
        }
        cnt = (*contig_array.offset(i as isize)).downwardConnect;
        while !cnt.is_null() {
            (*cnt).set_used(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*cnt).set_checking(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            cnt = (*cnt).next as *mut CONNECT;
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn output1gap(
    mut fo: *mut FILE,
    mut max_steps: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut seg: ::core::ffi::c_int = 0;
    seg = 0 as ::core::ffi::c_int;
    len = seg;
    i = 0 as ::core::ffi::c_int;
    while i < max_steps - 1 as ::core::ffi::c_int {
        if *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
            .offset((i + 1 as ::core::ffi::c_int) as isize) == 0 as ::core::ffi::c_uint
        {
            break;
        }
        len = (len as ::core::ffi::c_uint)
            .wrapping_add(
                (*contig_array
                    .offset(
                        *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize) as isize,
                    ))
                    .length,
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        seg += 1;
        i += 1;
    }
    fprintf(fo, b"GAP %d %d\0" as *const u8 as *const ::core::ffi::c_char, len, seg);
    i = 0 as ::core::ffi::c_int;
    while i < max_steps - 1 as ::core::ffi::c_int {
        if *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
            .offset((i + 1 as ::core::ffi::c_int) as isize) == 0 as ::core::ffi::c_uint
        {
            break;
        }
        fprintf(
            fo,
            b" %d\0" as *const u8 as *const ::core::ffi::c_char,
            *(*found_routes.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
        );
        i += 1;
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
static mut weakCounter: ::core::ffi::c_int = 0;
unsafe extern "C" fn printCnts(
    mut fp: *mut FILE,
    mut ctg: ::core::ffi::c_uint,
) -> boolean {
    let mut cnt: *mut CONNECT = (*contig_array.offset(ctg as isize)).downwardConnect;
    let mut flag: boolean = 0 as boolean;
    let mut ret: boolean = 0 as boolean;
    let mut bal_ctg: ::core::ffi::c_uint = getTwinCtg(ctg);
    let mut linkCtg: ::core::ffi::c_uint = 0;
    if isSameAsTwin(ctg) != 0 {
        return ret;
    }
    let mut bindCnt: *mut CONNECT = getBindCnt(ctg);
    if !bindCnt.is_null() && (*bindCnt).bySmall() as ::core::ffi::c_int != 0
        && (*bindCnt).weakPoint() as ::core::ffi::c_int != 0
    {
        weakCounter += 1;
        fprintf(fp, b"\tWP\0" as *const u8 as *const ::core::ffi::c_char);
        ret = 1 as boolean;
    }
    while !cnt.is_null() {
        if (*cnt).weight as ::core::ffi::c_int != 0 && (*cnt).inherit() == 0 {
            if flag == 0 {
                flag = 1 as boolean;
                fprintf(fp, b"\t#DOWN \0" as *const u8 as *const ::core::ffi::c_char);
            }
            linkCtg = (*cnt).contigID;
            if isLargerThanTwin(linkCtg) != 0 {
                linkCtg = getTwinCtg(linkCtg);
            }
            fprintf(
                fp,
                b"%d:%d:%d \0" as *const u8 as *const ::core::ffi::c_char,
                *index_array.offset(linkCtg as isize),
                (*cnt).weight as ::core::ffi::c_int,
                (*cnt).gapLen,
            );
        }
        cnt = (*cnt).next as *mut CONNECT;
    }
    flag = 0 as boolean;
    cnt = (*contig_array.offset(bal_ctg as isize)).downwardConnect;
    while !cnt.is_null() {
        if (*cnt).weight as ::core::ffi::c_int != 0 && (*cnt).inherit() == 0 {
            if flag == 0 {
                flag = 1 as boolean;
                fprintf(fp, b"\t#UP \0" as *const u8 as *const ::core::ffi::c_char);
            }
            linkCtg = (*cnt).contigID;
            if isLargerThanTwin(linkCtg) != 0 {
                linkCtg = getTwinCtg(linkCtg);
            }
            fprintf(
                fp,
                b"%d:%d:%d \0" as *const u8 as *const ::core::ffi::c_char,
                *index_array.offset(linkCtg as isize),
                (*cnt).weight as ::core::ffi::c_int,
                (*cnt).gapLen,
            );
        }
        cnt = (*cnt).next as *mut CONNECT;
    }
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn ScafStat(
    mut len_cut: ::core::ffi::c_int,
    mut graphfile: *mut ::core::ffi::c_char,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    sprintf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%s.scafSeq\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut line as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%s.contig\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp2 = ckopen(
        &raw mut line as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%s.scafStatistics\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fo = ckopen(
        &raw mut line as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fo,
        b"<-- Information for assembly Scaffold '%s.scafSeq'.(cut_off_length < 100bp) -->\n\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    let mut cut_off_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut Nucleotide: ::core::ffi::c_char = 0;
    let mut buf: [::core::ffi::c_char; 4000] = [0; 4000];
    let mut Scaffold_Number: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut Scaffold_Number_Scaf: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut Scaffold_Number_Contig: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut Singleton_Number_Scaf: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut Singleton_Number: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut Singleton_Seq: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut A_num_all: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut A_num: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut C_num_all: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut C_num: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut G_num_all: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut G_num: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut T_num_all: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut T_num: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut N_num_all: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut N_num: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut Non_ACGTN_all: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut Non_ACGTN: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut Size_includeN: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut Size_Seq: *mut ::core::ffi::c_long = malloc(
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
    ) as *mut ::core::ffi::c_long;
    let mut k: ::core::ffi::c_int = 0;
    let mut Sum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut flag: [::core::ffi::c_int; 10] = [0; 10];
    let mut flag_known: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut n100: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut n500: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut n1k: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut n10k: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut n100k: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut n1m: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut N50: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut N50_known: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut Num_N50_known: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    cut_off_len = len_cut;
    *A_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *C_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *G_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *T_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *N_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *Non_ACGTN.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *Size_Seq.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *Singleton_Seq.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    Nucleotide = fgetc(fp) as ::core::ffi::c_char;
    while Nucleotide as ::core::ffi::c_int
        != EOF as ::core::ffi::c_char as ::core::ffi::c_int
    {
        if Nucleotide as ::core::ffi::c_int == '>' as i32 {
            if Scaffold_Number > 0 as ::core::ffi::c_long
                && *Size_Seq
                    .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                    < cut_off_len as ::core::ffi::c_long
            {
                A_num_all = A_num_all
                    - *A_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                C_num_all = C_num_all
                    - *C_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                G_num_all = G_num_all
                    - *G_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                T_num_all = T_num_all
                    - *T_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                N_num_all = N_num_all
                    - *N_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                Non_ACGTN_all = Non_ACGTN_all
                    - *Non_ACGTN
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                Size_includeN = Size_includeN
                    - *Size_Seq
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                Singleton_Number = Singleton_Number
                    - *Singleton_Seq
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
                Scaffold_Number = Scaffold_Number - 1 as ::core::ffi::c_long;
            } else {
                Size_Seq = realloc(
                    Size_Seq as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                A_num = realloc(
                    A_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                C_num = realloc(
                    C_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                G_num = realloc(
                    G_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                T_num = realloc(
                    T_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                N_num = realloc(
                    N_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                Non_ACGTN = realloc(
                    Non_ACGTN as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                Singleton_Seq = realloc(
                    Singleton_Seq as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
            }
            Scaffold_Number += 1;
            *A_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *C_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *G_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *T_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *N_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *Non_ACGTN.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *Singleton_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            Nucleotide = fgetc(fp) as ::core::ffi::c_char;
            if Nucleotide as ::core::ffi::c_int == 'C' as i32 {
                Singleton_Number += 1;
                let ref mut fresh34 = *Singleton_Seq
                    .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
                *fresh34 += 1;
            }
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                4000 as ::core::ffi::c_int,
                fp,
            );
        } else if Nucleotide as ::core::ffi::c_int == 'N' as i32
            || Nucleotide as ::core::ffi::c_int == 'n' as i32
        {
            let ref mut fresh35 = *N_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh35 += 1;
            N_num_all += 1;
            let ref mut fresh36 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh36 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'A' as i32
            || Nucleotide as ::core::ffi::c_int == 'a' as i32
        {
            let ref mut fresh37 = *A_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh37 += 1;
            A_num_all += 1;
            let ref mut fresh38 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh38 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'C' as i32
            || Nucleotide as ::core::ffi::c_int == 'c' as i32
        {
            let ref mut fresh39 = *C_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh39 += 1;
            C_num_all += 1;
            let ref mut fresh40 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh40 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'G' as i32
            || Nucleotide as ::core::ffi::c_int == 'g' as i32
        {
            let ref mut fresh41 = *G_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh41 += 1;
            G_num_all += 1;
            let ref mut fresh42 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh42 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'T' as i32
            || Nucleotide as ::core::ffi::c_int == 't' as i32
        {
            let ref mut fresh43 = *T_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh43 += 1;
            T_num_all += 1;
            let ref mut fresh44 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh44 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int != '\n' as i32
            && Nucleotide as ::core::ffi::c_int != '\r' as i32
        {
            let ref mut fresh45 = *Non_ACGTN
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh45 += 1;
            Non_ACGTN_all += 1;
            let ref mut fresh46 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh46 += 1;
            Size_includeN += 1;
        }
        Nucleotide = fgetc(fp) as ::core::ffi::c_char;
    }
    if *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
        < cut_off_len as ::core::ffi::c_long
    {
        A_num_all = A_num_all
            - *A_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        C_num_all = C_num_all
            - *C_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        G_num_all = G_num_all
            - *G_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        T_num_all = T_num_all
            - *T_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        N_num_all = N_num_all
            - *N_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        Non_ACGTN_all = Non_ACGTN_all
            - *Non_ACGTN.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        Size_includeN = Size_includeN
            - *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        Singleton_Number = Singleton_Number
            - *Singleton_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
        Scaffold_Number = Scaffold_Number - 1 as ::core::ffi::c_long;
    }
    qsort(
        Size_Seq as *mut ::core::ffi::c_void,
        Scaffold_Number as size_t,
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    fprintf(
        fo,
        b"Size_includeN\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Size_includeN,
    );
    fprintf(
        fo,
        b"Size_withoutN\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Size_includeN - N_num_all,
    );
    fprintf(
        fo,
        b"Scaffold_Num\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Scaffold_Number,
    );
    fprintf(
        fo,
        b"Mean_Size\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Size_includeN / Scaffold_Number as ::core::ffi::c_longlong,
    );
    fprintf(
        fo,
        b"Median_Size\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        *Size_Seq
            .offset(
                ((Scaffold_Number + 1 as ::core::ffi::c_long) / 2 as ::core::ffi::c_long
                    - 1 as ::core::ffi::c_long) as isize,
            ),
    );
    fprintf(
        fo,
        b"Longest_Seq\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize),
    );
    fprintf(
        fo,
        b"Shortest_Seq\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        *Size_Seq.offset(0 as ::core::ffi::c_int as isize),
    );
    fprintf(
        fo,
        b"Singleton_Num\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Singleton_Number,
    );
    fprintf(
        fo,
        b"Average_length_of_break(N)_in_scaffold\t%lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        N_num_all / Scaffold_Number as ::core::ffi::c_longlong,
    );
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    if known_genome_size != 0 {
        fprintf(
            fo,
            b"Known_genome_size\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            known_genome_size,
        );
        fprintf(
            fo,
            b"Total_scaffold_length_as_percentage_of_known_genome_size\t%.2f%\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            100 as ::core::ffi::c_int as ::core::ffi::c_double
                * (1.0f64 * Size_includeN as ::core::ffi::c_double
                    / known_genome_size as ::core::ffi::c_double),
        );
    } else {
        fprintf(
            fo,
            b"Known_genome_size\tNaN\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        fprintf(
            fo,
            b"Total_scaffold_length_as_percentage_of_known_genome_size\tNaN\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    k = 0 as ::core::ffi::c_int;
    while (k as ::core::ffi::c_long) < Scaffold_Number {
        if *Size_Seq.offset(k as isize) > 100 as ::core::ffi::c_long {
            n100 += 1;
        }
        if *Size_Seq.offset(k as isize) > 500 as ::core::ffi::c_long {
            n500 += 1;
        }
        if *Size_Seq.offset(k as isize) > 1000 as ::core::ffi::c_long {
            n1k += 1;
        }
        if *Size_Seq.offset(k as isize) > 10000 as ::core::ffi::c_long {
            n10k += 1;
        }
        if *Size_Seq.offset(k as isize) > 100000 as ::core::ffi::c_long {
            n100k += 1;
        }
        if *Size_Seq.offset(k as isize) > 1000000 as ::core::ffi::c_long {
            n1m += 1;
        }
        k += 1;
    }
    fprintf(
        fo,
        b"scaffolds>100 \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n100,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n100 as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"scaffolds>500 \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n500,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n500 as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"scaffolds>1K  \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n1k,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n1k as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"scaffolds>10K \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n10k,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n10k as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"scaffolds>100K\t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n100k,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n100k as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"scaffolds>1M  \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n1m,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n1m as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fo,
        b"Nucleotide_A\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        A_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * A_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Nucleotide_C\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        C_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * C_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Nucleotide_G\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        G_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * G_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Nucleotide_T\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        T_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * T_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"GapContent_N\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        N_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * N_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Non_ACGTN\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        Non_ACGTN_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * Non_ACGTN_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"GC_Content\t%.2f%\t\t(G+C)/(A+C+G+T)\n\0" as *const u8
            as *const ::core::ffi::c_char,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * (G_num_all + C_num_all) as ::core::ffi::c_double
                / (A_num_all + C_num_all + G_num_all + T_num_all)
                    as ::core::ffi::c_double),
    );
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    k = 0 as ::core::ffi::c_int;
    while k < 10 as ::core::ffi::c_int {
        flag[k as usize] = 0 as ::core::ffi::c_int;
        k += 1;
    }
    k = (Scaffold_Number - 1 as ::core::ffi::c_long) as ::core::ffi::c_int;
    while k >= 0 as ::core::ffi::c_int {
        Sum = Sum + *Size_Seq.offset(k as isize) as ::core::ffi::c_longlong;
        if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.1f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.2f64
            && flag[1 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N10\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.2f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.3f64
            && flag[2 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N20\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.3f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.4f64
            && flag[3 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N30\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.4f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.5f64
            && flag[4 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N40\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[4 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.5f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.6f64
            && flag[5 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N50\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[5 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            N50 = *Size_Seq.offset(k as isize);
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.6f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.7f64
            && flag[6 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N60\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[6 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.7f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.8f64
            && flag[7 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N70\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[7 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.8f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.9f64
            && flag[8 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N80\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[8 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.9f64
            && flag[9 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N90\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[9 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
        if Sum as ::core::ffi::c_double
            >= known_genome_size as ::core::ffi::c_double * 0.5f64
            && flag_known == 0 as ::core::ffi::c_int
        {
            N50_known = *Size_Seq.offset(k as isize);
            Num_N50_known = Scaffold_Number - k as ::core::ffi::c_long;
            flag_known = 1 as ::core::ffi::c_int;
        }
        k -= 1;
    }
    if flag[5 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        Sum = 0 as ::core::ffi::c_longlong;
        k = (Scaffold_Number - 1 as ::core::ffi::c_long) as ::core::ffi::c_int;
        while k >= 0 as ::core::ffi::c_int {
            Sum = Sum + *Size_Seq.offset(k as isize) as ::core::ffi::c_longlong;
            if Sum as ::core::ffi::c_double
                >= Size_includeN as ::core::ffi::c_double * 0.5f64
            {
                fprintf(
                    fo,
                    b"N50\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *Size_Seq.offset(k as isize),
                    Scaffold_Number - k as ::core::ffi::c_long,
                );
                break;
            } else {
                k -= 1;
            }
        }
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    if known_genome_size != 0 {
        fprintf(
            fo,
            b"NG50\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            N50_known,
            Num_N50_known,
        );
        fprintf(
            fo,
            b"N50_scaffold-NG50_scaffold_length_difference\t%ld\n\0" as *const u8
                as *const ::core::ffi::c_char,
            abs((N50 - N50_known) as ::core::ffi::c_int),
        );
    } else {
        fprintf(fo, b"NG50\tNaN\tNaN\n\0" as *const u8 as *const ::core::ffi::c_char);
        fprintf(
            fo,
            b"N50_scaffold-NG50_scaffold_length_difference\tNaN\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    free(A_num as *mut ::core::ffi::c_void);
    free(C_num as *mut ::core::ffi::c_void);
    free(G_num as *mut ::core::ffi::c_void);
    free(T_num as *mut ::core::ffi::c_void);
    free(N_num as *mut ::core::ffi::c_void);
    free(Non_ACGTN as *mut ::core::ffi::c_void);
    free(Singleton_Seq as *mut ::core::ffi::c_void);
    free(Size_Seq as *mut ::core::ffi::c_void);
    Scaffold_Number_Scaf = Scaffold_Number;
    Singleton_Number_Scaf = Singleton_Number;
    fprintf(
        fo,
        b"<-- Information for assembly Contig '%s.contig'.(cut_off_length < 100bp) -->\n\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    cut_off_len = 0 as ::core::ffi::c_int;
    Scaffold_Number = 0 as ::core::ffi::c_long;
    Singleton_Number = 0 as ::core::ffi::c_long;
    Singleton_Seq = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    A_num_all = 0 as ::core::ffi::c_longlong;
    A_num = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    C_num_all = 0 as ::core::ffi::c_longlong;
    C_num = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    G_num_all = 0 as ::core::ffi::c_longlong;
    G_num = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    T_num_all = 0 as ::core::ffi::c_longlong;
    T_num = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    N_num_all = 0 as ::core::ffi::c_longlong;
    N_num = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    Non_ACGTN_all = 0 as ::core::ffi::c_longlong;
    Non_ACGTN = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    Size_includeN = 0 as ::core::ffi::c_longlong;
    Size_Seq = malloc(::core::mem::size_of::<::core::ffi::c_long>() as size_t)
        as *mut ::core::ffi::c_long;
    Sum = 0 as ::core::ffi::c_longlong;
    n100 = 0 as ::core::ffi::c_long;
    n500 = 0 as ::core::ffi::c_long;
    n1k = 0 as ::core::ffi::c_long;
    n10k = 0 as ::core::ffi::c_long;
    n100k = 0 as ::core::ffi::c_long;
    n1m = 0 as ::core::ffi::c_long;
    N50 = 0 as ::core::ffi::c_long;
    N50_known = 0 as ::core::ffi::c_long;
    Num_N50_known = 0 as ::core::ffi::c_long;
    flag_known = 0 as ::core::ffi::c_int;
    cut_off_len = len_cut;
    *A_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *C_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *G_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *T_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *N_num.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *Non_ACGTN.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *Size_Seq.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    *Singleton_Seq.offset(Scaffold_Number as isize) = 0 as ::core::ffi::c_long;
    Nucleotide = fgetc(fp2) as ::core::ffi::c_char;
    while Nucleotide as ::core::ffi::c_int
        != EOF as ::core::ffi::c_char as ::core::ffi::c_int
    {
        if Nucleotide as ::core::ffi::c_int == '>' as i32 {
            if Scaffold_Number > 0 as ::core::ffi::c_long
                && *Size_Seq
                    .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                    < cut_off_len as ::core::ffi::c_long
            {
                A_num_all = A_num_all
                    - *A_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                C_num_all = C_num_all
                    - *C_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                G_num_all = G_num_all
                    - *G_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                T_num_all = T_num_all
                    - *T_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                N_num_all = N_num_all
                    - *N_num
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                Non_ACGTN_all = Non_ACGTN_all
                    - *Non_ACGTN
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                Size_includeN = Size_includeN
                    - *Size_Seq
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                        as ::core::ffi::c_longlong;
                Singleton_Number = Singleton_Number
                    - *Singleton_Seq
                        .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
                Scaffold_Number = Scaffold_Number - 1 as ::core::ffi::c_long;
            } else {
                Size_Seq = realloc(
                    Size_Seq as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                A_num = realloc(
                    A_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                C_num = realloc(
                    C_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                G_num = realloc(
                    G_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                T_num = realloc(
                    T_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                N_num = realloc(
                    N_num as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                Non_ACGTN = realloc(
                    Non_ACGTN as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
                Singleton_Seq = realloc(
                    Singleton_Seq as *mut ::core::ffi::c_void,
                    ((Scaffold_Number + 2 as ::core::ffi::c_long) as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
                        ),
                ) as *mut ::core::ffi::c_long;
            }
            Scaffold_Number += 1;
            *A_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *C_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *G_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *T_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *N_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *Non_ACGTN.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            *Singleton_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize) = 0
                as ::core::ffi::c_long;
            Nucleotide = fgetc(fp2) as ::core::ffi::c_char;
            if Nucleotide as ::core::ffi::c_int == 'C' as i32 {
                Singleton_Number += 1;
                let ref mut fresh47 = *Singleton_Seq
                    .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
                *fresh47 += 1;
            }
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                4000 as ::core::ffi::c_int,
                fp2,
            );
        } else if Nucleotide as ::core::ffi::c_int == 'N' as i32
            || Nucleotide as ::core::ffi::c_int == 'n' as i32
        {
            let ref mut fresh48 = *N_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh48 += 1;
            N_num_all += 1;
            let ref mut fresh49 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh49 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'A' as i32
            || Nucleotide as ::core::ffi::c_int == 'a' as i32
        {
            let ref mut fresh50 = *A_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh50 += 1;
            A_num_all += 1;
            let ref mut fresh51 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh51 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'C' as i32
            || Nucleotide as ::core::ffi::c_int == 'c' as i32
        {
            let ref mut fresh52 = *C_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh52 += 1;
            C_num_all += 1;
            let ref mut fresh53 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh53 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'G' as i32
            || Nucleotide as ::core::ffi::c_int == 'g' as i32
        {
            let ref mut fresh54 = *G_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh54 += 1;
            G_num_all += 1;
            let ref mut fresh55 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh55 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int == 'T' as i32
            || Nucleotide as ::core::ffi::c_int == 't' as i32
        {
            let ref mut fresh56 = *T_num
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh56 += 1;
            T_num_all += 1;
            let ref mut fresh57 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh57 += 1;
            Size_includeN += 1;
        } else if Nucleotide as ::core::ffi::c_int != '\n' as i32
            && Nucleotide as ::core::ffi::c_int != '\r' as i32
        {
            let ref mut fresh58 = *Non_ACGTN
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh58 += 1;
            Non_ACGTN_all += 1;
            let ref mut fresh59 = *Size_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
            *fresh59 += 1;
            Size_includeN += 1;
        }
        Nucleotide = fgetc(fp2) as ::core::ffi::c_char;
    }
    if *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
        < cut_off_len as ::core::ffi::c_long
    {
        A_num_all = A_num_all
            - *A_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        C_num_all = C_num_all
            - *C_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        G_num_all = G_num_all
            - *G_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        T_num_all = T_num_all
            - *T_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        N_num_all = N_num_all
            - *N_num.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        Non_ACGTN_all = Non_ACGTN_all
            - *Non_ACGTN.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        Size_includeN = Size_includeN
            - *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize)
                as ::core::ffi::c_longlong;
        Singleton_Number = Singleton_Number
            - *Singleton_Seq
                .offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize);
        Scaffold_Number = Scaffold_Number - 1 as ::core::ffi::c_long;
    }
    qsort(
        Size_Seq as *mut ::core::ffi::c_void,
        Scaffold_Number as size_t,
        ::core::mem::size_of::<::core::ffi::c_long>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    fprintf(
        fo,
        b"Size_includeN\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Size_includeN,
    );
    fprintf(
        fo,
        b"Size_withoutN\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Size_includeN - N_num_all,
    );
    fprintf(
        fo,
        b"Contig_Num\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Scaffold_Number,
    );
    fprintf(
        fo,
        b"Mean_Size\t%lld\n\0" as *const u8 as *const ::core::ffi::c_char,
        Size_includeN / Scaffold_Number as ::core::ffi::c_longlong,
    );
    fprintf(
        fo,
        b"Median_Size\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        *Size_Seq
            .offset(
                ((Scaffold_Number + 1 as ::core::ffi::c_long) / 2 as ::core::ffi::c_long
                    - 1 as ::core::ffi::c_long) as isize,
            ),
    );
    fprintf(
        fo,
        b"Longest_Seq\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        *Size_Seq.offset((Scaffold_Number - 1 as ::core::ffi::c_long) as isize),
    );
    fprintf(
        fo,
        b"Shortest_Seq\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
        *Size_Seq.offset(0 as ::core::ffi::c_int as isize),
    );
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    k = 0 as ::core::ffi::c_int;
    while (k as ::core::ffi::c_long) < Scaffold_Number {
        if *Size_Seq.offset(k as isize) > 100 as ::core::ffi::c_long {
            n100 += 1;
        }
        if *Size_Seq.offset(k as isize) > 500 as ::core::ffi::c_long {
            n500 += 1;
        }
        if *Size_Seq.offset(k as isize) > 1000 as ::core::ffi::c_long {
            n1k += 1;
        }
        if *Size_Seq.offset(k as isize) > 10000 as ::core::ffi::c_long {
            n10k += 1;
        }
        if *Size_Seq.offset(k as isize) > 100000 as ::core::ffi::c_long {
            n100k += 1;
        }
        if *Size_Seq.offset(k as isize) > 1000000 as ::core::ffi::c_long {
            n1m += 1;
        }
        k += 1;
    }
    fprintf(
        fo,
        b"Contig>100 \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n100,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n100 as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Contig>500 \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n500,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n500 as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Contig>1K  \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n1k,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n1k as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Contig>10K \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n10k,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n10k as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Contig>100K\t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n100k,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n100k as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Contig>1M  \t%ld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        n1m,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * n1m as ::core::ffi::c_double
                / Scaffold_Number as ::core::ffi::c_double),
    );
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fo,
        b"Nucleotide_A\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        A_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * A_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Nucleotide_C\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        C_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * C_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Nucleotide_G\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        G_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * G_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Nucleotide_T\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        T_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * T_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"GapContent_N\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        N_num_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * N_num_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"Non_ACGTN\t%lld\t%.2f%\n\0" as *const u8 as *const ::core::ffi::c_char,
        Non_ACGTN_all,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * Non_ACGTN_all as ::core::ffi::c_double
                / Size_includeN as ::core::ffi::c_double),
    );
    fprintf(
        fo,
        b"GC_Content\t%.2f%\t\t(G+C)/(A+C+G+T)\n\0" as *const u8
            as *const ::core::ffi::c_char,
        100 as ::core::ffi::c_int as ::core::ffi::c_double
            * (1.0f64 * (G_num_all + C_num_all) as ::core::ffi::c_double
                / (A_num_all + C_num_all + G_num_all + T_num_all)
                    as ::core::ffi::c_double),
    );
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    k = 0 as ::core::ffi::c_int;
    while k < 10 as ::core::ffi::c_int {
        flag[k as usize] = 0 as ::core::ffi::c_int;
        k += 1;
    }
    k = (Scaffold_Number - 1 as ::core::ffi::c_long) as ::core::ffi::c_int;
    while k >= 0 as ::core::ffi::c_int {
        Sum = Sum + *Size_Seq.offset(k as isize) as ::core::ffi::c_longlong;
        if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.1f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.2f64
            && flag[1 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N10\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.2f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.3f64
            && flag[2 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N20\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.3f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.4f64
            && flag[3 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N30\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.4f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.5f64
            && flag[4 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N40\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[4 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.5f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.6f64
            && flag[5 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N50\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[5 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            N50 = *Size_Seq.offset(k as isize);
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.6f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.7f64
            && flag[6 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N60\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[6 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.7f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.8f64
            && flag[7 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N70\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[7 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.8f64
            && (Sum as ::core::ffi::c_double)
                < Size_includeN as ::core::ffi::c_double * 0.9f64
            && flag[8 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N80\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[8 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        } else if Sum as ::core::ffi::c_double
            >= Size_includeN as ::core::ffi::c_double * 0.9f64
            && flag[9 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        {
            fprintf(
                fo,
                b"N90\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Size_Seq.offset(k as isize),
                Scaffold_Number - k as ::core::ffi::c_long,
            );
            flag[9 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
        if Sum as ::core::ffi::c_double
            >= known_genome_size as ::core::ffi::c_double * 0.5f64
            && flag_known == 0 as ::core::ffi::c_int
        {
            N50_known = *Size_Seq.offset(k as isize);
            Num_N50_known = Scaffold_Number - k as ::core::ffi::c_long;
            flag_known = 1 as ::core::ffi::c_int;
        }
        k -= 1;
    }
    if flag[5 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        Sum = 0 as ::core::ffi::c_longlong;
        k = (Scaffold_Number - 1 as ::core::ffi::c_long) as ::core::ffi::c_int;
        while k >= 0 as ::core::ffi::c_int {
            Sum = Sum + *Size_Seq.offset(k as isize) as ::core::ffi::c_longlong;
            if Sum as ::core::ffi::c_double
                >= Size_includeN as ::core::ffi::c_double * 0.5f64
            {
                fprintf(
                    fo,
                    b"N50\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *Size_Seq.offset(k as isize),
                    Scaffold_Number - k as ::core::ffi::c_long,
                );
                break;
            } else {
                k -= 1;
            }
        }
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    if known_genome_size != 0 {
        fprintf(
            fo,
            b"NG50\t%ld\t%ld\n\0" as *const u8 as *const ::core::ffi::c_char,
            N50_known,
            Num_N50_known,
        );
        fprintf(
            fo,
            b"N50_contig-NG50_contig_length_difference\t%ld\n\0" as *const u8
                as *const ::core::ffi::c_char,
            abs((N50 - N50_known) as ::core::ffi::c_int),
        );
    } else {
        fprintf(fo, b"NG50\tNaN\tNaN\n\0" as *const u8 as *const ::core::ffi::c_char);
        fprintf(
            fo,
            b"N50_contig-NG50_contig_length_difference\tNaN\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    free(A_num as *mut ::core::ffi::c_void);
    free(C_num as *mut ::core::ffi::c_void);
    free(G_num as *mut ::core::ffi::c_void);
    free(T_num as *mut ::core::ffi::c_void);
    free(N_num as *mut ::core::ffi::c_void);
    free(Non_ACGTN as *mut ::core::ffi::c_void);
    free(Singleton_Seq as *mut ::core::ffi::c_void);
    free(Size_Seq as *mut ::core::ffi::c_void);
    Scaffold_Number_Contig = Scaffold_Number;
    fprintf(
        fo,
        b"Number_of_contigs_in_scaffolds\t%ld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        Scaffold_Number_Contig - Singleton_Number_Scaf,
    );
    fprintf(
        fo,
        b"Number_of_contigs_not_in_scaffolds(Singleton)\t%ld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        Singleton_Number_Scaf,
    );
    fprintf(
        fo,
        b"Average_number_of_contigs_per_scaffold\t%.1f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        1.0f64
            * (Scaffold_Number_Contig - Singleton_Number_Scaf) as ::core::ffi::c_double
            / (Scaffold_Number_Scaf - Singleton_Number_Scaf) as ::core::ffi::c_double,
    );
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(fp);
    fclose(fp2);
    fclose(fo);
}
#[no_mangle]
pub unsafe extern "C" fn getCnt(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
) -> *mut CONNECT {
    let mut pcnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    pcnt = (*contig_array.offset(from_c as isize)).downwardConnect;
    while !pcnt.is_null() {
        if (*pcnt).contigID == to_c {
            return pcnt;
        }
        pcnt = (*pcnt).next as *mut CONNECT;
    }
    return pcnt;
}
#[no_mangle]
pub unsafe extern "C" fn allConnect(
    mut ctg: ::core::ffi::c_uint,
    mut preCNT: *mut CONNECT,
) -> ::core::ffi::c_int {
    if !preCNT.is_null() && !(*preCNT).nextInScaf.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    let mut cn_temp: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*contig_array.offset(ctg as isize)).downwardConnect.is_null() {
        return count;
    }
    cn_temp = (*contig_array.offset(ctg as isize)).downwardConnect;
    while !cn_temp.is_null() {
        count += 1;
        cn_temp = (*cn_temp).next as *mut CONNECT;
    }
    return count;
}
#[no_mangle]
pub unsafe extern "C" fn get_ctg_score2(
    mut pos: ::core::ffi::c_int,
    mut tempCounter: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut id: ::core::ffi::c_int = 0;
    let mut innum: ::core::ffi::c_int = 0;
    let mut outnum: ::core::ffi::c_int = 0;
    let mut in_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut out: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut currId: ::core::ffi::c_int = 0;
    let mut dh_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    id = *(darrayGet(tempArray, pos as ::core::ffi::c_longlong)
        as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
    outnum = allConnect(id as ::core::ffi::c_uint, ::core::ptr::null_mut::<CONNECT>());
    innum = allConnect(
        getTwinCtg(id as ::core::ffi::c_uint),
        ::core::ptr::null_mut::<CONNECT>(),
    );
    let mut outlen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut inlen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outcut: ::core::ffi::c_int = 0;
    let mut incut: ::core::ffi::c_int = 0;
    if !(*contig_array.offset(id as isize)).downwardConnect.is_null() {
        outlen = (*(*contig_array.offset(id as isize)).downwardConnect).gapLen;
    }
    if !(*contig_array.offset(getTwinCtg(id as ::core::ffi::c_uint) as isize))
        .downwardConnect
        .is_null()
    {
        inlen = (*(*contig_array.offset(getTwinCtg(id as ::core::ffi::c_uint) as isize))
            .downwardConnect)
            .gapLen;
    }
    outcut = outlen / overlaplen;
    incut = inlen / overlaplen;
    if outcut > outnum * 10 as ::core::ffi::c_int
        || outcut < outnum * 2 as ::core::ffi::c_int
    {
        outcut = outnum * 10 as ::core::ffi::c_int;
    }
    if incut > innum * 10 as ::core::ffi::c_int
        || incut < innum * 2 as ::core::ffi::c_int
    {
        incut = innum * 10 as ::core::ffi::c_int;
    }
    let mut start: ::core::ffi::c_int = if pos - incut > 0 as ::core::ffi::c_int {
        pos - incut
    } else {
        0 as ::core::ffi::c_int
    };
    let mut end: ::core::ffi::c_int = if pos + outcut < tempCounter {
        pos + outcut
    } else {
        tempCounter
    };
    i = start;
    while i < end {
        if !(i == pos) {
            currId = *(darrayGet(tempArray, i as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
            if i < pos {
                dh_cnt = getCnt(
                    currId as ::core::ffi::c_uint,
                    id as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    in_0 += 1;
                }
            }
            if i > pos {
                dh_cnt = getCnt(
                    id as ::core::ffi::c_uint,
                    currId as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    out += 1;
                }
            }
        }
        i += 1;
    }
    if innum > pos {
        innum = pos;
    }
    if outnum > tempCounter - pos - 1 as ::core::ffi::c_int {
        outnum = tempCounter - pos - 1 as ::core::ffi::c_int;
    }
    if innum > 0 as ::core::ffi::c_int && outnum > 0 as ::core::ffi::c_int {
        if pos < tempCounter - 1 as ::core::ffi::c_int && pos > 0 as ::core::ffi::c_int {
            if outnum < 3 as ::core::ffi::c_int && out == 0 as ::core::ffi::c_int {
                if in_0 > 0 as ::core::ffi::c_int {
                    return (in_0 as ::core::ffi::c_double
                        / innum as ::core::ffi::c_double
                        * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                        as ::core::ffi::c_int;
                }
            }
            if innum < 3 as ::core::ffi::c_int && in_0 == 0 as ::core::ffi::c_int {
                if out > 0 as ::core::ffi::c_int {
                    return (out as ::core::ffi::c_double
                        / outnum as ::core::ffi::c_double
                        * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                        as ::core::ffi::c_int;
                }
            }
            if in_0 == 0 as ::core::ffi::c_int || out == 0 as ::core::ffi::c_int {
                return 0 as ::core::ffi::c_int;
            }
            return ((in_0 * out) as ::core::ffi::c_double
                / (innum * outnum) as ::core::ffi::c_double
                * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
        }
        if pos == 0 as ::core::ffi::c_int {
            return (out as ::core::ffi::c_double / outnum as ::core::ffi::c_double
                * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
        }
        if pos == tempCounter - 1 as ::core::ffi::c_int {
            return (in_0 as ::core::ffi::c_double / innum as ::core::ffi::c_double
                * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
        }
    } else if innum > 0 as ::core::ffi::c_int {
        if pos == tempCounter - 1 as ::core::ffi::c_int
            && in_0 == 1 as ::core::ffi::c_int && innum > 5 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        return (in_0 as ::core::ffi::c_double / innum as ::core::ffi::c_double
            * 100 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    } else if outnum > 0 as ::core::ffi::c_int {
        if pos == 0 as ::core::ffi::c_int && out == 1 as ::core::ffi::c_int
            && outnum > 5 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
        return (out as ::core::ffi::c_double / outnum as ::core::ffi::c_double
            * 100 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn get_ctg_score(
    mut pos: ::core::ffi::c_int,
    mut num3: ::core::ffi::c_int,
    mut num5: ::core::ffi::c_int,
    mut flag: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut in_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut out: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut innum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outnum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut threeid: ::core::ffi::c_int = 0;
    let mut dh_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut id: ::core::ffi::c_int = 0;
    if flag == 0 as ::core::ffi::c_int {
        id = *(darrayGet(scaf3, pos as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
        let mut end: ::core::ffi::c_int = if pos > 100 as ::core::ffi::c_int {
            pos - 100 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        let mut start: ::core::ffi::c_int = if (pos + 100 as ::core::ffi::c_int) < num3 {
            pos + 100 as ::core::ffi::c_int
        } else {
            num3
        };
        in_0 = 0 as ::core::ffi::c_int;
        out = 0 as ::core::ffi::c_int;
        i = start;
        while i >= end {
            threeid = *(darrayGet(scaf3, i as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
            if threeid == id {
                pos = i;
            } else {
                dh_cnt = getCnt(
                    id as ::core::ffi::c_uint,
                    threeid as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    out += 1;
                }
                dh_cnt = getCnt(
                    threeid as ::core::ffi::c_uint,
                    id as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    in_0 += 1;
                }
            }
            i -= 1;
        }
        outnum = allConnect(
            id as ::core::ffi::c_uint,
            ::core::ptr::null_mut::<CONNECT>(),
        );
        innum = allConnect(
            getTwinCtg(id as ::core::ffi::c_uint),
            ::core::ptr::null_mut::<CONNECT>(),
        );
        let mut num5_check: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if pos - end < outnum {
            i = 0 as ::core::ffi::c_int;
            while i < num5 {
                num5_check += 1;
                threeid = *(darrayGet(scaf5, i as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                dh_cnt = getCnt(
                    id as ::core::ffi::c_uint,
                    threeid as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    out += 1;
                }
                if num5_check == outnum {
                    break;
                }
                i += 1;
            }
        }
        if pos - end + num5_check < outnum {
            outnum = pos - end + num5_check;
        }
        if start - pos < innum {
            innum = start - pos;
        }
        if innum > 0 as ::core::ffi::c_int && outnum > 0 as ::core::ffi::c_int {
            if pos != num3 && pos > 0 as ::core::ffi::c_int {
                if outnum < 5 as ::core::ffi::c_int && out == 0 as ::core::ffi::c_int {
                    if innum > 0 as ::core::ffi::c_int {
                        return (in_0 as ::core::ffi::c_double
                            / innum as ::core::ffi::c_double
                            * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                }
                if innum < 5 as ::core::ffi::c_int && in_0 == 0 as ::core::ffi::c_int {
                    if outnum > 0 as ::core::ffi::c_int {
                        return (out as ::core::ffi::c_double
                            / outnum as ::core::ffi::c_double
                            * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                }
                if in_0 == 0 as ::core::ffi::c_int || out == 0 as ::core::ffi::c_int {
                    return 0 as ::core::ffi::c_int;
                }
                return ((in_0 * out) as ::core::ffi::c_double
                    / (innum * outnum) as ::core::ffi::c_double
                    * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            }
            if pos == num3 {
                return (out as ::core::ffi::c_double / outnum as ::core::ffi::c_double
                    * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            }
            if pos == 0 as ::core::ffi::c_int {
                return (in_0 as ::core::ffi::c_double / innum as ::core::ffi::c_double
                    * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            }
        } else if innum > 0 as ::core::ffi::c_int {
            return (in_0 as ::core::ffi::c_double / innum as ::core::ffi::c_double
                * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int
        } else if outnum > 0 as ::core::ffi::c_int {
            if pos == num3 && out == 1 as ::core::ffi::c_int
                && outnum > 5 as ::core::ffi::c_int
            {
                return 0 as ::core::ffi::c_int;
            }
            return (out as ::core::ffi::c_double / outnum as ::core::ffi::c_double
                * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    } else {
        id = *(darrayGet(scaf5, pos as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
        let mut start_0: ::core::ffi::c_int = if pos > 100 as ::core::ffi::c_int {
            pos - 100 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        let mut end_0: ::core::ffi::c_int = if (pos + 100 as ::core::ffi::c_int) < num5 {
            pos + 100 as ::core::ffi::c_int
        } else {
            num5
        };
        in_0 = 0 as ::core::ffi::c_int;
        out = 0 as ::core::ffi::c_int;
        i = start_0;
        while i < end_0 {
            threeid = *(darrayGet(scaf5, i as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
            if threeid == id {
                pos = i;
            } else {
                dh_cnt = getCnt(
                    id as ::core::ffi::c_uint,
                    threeid as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    out += 1;
                }
                dh_cnt = getCnt(
                    threeid as ::core::ffi::c_uint,
                    id as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    in_0 += 1;
                }
            }
            i += 1;
        }
        outnum = allConnect(
            id as ::core::ffi::c_uint,
            ::core::ptr::null_mut::<CONNECT>(),
        );
        innum = allConnect(
            getTwinCtg(id as ::core::ffi::c_uint),
            ::core::ptr::null_mut::<CONNECT>(),
        );
        let mut num3_check: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if pos - start_0 < innum {
            i = 0 as ::core::ffi::c_int;
            while i < num3 {
                num3_check += 1;
                threeid = *(darrayGet(scaf3, i as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                dh_cnt = getCnt(
                    threeid as ::core::ffi::c_uint,
                    id as ::core::ffi::c_uint,
                );
                if !dh_cnt.is_null()
                    && (*dh_cnt).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                {
                    in_0 += 1;
                }
                if num3_check == innum {
                    break;
                }
                i += 1;
            }
        }
        if pos - start_0 + num3_check < innum {
            innum = pos - start_0 + num3_check;
        }
        if (end_0 - pos - 1 as ::core::ffi::c_int) < outnum {
            outnum = end_0 - pos - 1 as ::core::ffi::c_int;
        }
        if innum > 0 as ::core::ffi::c_int && outnum > 0 as ::core::ffi::c_int {
            if pos != num5 - 1 as ::core::ffi::c_int && pos > 0 as ::core::ffi::c_int {
                if outnum < 5 as ::core::ffi::c_int && out == 0 as ::core::ffi::c_int
                    && innum > 0 as ::core::ffi::c_int
                {
                    return (in_0 as ::core::ffi::c_double
                        / innum as ::core::ffi::c_double
                        * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                        as ::core::ffi::c_int;
                }
                if innum < 5 as ::core::ffi::c_int && in_0 == 0 as ::core::ffi::c_int
                    && outnum > 0 as ::core::ffi::c_int
                {
                    return (out as ::core::ffi::c_double
                        / outnum as ::core::ffi::c_double
                        * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                        as ::core::ffi::c_int;
                }
                if in_0 == 0 as ::core::ffi::c_int || out == 0 as ::core::ffi::c_int {
                    return 0 as ::core::ffi::c_int;
                }
                return ((in_0 * out) as ::core::ffi::c_double
                    / (innum * outnum) as ::core::ffi::c_double
                    * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            }
            if pos == 0 as ::core::ffi::c_int {
                return (out as ::core::ffi::c_double / outnum as ::core::ffi::c_double
                    * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            }
            if pos == num5 - 1 as ::core::ffi::c_int {
                return (in_0 as ::core::ffi::c_double / innum as ::core::ffi::c_double
                    * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            }
        } else if innum > 0 as ::core::ffi::c_int {
            if pos == num5 - 1 as ::core::ffi::c_int && in_0 == 1 as ::core::ffi::c_int
                && innum > 5 as ::core::ffi::c_int
            {
                return 0 as ::core::ffi::c_int;
            }
            return (in_0 as ::core::ffi::c_double / innum as ::core::ffi::c_double
                * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
        } else if outnum > 0 as ::core::ffi::c_int {
            return (out as ::core::ffi::c_double / outnum as ::core::ffi::c_double
                * 100 as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int
        }
        return 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn scaffolding(
    mut len_cut: ::core::ffi::c_uint,
    mut outfile: *mut ::core::ffi::c_char,
) {
    let mut prev_ctg: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut length_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut num_lctg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut score_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut max_steps: ::core::ffi::c_uint = 5 as ::core::ffi::c_uint;
    let mut num5: ::core::ffi::c_int = 0;
    let mut num3: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut num_route: ::core::ffi::c_int = 0;
    let mut gap_c: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tempCounter: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_short = 0 as ::core::ffi::c_short;
    let mut sum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut N50: ::core::ffi::c_longlong = 0;
    let mut N90: ::core::ffi::c_longlong = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut nextCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut dh_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut excep: boolean = 0;
    let mut weak: boolean = 0;
    weakCounter = 0 as ::core::ffi::c_int;
    so_far = ckalloc(
        (max_n_routes as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    found_routes = ckalloc(
        (max_n_routes as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_int;
    while j < max_n_routes {
        let ref mut fresh0 = *found_routes.offset(j as isize);
        *fresh0 = ckalloc(
            (max_steps as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_uint;
        j += 1;
    }
    length_array = ckalloc(
        (num_ctg.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        *length_array.offset(i as isize) = 0 as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if *index_array.offset(i as isize) > 0 as ::core::ffi::c_uint {
            *length_array.offset(*index_array.offset(i as isize) as isize) = i;
        }
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        *index_array.offset(i as isize) = *length_array.offset(i as isize);
        i = i.wrapping_add(1);
    }
    orig2new = 0 as boolean;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.scaf\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.scaf_gap\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fo = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    scaf3 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    scaf5 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    gap3 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    gap5 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    tempArray = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let ref mut fresh1 = *contig_array.offset(i as isize);
        (*fresh1).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if (*contig_array.offset(i as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint) >= len_cut
        {
            num_lctg = num_lctg.wrapping_add(1);
            if !((*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0
                || (*contig_array.offset(i as isize)).mask() as ::core::ffi::c_int != 0
                || (*contig_array.offset(i as isize)).downwardConnect.is_null()
                || validConnect(i, ::core::ptr::null_mut::<CONNECT>()) == 0)
            {
                num3 = 0 as ::core::ffi::c_int;
                num5 = num3;
                ctg = i;
                let fresh2 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5, fresh2 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh3 = *contig_array.offset(i as isize);
                (*fresh3).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                bal_ctg = getTwinCtg(ctg);
                let ref mut fresh4 = *contig_array.offset(bal_ctg as isize);
                (*fresh4).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                len = (*contig_array.offset(i as isize)).length as ::core::ffi::c_int;
                prevCNT = ::core::ptr::null_mut::<CONNECT>();
                cnt = getNextContig(ctg, prevCNT, &raw mut excep);
                while !cnt.is_null() {
                    nextCnt = getNextContig((*cnt).contigID, cnt, &raw mut excep);
                    if excep as ::core::ffi::c_int != 0 && !prevCNT.is_null() {
                        fprintf(
                            __stderrp,
                            b"scaffolding: exception --- prev cnt from %u\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*prevCNT).contigID,
                        );
                    }
                    if !nextCnt.is_null() && (*nextCnt).used() as ::core::ffi::c_int != 0
                    {
                        break;
                    }
                    setConnectUsed(ctg, (*cnt).contigID, 1 as ::core::ffi::c_char);
                    *(darrayPut(
                        gap5,
                        (num5 - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
                    ) as *mut ::core::ffi::c_int) = (*cnt).gapLen;
                    ctg = (*cnt).contigID;
                    let fresh5 = num5;
                    num5 = num5 + 1;
                    *(darrayPut(scaf5, fresh5 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = ctg;
                    len = (len as ::core::ffi::c_uint)
                        .wrapping_add(
                            ((*cnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add((*contig_array.offset(ctg as isize)).length),
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh6 = *contig_array.offset(ctg as isize);
                    (*fresh6)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh7 = *contig_array.offset(bal_ctg as isize);
                    (*fresh7)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    prevCNT = cnt;
                    cnt = nextCnt;
                }
                ctg = getTwinCtg(i);
                if num5 >= 2 as ::core::ffi::c_int {
                    prevCNT = checkConnect(
                        getTwinCtg(
                            *(darrayGet(scaf5, 1 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint),
                        ),
                        ctg,
                    );
                } else {
                    prevCNT = ::core::ptr::null_mut::<CONNECT>();
                }
                cnt = getNextContig(ctg, prevCNT, &raw mut excep);
                while !cnt.is_null() {
                    nextCnt = getNextContig((*cnt).contigID, cnt, &raw mut excep);
                    if excep as ::core::ffi::c_int != 0 && !prevCNT.is_null() {
                        fprintf(
                            __stderrp,
                            b"scaffolding: exception -- prev cnt from %u\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*prevCNT).contigID,
                        );
                    }
                    if !nextCnt.is_null() && (*nextCnt).used() as ::core::ffi::c_int != 0
                    {
                        break;
                    }
                    setConnectUsed(ctg, (*cnt).contigID, 1 as ::core::ffi::c_char);
                    ctg = (*cnt).contigID;
                    len = (len as ::core::ffi::c_uint)
                        .wrapping_add(
                            ((*cnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add((*contig_array.offset(ctg as isize)).length),
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh8 = *contig_array.offset(ctg as isize);
                    (*fresh8)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh9 = *contig_array.offset(bal_ctg as isize);
                    (*fresh9)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    *(darrayPut(gap3, num3 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_int) = (*cnt).gapLen;
                    let fresh10 = num3;
                    num3 = num3 + 1;
                    *(darrayPut(scaf3, fresh10 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = bal_ctg;
                    prevCNT = cnt;
                    cnt = nextCnt;
                }
                if num5 + num3 == 1 as ::core::ffi::c_int {
                    let ref mut fresh11 = *contig_array.offset(i as isize);
                    (*fresh11)
                        .set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                } else {
                    len += overlaplen;
                    sum += len as ::core::ffi::c_longlong;
                    let fresh12 = count;
                    count = count.wrapping_add(1);
                    *length_array.offset(fresh12 as isize) = len as ::core::ffi::c_uint;
                    if num5 + num3 < 1 as ::core::ffi::c_int {
                        fprintf(
                            __stderrp,
                            b"no scaffold created for contig %d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                        );
                    } else {
                        tempCounter = 0 as ::core::ffi::c_int;
                        j = num3 - 1 as ::core::ffi::c_int;
                        while j >= 0 as ::core::ffi::c_int {
                            let fresh13 = tempCounter;
                            tempCounter = tempCounter + 1;
                            *(darrayPut(tempArray, fresh13 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) = *(darrayGet(
                                scaf3,
                                j as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            j -= 1;
                        }
                        j = 0 as ::core::ffi::c_int;
                        while j < num5 {
                            let fresh14 = tempCounter;
                            tempCounter = tempCounter + 1;
                            *(darrayPut(tempArray, fresh14 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) = *(darrayGet(
                                scaf5,
                                j as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            j += 1;
                        }
                        score_array = ckalloc(
                            (tempCounter as usize)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_uint>() as usize,
                                ) as ::core::ffi::c_ulonglong,
                        ) as *mut ::core::ffi::c_uint;
                        let mut now_cnt_weight: ::core::ffi::c_int = 0;
                        let mut curr_ctg_score: ::core::ffi::c_int = 0;
                        let mut pre_score: ::core::ffi::c_int = -(1
                            as ::core::ffi::c_int);
                        let mut prev_id: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        let mut mask_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        let mut score_count: ::core::ffi::c_int = 0
                            as ::core::ffi::c_int;
                        let mut prev_p: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        let mut current_block_133: u64;
                        j = 0 as ::core::ffi::c_int;
                        while j < tempCounter {
                            let mut currId: ::core::ffi::c_int = *(darrayGet(
                                tempArray,
                                j as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                            dh_cnt = getCntBetween(
                                prev_id as ::core::ffi::c_uint,
                                currId as ::core::ffi::c_uint,
                            );
                            if !dh_cnt.is_null() {
                                now_cnt_weight = (*dh_cnt).weight as ::core::ffi::c_int;
                            } else {
                                now_cnt_weight = 0 as ::core::ffi::c_int;
                            }
                            curr_ctg_score = get_ctg_score2(j, tempCounter);
                            if prev_id == 0 as ::core::ffi::c_int {
                                pre_score = curr_ctg_score;
                                prev_id = currId;
                                prev_p = j;
                            } else {
                                if score_mask != 0 {
                                    if now_cnt_weight == 0 as ::core::ffi::c_int
                                        && j > 0 as ::core::ffi::c_int
                                        && j < tempCounter - 1 as ::core::ffi::c_int
                                    {
                                        if pre_score == 0 as ::core::ffi::c_int {
                                            *(darrayPut(tempArray, prev_p as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint) = 0 as ::core::ffi::c_uint;
                                            let ref mut fresh15 = *contig_array
                                                .offset(prev_id as isize);
                                            (*fresh15)
                                                .set_flag(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            let ref mut fresh16 = *contig_array
                                                .offset(
                                                    getTwinCtg(prev_id as ::core::ffi::c_uint) as isize,
                                                );
                                            (*fresh16)
                                                .set_flag(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            mask_num += 1;
                                            current_block_133 = 5706227035632243100;
                                        } else if curr_ctg_score == 0 as ::core::ffi::c_int {
                                            *(darrayPut(tempArray, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint) = 0 as ::core::ffi::c_uint;
                                            let ref mut fresh17 = *contig_array.offset(currId as isize);
                                            (*fresh17)
                                                .set_flag(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            let ref mut fresh18 = *contig_array
                                                .offset(getTwinCtg(currId as ::core::ffi::c_uint) as isize);
                                            (*fresh18)
                                                .set_flag(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            mask_num += 1;
                                            if j < tempCounter - 1 as ::core::ffi::c_int {
                                                current_block_133 = 12705158477165241210;
                                            } else {
                                                current_block_133 = 5706227035632243100;
                                            }
                                        } else {
                                            current_block_133 = 5706227035632243100;
                                        }
                                    } else {
                                        current_block_133 = 5706227035632243100;
                                    }
                                    match current_block_133 {
                                        12705158477165241210 => {}
                                        _ => {
                                            if abs(prev_id - currId) <= 2 as ::core::ffi::c_int
                                                && now_cnt_weight == 0 as ::core::ffi::c_int
                                                && *(darrayGet(tempArray, prev_p as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
                                                && *(darrayGet(tempArray, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
                                            {
                                                mask_num += 1;
                                                if ((*contig_array.offset(prev_id as isize)).cvg
                                                    as ::core::ffi::c_int)
                                                    < (*contig_array.offset(currId as isize)).cvg
                                                        as ::core::ffi::c_int
                                                {
                                                    *(darrayPut(tempArray, prev_p as ::core::ffi::c_longlong)
                                                        as *mut ::core::ffi::c_uint) = 0 as ::core::ffi::c_uint;
                                                    let ref mut fresh19 = *contig_array
                                                        .offset(prev_id as isize);
                                                    (*fresh19)
                                                        .set_flag(
                                                            0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                        );
                                                    let ref mut fresh20 = *contig_array
                                                        .offset(
                                                            getTwinCtg(prev_id as ::core::ffi::c_uint) as isize,
                                                        );
                                                    (*fresh20)
                                                        .set_flag(
                                                            0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                        );
                                                    current_block_133 = 9508502311343125869;
                                                } else {
                                                    *(darrayPut(tempArray, j as ::core::ffi::c_longlong)
                                                        as *mut ::core::ffi::c_uint) = 0 as ::core::ffi::c_uint;
                                                    let ref mut fresh21 = *contig_array.offset(currId as isize);
                                                    (*fresh21)
                                                        .set_flag(
                                                            0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                        );
                                                    let ref mut fresh22 = *contig_array
                                                        .offset(getTwinCtg(currId as ::core::ffi::c_uint) as isize);
                                                    (*fresh22)
                                                        .set_flag(
                                                            0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                        );
                                                    if j < tempCounter - 1 as ::core::ffi::c_int {
                                                        current_block_133 = 12705158477165241210;
                                                    } else {
                                                        current_block_133 = 9508502311343125869;
                                                    }
                                                }
                                            } else {
                                                current_block_133 = 9508502311343125869;
                                            }
                                        }
                                    }
                                } else {
                                    current_block_133 = 9508502311343125869;
                                }
                                match current_block_133 {
                                    12705158477165241210 => {}
                                    _ => {
                                        if *(darrayGet(tempArray, prev_p as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
                                        {
                                            let fresh23 = score_count;
                                            score_count = score_count + 1;
                                            *score_array.offset(fresh23 as isize) = pre_score
                                                as ::core::ffi::c_uint;
                                        }
                                        pre_score = curr_ctg_score;
                                        prev_id = currId;
                                        prev_p = j;
                                    }
                                }
                            }
                            j += 1;
                        }
                        if *(darrayGet(tempArray, prev_p as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint
                        {
                            let fresh24 = score_count;
                            score_count = score_count + 1;
                            *score_array.offset(fresh24 as isize) = pre_score
                                as ::core::ffi::c_uint;
                        }
                        if score_mask == 1 as ::core::ffi::c_int
                            && (num3 + num5 > 5 as ::core::ffi::c_int
                                && score_count < 2 as ::core::ffi::c_int
                                || score_count == 1 as ::core::ffi::c_int)
                        {
                            free(score_array as *mut ::core::ffi::c_void);
                            count = count.wrapping_sub(1);
                            sum -= len as ::core::ffi::c_longlong;
                            j = 0 as ::core::ffi::c_int;
                            while j < num3 {
                                ctg = *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint);
                                let ref mut fresh25 = *contig_array.offset(ctg as isize);
                                (*fresh25)
                                    .set_flag(
                                        0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                    );
                                let ref mut fresh26 = *contig_array
                                    .offset(getTwinCtg(ctg) as isize);
                                (*fresh26)
                                    .set_flag(
                                        0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                    );
                                j += 1;
                            }
                            j = 0 as ::core::ffi::c_int;
                            while j < num5 {
                                ctg = *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint);
                                let ref mut fresh27 = *contig_array.offset(ctg as isize);
                                (*fresh27)
                                    .set_flag(
                                        0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                    );
                                let ref mut fresh28 = *contig_array
                                    .offset(getTwinCtg(ctg) as isize);
                                (*fresh28)
                                    .set_flag(
                                        0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                    );
                                j += 1;
                            }
                        } else {
                            fprintf(
                                fp,
                                b">scaffold%d %d %d %d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                count,
                                score_count,
                                len,
                                num3 + num5,
                                mask_num,
                            );
                            fprintf(
                                fo,
                                b">scaffold%d %d %d %d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                count,
                                score_count,
                                len,
                                num3 + num5,
                                mask_num,
                            );
                            prev_ctg = 0 as ::core::ffi::c_uint;
                            len = prev_ctg as ::core::ffi::c_int;
                            tempCounter = 0 as ::core::ffi::c_int;
                            score_count = 0 as ::core::ffi::c_int;
                            j = num3 - 1 as ::core::ffi::c_int;
                            while j >= 0 as ::core::ffi::c_int {
                                let mut now_cnt_weigth: ::core::ffi::c_int = 0
                                    as ::core::ffi::c_int;
                                let mut nextid: ::core::ffi::c_int = 0;
                                let mut start: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                let mut currId_0: ::core::ffi::c_int = *(darrayGet(
                                    scaf3,
                                    j as ::core::ffi::c_longlong,
                                ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                let fresh29 = tempCounter;
                                tempCounter = tempCounter + 1;
                                let mut tmpid: ::core::ffi::c_int = *(darrayGet(
                                    tempArray,
                                    fresh29 as ::core::ffi::c_longlong,
                                ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                if tmpid == 0 as ::core::ffi::c_int {
                                    if j == num3 - 1 as ::core::ffi::c_int {
                                        len = 0 as ::core::ffi::c_int;
                                    } else {
                                        len = (len as ::core::ffi::c_uint)
                                            .wrapping_add(
                                                (*contig_array
                                                    .offset(
                                                        *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .length
                                                    .wrapping_add(
                                                        *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                    ),
                                            ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                        let mut tmpgap: ::core::ffi::c_int = (*contig_array
                                            .offset(
                                                *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint) as isize,
                                            ))
                                            .length
                                            .wrapping_add(
                                                *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                            ) as ::core::ffi::c_int;
                                        gap = (gap as ::core::ffi::c_int
                                            + if tmpgap > 0 as ::core::ffi::c_int {
                                                tmpgap
                                            } else {
                                                0 as ::core::ffi::c_int
                                            }) as ::core::ffi::c_short;
                                    }
                                } else {
                                    if j > 0 as ::core::ffi::c_int {
                                        nextid = *(darrayGet(
                                            tempArray,
                                            (tempCounter + start) as ::core::ffi::c_longlong,
                                        ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                        while nextid == 0 as ::core::ffi::c_int
                                            && (tempCounter + start + 1 as ::core::ffi::c_int)
                                                < num3 + num5
                                        {
                                            start += 1;
                                            nextid = *(darrayGet(
                                                tempArray,
                                                (tempCounter + start) as ::core::ffi::c_longlong,
                                            ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                        }
                                    } else {
                                        nextid = i as ::core::ffi::c_int;
                                    }
                                    let mut dh_cnt_0: *mut CONNECT = getCntBetween(
                                        currId_0 as ::core::ffi::c_uint,
                                        nextid as ::core::ffi::c_uint,
                                    );
                                    if !dh_cnt_0.is_null() {
                                        now_cnt_weigth = (*dh_cnt_0).weight as ::core::ffi::c_int;
                                    } else {
                                        now_cnt_weigth = 0 as ::core::ffi::c_int;
                                    }
                                    let fresh30 = score_count;
                                    score_count = score_count + 1;
                                    curr_ctg_score = *score_array.offset(fresh30 as isize)
                                        as ::core::ffi::c_int;
                                    if score_mask == 1 as ::core::ffi::c_int
                                        && curr_ctg_score == 0 as ::core::ffi::c_int
                                        && num3 + num5 > 2 as ::core::ffi::c_int
                                        && (j == num3 - 1 as ::core::ffi::c_int
                                            && (*contig_array.offset(nextid as isize)).length
                                                < 200 as ::core::ffi::c_uint
                                            && num3 + num5 > 5 as ::core::ffi::c_int
                                            || now_cnt_weigth == 0 as ::core::ffi::c_int
                                                && j > 0 as ::core::ffi::c_int)
                                    {
                                        if j == num3 - 1 as ::core::ffi::c_int {
                                            len = 0 as ::core::ffi::c_int;
                                        } else {
                                            len = (len as ::core::ffi::c_uint)
                                                .wrapping_add(
                                                    (*contig_array
                                                        .offset(
                                                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_uint) as isize,
                                                        ))
                                                        .length
                                                        .wrapping_add(
                                                            *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                        ),
                                                ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                            let mut tmpgap_0: ::core::ffi::c_int = (*contig_array
                                                .offset(
                                                    *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                        as *mut ::core::ffi::c_uint) as isize,
                                                ))
                                                .length
                                                .wrapping_add(
                                                    *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                                        as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                ) as ::core::ffi::c_int;
                                            gap = (gap as ::core::ffi::c_int
                                                + if tmpgap_0 > 0 as ::core::ffi::c_int {
                                                    tmpgap_0
                                                } else {
                                                    0 as ::core::ffi::c_int
                                                }) as ::core::ffi::c_short;
                                        }
                                    } else {
                                        if isLargerThanTwin(
                                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint),
                                        ) == 0
                                        {
                                            fprintf(
                                                fp,
                                                b"%-10d %-10d +   %d  %d  %d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *index_array
                                                    .offset(
                                                        *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ),
                                                len,
                                                (*contig_array
                                                    .offset(
                                                        *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .length
                                                    .wrapping_add(overlaplen as ::core::ffi::c_uint),
                                                now_cnt_weigth,
                                                curr_ctg_score,
                                            );
                                            weak = printCnts(
                                                fp,
                                                *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint),
                                            );
                                        } else {
                                            fprintf(
                                                fp,
                                                b"%-10d %-10d -   %d  %d  %d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *index_array
                                                    .offset(
                                                        getTwinCtg(
                                                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_uint),
                                                        ) as isize,
                                                    ),
                                                len,
                                                (*contig_array
                                                    .offset(
                                                        *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .length
                                                    .wrapping_add(overlaplen as ::core::ffi::c_uint),
                                                now_cnt_weigth,
                                                curr_ctg_score,
                                            );
                                            weak = printCnts(
                                                fp,
                                                *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint),
                                            );
                                        }
                                        if prev_ctg != 0 {
                                            num_trace = 0 as ::core::ffi::c_int;
                                            num_route = num_trace;
                                            traceAlongArc(
                                                *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint),
                                                prev_ctg,
                                                max_steps as ::core::ffi::c_int,
                                                gap as ::core::ffi::c_int - ins_size_var,
                                                gap as ::core::ffi::c_int + ins_size_var,
                                                0 as ::core::ffi::c_int,
                                                0 as ::core::ffi::c_int,
                                                &raw mut num_route,
                                            );
                                            if num_route == 1 as ::core::ffi::c_int {
                                                output1gap(fo, max_steps as ::core::ffi::c_int);
                                                gap_c += 1;
                                            }
                                        }
                                        fprintf(
                                            fo,
                                            b"%-10d %-10d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint),
                                            len,
                                        );
                                        len = (len as ::core::ffi::c_uint)
                                            .wrapping_add(
                                                (*contig_array
                                                    .offset(
                                                        *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .length
                                                    .wrapping_add(
                                                        *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                    ),
                                            ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                        prev_ctg = *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_uint);
                                        gap = (if *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_int) > 0 as ::core::ffi::c_int
                                        {
                                            *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_int)
                                        } else {
                                            0 as ::core::ffi::c_int
                                        }) as ::core::ffi::c_short;
                                    }
                                }
                                j -= 1;
                            }
                            j = 0 as ::core::ffi::c_int;
                            while j < num5 {
                                let mut now_cnt_weigth_0: ::core::ffi::c_int = 0
                                    as ::core::ffi::c_int;
                                let mut currId_1: ::core::ffi::c_int = 0;
                                let mut nextid_0: ::core::ffi::c_int = 0;
                                let mut start_0: ::core::ffi::c_int = 0
                                    as ::core::ffi::c_int;
                                currId_1 = *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                let fresh31 = tempCounter;
                                tempCounter = tempCounter + 1;
                                let mut tmpid_0: ::core::ffi::c_int = *(darrayGet(
                                    tempArray,
                                    fresh31 as ::core::ffi::c_longlong,
                                ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                if tmpid_0 == 0 as ::core::ffi::c_int {
                                    if !(j == num5 - 1 as ::core::ffi::c_int) {
                                        len = (len as ::core::ffi::c_uint)
                                            .wrapping_add(
                                                (*contig_array
                                                    .offset(
                                                        *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .length
                                                    .wrapping_add(
                                                        *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                    ),
                                            ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                        let mut tmpgap_1: ::core::ffi::c_int = (*contig_array
                                            .offset(
                                                *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint) as isize,
                                            ))
                                            .length
                                            .wrapping_add(
                                                *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                            ) as ::core::ffi::c_int;
                                        gap = (gap as ::core::ffi::c_int
                                            + if tmpgap_1 > 0 as ::core::ffi::c_int {
                                                tmpgap_1
                                            } else {
                                                0 as ::core::ffi::c_int
                                            }) as ::core::ffi::c_short;
                                    }
                                } else {
                                    if j < num5 - 1 as ::core::ffi::c_int {
                                        nextid_0 = *(darrayGet(
                                            tempArray,
                                            (tempCounter + start_0) as ::core::ffi::c_longlong,
                                        ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                        while nextid_0 == 0 as ::core::ffi::c_int
                                            && (tempCounter + start_0 + 1 as ::core::ffi::c_int)
                                                < num3 + num5
                                        {
                                            start_0 += 1;
                                            nextid_0 = *(darrayGet(
                                                tempArray,
                                                (tempCounter + start_0) as ::core::ffi::c_longlong,
                                            ) as *mut ::core::ffi::c_uint) as ::core::ffi::c_int;
                                        }
                                        let mut dh_cnt_1: *mut CONNECT = getCntBetween(
                                            currId_1 as ::core::ffi::c_uint,
                                            nextid_0 as ::core::ffi::c_uint,
                                        );
                                        if !dh_cnt_1.is_null() {
                                            now_cnt_weigth_0 = (*dh_cnt_1).weight as ::core::ffi::c_int;
                                        } else {
                                            now_cnt_weigth_0 = 0 as ::core::ffi::c_int;
                                        }
                                    }
                                    let fresh32 = score_count;
                                    score_count = score_count + 1;
                                    curr_ctg_score = *score_array.offset(fresh32 as isize)
                                        as ::core::ffi::c_int;
                                    if score_mask == 1 as ::core::ffi::c_int
                                        && curr_ctg_score == 0 as ::core::ffi::c_int
                                        && num3 + num5 > 2 as ::core::ffi::c_int
                                        && (j == num5 - 1 as ::core::ffi::c_int
                                            && (*contig_array
                                                .offset(
                                                    *(darrayGet(
                                                        scaf5,
                                                        (j - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
                                                    ) as *mut ::core::ffi::c_uint) as isize,
                                                ))
                                                .length < 200 as ::core::ffi::c_uint
                                            && num3 + num5 > 5 as ::core::ffi::c_int
                                            || j != num5 - 1 as ::core::ffi::c_int
                                                && now_cnt_weigth_0 == 0 as ::core::ffi::c_int)
                                    {
                                        if !(j == num5 - 1 as ::core::ffi::c_int) {
                                            len = (len as ::core::ffi::c_uint)
                                                .wrapping_add(
                                                    (*contig_array
                                                        .offset(
                                                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_uint) as isize,
                                                        ))
                                                        .length
                                                        .wrapping_add(
                                                            *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                        ),
                                                ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                            let mut tmpgap_2: ::core::ffi::c_int = (*contig_array
                                                .offset(
                                                    *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                        as *mut ::core::ffi::c_uint) as isize,
                                                ))
                                                .length
                                                .wrapping_add(
                                                    *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                                        as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                ) as ::core::ffi::c_int;
                                            gap = (gap as ::core::ffi::c_int
                                                + if tmpgap_2 > 0 as ::core::ffi::c_int {
                                                    tmpgap_2
                                                } else {
                                                    0 as ::core::ffi::c_int
                                                }) as ::core::ffi::c_short;
                                        }
                                    } else {
                                        if isLargerThanTwin(
                                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint),
                                        ) == 0
                                        {
                                            fprintf(
                                                fp,
                                                b"%-10d %-10d +   %d  %d  %d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *index_array
                                                    .offset(
                                                        *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ),
                                                len,
                                                (*contig_array
                                                    .offset(
                                                        *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .length
                                                    .wrapping_add(overlaplen as ::core::ffi::c_uint),
                                                now_cnt_weigth_0,
                                                curr_ctg_score,
                                            );
                                            weak = printCnts(
                                                fp,
                                                *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint),
                                            );
                                        } else {
                                            fprintf(
                                                fp,
                                                b"%-10d %-10d -   %d  %d  %d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *index_array
                                                    .offset(
                                                        getTwinCtg(
                                                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_uint),
                                                        ) as isize,
                                                    ),
                                                len,
                                                (*contig_array
                                                    .offset(
                                                        *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                            as *mut ::core::ffi::c_uint) as isize,
                                                    ))
                                                    .length
                                                    .wrapping_add(overlaplen as ::core::ffi::c_uint),
                                                now_cnt_weigth_0,
                                                curr_ctg_score,
                                            );
                                            weak = printCnts(
                                                fp,
                                                *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint),
                                            );
                                        }
                                        if prev_ctg != 0 {
                                            num_trace = 0 as ::core::ffi::c_int;
                                            num_route = num_trace;
                                            traceAlongArc(
                                                *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_uint),
                                                prev_ctg,
                                                max_steps as ::core::ffi::c_int,
                                                gap as ::core::ffi::c_int - ins_size_var,
                                                gap as ::core::ffi::c_int + ins_size_var,
                                                0 as ::core::ffi::c_int,
                                                0 as ::core::ffi::c_int,
                                                &raw mut num_route,
                                            );
                                            if num_route == 1 as ::core::ffi::c_int {
                                                output1gap(fo, max_steps as ::core::ffi::c_int);
                                                gap_c += 1;
                                            }
                                        }
                                        fprintf(
                                            fo,
                                            b"%-10d %-10d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint),
                                            len,
                                        );
                                        if j < num5 - 1 as ::core::ffi::c_int {
                                            len = (len as ::core::ffi::c_uint)
                                                .wrapping_add(
                                                    (*contig_array
                                                        .offset(
                                                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_uint) as isize,
                                                        ))
                                                        .length
                                                        .wrapping_add(
                                                            *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                                                as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                                        ),
                                                ) as ::core::ffi::c_int as ::core::ffi::c_int;
                                            prev_ctg = *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint);
                                            gap = (if *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_int) > 0 as ::core::ffi::c_int
                                            {
                                                *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                                    as *mut ::core::ffi::c_int)
                                            } else {
                                                0 as ::core::ffi::c_int
                                            }) as ::core::ffi::c_short;
                                        }
                                    }
                                }
                                j += 1;
                            }
                            free(score_array as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    freeDarray(scaf3);
    freeDarray(scaf5);
    freeDarray(gap3);
    freeDarray(gap5);
    freeDarray(tempArray);
    fclose(fp);
    fclose(fo);
    fprintf(
        __stderrp,
        b"\nThe final rank\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if count == 0 as ::core::ffi::c_uint {
        fprintf(
            __stderrp,
            b"\n\nNo scaffold was constructed.\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        free(length_array as *mut ::core::ffi::c_void);
        j = 0 as ::core::ffi::c_int;
        while j < max_n_routes {
            free(*found_routes.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
        free(found_routes as *mut ::core::ffi::c_void);
        free(so_far as *mut ::core::ffi::c_void);
        return;
    }
    fprintf(
        __stderrp,
        b"\n*******************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b" Scaffold number                  %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count,
    );
    fprintf(
        __stderrp,
        b" In-scaffold contig number        %u\n\0" as *const u8
            as *const ::core::ffi::c_char,
        num_lctg.wrapping_div(2 as ::core::ffi::c_uint),
    );
    fprintf(
        __stderrp,
        b" Total scaffold length            %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        sum,
    );
    fprintf(
        __stderrp,
        b" Average scaffold length          %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        sum / count as ::core::ffi::c_longlong,
    );
    fprintf(
        __stderrp,
        b" Filled gap number                %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        gap_c,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint) < len_cut
            || (*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0)
        {
            let fresh33 = count;
            count = count.wrapping_add(1);
            *length_array.offset(fresh33 as isize) = (*contig_array.offset(i as isize))
                .length;
            sum += (*contig_array.offset(i as isize)).length as ::core::ffi::c_longlong;
            if isSmallerThanTwin(i) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    let mut total_len: ::core::ffi::c_longlong = sum;
    qsort(
        length_array as *mut ::core::ffi::c_void,
        count as size_t,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    N50 = (sum as ::core::ffi::c_double * 0.5f64) as ::core::ffi::c_longlong;
    N90 = (sum as ::core::ffi::c_double * 0.9f64) as ::core::ffi::c_longlong;
    let mut N50length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut N90length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    flag = 0 as ::core::ffi::c_int;
    sum = flag as ::core::ffi::c_longlong;
    j = count.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    while j >= 0 as ::core::ffi::c_int {
        sum += *length_array.offset(j as isize) as ::core::ffi::c_longlong;
        if flag == 0 && sum >= N50 && N50length == 0 as ::core::ffi::c_int {
            N50length = *length_array.offset(j as isize) as ::core::ffi::c_int;
            flag += 1;
        }
        if sum >= N90 && N90length == 0 as ::core::ffi::c_int {
            N90length = *length_array.offset(j as isize) as ::core::ffi::c_int;
            break;
        } else {
            j -= 1;
        }
    }
    fprintf(
        __stderrp,
        b" Longest scaffold                 %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        *length_array.offset(count.wrapping_sub(1 as ::core::ffi::c_uint) as isize),
    );
    fprintf(
        __stderrp,
        b" Scaffold and singleton number    %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count,
    );
    fprintf(
        __stderrp,
        b" Scaffold and singleton length    %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        total_len,
    );
    fprintf(
        __stderrp,
        b" Average length                   %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        total_len / count as ::core::ffi::c_longlong,
    );
    fprintf(
        __stderrp,
        b" N50                              %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        N50length,
    );
    fprintf(
        __stderrp,
        b" N90                              %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        N90length,
    );
    fprintf(
        __stderrp,
        b" Weak points                      %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        weakCounter,
    );
    fprintf(
        __stderrp,
        b"\n*******************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(__stdoutp);
    free(length_array as *mut ::core::ffi::c_void);
    j = 0 as ::core::ffi::c_int;
    while j < max_n_routes {
        free(*found_routes.offset(j as isize) as *mut ::core::ffi::c_void);
        j += 1;
    }
    free(found_routes as *mut ::core::ffi::c_void);
    free(so_far as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn scaffold_count(
    mut rank: ::core::ffi::c_int,
    mut len_cut: ::core::ffi::c_uint,
) {
    static mut scaf3_0: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
    static mut scaf5_0: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
    static mut gap3_0: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
    static mut gap5_0: *mut DARRAY = ::core::ptr::null::<DARRAY>() as *mut DARRAY;
    let mut prev_ctg: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut length_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut num_lctg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint = 0;
    let mut max_steps: ::core::ffi::c_uint = 5 as ::core::ffi::c_uint;
    let mut num5: ::core::ffi::c_int = 0;
    let mut num3: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut num_route: ::core::ffi::c_int = 0;
    let mut gap_c: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut gap: ::core::ffi::c_short = 0 as ::core::ffi::c_short;
    let mut sum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut N50: ::core::ffi::c_longlong = 0;
    let mut N90: ::core::ffi::c_longlong = 0;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut nextCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut excep: boolean = 0;
    so_far = ckalloc(
        (max_n_routes as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    found_routes = ckalloc(
        (max_n_routes as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_int;
    while j < max_n_routes {
        let ref mut fresh60 = *found_routes.offset(j as isize);
        *fresh60 = ckalloc(
            (max_steps as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_uint;
        j += 1;
    }
    length_array = ckalloc(
        (num_ctg.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        *length_array.offset(i as isize) = 0 as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if *index_array.offset(i as isize) > 0 as ::core::ffi::c_uint {
            *length_array.offset(*index_array.offset(i as isize) as isize) = i;
        }
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        *index_array.offset(i as isize) = *length_array.offset(i as isize);
        i = i.wrapping_add(1);
    }
    orig2new = 0 as boolean;
    scaf3_0 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    scaf5_0 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    gap3_0 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    gap5_0 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let ref mut fresh61 = *contig_array.offset(i as isize);
        (*fresh61).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if (*contig_array.offset(i as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint) >= len_cut
        {
            num_lctg = num_lctg.wrapping_add(1);
            if !((*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0
                || (*contig_array.offset(i as isize)).mask() as ::core::ffi::c_int != 0
                || (*contig_array.offset(i as isize)).downwardConnect.is_null()
                || validConnect(i, ::core::ptr::null_mut::<CONNECT>()) == 0)
            {
                num3 = 0 as ::core::ffi::c_int;
                num5 = num3;
                ctg = i;
                let fresh62 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5_0, fresh62 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh63 = *contig_array.offset(i as isize);
                (*fresh63).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                bal_ctg = getTwinCtg(ctg);
                let ref mut fresh64 = *contig_array.offset(bal_ctg as isize);
                (*fresh64).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                len = (*contig_array.offset(i as isize)).length as ::core::ffi::c_int;
                prevCNT = ::core::ptr::null_mut::<CONNECT>();
                cnt = getNextContig(ctg, prevCNT, &raw mut excep);
                while !cnt.is_null() {
                    nextCnt = getNextContig((*cnt).contigID, cnt, &raw mut excep);
                    if excep as ::core::ffi::c_int != 0 && !prevCNT.is_null() {
                        fprintf(
                            __stderrp,
                            b"scaffolding: exception --- prev cnt from %u\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*prevCNT).contigID,
                        );
                    }
                    if !nextCnt.is_null() && (*nextCnt).used() as ::core::ffi::c_int != 0
                    {
                        break;
                    }
                    setConnectUsed(ctg, (*cnt).contigID, 1 as ::core::ffi::c_char);
                    *(darrayPut(
                        gap5_0,
                        (num5 - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
                    ) as *mut ::core::ffi::c_int) = (*cnt).gapLen;
                    ctg = (*cnt).contigID;
                    let fresh65 = num5;
                    num5 = num5 + 1;
                    *(darrayPut(scaf5_0, fresh65 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = ctg;
                    len = (len as ::core::ffi::c_uint)
                        .wrapping_add(
                            ((*cnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add((*contig_array.offset(ctg as isize)).length),
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh66 = *contig_array.offset(ctg as isize);
                    (*fresh66)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh67 = *contig_array.offset(bal_ctg as isize);
                    (*fresh67)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    prevCNT = cnt;
                    cnt = nextCnt;
                }
                ctg = getTwinCtg(i);
                if num5 >= 2 as ::core::ffi::c_int {
                    prevCNT = checkConnect(
                        getTwinCtg(
                            *(darrayGet(scaf5_0, 1 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint),
                        ),
                        ctg,
                    );
                } else {
                    prevCNT = ::core::ptr::null_mut::<CONNECT>();
                }
                cnt = getNextContig(ctg, prevCNT, &raw mut excep);
                while !cnt.is_null() {
                    nextCnt = getNextContig((*cnt).contigID, cnt, &raw mut excep);
                    if excep as ::core::ffi::c_int != 0 && !prevCNT.is_null() {
                        fprintf(
                            __stderrp,
                            b"scaffolding: exception -- prev cnt from %u\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            (*prevCNT).contigID,
                        );
                    }
                    if !nextCnt.is_null() && (*nextCnt).used() as ::core::ffi::c_int != 0
                    {
                        break;
                    }
                    setConnectUsed(ctg, (*cnt).contigID, 1 as ::core::ffi::c_char);
                    ctg = (*cnt).contigID;
                    len = (len as ::core::ffi::c_uint)
                        .wrapping_add(
                            ((*cnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add((*contig_array.offset(ctg as isize)).length),
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh68 = *contig_array.offset(ctg as isize);
                    (*fresh68)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh69 = *contig_array.offset(bal_ctg as isize);
                    (*fresh69)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    *(darrayPut(gap3_0, num3 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_int) = (*cnt).gapLen;
                    let fresh70 = num3;
                    num3 = num3 + 1;
                    *(darrayPut(scaf3_0, fresh70 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = bal_ctg;
                    prevCNT = cnt;
                    cnt = nextCnt;
                }
                len += overlaplen;
                sum += len as ::core::ffi::c_longlong;
                let fresh71 = count;
                count = count.wrapping_add(1);
                *length_array.offset(fresh71 as isize) = len as ::core::ffi::c_uint;
                if num5 + num3 < 1 as ::core::ffi::c_int {
                    fprintf(
                        __stderrp,
                        b"no scaffold created for contig %d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        i,
                    );
                } else {
                    prev_ctg = 0 as ::core::ffi::c_uint;
                    len = prev_ctg as ::core::ffi::c_int;
                    j = num3 - 1 as ::core::ffi::c_int;
                    while j >= 0 as ::core::ffi::c_int {
                        if prev_ctg != 0 {
                            num_trace = 0 as ::core::ffi::c_int;
                            num_route = num_trace;
                            traceAlongArc(
                                *(darrayGet(scaf3_0, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint),
                                prev_ctg,
                                max_steps as ::core::ffi::c_int,
                                gap as ::core::ffi::c_int - ins_size_var,
                                gap as ::core::ffi::c_int + ins_size_var,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                &raw mut num_route,
                            );
                            if num_route == 1 as ::core::ffi::c_int {
                                gap_c += 1;
                            }
                        }
                        len = (len as ::core::ffi::c_uint)
                            .wrapping_add(
                                (*contig_array
                                    .offset(
                                        *(darrayGet(scaf3_0, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_uint) as isize,
                                    ))
                                    .length
                                    .wrapping_add(
                                        *(darrayGet(gap3_0, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                    ),
                            ) as ::core::ffi::c_int as ::core::ffi::c_int;
                        prev_ctg = *(darrayGet(scaf3_0, j as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint);
                        gap = (if *(darrayGet(gap3_0, j as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_int) > 0 as ::core::ffi::c_int
                        {
                            *(darrayGet(gap3_0, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_int)
                        } else {
                            0 as ::core::ffi::c_int
                        }) as ::core::ffi::c_short;
                        j -= 1;
                    }
                    j = 0 as ::core::ffi::c_int;
                    while j < num5 {
                        if prev_ctg != 0 {
                            num_trace = 0 as ::core::ffi::c_int;
                            num_route = num_trace;
                            traceAlongArc(
                                *(darrayGet(scaf5_0, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint),
                                prev_ctg,
                                max_steps as ::core::ffi::c_int,
                                gap as ::core::ffi::c_int - ins_size_var,
                                gap as ::core::ffi::c_int + ins_size_var,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                &raw mut num_route,
                            );
                            if num_route == 1 as ::core::ffi::c_int {
                                gap_c += 1;
                            }
                        }
                        if j < num5 - 1 as ::core::ffi::c_int {
                            len = (len as ::core::ffi::c_uint)
                                .wrapping_add(
                                    (*contig_array
                                        .offset(
                                            *(darrayGet(scaf5_0, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_uint) as isize,
                                        ))
                                        .length
                                        .wrapping_add(
                                            *(darrayGet(gap5_0, j as ::core::ffi::c_longlong)
                                                as *mut ::core::ffi::c_int) as ::core::ffi::c_uint,
                                        ),
                                ) as ::core::ffi::c_int as ::core::ffi::c_int;
                            prev_ctg = *(darrayGet(scaf5_0, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                            gap = (if *(darrayGet(gap5_0, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_int) > 0 as ::core::ffi::c_int
                            {
                                *(darrayGet(gap5_0, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_int)
                            } else {
                                0 as ::core::ffi::c_int
                            }) as ::core::ffi::c_short;
                        }
                        j += 1;
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    freeDarray(scaf3_0);
    freeDarray(scaf5_0);
    freeDarray(gap3_0);
    freeDarray(gap5_0);
    if count == 0 as ::core::ffi::c_uint {
        fprintf(
            __stderrp,
            b"\n\nNo scaffold was constructed.\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        free(length_array as *mut ::core::ffi::c_void);
        j = 0 as ::core::ffi::c_int;
        while j < max_n_routes {
            free(*found_routes.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
        free(found_routes as *mut ::core::ffi::c_void);
        free(so_far as *mut ::core::ffi::c_void);
        return;
    }
    fprintf(
        __stderrp,
        b"\nRank %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        rank,
    );
    fprintf(
        __stderrp,
        b" Scaffold number                  %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count,
    );
    fprintf(
        __stderrp,
        b" In-scaffold contig number        %u\n\0" as *const u8
            as *const ::core::ffi::c_char,
        num_lctg.wrapping_div(2 as ::core::ffi::c_uint),
    );
    fprintf(
        __stderrp,
        b" Total scaffold length            %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        sum,
    );
    fprintf(
        __stderrp,
        b" Average scaffold length          %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        sum / count as ::core::ffi::c_longlong,
    );
    fprintf(
        __stderrp,
        b" Filled gap number                %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        gap_c,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint) < len_cut
            || (*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0)
        {
            let fresh72 = count;
            count = count.wrapping_add(1);
            *length_array.offset(fresh72 as isize) = (*contig_array.offset(i as isize))
                .length;
            sum += (*contig_array.offset(i as isize)).length as ::core::ffi::c_longlong;
            if isSmallerThanTwin(i) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    let mut total_len: ::core::ffi::c_long = sum as ::core::ffi::c_long;
    qsort(
        length_array as *mut ::core::ffi::c_void,
        count as size_t,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    N50 = (sum as ::core::ffi::c_double * 0.5f64) as ::core::ffi::c_longlong;
    N90 = (sum as ::core::ffi::c_double * 0.9f64) as ::core::ffi::c_longlong;
    let mut N50length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut N90length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    flag = 0 as ::core::ffi::c_int;
    sum = flag as ::core::ffi::c_longlong;
    j = count.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    while j >= 0 as ::core::ffi::c_int {
        sum += *length_array.offset(j as isize) as ::core::ffi::c_longlong;
        if flag == 0 && sum >= N50 && N50length == 0 as ::core::ffi::c_int {
            N50length = *length_array.offset(j as isize) as ::core::ffi::c_int;
            flag += 1;
        }
        if sum >= N90 && N90length == 0 as ::core::ffi::c_int {
            N90length = *length_array.offset(j as isize) as ::core::ffi::c_int;
            break;
        } else {
            j -= 1;
        }
    }
    fprintf(
        __stderrp,
        b" Longest scaffold                 %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        *length_array.offset(count.wrapping_sub(1 as ::core::ffi::c_uint) as isize),
    );
    fprintf(
        __stderrp,
        b" Scaffold and singleton number    %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count,
    );
    fprintf(
        __stderrp,
        b" Scaffold and singleton length    %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        total_len,
    );
    fprintf(
        __stderrp,
        b" Average length                   %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        total_len / count as ::core::ffi::c_long,
    );
    fprintf(
        __stderrp,
        b" N50                              %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        N50length,
    );
    fprintf(
        __stderrp,
        b" N90                              %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        N90length,
    );
    free(length_array as *mut ::core::ffi::c_void);
    j = 0 as ::core::ffi::c_int;
    while j < max_n_routes {
        free(*found_routes.offset(j as isize) as *mut ::core::ffi::c_void);
        j += 1;
    }
    free(found_routes as *mut ::core::ffi::c_void);
    free(so_far as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn outputLinks(mut fp: *mut FILE, mut insertS: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut bal_toCtg: ::core::ffi::c_uint = 0;
    let mut cnts: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    fprintf(
        fp,
        b"id contigID\tgapLen\tweight\tinsertS\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        cnts = (*contig_array.offset(i as isize)).downwardConnect;
        bal_ctg = getTwinCtg(i);
        while !cnts.is_null() {
            if ((*cnts).weight as ::core::ffi::c_int) < 1 as ::core::ffi::c_int {
                cnts = (*cnts).next as *mut CONNECT;
            } else {
                fprintf(
                    fp,
                    b"%-10d %-10d\t%d\t%d\t%d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    (*cnts).contigID,
                    (*cnts).gapLen,
                    (*cnts).weight as ::core::ffi::c_int,
                    insertS,
                );
                (*cnts).weight = 0 as ::core::ffi::c_uchar;
                bal_toCtg = getTwinCtg((*cnts).contigID);
                temp_cnt = getCntBetween(bal_toCtg, bal_ctg);
                if !temp_cnt.is_null() {
                    (*temp_cnt).weight = 0 as ::core::ffi::c_uchar;
                }
                cnts = (*cnts).next as *mut CONNECT;
            }
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PE2Links(mut infile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut linkF: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut i: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut j: ::core::ffi::c_uint = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.links\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    let mut filesOK: boolean = check_file(&raw mut name as *mut ::core::ffi::c_char);
    if filesOK != 0 {
        fprintf(
            __stderrp,
            b"File %s exists, skip creating the links...\n\0" as *const u8
                as *const ::core::ffi::c_char,
            &raw mut name as *mut ::core::ffi::c_char,
        );
        return;
    }
    linkF = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if pes.is_null() {
        loadPEgrads(infile);
    }
    fprintf(
        __stderrp,
        b"*****************************************************\nStart to load paired-end reads information.\n\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    if COMPATIBLE_MODE == 1 as ::core::ffi::c_int {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.readOnContig\0" as *const u8 as *const ::core::ffi::c_char,
            infile,
        );
        fp1 = ckopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    } else {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.readOnContig.gz\0" as *const u8 as *const ::core::ffi::c_char,
            infile,
        );
        fp2 = gzopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut gzFile;
    }
    lineLen = 1024 as ::core::ffi::c_int;
    line = ckalloc(
        (lineLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    if COMPATIBLE_MODE == 1 as ::core::ffi::c_int {
        fgets(line, lineLen, fp1);
    } else {
        gzgets(fp2 as gzFile, line, lineLen);
    }
    *line.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        createCntMemManager();
        createCntLookupTable();
        newCntCounter = 0 as ::core::ffi::c_longlong;
        if COMPATIBLE_MODE == 1 as ::core::ffi::c_int {
            flag += connectByPE_grad(fp1, i, line);
        } else {
            flag += connectByPE_grad_gz(fp2, i, line);
        }
        fprintf(
            __stderrp,
            b"%lld new connections.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            newCntCounter / 2 as ::core::ffi::c_longlong,
        );
        if flag == 0 {
            destroyConnectMem();
            deleteCntLookupTable();
            j = 1 as ::core::ffi::c_uint;
            while j <= num_ctg {
                let ref mut fresh164 = (*contig_array.offset(j as isize))
                    .downwardConnect;
                *fresh164 = ::core::ptr::null_mut::<CONNECT>();
                j = j.wrapping_add(1);
            }
            fprintf(__stderrp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        } else {
            flag = 0 as ::core::ffi::c_int;
            outputLinks(linkF, (*pes.offset(i as isize)).insertS);
            destroyConnectMem();
            deleteCntLookupTable();
            j = 1 as ::core::ffi::c_uint;
            while j <= num_ctg {
                let ref mut fresh165 = (*contig_array.offset(j as isize))
                    .downwardConnect;
                *fresh165 = ::core::ptr::null_mut::<CONNECT>();
                j = j.wrapping_add(1);
            }
        }
        i += 1;
    }
    free(line as *mut ::core::ffi::c_void);
    if COMPATIBLE_MODE == 1 as ::core::ffi::c_int {
        fclose(fp1);
    } else {
        gzclose(fp2 as gzFile);
    }
    fclose(linkF);
    fprintf(
        __stderrp,
        b"All paired-end reads information loaded.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn inputLinks(
    mut fp: *mut FILE,
    mut insertS: ::core::ffi::c_int,
    mut line: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut toCtg: ::core::ffi::c_uint = 0;
    let mut bal_toCtg: ::core::ffi::c_uint = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut wt: ::core::ffi::c_int = 0;
    let mut ins: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut onScafCounter: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut maskCounter: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    if strlen(line) != 0 {
        sscanf(
            line,
            b"%d %d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut ctg,
            &raw mut toCtg,
            &raw mut gap,
            &raw mut wt,
            &raw mut ins,
        );
        if ins != insertS {
            return counter as ::core::ffi::c_int;
        }
        bal_ctg = getTwinCtg(ctg);
        bal_toCtg = getTwinCtg(toCtg);
        cnt = add1Connect(ctg, toCtg, gap, wt, 0 as boolean);
        bal_cnt = add1Connect(bal_toCtg, bal_ctg, gap, wt, 0 as boolean);
        if !cnt.is_null() && insertS > 1000 as ::core::ffi::c_int {
            let mut rhs = {
                (*bal_cnt).set_newIns(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                (*bal_cnt).newIns()
            } as ::core::ffi::c_uchar;
            (*cnt).set_newIns(rhs);
        }
        counter = counter.wrapping_add(1);
        if (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(toCtg as isize)).mask() as ::core::ffi::c_int != 0
        {
            maskCounter = maskCounter.wrapping_add(1);
        }
        if insertS > 1000 as ::core::ffi::c_int
            && (*contig_array.offset(ctg as isize)).from_vt
                == (*contig_array.offset(toCtg as isize)).from_vt
            && ((*contig_array.offset(ctg as isize)).indexInScaf as ::core::ffi::c_int)
                < (*contig_array.offset(toCtg as isize)).indexInScaf
                    as ::core::ffi::c_int
        {
            add1LongPEcov(ctg, toCtg, wt);
            onScafCounter = onScafCounter.wrapping_add(1);
        }
    }
    while !fgets(line, lineLen, fp).is_null() {
        sscanf(
            line,
            b"%d %d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut ctg,
            &raw mut toCtg,
            &raw mut gap,
            &raw mut wt,
            &raw mut ins,
        );
        if ins > insertS {
            break;
        }
        if insertS > 1000 as ::core::ffi::c_int
            && (*contig_array.offset(ctg as isize)).from_vt
                == (*contig_array.offset(toCtg as isize)).from_vt
            && ((*contig_array.offset(ctg as isize)).indexInScaf as ::core::ffi::c_int)
                < (*contig_array.offset(toCtg as isize)).indexInScaf
                    as ::core::ffi::c_int
        {
            add1LongPEcov(ctg, toCtg, wt);
            onScafCounter = onScafCounter.wrapping_add(1);
        }
        bal_ctg = getTwinCtg(ctg);
        bal_toCtg = getTwinCtg(toCtg);
        cnt = add1Connect(ctg, toCtg, gap, wt, 0 as boolean);
        bal_cnt = add1Connect(bal_toCtg, bal_ctg, gap, wt, 0 as boolean);
        if !cnt.is_null() && insertS > 1000 as ::core::ffi::c_int {
            let mut rhs_0 = {
                (*bal_cnt).set_newIns(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                (*bal_cnt).newIns()
            } as ::core::ffi::c_uchar;
            (*cnt).set_newIns(rhs_0);
        }
        counter = counter.wrapping_add(1);
        if (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(toCtg as isize)).mask() as ::core::ffi::c_int != 0
        {
            maskCounter = maskCounter.wrapping_add(1);
        }
    }
    fprintf(
        __stderrp,
        b"***************************\nFor insert size: %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        insertS,
    );
    fprintf(
        __stderrp,
        b" Total PE links                %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        counter,
    );
    fprintf(
        __stderrp,
        b" PE links to masked contigs    %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        maskCounter,
    );
    fprintf(
        __stderrp,
        b" On same scaffold PE links     %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        onScafCounter,
    );
    return counter as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn Links2Scaf(mut infile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut lib_n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cutoff_sum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag2: ::core::ffi::c_int = 0;
    let mut downS: boolean = 0;
    let mut nonLinear: boolean = 0 as boolean;
    let mut smallPE: boolean = 0 as boolean;
    let mut isPrevSmall: boolean = 0 as boolean;
    let mut markSmall: boolean = 0;
    if cvg4SNP as ::core::ffi::c_double > 0.001f64 {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.bubbleInScaff\0" as *const u8 as *const ::core::ffi::c_char,
            infile,
        );
        snp_fp = ckopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    cvg4SNP = (cvg4SNP * cvgAvg as ::core::ffi::c_float) as ::core::ffi::c_double
        as ::core::ffi::c_float;
    if pes.is_null() {
        loadPEgrads(infile);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.links\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    createCntMemManager();
    createCntLookupTable();
    lineLen = 1024 as ::core::ffi::c_int;
    line = ckalloc(
        (lineLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    fgets(line, lineLen, fp);
    *line.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    solidArray = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    tempArray = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    scaf3 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    scaf5 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    gap3 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    gap5 = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    weakPE = 3 as ::core::ffi::c_int;
    fprintf(__stderrp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        if MinWeakCut == 0 as ::core::ffi::c_int && i == 0 as ::core::ffi::c_int {
            MinWeakCut = (*pes.offset(i as isize)).pair_num_cut;
        }
        if (*pes.offset(i as isize)).insertS < 1000 as ::core::ffi::c_int {
            isPrevSmall = 1 as boolean;
            if MinWeakCut > (*pes.offset(i as isize)).pair_num_cut {
                MinWeakCut = (*pes.offset(i as isize)).pair_num_cut;
            }
        } else if (*pes.offset(i as isize)).insertS > 1000 as ::core::ffi::c_int
            && isPrevSmall as ::core::ffi::c_int != 0
        {
            smallScaf();
            isPrevSmall = 0 as boolean;
        }
        Insert_size = (*pes.offset(i as isize)).insertS;
        discardCntCounter = 0 as ::core::ffi::c_longlong;
        flag2 = inputLinks(fp, (*pes.offset(i as isize)).insertS, line);
        if flag2 != 0 {
            lib_n += 1;
            cutoff_sum += (*pes.offset(i as isize)).pair_num_cut;
        }
        flag += flag2;
        if flag == 0 {
            fprintf(__stderrp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        } else if i == gradsCounter - 1 as ::core::ffi::c_int
            || (*pes.offset((i + 1 as ::core::ffi::c_int) as isize)).rank
                != (*pes.offset(i as isize)).rank
        {
            markSmall = 0 as boolean;
            downS = markSmall;
            nonLinear = downS;
            flag = nonLinear as ::core::ffi::c_int;
            if (*pes.offset(i as isize)).insertS > 1000 as ::core::ffi::c_int
                && (*pes.offset(i as isize)).rank > 1 as ::core::ffi::c_int
            {
                downS = 1 as boolean;
            }
            if (*pes.offset(i as isize)).insertS <= 1000 as ::core::ffi::c_int {
                smallPE = 1 as boolean;
            }
            if (*pes.offset(i as isize)).insertS >= 1000 as ::core::ffi::c_int {
                ins_size_var = 50 as ::core::ffi::c_int;
                OverlapPercent = 0.05f64;
            } else if (*pes.offset(i as isize)).insertS >= 300 as ::core::ffi::c_int {
                ins_size_var = 30 as ::core::ffi::c_int;
                OverlapPercent = 0.05f64;
            } else {
                ins_size_var = 20 as ::core::ffi::c_int;
                OverlapPercent = 0.05f64;
            }
            if (*pes.offset(i as isize)).insertS > 1000 as ::core::ffi::c_int {
                weakPE = 5 as ::core::ffi::c_int;
            }
            bySmall = if Insert_size > 1000 as ::core::ffi::c_int {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            };
            if lib_n > 0 as ::core::ffi::c_int {
                weakPE = if weakPE < cutoff_sum / lib_n {
                    cutoff_sum / lib_n
                } else {
                    weakPE
                };
                cutoff_sum = 0 as ::core::ffi::c_int;
                lib_n = cutoff_sum;
            }
            if MinWeakCut > weakPE {
                MinWeakCut = weakPE;
            }
            fprintf(
                __stderrp,
                b"Cutoff of PE links to make a reliable connection: %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                weakPE,
            );
            if i == gradsCounter - 1 as ::core::ffi::c_int {
                nonLinear = 1 as boolean;
            }
            if Insert_size > 1000 as ::core::ffi::c_int {
                detectBreakScaff();
            }
            ordering(1 as boolean, downS, nonLinear, infile);
            if i == gradsCounter - 1 as ::core::ffi::c_int {
                recoverMask();
            } else {
                scaffold_count(j, 100 as ::core::ffi::c_uint);
                j += 1;
                fprintf(__stderrp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            if Insert_size > 1000 as ::core::ffi::c_int
                && i != gradsCounter - 1 as ::core::ffi::c_int
            {
                clearNewInsFlag();
            }
        }
        i += 1;
    }
    freeDarray(tempArray);
    freeDarray(solidArray);
    freeDarray(scaf3);
    freeDarray(scaf5);
    freeDarray(gap3);
    freeDarray(gap5);
    free(line as *mut ::core::ffi::c_void);
    fclose(fp);
    if cvg4SNP as ::core::ffi::c_double > 0.001f64 {
        fclose(snp_fp);
    }
    fprintf(
        __stderrp,
        b"\nAll links loaded.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn putNodeInArray(
    mut node: ::core::ffi::c_uint,
    mut maxNodes: ::core::ffi::c_int,
    mut dis: ::core::ffi::c_int,
) -> boolean {
    if (*contig_array.offset(node as isize)).inSubGraph() != 0 {
        return 1 as boolean;
    }
    let mut index: ::core::ffi::c_int = nodeCounter;
    if index > maxNodes {
        return 0 as boolean;
    }
    if (*contig_array.offset(getTwinCtg(node) as isize)).inSubGraph() != 0 {
        return 0 as boolean;
    }
    ctg4heapArray[index as usize].ctgID = node;
    ctg4heapArray[index as usize].dis = dis;
    let ref mut fresh132 = *contig_array.offset(node as isize);
    (*fresh132).set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    ctg4heapArray[index as usize]
        .set_ds_shut4dheap(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    ctg4heapArray[index as usize]
        .set_us_shut4dheap(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    ctg4heapArray[index as usize]
        .set_ds_shut4uheap(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    ctg4heapArray[index as usize]
        .set_us_shut4uheap(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    return 1 as boolean;
}
unsafe extern "C" fn setInGraph(mut flag: boolean) {
    let mut i: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_int = 0;
    nodeCounter = if nodeCounter > MaxNodeInSub { MaxNodeInSub } else { nodeCounter };
    i = 1 as ::core::ffi::c_int;
    while i <= nodeCounter {
        node = ctg4heapArray[i as usize].ctgID as ::core::ffi::c_int;
        if node > 0 as ::core::ffi::c_int {
            let ref mut fresh111 = *contig_array.offset(node as isize);
            (*fresh111)
                .set_inSubGraph(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        }
        i += 1;
    }
}
unsafe extern "C" fn dispatch1node(
    mut dis: ::core::ffi::c_int,
    mut tempNode: ::core::ffi::c_uint,
    mut maxNodes: ::core::ffi::c_int,
    mut dheap: *mut FibHeap,
    mut uheap: *mut FibHeap,
    mut DmaxDis: *mut ::core::ffi::c_int,
    mut UmaxDis: *mut ::core::ffi::c_int,
) -> boolean {
    let mut ret: boolean = 0;
    if dis >= 0 as ::core::ffi::c_int {
        nodeCounter += 1;
        ret = putNodeInArray(tempNode, maxNodes, dis);
        if ret == 0 {
            return 0 as boolean;
        }
        insertNodeIntoHeap(dheap, dis as Coordinate, nodeCounter as ::core::ffi::c_uint);
        if dis > *DmaxDis {
            *DmaxDis = dis;
        }
        return 1 as boolean;
    } else {
        nodeCounter += 1;
        ret = putNodeInArray(tempNode, maxNodes, dis);
        if ret == 0 {
            return 0 as boolean;
        }
        insertNodeIntoHeap(
            uheap,
            -dis as Coordinate,
            nodeCounter as ::core::ffi::c_uint,
        );
        let mut temp_len: ::core::ffi::c_int = (*contig_array.offset(tempNode as isize))
            .length as ::core::ffi::c_int;
        if -dis + temp_len > *UmaxDis {
            *UmaxDis = (-dis as ::core::ffi::c_uint)
                .wrapping_add((*contig_array.offset(tempNode as isize)).length)
                as ::core::ffi::c_int;
        }
        return -(1 as ::core::ffi::c_int) as boolean;
    };
}
unsafe extern "C" fn canDheapWait(
    mut currNode: ::core::ffi::c_uint,
    mut dis: ::core::ffi::c_int,
    mut DmaxDis: ::core::ffi::c_int,
) -> boolean {
    if dis < DmaxDis { return 0 as boolean } else { return 1 as boolean };
}
unsafe extern "C" fn workOnDheap(
    mut dheap: *mut FibHeap,
    mut uheap: *mut FibHeap,
    mut Dwait: *mut boolean,
    mut Uwait: *mut boolean,
    mut DmaxDis: *mut ::core::ffi::c_int,
    mut UmaxDis: *mut ::core::ffi::c_int,
    mut maxNodes: ::core::ffi::c_int,
) -> boolean {
    if *Dwait != 0 {
        return 1 as boolean;
    }
    let mut currNode: ::core::ffi::c_uint = 0;
    let mut twin: ::core::ffi::c_uint = 0;
    let mut tempNode: ::core::ffi::c_uint = 0;
    let mut ctgInHeap: *mut CTGinHEAP = ::core::ptr::null_mut::<CTGinHEAP>();
    let mut indexInArray: ::core::ffi::c_int = 0;
    let mut us_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut ds_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut dis0: ::core::ffi::c_int = 0;
    let mut dis: ::core::ffi::c_int = 0;
    let mut ret: boolean = 0;
    let mut isEmpty: boolean = 0;
    loop {
        indexInArray = removeNextNodeFromHeap(dheap) as ::core::ffi::c_int;
        if !(indexInArray != 0 as ::core::ffi::c_int) {
            break;
        }
        ctgInHeap = (&raw mut ctg4heapArray as *mut CTGinHEAP)
            .offset(indexInArray as isize) as *mut CTGinHEAP;
        currNode = (*ctgInHeap).ctgID;
        dis0 = (*ctgInHeap).dis;
        isEmpty = IsHeapEmpty(dheap);
        twin = getTwinCtg(currNode);
        us_cnt = if (*ctgInHeap).us_shut4dheap() as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<CONNECT>()
        } else {
            (*contig_array.offset(twin as isize)).downwardConnect
        };
        while !us_cnt.is_null() {
            if (*us_cnt).deleted() as ::core::ffi::c_int != 0
                || (*us_cnt).mask() as ::core::ffi::c_int != 0
                || (*contig_array.offset(getTwinCtg((*us_cnt).contigID) as isize))
                    .inSubGraph() as ::core::ffi::c_int != 0
            {
                us_cnt = (*us_cnt).next as *mut CONNECT;
            } else {
                tempNode = getTwinCtg((*us_cnt).contigID);
                if (*contig_array.offset(tempNode as isize)).inSubGraph() != 0 {
                    us_cnt = (*us_cnt).next as *mut CONNECT;
                } else {
                    dis = dis0 - (*us_cnt).gapLen
                        - (*contig_array.offset(twin as isize)).length
                            as ::core::ffi::c_int;
                    ret = dispatch1node(
                        dis,
                        tempNode,
                        maxNodes,
                        dheap,
                        uheap,
                        DmaxDis,
                        UmaxDis,
                    );
                    if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                        return 0 as boolean
                    } else if (ret as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                        *Uwait = 0 as boolean;
                    }
                    us_cnt = (*us_cnt).next as *mut CONNECT;
                }
            }
        }
        if nodeCounter > 1 as ::core::ffi::c_int && isEmpty as ::core::ffi::c_int != 0 {
            *Dwait = canDheapWait(currNode, dis0, *DmaxDis);
            if *Dwait != 0 {
                isEmpty = IsHeapEmpty(dheap);
                insertNodeIntoHeap(
                    dheap,
                    dis0 as Coordinate,
                    indexInArray as ::core::ffi::c_uint,
                );
                ctg4heapArray[indexInArray as usize]
                    .set_us_shut4dheap(
                        1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                    );
                if !(isEmpty != 0) {
                    continue;
                }
                return 1 as boolean;
            }
        }
        ds_cnt = if (*ctgInHeap).ds_shut4dheap() as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<CONNECT>()
        } else {
            (*contig_array.offset(currNode as isize)).downwardConnect
        };
        while !ds_cnt.is_null() {
            if (*ds_cnt).deleted() as ::core::ffi::c_int != 0
                || (*ds_cnt).mask() as ::core::ffi::c_int != 0
                || (*contig_array.offset((*ds_cnt).contigID as isize)).inSubGraph()
                    as ::core::ffi::c_int != 0
            {
                ds_cnt = (*ds_cnt).next as *mut CONNECT;
            } else {
                tempNode = (*ds_cnt).contigID;
                dis = dis0 + (*ds_cnt).gapLen
                    + (*contig_array.offset(tempNode as isize)).length
                        as ::core::ffi::c_int;
                ret = dispatch1node(
                    dis,
                    tempNode,
                    maxNodes,
                    dheap,
                    uheap,
                    DmaxDis,
                    UmaxDis,
                );
                if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    return 0 as boolean
                } else if (ret as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                    *Uwait = 0 as boolean;
                }
                ds_cnt = (*ds_cnt).next as *mut CONNECT;
            }
        }
    }
    *Dwait = 1 as boolean;
    return 1 as boolean;
}
unsafe extern "C" fn canUheapWait(
    mut currNode: ::core::ffi::c_uint,
    mut dis: ::core::ffi::c_int,
    mut UmaxDis: ::core::ffi::c_int,
) -> boolean {
    let mut temp_len: ::core::ffi::c_int = (*contig_array.offset(currNode as isize))
        .length as ::core::ffi::c_int;
    if -dis + temp_len < UmaxDis { return 0 as boolean } else { return 1 as boolean };
}
unsafe extern "C" fn workOnUheap(
    mut dheap: *mut FibHeap,
    mut uheap: *mut FibHeap,
    mut Dwait: *mut boolean,
    mut Uwait: *mut boolean,
    mut DmaxDis: *mut ::core::ffi::c_int,
    mut UmaxDis: *mut ::core::ffi::c_int,
    mut maxNodes: ::core::ffi::c_int,
) -> boolean {
    if *Uwait != 0 {
        return 1 as boolean;
    }
    let mut currNode: ::core::ffi::c_uint = 0;
    let mut twin: ::core::ffi::c_uint = 0;
    let mut tempNode: ::core::ffi::c_uint = 0;
    let mut ctgInHeap: *mut CTGinHEAP = ::core::ptr::null_mut::<CTGinHEAP>();
    let mut indexInArray: ::core::ffi::c_int = 0;
    let mut us_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut ds_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut dis0: ::core::ffi::c_int = 0;
    let mut dis: ::core::ffi::c_int = 0;
    let mut ret: boolean = 0;
    let mut isEmpty: boolean = 0;
    loop {
        indexInArray = removeNextNodeFromHeap(uheap) as ::core::ffi::c_int;
        if !(indexInArray != 0 as ::core::ffi::c_int) {
            break;
        }
        ctgInHeap = (&raw mut ctg4heapArray as *mut CTGinHEAP)
            .offset(indexInArray as isize) as *mut CTGinHEAP;
        currNode = (*ctgInHeap).ctgID;
        dis0 = (*ctgInHeap).dis;
        isEmpty = IsHeapEmpty(uheap);
        ds_cnt = if (*ctgInHeap).ds_shut4uheap() as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<CONNECT>()
        } else {
            (*contig_array.offset(currNode as isize)).downwardConnect
        };
        while !ds_cnt.is_null() {
            if (*ds_cnt).deleted() as ::core::ffi::c_int != 0
                || (*ds_cnt).mask() as ::core::ffi::c_int != 0
                || (*contig_array.offset((*ds_cnt).contigID as isize)).inSubGraph()
                    as ::core::ffi::c_int != 0
            {
                ds_cnt = (*ds_cnt).next as *mut CONNECT;
            } else {
                tempNode = (*ds_cnt).contigID;
                dis = ((dis0 + (*ds_cnt).gapLen) as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(tempNode as isize)).length)
                    as ::core::ffi::c_int;
                ret = dispatch1node(
                    dis,
                    tempNode,
                    maxNodes,
                    dheap,
                    uheap,
                    DmaxDis,
                    UmaxDis,
                );
                if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    return 0 as boolean
                } else if ret as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                    *Dwait = 0 as boolean;
                }
                ds_cnt = (*ds_cnt).next as *mut CONNECT;
            }
        }
        if nodeCounter > 1 as ::core::ffi::c_int && isEmpty as ::core::ffi::c_int != 0 {
            *Uwait = canUheapWait(currNode, dis0, *UmaxDis);
            if *Uwait != 0 {
                isEmpty = IsHeapEmpty(uheap);
                insertNodeIntoHeap(
                    uheap,
                    dis0 as Coordinate,
                    indexInArray as ::core::ffi::c_uint,
                );
                ctg4heapArray[indexInArray as usize]
                    .set_ds_shut4uheap(
                        1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                    );
                if !(isEmpty != 0) {
                    continue;
                }
                return 1 as boolean;
            }
        }
        twin = getTwinCtg(currNode);
        us_cnt = if (*ctgInHeap).us_shut4uheap() as ::core::ffi::c_int != 0 {
            ::core::ptr::null_mut::<CONNECT>()
        } else {
            (*contig_array.offset(twin as isize)).downwardConnect
        };
        while !us_cnt.is_null() {
            if (*us_cnt).deleted() as ::core::ffi::c_int != 0
                || (*us_cnt).mask() as ::core::ffi::c_int != 0
                || (*contig_array.offset(getTwinCtg((*us_cnt).contigID) as isize))
                    .inSubGraph() as ::core::ffi::c_int != 0
            {
                us_cnt = (*us_cnt).next as *mut CONNECT;
            } else {
                tempNode = getTwinCtg((*us_cnt).contigID);
                if (*contig_array.offset(tempNode as isize)).inSubGraph() != 0 {
                    us_cnt = (*us_cnt).next as *mut CONNECT;
                } else {
                    dis = ((dis0 - (*us_cnt).gapLen) as ::core::ffi::c_uint)
                        .wrapping_sub((*contig_array.offset(twin as isize)).length)
                        as ::core::ffi::c_int;
                    ret = dispatch1node(
                        dis,
                        tempNode,
                        maxNodes,
                        dheap,
                        uheap,
                        DmaxDis,
                        UmaxDis,
                    );
                    if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                        return 0 as boolean
                    } else if ret as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                        *Dwait = 0 as boolean;
                    }
                    us_cnt = (*us_cnt).next as *mut CONNECT;
                }
            }
        }
    }
    *Uwait = 1 as boolean;
    return 1 as boolean;
}
unsafe extern "C" fn pickUpGeneralSubgraph(
    mut node1: ::core::ffi::c_uint,
    mut maxNodes: ::core::ffi::c_int,
) -> boolean {
    let mut Uheap: *mut FibHeap = newFibHeap();
    let mut Dheap: *mut FibHeap = newFibHeap();
    let mut UmaxDis: ::core::ffi::c_int = 0;
    let mut DmaxDis: ::core::ffi::c_int = 0;
    let mut Uwait: boolean = 0;
    let mut Dwait: boolean = 0;
    let mut dis: ::core::ffi::c_int = 0;
    let mut ret: boolean = 0;
    dis = 0 as ::core::ffi::c_int;
    nodeCounter = 1 as ::core::ffi::c_int;
    putNodeInArray(node1, maxNodes, dis);
    insertNodeIntoHeap(Dheap, dis as Coordinate, nodeCounter as ::core::ffi::c_uint);
    ctg4heapArray[nodeCounter as usize]
        .set_us_shut4dheap(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    Dwait = 0 as boolean;
    DmaxDis = 0 as ::core::ffi::c_int;
    insertNodeIntoHeap(Uheap, dis as Coordinate, nodeCounter as ::core::ffi::c_uint);
    ctg4heapArray[nodeCounter as usize]
        .set_ds_shut4uheap(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    Uwait = 1 as boolean;
    UmaxDis = (*contig_array.offset(node1 as isize)).length as ::core::ffi::c_int;
    loop {
        ret = workOnDheap(
            Dheap,
            Uheap,
            &raw mut Dwait,
            &raw mut Uwait,
            &raw mut DmaxDis,
            &raw mut UmaxDis,
            maxNodes,
        );
        if ret == 0 {
            setInGraph(0 as boolean);
            destroyHeap(Dheap);
            destroyHeap(Uheap);
            return 0 as boolean;
        }
        ret = workOnUheap(
            Dheap,
            Uheap,
            &raw mut Dwait,
            &raw mut Uwait,
            &raw mut DmaxDis,
            &raw mut UmaxDis,
            maxNodes,
        );
        if ret == 0 {
            setInGraph(0 as boolean);
            destroyHeap(Dheap);
            destroyHeap(Uheap);
            return 0 as boolean;
        }
        if Uwait as ::core::ffi::c_int != 0 && Dwait as ::core::ffi::c_int != 0 {
            destroyHeap(Dheap);
            destroyHeap(Uheap);
            return 1 as boolean;
        }
    };
}
unsafe extern "C" fn cmp_ctg(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut CTGinHEAP = ::core::ptr::null_mut::<CTGinHEAP>();
    let mut B: *mut CTGinHEAP = ::core::ptr::null_mut::<CTGinHEAP>();
    A = a as *mut CTGinHEAP;
    B = b as *mut CTGinHEAP;
    if (*A).dis > (*B).dis {
        return 1 as ::core::ffi::c_int
    } else if (*A).dis == (*B).dis {
        return 0 as ::core::ffi::c_int
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn checkEligible() -> boolean {
    let mut firstNode: ::core::ffi::c_uint = ctg4heapArray[1 as ::core::ffi::c_int
            as usize]
        .ctgID;
    let mut twin: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0 as boolean;
    twin = getTwinCtg(firstNode);
    let mut ite_cnt: *mut CONNECT = (*contig_array.offset(twin as isize))
        .downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*ite_cnt).mask() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            if (*contig_array.offset((*ite_cnt).contigID as isize)).inSubGraph() != 0 {
                return 0 as boolean;
            }
            if (*ite_cnt).prevInScaf() != 0 {
                if flag != 0 {
                    return 0 as boolean;
                }
                flag = 1 as boolean;
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    let mut lastNode: ::core::ffi::c_uint = ctg4heapArray[nodeCounter as usize].ctgID;
    ite_cnt = (*contig_array.offset(lastNode as isize)).downwardConnect;
    flag = 0 as boolean;
    while !ite_cnt.is_null() {
        if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*ite_cnt).mask() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            twin = getTwinCtg((*ite_cnt).contigID);
            if (*contig_array.offset(twin as isize)).inSubGraph() != 0 {
                return 0 as boolean;
            }
            if (*ite_cnt).prevInScaf() != 0 {
                if flag != 0 {
                    return 0 as boolean;
                }
                flag = 1 as boolean;
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    i = 1 as ::core::ffi::c_int;
    while i < nodeCounter {
        ite_cnt = (*contig_array.offset(ctg4heapArray[i as usize].ctgID as isize))
            .downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
                || (*ite_cnt).mask() as ::core::ffi::c_int != 0
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                if (*contig_array.offset((*ite_cnt).contigID as isize)).inSubGraph() == 0
                {
                    return 0 as boolean;
                }
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            }
        }
        i += 1;
    }
    i = 2 as ::core::ffi::c_int;
    while i <= nodeCounter {
        twin = getTwinCtg(ctg4heapArray[i as usize].ctgID);
        ite_cnt = (*contig_array.offset(twin as isize)).downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
                || (*ite_cnt).mask() as ::core::ffi::c_int != 0
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                if (*contig_array.offset(getTwinCtg((*ite_cnt).contigID) as isize))
                    .inSubGraph() == 0
                {
                    return 0 as boolean;
                }
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            }
        }
        i += 1;
    }
    return 1 as boolean;
}
unsafe extern "C" fn arrayvalue(
    mut init_array: *mut CTGinHEAP,
    mut value_array: *mut CTGinHEAP,
) {
    (*init_array).ctgID = (*value_array).ctgID;
    (*init_array).dis = (*value_array).dis;
    (*init_array)
        .set_ds_shut4dheap((*value_array).ds_shut4dheap() as ::core::ffi::c_uchar);
    (*init_array)
        .set_ds_shut4uheap((*value_array).ds_shut4uheap() as ::core::ffi::c_uchar);
    (*init_array)
        .set_us_shut4dheap((*value_array).us_shut4dheap() as ::core::ffi::c_uchar);
    (*init_array)
        .set_us_shut4uheap((*value_array).us_shut4uheap() as ::core::ffi::c_uchar);
}
unsafe extern "C" fn arrayexchange(
    mut from_id: ::core::ffi::c_uint,
    mut to_id: ::core::ffi::c_uint,
) {
    let mut tmp_h: CTGinHEAP = ctg4heap {
        ctgID: 0,
        dis: 0,
        ds_shut4dheap_us_shut4dheap_ds_shut4uheap_us_shut4uheap: [0; 1],
        c2rust_padding: [0; 3],
    };
    arrayvalue(
        &raw mut tmp_h,
        (&raw mut ctg4heapArray as *mut CTGinHEAP).offset(from_id as isize)
            as *mut CTGinHEAP,
    );
    arrayvalue(
        (&raw mut ctg4heapArray as *mut CTGinHEAP).offset(from_id as isize)
            as *mut CTGinHEAP,
        (&raw mut ctg4heapArray as *mut CTGinHEAP).offset(to_id as isize)
            as *mut CTGinHEAP,
    );
    arrayvalue(
        (&raw mut ctg4heapArray as *mut CTGinHEAP).offset(to_id as isize)
            as *mut CTGinHEAP,
        &raw mut tmp_h,
    );
}
#[no_mangle]
pub unsafe extern "C" fn getnextInScafCtg(
    mut id: ::core::ffi::c_int,
    mut mask: ::core::ffi::c_int,
    mut flag: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut tmp_cn: *mut CONNECT = (*contig_array.offset(id as isize)).downwardConnect;
    let mut currId: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while !tmp_cn.is_null() {
        if (*tmp_cn).prevInScaf() != 0 {
            currId = (*tmp_cn).contigID as ::core::ffi::c_int;
            if mask != 0 as ::core::ffi::c_int
                && (*tmp_cn).contigID != mask as ::core::ffi::c_uint
            {
                break;
            }
        }
        tmp_cn = (*tmp_cn).next as *mut CONNECT;
    }
    if mask == currId && mask != 0 as ::core::ffi::c_int {
        currId = 0 as ::core::ffi::c_int;
    }
    if flag == 0 as ::core::ffi::c_int && currId != 0 as ::core::ffi::c_int {
        currId = getTwinCtg(currId as ::core::ffi::c_uint) as ::core::ffi::c_int;
    }
    return currId;
}
#[no_mangle]
pub unsafe extern "C" fn delete_PrevNext(
    mut i: ::core::ffi::c_int,
    mut flag: ::core::ffi::c_int,
) {
    let mut id: ::core::ffi::c_int = ctg4heapArray[i as usize].ctgID
        as ::core::ffi::c_int;
    let mut pid: ::core::ffi::c_int = getTwinCtg(id as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
    let mut ite_cnt: *mut CONNECT = (*contig_array.offset(id as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).mask() as ::core::ffi::c_int != 0
            || (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*contig_array.offset((*ite_cnt).contigID as isize)).inSubGraph() == 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            if flag == 1 as ::core::ffi::c_int {
                setNextInScaf(ite_cnt, ::core::ptr::null_mut::<CONNECT>());
            }
            if flag == 0 as ::core::ffi::c_int {
                setPrevInScaf(ite_cnt, 0 as boolean);
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    ite_cnt = (*contig_array.offset(pid as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).mask() as ::core::ffi::c_int != 0
            || (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*contig_array.offset((*ite_cnt).contigID as isize)).inSubGraph() == 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            if flag == 0 as ::core::ffi::c_int {
                setNextInScaf(ite_cnt, ::core::ptr::null_mut::<CONNECT>());
            }
            if flag == 1 as ::core::ffi::c_int {
                setPrevInScaf(ite_cnt, 0 as boolean);
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
}
unsafe extern "C" fn getCntNodes(
    mut node: ::core::ffi::c_uint,
    mut nodeArray: *mut ::core::ffi::c_uint,
    mut gapArray: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cnt: *mut CONNECT = (*contig_array.offset(node as isize)).downwardConnect;
    while !cnt.is_null() {
        if 0 as ::core::ffi::c_int == bySmall
            && ((*cnt).weight as ::core::ffi::c_int) < 3 as ::core::ffi::c_int
            && (*cnt).smallIns() == 0 && (*cnt).bySmall() == 0
        {
            cnt = (*cnt).next as *mut CONNECT;
        } else {
            *nodeArray.offset(count as isize) = (*cnt).contigID;
            let fresh118 = count;
            count = count + 1;
            *gapArray.offset(fresh118 as isize) = (*cnt).gapLen as ::core::ffi::c_uint;
            if count == MaxCntNode {
                break;
            }
            cnt = (*cnt).next as *mut CONNECT;
        }
    }
    return count;
}
unsafe extern "C" fn calGapLen(
    mut cntCounter: *mut ::core::ffi::c_int,
    mut cntNodeArr_0: *mut ::core::ffi::c_uint,
    mut cntGapArr_0: *mut ::core::ffi::c_int,
    mut node1: ::core::ffi::c_uint,
    mut node2: ::core::ffi::c_uint,
    mut tmpNode: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut gapLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut target_node: ::core::ffi::c_uint = 0;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut len: ::core::ffi::c_int = (*contig_array.offset(node2 as isize)).length
        as ::core::ffi::c_int;
    while i < *cntCounter {
        cnt = getCntBetween(tmpNode, *cntNodeArr_0.offset(i as isize));
        if !cnt.is_null()
            && ((*cnt).weight as ::core::ffi::c_int >= 3 as ::core::ffi::c_int
                || bySmall != 0 || (*cnt).smallIns() as ::core::ffi::c_int != 0
                || (*cnt).bySmall() as ::core::ffi::c_int != 0)
        {
            if tmpNode == node1 {
                gapLen += (*cnt).gapLen - *cntGapArr_0.offset(i as isize) - len;
            } else {
                gapLen += *cntGapArr_0.offset(i as isize) - (*cnt).gapLen - len;
            }
            count += 1;
        }
        i += 1;
    }
    *cntCounter = count;
    return gapLen;
}
unsafe extern "C" fn arrangeNodes_general() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut adjustedGap: ::core::ffi::c_int = 0;
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prev_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut next_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut dh_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut three_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut node1: ::core::ffi::c_uint = 0;
    let mut node2: ::core::ffi::c_uint = 0;
    let mut tmpNode: ::core::ffi::c_uint = 0;
    let mut bal_nd1: ::core::ffi::c_uint = 0;
    let mut bal_nd2: ::core::ffi::c_uint = 0;
    let mut pre_node: ::core::ffi::c_uint = 0;
    let mut bal_pre_node: ::core::ffi::c_uint = 0;
    let mut next_node: ::core::ffi::c_uint = 0;
    let mut bal_next_node: ::core::ffi::c_uint = 0;
    let mut first_node: ::core::ffi::c_uint = 0;
    let mut bal_first_node: ::core::ffi::c_uint = 0;
    let mut last_node: ::core::ffi::c_uint = 0;
    let mut bal_last_node: ::core::ffi::c_uint = 0;
    let mut affected_node1: ::core::ffi::c_uint = 0;
    let mut bal_affected_node1: ::core::ffi::c_uint = 0;
    let mut affected_node2: ::core::ffi::c_uint = 0;
    let mut bal_affected_node2: ::core::ffi::c_uint = 0;
    let mut exchangeNode1: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut exchangeNode2: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut cntCounter: ::core::ffi::c_int = 0;
    let mut comCount: ::core::ffi::c_int = 0;
    let mut tmp_dis: ::core::ffi::c_int = 0;
    i = 1 as ::core::ffi::c_int;
    while i <= nodeCounter {
        node1 = ctg4heapArray[i as usize].ctgID;
        ite_cnt = (*contig_array.offset(node1 as isize)).downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).mask() as ::core::ffi::c_int != 0
                || (*ite_cnt).deleted() as ::core::ffi::c_int != 0
                || (*contig_array.offset((*ite_cnt).contigID as isize)).inSubGraph() == 0
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                (*ite_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                setNextInScaf(ite_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(ite_cnt, 0 as boolean);
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            }
        }
        bal_nd1 = getTwinCtg(node1);
        ite_cnt = (*contig_array.offset(bal_nd1 as isize)).downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).mask() as ::core::ffi::c_int != 0
                || (*ite_cnt).deleted() as ::core::ffi::c_int != 0
                || (*contig_array.offset(getTwinCtg((*ite_cnt).contigID) as isize))
                    .inSubGraph() == 0
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                (*ite_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                setNextInScaf(ite_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(ite_cnt, 0 as boolean);
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            }
        }
        i += 1;
    }
    let mut first_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut last_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut tmp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut affected_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_affected_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    bal_next_node = 0 as ::core::ffi::c_uint;
    next_node = bal_next_node;
    bal_pre_node = next_node;
    pre_node = bal_pre_node;
    first_node = ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID;
    bal_first_node = getTwinCtg(first_node);
    ite_cnt = (*contig_array.offset(bal_first_node as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*ite_cnt).mask() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            if (*ite_cnt).prevInScaf() != 0 {
                if first_cnt.is_null() {
                    first_cnt = ite_cnt;
                }
                bal_pre_node = (*ite_cnt).contigID;
                pre_node = getTwinCtg(bal_pre_node);
                tmp_cnt = getCntBetween(pre_node, first_node);
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    last_node = ctg4heapArray[nodeCounter as usize].ctgID;
    bal_last_node = getTwinCtg(last_node);
    ite_cnt = (*contig_array.offset(last_node as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*ite_cnt).mask() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            if (*ite_cnt).prevInScaf() != 0 {
                if last_cnt.is_null() {
                    last_cnt = ite_cnt;
                }
                next_node = (*ite_cnt).contigID;
                bal_next_node = getTwinCtg(next_node);
                tmp_cnt = getCntBetween(bal_next_node, bal_last_node);
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    next_cnt = ::core::ptr::null_mut::<CONNECT>();
    prev_cnt = next_cnt;
    let mut current_block_189: u64;
    i = 1 as ::core::ffi::c_int;
    while i < nodeCounter {
        node1 = ctg4heapArray[i as usize].ctgID;
        node2 = ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID;
        bal_nd1 = getTwinCtg(node1);
        bal_nd2 = getTwinCtg(node2);
        gap = ((ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis
            - ctg4heapArray[i as usize].dis) as ::core::ffi::c_uint)
            .wrapping_sub((*contig_array.offset(node2 as isize)).length)
            as ::core::ffi::c_int;
        temp_cnt = getCntBetween(node1, node2);
        dh_cnt = getCntBetween(node2, node1);
        if i >= 2 as ::core::ffi::c_int {
            three_cnt = getCntBetween(
                ctg4heapArray[(i - 1 as ::core::ffi::c_int) as usize].ctgID,
                node2,
            );
        }
        if !dh_cnt.is_null() {
            tmp_dis = (*contig_array.offset(node1 as isize)).length as ::core::ffi::c_int
                + (*contig_array.offset(node2 as isize)).length as ::core::ffi::c_int
                + gap + (*dh_cnt).gapLen;
        } else {
            tmp_dis = -(1 as ::core::ffi::c_int);
        }
        if !temp_cnt.is_null()
            && (bySmall != 0 || (*temp_cnt).bySmall() as ::core::ffi::c_int != 0
                || (*temp_cnt).smallIns() as ::core::ffi::c_int != 0 || dh_cnt.is_null()
                || (*dh_cnt).bySmall() == 0 || (*dh_cnt).smallIns() == 0)
        {
            (*temp_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*temp_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            bal_cnt = getCntBetween(bal_nd2, bal_nd1);
            (*bal_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            current_block_189 = 5260680050201874961;
        } else if !dh_cnt.is_null()
            && ((*dh_cnt).bySmall() as ::core::ffi::c_int != 0
                || (*dh_cnt).smallIns() as ::core::ffi::c_int != 0 || bySmall != 0
                || (-gap
                    > (*contig_array.offset(node1 as isize)).length as ::core::ffi::c_int
                    || -gap
                        > (*contig_array.offset(node2 as isize)).length
                            as ::core::ffi::c_int) && tmp_dis > 0 as ::core::ffi::c_int
                    && tmp_dis < 500 as ::core::ffi::c_int
                    && (*dh_cnt).weight as ::core::ffi::c_int > 3 as ::core::ffi::c_int)
        {
            (*dh_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*dh_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            dh_cnt = getCntBetween(bal_nd1, bal_nd2);
            (*dh_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*dh_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            arrayexchange(
                i as ::core::ffi::c_uint,
                (i + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
            );
            if i == 1 as ::core::ffi::c_int {
                i = 0 as ::core::ffi::c_int;
            } else if i == 2 as ::core::ffi::c_int {
                (*prev_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                prev_cnt = ::core::ptr::null_mut::<CONNECT>();
                (*next_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                next_cnt = ::core::ptr::null_mut::<CONNECT>();
                i = 0 as ::core::ffi::c_int;
            } else {
                bal_affected_node2 = (*next_cnt).contigID;
                affected_node2 = getTwinCtg(bal_affected_node2);
                bal_affected_cnt = (*next_cnt).nextInScaf as *mut CONNECT;
                bal_affected_node1 = (*bal_affected_cnt).contigID;
                affected_node1 = getTwinCtg(bal_affected_node1);
                affected_cnt = getCntBetween(affected_node1, affected_node2);
                if affected_cnt.is_null() {
                    fprintf(
                        __stderrp,
                        b"affected cnt between %u(%u) and %u(%u) doesn't exists!\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        affected_node1,
                        bal_affected_node1,
                        affected_node2,
                        bal_affected_node2,
                    );
                    exit(1 as ::core::ffi::c_int);
                }
                setNextInScaf(affected_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(bal_affected_cnt, 0 as boolean);
                setNextInScaf(next_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(prev_cnt, 0 as boolean);
                (*prev_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                prev_cnt = ::core::ptr::null_mut::<CONNECT>();
                (*next_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                next_cnt = ::core::ptr::null_mut::<CONNECT>();
                i -= 3 as ::core::ffi::c_int;
            }
            current_block_189 = 6476622998065200121;
        } else {
            if bySmall > 0 as ::core::ffi::c_int && gap < 0 as ::core::ffi::c_int
                || (-gap
                    > (*contig_array.offset(node1 as isize)).length as ::core::ffi::c_int
                    || -gap
                        > (*contig_array.offset(node2 as isize)).length
                            as ::core::ffi::c_int)
                    && i != nodeCounter - 1 as ::core::ffi::c_int
            {
                comCount = 0 as ::core::ffi::c_int;
                adjustedGap = comCount;
                uCntCounter1 = getCntNodes(
                    getTwinCtg(node1),
                    &raw mut uCntNodeArr1 as *mut ::core::ffi::c_uint,
                    &raw mut uCntGapArr1 as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_uint,
                );
                dCntCounter1 = getCntNodes(
                    node1,
                    &raw mut dCntNodeArr1 as *mut ::core::ffi::c_uint,
                    &raw mut dCntGapArr1 as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_uint,
                );
                uCntCounter2 = getCntNodes(
                    getTwinCtg(node2),
                    &raw mut uCntNodeArr2 as *mut ::core::ffi::c_uint,
                    &raw mut uCntGapArr2 as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_uint,
                );
                dCntCounter2 = getCntNodes(
                    node2,
                    &raw mut dCntNodeArr2 as *mut ::core::ffi::c_uint,
                    &raw mut dCntGapArr2 as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_uint,
                );
                if uCntCounter1 < uCntCounter2 {
                    tmpNode = getTwinCtg(node2);
                    cntCounter = uCntCounter1;
                    cntNodeArr = (&raw mut uCntNodeArr1 as *mut ::core::ffi::c_uint)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_uint;
                    cntGapArr = (&raw mut uCntGapArr1 as *mut ::core::ffi::c_int)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_int;
                } else {
                    tmpNode = getTwinCtg(node1);
                    cntCounter = uCntCounter2;
                    cntNodeArr = (&raw mut uCntNodeArr2 as *mut ::core::ffi::c_uint)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_uint;
                    cntGapArr = (&raw mut uCntGapArr2 as *mut ::core::ffi::c_int)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_int;
                }
                adjustedGap
                    += calGapLen(
                        &raw mut cntCounter,
                        cntNodeArr,
                        cntGapArr,
                        getTwinCtg(node2),
                        getTwinCtg(node1),
                        tmpNode,
                    );
                comCount += cntCounter;
                if dCntCounter1 < dCntCounter2 {
                    tmpNode = node2;
                    cntCounter = dCntCounter1;
                    cntNodeArr = (&raw mut dCntNodeArr1 as *mut ::core::ffi::c_uint)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_uint;
                    cntGapArr = (&raw mut dCntGapArr1 as *mut ::core::ffi::c_int)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_int;
                } else {
                    tmpNode = node1;
                    cntCounter = dCntCounter2;
                    cntNodeArr = (&raw mut dCntNodeArr2 as *mut ::core::ffi::c_uint)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_uint;
                    cntGapArr = (&raw mut dCntGapArr2 as *mut ::core::ffi::c_int)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_int;
                }
                adjustedGap
                    += calGapLen(
                        &raw mut cntCounter,
                        cntNodeArr,
                        cntGapArr,
                        node1,
                        node2,
                        tmpNode,
                    );
                comCount += cntCounter;
                if comCount > 0 as ::core::ffi::c_int {
                    gap = adjustedGap / comCount;
                }
            }
            if (-gap
                > (*contig_array.offset(node1 as isize)).length as ::core::ffi::c_int
                || -gap
                    > (*contig_array.offset(node2 as isize)).length
                        as ::core::ffi::c_int)
                && i != nodeCounter - 1 as ::core::ffi::c_int
                && (exchangeNode1 == 0 as ::core::ffi::c_uint
                    && exchangeNode2 == 0 as ::core::ffi::c_uint
                    || exchangeNode1
                        != ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID
                        && exchangeNode2 != ctg4heapArray[i as usize].ctgID)
            {
                exchangeNode1 = ctg4heapArray[i as usize].ctgID;
                exchangeNode2 = ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize]
                    .ctgID;
                arrayexchange(
                    i as ::core::ffi::c_uint,
                    (i + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                );
                if i == 1 as ::core::ffi::c_int {
                    i -= 1;
                } else if i == 2 as ::core::ffi::c_int {
                    (*prev_cnt)
                        .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    prev_cnt = ::core::ptr::null_mut::<CONNECT>();
                    (*next_cnt)
                        .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    next_cnt = ::core::ptr::null_mut::<CONNECT>();
                    i = 0 as ::core::ffi::c_int;
                } else {
                    bal_affected_node2 = (*next_cnt).contigID;
                    affected_node2 = getTwinCtg(bal_affected_node2);
                    bal_affected_cnt = (*next_cnt).nextInScaf as *mut CONNECT;
                    bal_affected_node1 = (*bal_affected_cnt).contigID;
                    affected_node1 = getTwinCtg(bal_affected_node1);
                    affected_cnt = getCntBetween(affected_node1, affected_node2);
                    if affected_cnt.is_null() {
                        fprintf(
                            __stderrp,
                            b"affected cnt between %u(%u) and %u(%u) doesn't exists!\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            affected_node1,
                            bal_affected_node1,
                            affected_node2,
                            bal_affected_node2,
                        );
                        exit(1 as ::core::ffi::c_int);
                    }
                    setNextInScaf(affected_cnt, ::core::ptr::null_mut::<CONNECT>());
                    setPrevInScaf(bal_affected_cnt, 0 as boolean);
                    setNextInScaf(next_cnt, ::core::ptr::null_mut::<CONNECT>());
                    setPrevInScaf(prev_cnt, 0 as boolean);
                    (*prev_cnt)
                        .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    prev_cnt = ::core::ptr::null_mut::<CONNECT>();
                    (*next_cnt)
                        .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    next_cnt = ::core::ptr::null_mut::<CONNECT>();
                    i -= 3 as ::core::ffi::c_int;
                }
                current_block_189 = 6476622998065200121;
            } else {
                temp_cnt = allocateCN(node2, gap);
                if !cntLookupTable.is_null() {
                    putCnt2LookupTable(node1, temp_cnt);
                }
                (*temp_cnt).weight = 0 as ::core::ffi::c_uchar;
                (*temp_cnt).next = (*contig_array.offset(node1 as isize)).downwardConnect
                    as *mut connection;
                let ref mut fresh112 = (*contig_array.offset(node1 as isize))
                    .downwardConnect;
                *fresh112 = temp_cnt;
                bal_cnt = allocateCN(bal_nd1, gap);
                if !cntLookupTable.is_null() {
                    putCnt2LookupTable(bal_nd2, bal_cnt);
                }
                (*bal_cnt).weight = 0 as ::core::ffi::c_uchar;
                (*bal_cnt).next = (*contig_array.offset(bal_nd2 as isize))
                    .downwardConnect as *mut connection;
                let ref mut fresh113 = (*contig_array.offset(bal_nd2 as isize))
                    .downwardConnect;
                *fresh113 = bal_cnt;
                current_block_189 = 5260680050201874961;
            }
        }
        match current_block_189 {
            5260680050201874961 => {
                if !prev_cnt.is_null() {
                    setNextInScaf(prev_cnt, temp_cnt);
                    setPrevInScaf(temp_cnt, 1 as boolean);
                }
                if !next_cnt.is_null() {
                    setNextInScaf(bal_cnt, next_cnt);
                    setPrevInScaf(next_cnt, 1 as boolean);
                }
                prev_cnt = temp_cnt;
                next_cnt = bal_cnt;
            }
            _ => {}
        }
        i += 1;
    }
    if !first_cnt.is_null() {
        if ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID == first_node {
            bal_nd1 = (*first_cnt).contigID;
            node1 = getTwinCtg(bal_nd1);
            node2 = first_node;
            temp_cnt = checkConnect(node1, node2);
            bal_cnt = first_cnt;
            next_cnt = checkConnect(
                ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID,
                ctg4heapArray[2 as ::core::ffi::c_int as usize].ctgID,
            );
            prev_cnt = checkConnect(
                getTwinCtg(ctg4heapArray[2 as ::core::ffi::c_int as usize].ctgID),
                getTwinCtg(ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID),
            );
            if !temp_cnt.is_null() {
                setNextInScaf(temp_cnt, next_cnt);
                setPrevInScaf((*temp_cnt).nextInScaf as *mut CONNECT, 0 as boolean);
                setPrevInScaf(next_cnt, 1 as boolean);
                setNextInScaf(prev_cnt, bal_cnt);
            }
        } else {
            bal_pre_node = (*first_cnt).contigID;
            pre_node = getTwinCtg(bal_pre_node);
            j = 1 as ::core::ffi::c_int;
            node1 = ctg4heapArray[j as usize].ctgID;
            node2 = ctg4heapArray[(j + 1 as ::core::ffi::c_int) as usize].ctgID;
            ite_cnt = getCntBetween(pre_node, node1);
            bal_cnt = getCntBetween(getTwinCtg(node1), bal_pre_node);
            while ite_cnt.is_null() && node2 != first_node {
                tmp_cnt = getCntBetween(node1, node2);
                bal_cnt = getCntBetween(getTwinCtg(node2), getTwinCtg(node1));
                setNextInScaf(tmp_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(tmp_cnt, 0 as boolean);
                (*tmp_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                setNextInScaf(bal_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(bal_cnt, 0 as boolean);
                (*bal_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                j += 1;
                node1 = ctg4heapArray[j as usize].ctgID;
                node2 = ctg4heapArray[(j + 1 as ::core::ffi::c_int) as usize].ctgID;
                ite_cnt = getCntBetween(pre_node, node1);
                bal_cnt = getCntBetween(getTwinCtg(node1), bal_pre_node);
            }
            if ite_cnt.is_null() {
                tmp_cnt = getCntBetween(node1, first_node);
                gap = (((*first_cnt).gapLen - (*tmp_cnt).gapLen) as ::core::ffi::c_uint)
                    .wrapping_sub((*contig_array.offset(node1 as isize)).length)
                    as ::core::ffi::c_int;
                ite_cnt = allocateCN(node1, gap);
                (*ite_cnt).weight = 0 as ::core::ffi::c_uchar;
                if !cntLookupTable.is_null() {
                    putCnt2LookupTable(pre_node, ite_cnt);
                }
                (*ite_cnt).next = (*contig_array.offset(pre_node as isize))
                    .downwardConnect as *mut connection;
                let ref mut fresh114 = (*contig_array.offset(pre_node as isize))
                    .downwardConnect;
                *fresh114 = ite_cnt;
                bal_cnt = allocateCN(bal_pre_node, gap);
                (*bal_cnt).weight = 0 as ::core::ffi::c_uchar;
                if !cntLookupTable.is_null() {
                    putCnt2LookupTable(getTwinCtg(node1), bal_cnt);
                }
                (*bal_cnt).next = (*contig_array.offset(getTwinCtg(node1) as isize))
                    .downwardConnect as *mut connection;
                let ref mut fresh115 = (*contig_array.offset(getTwinCtg(node1) as isize))
                    .downwardConnect;
                *fresh115 = bal_cnt;
            }
            (*ite_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*ite_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            tmp_cnt = getCntBetween(node1, node2);
            setNextInScaf(ite_cnt, tmp_cnt);
            setPrevInScaf(tmp_cnt, 1 as boolean);
            tmp_cnt = getCntBetween(getTwinCtg(node2), getTwinCtg(node1));
            setNextInScaf(tmp_cnt, bal_cnt);
            setPrevInScaf(bal_cnt, 1 as boolean);
            if !(*first_cnt).nextInScaf.is_null() {
                setNextInScaf(bal_cnt, (*first_cnt).nextInScaf as *mut CONNECT);
                bal_affected_node1 = (*(*first_cnt).nextInScaf).contigID;
                affected_node1 = getTwinCtg(bal_affected_node1);
                affected_cnt = getCntBetween(affected_node1, pre_node);
                setNextInScaf(affected_cnt, ite_cnt);
                setPrevInScaf(ite_cnt, 1 as boolean);
            }
            setNextInScaf(first_cnt, ::core::ptr::null_mut::<CONNECT>());
            setPrevInScaf(first_cnt, 0 as boolean);
            (*first_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*first_cnt).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            tmp_cnt = getCntBetween(pre_node, first_node);
            setNextInScaf(tmp_cnt, ::core::ptr::null_mut::<CONNECT>());
            setPrevInScaf(tmp_cnt, 0 as boolean);
            (*tmp_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*tmp_cnt).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        }
    }
    if !last_cnt.is_null() {
        node1 = ctg4heapArray[nodeCounter as usize].ctgID;
        if node1 == last_node {
            node2 = (*last_cnt).contigID;
            bal_nd1 = getTwinCtg(node1);
            bal_nd2 = getTwinCtg(node2);
            temp_cnt = last_cnt;
            bal_cnt = checkConnect(bal_nd2, bal_nd1);
            next_cnt = checkConnect(
                getTwinCtg(ctg4heapArray[nodeCounter as usize].ctgID),
                getTwinCtg(
                    ctg4heapArray[(nodeCounter - 1 as ::core::ffi::c_int) as usize].ctgID,
                ),
            );
            prev_cnt = checkConnect(
                ctg4heapArray[(nodeCounter - 1 as ::core::ffi::c_int) as usize].ctgID,
                ctg4heapArray[nodeCounter as usize].ctgID,
            );
            setNextInScaf(prev_cnt, temp_cnt);
            setNextInScaf(bal_cnt, next_cnt);
            setPrevInScaf(next_cnt, 1 as boolean);
        } else {
            next_node = (*last_cnt).contigID;
            bal_next_node = getTwinCtg(next_node);
            j = nodeCounter;
            node1 = ctg4heapArray[(j - 1 as ::core::ffi::c_int) as usize].ctgID;
            node2 = ctg4heapArray[j as usize].ctgID;
            ite_cnt = getCntBetween(node2, next_node);
            bal_cnt = getCntBetween(bal_next_node, getTwinCtg(node2));
            while ite_cnt.is_null() && node1 != last_node {
                tmp_cnt = getCntBetween(node1, node2);
                bal_cnt = getCntBetween(getTwinCtg(node2), getTwinCtg(node1));
                setNextInScaf(tmp_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(tmp_cnt, 0 as boolean);
                (*tmp_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                setNextInScaf(bal_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(bal_cnt, 0 as boolean);
                (*bal_cnt)
                    .set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                j -= 1;
                node1 = ctg4heapArray[(j - 1 as ::core::ffi::c_int) as usize].ctgID;
                node2 = ctg4heapArray[j as usize].ctgID;
                ite_cnt = getCntBetween(node2, next_node);
                bal_cnt = getCntBetween(bal_next_node, getTwinCtg(node2));
            }
            if ite_cnt.is_null() {
                tmp_cnt = getCntBetween(node1, node2);
                gap = (((*last_cnt).gapLen - (*tmp_cnt).gapLen) as ::core::ffi::c_uint)
                    .wrapping_sub((*contig_array.offset(node2 as isize)).length)
                    as ::core::ffi::c_int;
                ite_cnt = allocateCN(next_node, gap);
                (*ite_cnt).weight = 0 as ::core::ffi::c_uchar;
                if !cntLookupTable.is_null() {
                    putCnt2LookupTable(node2, ite_cnt);
                }
                (*ite_cnt).next = (*contig_array.offset(node2 as isize)).downwardConnect
                    as *mut connection;
                let ref mut fresh116 = (*contig_array.offset(node2 as isize))
                    .downwardConnect;
                *fresh116 = ite_cnt;
                bal_cnt = allocateCN(getTwinCtg(node2), gap);
                (*bal_cnt).weight = 0 as ::core::ffi::c_uchar;
                if !cntLookupTable.is_null() {
                    putCnt2LookupTable(bal_next_node, bal_cnt);
                }
                (*bal_cnt).next = (*contig_array.offset(bal_next_node as isize))
                    .downwardConnect as *mut connection;
                let ref mut fresh117 = (*contig_array.offset(bal_next_node as isize))
                    .downwardConnect;
                *fresh117 = bal_cnt;
            }
            (*ite_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*ite_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            tmp_cnt = getCntBetween(node1, node2);
            setNextInScaf(tmp_cnt, ite_cnt);
            setPrevInScaf(ite_cnt, 1 as boolean);
            tmp_cnt = getCntBetween(getTwinCtg(node2), getTwinCtg(node1));
            setNextInScaf(bal_cnt, tmp_cnt);
            setPrevInScaf(tmp_cnt, 1 as boolean);
            if !(*last_cnt).nextInScaf.is_null() {
                setNextInScaf(ite_cnt, (*last_cnt).nextInScaf as *mut CONNECT);
                affected_node1 = (*(*last_cnt).nextInScaf).contigID;
                bal_affected_node1 = getTwinCtg(affected_node1);
                bal_affected_cnt = getCntBetween(bal_affected_node1, bal_next_node);
                setNextInScaf(bal_affected_cnt, bal_cnt);
                setPrevInScaf(bal_cnt, 1 as boolean);
            }
            setNextInScaf(last_cnt, ::core::ptr::null_mut::<CONNECT>());
            setPrevInScaf(last_cnt, 0 as boolean);
            (*last_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            tmp_cnt = getCntBetween(bal_next_node, bal_last_node);
            setNextInScaf(tmp_cnt, ::core::ptr::null_mut::<CONNECT>());
            setPrevInScaf(tmp_cnt, 0 as boolean);
            (*tmp_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn checkOverlapInBetween_general(
    mut tolerance: ::core::ffi::c_double,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut node1: ::core::ffi::c_uint = 0;
    let mut node2: ::core::ffi::c_uint = 0;
    let mut lenSum: ::core::ffi::c_int = 0;
    let mut lenOlp: ::core::ffi::c_int = 0;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    lenOlp = 0 as ::core::ffi::c_int;
    lenSum = lenOlp;
    i = 1 as ::core::ffi::c_int;
    while i <= nodeCounter {
        node1 = ctg4heapArray[i as usize].ctgID;
        lenSum = (lenSum as ::core::ffi::c_uint)
            .wrapping_add((*contig_array.offset(node1 as isize)).length)
            as ::core::ffi::c_int as ::core::ffi::c_int;
        i += 1;
    }
    if lenSum < 1 as ::core::ffi::c_int {
        return 0 as boolean;
    }
    let mut current_block_17: u64;
    i = 1 as ::core::ffi::c_int;
    while i < nodeCounter {
        node2 = ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID;
        gap = ((ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis
            - ctg4heapArray[i as usize].dis) as ::core::ffi::c_uint)
            .wrapping_sub((*contig_array.offset(node2 as isize)).length)
            as ::core::ffi::c_int;
        if -gap > 0 as ::core::ffi::c_int {
            node1 = ctg4heapArray[i as usize].ctgID;
            cnt = getCntBetween(node1, node2);
            if !cnt.is_null() && (*cnt).gapLen > gap {
                current_block_17 = 5720623009719927633;
            } else {
                cnt = getCntBetween(node2, node1);
                if !cnt.is_null() && (*cnt).gapLen > gap {
                    current_block_17 = 5720623009719927633;
                } else if -gap < overlaplen {
                    current_block_17 = 5720623009719927633;
                } else {
                    lenOlp += -gap;
                    current_block_17 = 2370887241019905314;
                }
            }
        } else {
            current_block_17 = 2370887241019905314;
        }
        match current_block_17 {
            2370887241019905314 => {
                if lenOlp as ::core::ffi::c_double / lenSum as ::core::ffi::c_double
                    > tolerance
                {
                    return 0 as boolean;
                }
            }
            _ => {}
        }
        i += 1;
    }
    return 1 as boolean;
}
#[no_mangle]
pub static mut failexchange: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut exchange_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut canexchange: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn checkConflictCnt_general(
    mut tolerance: ::core::ffi::c_double,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut supportCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut objectCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    i = 1 as ::core::ffi::c_int;
    while i < nodeCounter {
        j = i + 1 as ::core::ffi::c_int;
        while j <= nodeCounter {
            cnt = checkConnect(
                ctg4heapArray[i as usize].ctgID,
                ctg4heapArray[j as usize].ctgID,
            );
            if !cnt.is_null() {
                supportCounter += (*cnt).weight as ::core::ffi::c_int;
            }
            cnt = checkConnect(
                ctg4heapArray[j as usize].ctgID,
                ctg4heapArray[i as usize].ctgID,
            );
            if !cnt.is_null() {
                gap = ((ctg4heapArray[j as usize].dis - ctg4heapArray[i as usize].dis)
                    as ::core::ffi::c_uint)
                    .wrapping_sub(
                        (*contig_array.offset(ctg4heapArray[j as usize].ctgID as isize))
                            .length,
                    ) as ::core::ffi::c_int;
                if gap > -overlaplen && gap >= (*cnt).gapLen
                    && (*cnt).inherit() as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                {
                    objectCounter += (*cnt).weight as ::core::ffi::c_int;
                }
            }
            j += 1;
        }
        i += 1;
    }
    if supportCounter < 1 as ::core::ffi::c_int {
        return 1 as boolean;
    }
    if (objectCounter as ::core::ffi::c_double / supportCounter as ::core::ffi::c_double)
        < tolerance
    {
        return 0 as boolean;
    }
    return 1 as boolean;
}
unsafe extern "C" fn transferCnt2RemainNode(
    mut maskNode: ::core::ffi::c_uint,
    mut remainNode: ::core::ffi::c_uint,
) {
    let mut cnt: *mut CONNECT = (*contig_array.offset(maskNode as isize))
        .downwardConnect;
    let mut bal_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut nextCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_nextCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut tmpCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_tmpCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut nextNode1: ::core::ffi::c_uint = 0;
    let mut bal_nextNode1: ::core::ffi::c_uint = 0;
    let mut nextNode2: ::core::ffi::c_uint = 0;
    let mut bal_nextNode2: ::core::ffi::c_uint = 0;
    let mut bal_maskNode: ::core::ffi::c_uint = getTwinCtg(maskNode);
    let mut bal_remainNode: ::core::ffi::c_uint = getTwinCtg(remainNode);
    let mut gap: ::core::ffi::c_int = 0;
    let mut weight: ::core::ffi::c_int = 0;
    let mut inherit: ::core::ffi::c_int = 0;
    while !cnt.is_null() {
        if (*cnt).mask() != 0 {
            cnt = (*cnt).next as *mut CONNECT;
        } else {
            nextNode1 = (*cnt).contigID;
            bal_nextNode1 = getTwinCtg(nextNode1);
            bal_cnt = getCntBetween(bal_nextNode1, bal_maskNode);
            gap = (*cnt).gapLen;
            weight = (*cnt).weight as ::core::ffi::c_int;
            tmpCnt = getCntBetween(remainNode, nextNode1);
            if !tmpCnt.is_null() {
                inherit = 0 as ::core::ffi::c_int;
            } else {
                inherit = 1 as ::core::ffi::c_int;
            }
            if !(*cnt).nextInScaf.is_null() {
                nextNode2 = (*(*cnt).nextInScaf).contigID;
                bal_nextNode2 = getTwinCtg(nextNode2);
                nextCnt = getCntBetween(nextNode1, nextNode2);
                bal_nextCnt = getCntBetween(bal_nextNode2, bal_nextNode1);
                if nextNode1 != remainNode && nextNode2 != remainNode {
                    tmpCnt = add1Connect(
                        remainNode,
                        nextNode1,
                        gap,
                        weight,
                        inherit as boolean,
                    );
                    bal_tmpCnt = add1Connect(
                        bal_nextNode1,
                        bal_remainNode,
                        gap,
                        weight,
                        inherit as boolean,
                    );
                    (*tmpCnt).nextInScaf = nextCnt as *mut connection;
                    (*tmpCnt)
                        .set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    (*tmpCnt)
                        .set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    (*bal_nextCnt).nextInScaf = bal_tmpCnt as *mut connection;
                    (*bal_tmpCnt)
                        .set_prevInScaf(
                            1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                        );
                    (*bal_tmpCnt)
                        .set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    (*bal_tmpCnt)
                        .set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                } else {
                    (*nextCnt)
                        .set_prevInScaf(
                            0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                        );
                    (*bal_nextCnt).nextInScaf = ::core::ptr::null_mut::<connection>();
                }
            }
            (*cnt).nextInScaf = ::core::ptr::null_mut::<connection>();
            (*cnt).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*cnt).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).nextInScaf = ::core::ptr::null_mut::<connection>();
            (*bal_cnt).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            cnt = (*cnt).next as *mut CONNECT;
        }
    }
}
unsafe extern "C" fn getEndKmers(
    mut seq: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
    mut rev: ::core::ffi::c_int,
    mut firstKmer: *mut ::core::ffi::c_char,
    mut lastKmer: *mut ::core::ffi::c_char,
) {
    let mut j: ::core::ffi::c_int = 0;
    if 0 as ::core::ffi::c_int == rev {
        j = 0 as ::core::ffi::c_int;
        while j < overlaplen {
            *firstKmer.offset(j as isize) = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(*b"ACTG\0")[getCharInTightString(seq, j) as ::core::ffi::c_int as usize];
            *lastKmer.offset(j as isize) = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"ACTG\0",
            )[getCharInTightString(seq, len - j - 1 as ::core::ffi::c_int)
                as ::core::ffi::c_int as usize];
            j += 1;
        }
    } else {
        j = 0 as ::core::ffi::c_int;
        while j < overlaplen {
            *firstKmer.offset(j as isize) = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"TGAC\0",
            )[getCharInTightString(seq, len - j - 1 as ::core::ffi::c_int)
                as ::core::ffi::c_int as usize];
            *lastKmer.offset(j as isize) = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(*b"TGAC\0")[getCharInTightString(seq, j) as ::core::ffi::c_int as usize];
            j += 1;
        }
    };
}
unsafe extern "C" fn output_ctg(mut ctg: ::core::ffi::c_uint, mut fo: *mut FILE) {
    if (*contig_array.offset(ctg as isize)).length < 1 as ::core::ffi::c_uint {
        return;
    }
    let mut len: ::core::ffi::c_int = 0;
    let mut bal_ctg: ::core::ffi::c_uint = getTwinCtg(ctg);
    len = (*contig_array.offset(ctg as isize))
        .length
        .wrapping_add(overlaplen as ::core::ffi::c_uint) as ::core::ffi::c_int;
    let mut col: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if !(*contig_array.offset(ctg as isize)).seq.is_null() {
        fprintf(
            fo,
            b">C%d %4.1f\n\0" as *const u8 as *const ::core::ffi::c_char,
            ctg,
            (*contig_array.offset(ctg as isize)).cvg as ::core::ffi::c_double,
        );
        outputTightStr(
            fo,
            (*contig_array.offset(ctg as isize)).seq,
            0 as ::core::ffi::c_int,
            len,
            len,
            0 as ::core::ffi::c_int,
            &raw mut col,
        );
    } else if !(*contig_array.offset(bal_ctg as isize)).seq.is_null() {
        fprintf(
            fo,
            b">C%d %4.1f\n\0" as *const u8 as *const ::core::ffi::c_char,
            bal_ctg,
            (*contig_array.offset(ctg as isize)).cvg as ::core::ffi::c_double,
        );
        outputTightStr(
            fo,
            (*contig_array.offset(bal_ctg as isize)).seq,
            0 as ::core::ffi::c_int,
            len,
            len,
            0 as ::core::ffi::c_int,
            &raw mut col,
        );
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn removeBubbleCtg() -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut SnpCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut conflict: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut node1: ::core::ffi::c_uint = 0;
    let mut node2: ::core::ffi::c_uint = 0;
    let mut bal_node1: ::core::ffi::c_uint = 0;
    let mut bal_node2: ::core::ffi::c_uint = 0;
    let mut len1: ::core::ffi::c_int = 0;
    let mut len2: ::core::ffi::c_int = 0;
    let mut addLast: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tightStr1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tightStr2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let vla = (overlaplen + 1 as ::core::ffi::c_int) as usize;
    let mut firstKmer1: Vec<::core::ffi::c_char> = ::std::vec::from_elem(0, vla);
    let vla_0 = (overlaplen + 1 as ::core::ffi::c_int) as usize;
    let mut lastKmer1: Vec<::core::ffi::c_char> = ::std::vec::from_elem(0, vla_0);
    let vla_1 = (overlaplen + 1 as ::core::ffi::c_int) as usize;
    let mut firstKmer2: Vec<::core::ffi::c_char> = ::std::vec::from_elem(0, vla_1);
    let vla_2 = (overlaplen + 1 as ::core::ffi::c_int) as usize;
    let mut lastKmer2: Vec<::core::ffi::c_char> = ::std::vec::from_elem(0, vla_2);
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    count = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_int;
    while i < nodeCounter {
        node1 = ctg4heapArray[i as usize].ctgID;
        node2 = ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID;
        bal_node1 = getTwinCtg(node1);
        bal_node2 = getTwinCtg(node2);
        cnt = getCntBetween(node1, node2);
        bal_cnt = getCntBetween(node2, node1);
        gap = ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis
            - ctg4heapArray[i as usize].dis
            - (*contig_array.offset(node2 as isize)).length as ::core::ffi::c_int;
        if gap >= 0 as ::core::ffi::c_int
            || (*contig_array.offset(node1 as isize)).cvg as ::core::ffi::c_int
                as ::core::ffi::c_float >= cvg4SNP
            || (*contig_array.offset(node2 as isize)).cvg as ::core::ffi::c_int
                as ::core::ffi::c_float >= cvg4SNP || !cnt.is_null()
            || !bal_cnt.is_null()
        {
            nodesInSubInOrder[count as usize] = node1;
            let fresh119 = count;
            count = count + 1;
            nodeDistanceInOrder[fresh119 as usize] = ctg4heapArray[i as usize].dis;
        } else {
            len1 = (*contig_array.offset(node1 as isize))
                .length
                .wrapping_add(overlaplen as ::core::ffi::c_uint) as ::core::ffi::c_int;
            len2 = (*contig_array.offset(node2 as isize))
                .length
                .wrapping_add(overlaplen as ::core::ffi::c_uint) as ::core::ffi::c_int;
            if !(*contig_array.offset(node1 as isize)).seq.is_null() {
                getEndKmers(
                    (*contig_array.offset(node1 as isize)).seq,
                    len1,
                    0 as ::core::ffi::c_int,
                    firstKmer1.as_mut_ptr(),
                    lastKmer1.as_mut_ptr(),
                );
            } else {
                getEndKmers(
                    (*contig_array.offset(bal_node1 as isize)).seq,
                    len1,
                    1 as ::core::ffi::c_int,
                    firstKmer1.as_mut_ptr(),
                    lastKmer1.as_mut_ptr(),
                );
            }
            if !(*contig_array.offset(node2 as isize)).seq.is_null() {
                getEndKmers(
                    (*contig_array.offset(node2 as isize)).seq,
                    len2,
                    0 as ::core::ffi::c_int,
                    firstKmer2.as_mut_ptr(),
                    lastKmer2.as_mut_ptr(),
                );
            } else {
                getEndKmers(
                    (*contig_array.offset(bal_node2 as isize)).seq,
                    len2,
                    1 as ::core::ffi::c_int,
                    firstKmer2.as_mut_ptr(),
                    lastKmer2.as_mut_ptr(),
                );
            }
            j = 0 as ::core::ffi::c_int;
            while j < overlaplen {
                if *firstKmer1.as_mut_ptr().offset(j as isize) as ::core::ffi::c_int
                    != *firstKmer2.as_mut_ptr().offset(j as isize) as ::core::ffi::c_int
                    || *lastKmer1.as_mut_ptr().offset(j as isize) as ::core::ffi::c_int
                        != *lastKmer2.as_mut_ptr().offset(j as isize)
                            as ::core::ffi::c_int
                {
                    nodesInSubInOrder[count as usize] = node1;
                    let fresh120 = count;
                    count = count + 1;
                    nodeDistanceInOrder[fresh120 as usize] = ctg4heapArray[i as usize]
                        .dis;
                    conflict = 1 as ::core::ffi::c_int;
                    break;
                } else {
                    j += 1;
                }
            }
            if 1 as ::core::ffi::c_int == conflict {
                conflict = 0 as ::core::ffi::c_int;
            } else {
                SnpCounter += 1;
                if (*contig_array.offset(node1 as isize)).bubbleInScaff()
                    as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                    || (*contig_array.offset(node2 as isize)).bubbleInScaff()
                        as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                {
                    let ref mut fresh121 = *contig_array.offset(node1 as isize);
                    (*fresh121)
                        .set_bubbleInScaff(
                            1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                        );
                    let ref mut fresh122 = *contig_array.offset(bal_node1 as isize);
                    (*fresh122)
                        .set_bubbleInScaff(
                            1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                        );
                    let ref mut fresh123 = *contig_array.offset(node2 as isize);
                    (*fresh123)
                        .set_bubbleInScaff(
                            1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                        );
                    let ref mut fresh124 = *contig_array.offset(bal_node2 as isize);
                    (*fresh124)
                        .set_bubbleInScaff(
                            1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                        );
                    output_ctg(node1, snp_fp);
                    output_ctg(node2, snp_fp);
                }
                if (*contig_array.offset(node1 as isize)).cvg as ::core::ffi::c_int
                    > (*contig_array.offset(node2 as isize)).cvg as ::core::ffi::c_int
                    || len1 > len2
                        && (*contig_array.offset(node1 as isize)).cvg
                            as ::core::ffi::c_int
                            == (*contig_array.offset(node2 as isize)).cvg
                                as ::core::ffi::c_int
                {
                    if i == nodeCounter - 1 as ::core::ffi::c_int {
                        nodesInSubInOrder[count as usize] = node1;
                        let fresh125 = count;
                        count = count + 1;
                        nodeDistanceInOrder[fresh125 as usize] = ctg4heapArray[i
                                as usize]
                            .dis;
                        addLast = 1 as ::core::ffi::c_int;
                    }
                    transferCnt2RemainNode(node2, node1);
                    transferCnt2RemainNode(bal_node2, bal_node1);
                    let ref mut fresh126 = *contig_array.offset(node2 as isize);
                    (*fresh126)
                        .set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh127 = *contig_array.offset(bal_node2 as isize);
                    (*fresh127)
                        .set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID = node1;
                    ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis = ctg4heapArray[i
                            as usize]
                        .dis;
                } else {
                    if i == nodeCounter - 1 as ::core::ffi::c_int {
                        nodesInSubInOrder[count as usize] = node2;
                        let fresh128 = count;
                        count = count + 1;
                        nodeDistanceInOrder[fresh128 as usize] = ctg4heapArray[(i
                                + 1 as ::core::ffi::c_int) as usize]
                            .dis;
                        addLast = 1 as ::core::ffi::c_int;
                    }
                    transferCnt2RemainNode(node1, node2);
                    transferCnt2RemainNode(bal_node1, bal_node2);
                    let ref mut fresh129 = *contig_array.offset(node1 as isize);
                    (*fresh129)
                        .set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh130 = *contig_array
                        .offset(getTwinCtg(node1) as isize);
                    (*fresh130)
                        .set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                }
            }
        }
        i += 1;
    }
    if 0 as ::core::ffi::c_int == addLast {
        nodesInSubInOrder[count as usize] = ctg4heapArray[nodeCounter as usize].ctgID;
        let fresh131 = count;
        count = count + 1;
        nodeDistanceInOrder[fresh131 as usize] = ctg4heapArray[nodeCounter as usize].dis;
    }
    i = 0 as ::core::ffi::c_int;
    while i < count {
        ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID = nodesInSubInOrder[i
            as usize];
        ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis = nodeDistanceInOrder[i
            as usize];
        i += 1;
    }
    nodeCounter = count;
    return SnpCounter;
}
unsafe extern "C" fn general_linearization(mut strict: boolean) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut subCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0;
    let mut conflCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut overlapCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut eligibleCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut SNPCtgCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut overlapTolerance: ::core::ffi::c_double = 0.;
    let mut conflTolerance: ::core::ffi::c_double = 0.;
    canexchange = 0 as ::core::ffi::c_int;
    exchange_num = 0 as ::core::ffi::c_int;
    failexchange = 0 as ::core::ffi::c_int;
    fprintf(
        __stderrp,
        b"Start to linearize sub-graph.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = num_ctg;
    while i > 0 as ::core::ffi::c_uint {
        if !((*contig_array.offset(i as isize)).mask() != 0) {
            out_num = validConnect(i, ::core::ptr::null_mut::<CONNECT>());
            if !(out_num < 2 as ::core::ffi::c_int) {
                flag = pickUpGeneralSubgraph(i, MaxNodeInSub);
                if !(flag == 0) {
                    subCounter += 1;
                    qsort(
                        (&raw mut ctg4heapArray as *mut CTGinHEAP)
                            .offset(1 as ::core::ffi::c_int as isize) as *mut CTGinHEAP
                            as *mut ::core::ffi::c_void,
                        nodeCounter as size_t,
                        ::core::mem::size_of::<CTGinHEAP>() as size_t,
                        Some(
                            cmp_ctg
                                as unsafe extern "C" fn(
                                    *const ::core::ffi::c_void,
                                    *const ::core::ffi::c_void,
                                ) -> ::core::ffi::c_int,
                        ),
                    );
                    if Insert_size < 1000 as ::core::ffi::c_int
                        && cvg4SNP as ::core::ffi::c_double > 0.001f64
                    {
                        SNPCtgCounter += removeBubbleCtg();
                    }
                    flag = checkEligible();
                    if flag == 0 {
                        eligibleCounter += 1;
                        setInGraph(0 as boolean);
                    } else {
                        if strict != 0 {
                            overlapTolerance = OverlapPercent;
                            conflTolerance = ConflPercent;
                        } else {
                            overlapTolerance = 2 as ::core::ffi::c_int
                                as ::core::ffi::c_double * OverlapPercent;
                            conflTolerance = 2 as ::core::ffi::c_int
                                as ::core::ffi::c_double * ConflPercent;
                        }
                        flag = checkOverlapInBetween_general(overlapTolerance);
                        if flag == 0 {
                            overlapCounter += 1;
                            setInGraph(0 as boolean);
                        } else {
                            flag = checkConflictCnt_general(conflTolerance);
                            if flag != 0 {
                                conflCounter += 1;
                                setInGraph(0 as boolean);
                            } else {
                                arrangeNodes_general();
                                setInGraph(0 as boolean);
                            }
                        }
                    }
                }
            }
        }
        i = i.wrapping_sub(1);
    }
    fprintf(
        __stderrp,
        b" Picked sub-graphs          %d\n Connection-conflict        %d\n Significant overlapping    %d\n Eligible                   %d\n Bubble structures          %d\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        subCounter,
        conflCounter,
        overlapCounter,
        eligibleCounter,
        SNPCtgCounter,
    );
}
unsafe extern "C" fn smallScaf() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut prevCtg: ::core::ffi::c_uint = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut bindCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let ref mut fresh157 = *contig_array.offset(i as isize);
        (*fresh157).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).downwardConnect.is_null())
        {
            bindCnt = getBindCnt(i);
            if !bindCnt.is_null() {
                counter += 1;
                let ref mut fresh158 = *contig_array.offset(i as isize);
                (*fresh158).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh159 = *contig_array.offset(getTwinCtg(i) as isize);
                (*fresh159).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                prevCtg = getTwinCtg(i);
                while !bindCnt.is_null() {
                    ctg = (*bindCnt).contigID;
                    bal_ctg = getTwinCtg(ctg);
                    (*bindCnt)
                        .set_bySmall(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    cnt = getCntBetween(bal_ctg, prevCtg);
                    if !cnt.is_null() {
                        (*cnt)
                            .set_bySmall(
                                1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                            );
                    }
                    let ref mut fresh160 = *contig_array.offset(ctg as isize);
                    (*fresh160)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh161 = *contig_array.offset(bal_ctg as isize);
                    (*fresh161)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    prevCtg = bal_ctg;
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                ctg = getTwinCtg(i);
                bindCnt = getBindCnt(ctg);
                prevCtg = i;
                while !bindCnt.is_null() {
                    ctg = (*bindCnt).contigID;
                    bal_ctg = getTwinCtg(ctg);
                    (*bindCnt)
                        .set_bySmall(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    cnt = getCntBetween(bal_ctg, prevCtg);
                    if !cnt.is_null() {
                        (*cnt)
                            .set_bySmall(
                                1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                            );
                    }
                    let ref mut fresh162 = *contig_array.offset(ctg as isize);
                    (*fresh162)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh163 = *contig_array.offset(bal_ctg as isize);
                    (*fresh163)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    prevCtg = bal_ctg;
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"Report from smallScaf: %d scaffolds by smallPE.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        counter,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !(*contig_array.offset(i as isize)).downwardConnect.is_null() {
            cnt = (*contig_array.offset(i as isize)).downwardConnect;
            while !cnt.is_null() {
                (*cnt).set_smallIns(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                cnt = (*cnt).next as *mut CONNECT;
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn clearNewInsFlag() {
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    while i as ::core::ffi::c_uint <= num_ctg {
        cnt = (*contig_array.offset(i as isize)).downwardConnect;
        while !cnt.is_null() {
            (*cnt).set_newIns(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            if Insert_size > 15000 as ::core::ffi::c_int {
                cnt = (*cnt).next as *mut CONNECT;
            } else {
                (*cnt).maxGap = 0 as ::core::ffi::c_ushort;
                cnt = (*cnt).next as *mut CONNECT;
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn putItem2Sarray(
    mut scaf: ::core::ffi::c_uint,
    mut wt: ::core::ffi::c_int,
    mut SCAF: *mut DARRAY,
    mut WT: *mut DARRAY,
    mut counter: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut scafP: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut wtP: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    i = 0 as ::core::ffi::c_int;
    while i < counter {
        scafP = darrayGet(SCAF, i as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint;
        if *scafP == scaf {
            wtP = darrayGet(WT, i as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_uint;
            *wtP = (*wtP).wrapping_add(wt as ::core::ffi::c_uint);
            return 0 as boolean;
        }
        i += 1;
    }
    scafP = darrayPut(SCAF, counter as ::core::ffi::c_longlong)
        as *mut ::core::ffi::c_uint;
    wtP = darrayPut(WT, counter as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint;
    *scafP = scaf;
    *wtP = wt as ::core::ffi::c_uint;
    return 1 as boolean;
}
unsafe extern "C" fn getDSLink2Scaf(
    mut scafStack: *mut STACK,
    mut SCAF: *mut DARRAY,
    mut WT: *mut DARRAY,
    mut total_len: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bind_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut targetCtg: ::core::ffi::c_uint = 0;
    let mut bal_targetCtg: ::core::ffi::c_uint = 0;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut gap: ::core::ffi::c_int = 0;
    let mut inc: boolean = 0;
    stackRecover(scafStack);
    loop {
        pt = stackPop(scafStack) as *mut ::core::ffi::c_uint;
        if pt.is_null() {
            break;
        }
        ctg = *pt;
        bind_cnt = getBindCnt(ctg);
        gap = if !bind_cnt.is_null() {
            (*bind_cnt).gapLen
        } else {
            0 as ::core::ffi::c_int
        };
        len = (len as ::core::ffi::c_uint)
            .wrapping_add(
                (*contig_array.offset(ctg as isize))
                    .length
                    .wrapping_add(gap as ::core::ffi::c_uint),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        if (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_int != 0
            && (*contig_array.offset(ctg as isize)).length < 500 as ::core::ffi::c_uint
            || (*contig_array.offset(ctg as isize)).downwardConnect.is_null()
            || total_len - len > Insert_size
        {
            continue;
        }
        ite_cnt = (*contig_array.offset(ctg as isize)).downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).newIns() as ::core::ffi::c_int != 1 as ::core::ffi::c_int {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                targetCtg = (*ite_cnt).contigID;
                bal_targetCtg = getTwinCtg(targetCtg);
                if (*ite_cnt).mask() as ::core::ffi::c_int != 0
                    && (*contig_array.offset(targetCtg as isize)).length
                        < 500 as ::core::ffi::c_uint
                    || (*ite_cnt).singleInScaf() as ::core::ffi::c_int != 0
                    || !(*ite_cnt).nextInScaf.is_null()
                    || (*ite_cnt).prevInScaf() as ::core::ffi::c_int != 0
                    || (*ite_cnt).inherit() as ::core::ffi::c_int != 0
                {
                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                } else if (*contig_array.offset(ctg as isize)).from_vt
                    == (*contig_array.offset(targetCtg as isize)).from_vt
                    || targetCtg == (*contig_array.offset(targetCtg as isize)).from_vt
                        && bal_targetCtg
                            == (*contig_array.offset(bal_targetCtg as isize)).from_vt
                {
                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                } else {
                    inc = putItem2Sarray(
                        (*contig_array.offset(targetCtg as isize)).from_vt,
                        (*ite_cnt).weight as ::core::ffi::c_int,
                        SCAF,
                        WT,
                        counter,
                    );
                    if inc != 0 {
                        counter += 1;
                    }
                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                }
            }
        }
    }
    return counter;
}
unsafe extern "C" fn getScaffold(
    mut start: ::core::ffi::c_uint,
    mut scafStack: *mut STACK,
) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int = (*contig_array.offset(start as isize)).length
        as ::core::ffi::c_int;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut ctg: ::core::ffi::c_uint = 0;
    emptyStack(scafStack);
    pt = stackPush(scafStack) as *mut ::core::ffi::c_uint;
    *pt = start;
    let mut bindCnt: *mut CONNECT = getBindCnt(start);
    while !bindCnt.is_null() {
        ctg = (*bindCnt).contigID;
        pt = stackPush(scafStack) as *mut ::core::ffi::c_uint;
        *pt = ctg;
        len = (len as ::core::ffi::c_uint)
            .wrapping_add(
                ((*bindCnt).gapLen as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(ctg as isize)).length),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
        bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
    }
    stackBackup(scafStack);
    return len;
}
unsafe extern "C" fn isLinkReliable(
    mut WT: *mut DARRAY,
    mut count: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        if *(darrayGet(WT, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_int)
            >= weakPE
        {
            return 1 as boolean;
        }
        i += 1;
    }
    return 0 as boolean;
}
unsafe extern "C" fn getWtFromSarray(
    mut SCAF: *mut DARRAY,
    mut WT: *mut DARRAY,
    mut count: ::core::ffi::c_int,
    mut scaf: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        if *(darrayGet(SCAF, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint)
            == scaf
        {
            return *(darrayGet(WT, i as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_int);
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn switch2twin(mut scafStack: *mut STACK) {
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    stackRecover(scafStack);
    loop {
        pt = stackPop(scafStack) as *mut ::core::ffi::c_uint;
        if pt.is_null() {
            break;
        }
        *pt = getTwinCtg(*pt);
    };
}
unsafe extern "C" fn recoverLinks(mut scafStack: *mut STACK) {
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut targetCtg: ::core::ffi::c_uint = 0;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut inc: boolean = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    stackRecover(scafStack);
    loop {
        pt = stackPop(scafStack) as *mut ::core::ffi::c_uint;
        if pt.is_null() {
            break;
        }
        ctg = *pt;
        if (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(ctg as isize)).downwardConnect.is_null()
        {
            continue;
        }
        ite_cnt = (*contig_array.offset(ctg as isize)).downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).mask() as ::core::ffi::c_int != 0
                || (*ite_cnt).singleInScaf() as ::core::ffi::c_int != 0
                || !(*ite_cnt).nextInScaf.is_null()
                || (*ite_cnt).prevInScaf() as ::core::ffi::c_int != 0
                || (*ite_cnt).inherit() as ::core::ffi::c_int != 0
                || ((*ite_cnt).weight as ::core::ffi::c_int) < weakPE
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                targetCtg = (*ite_cnt).contigID;
                if (*contig_array.offset(ctg as isize)).from_vt
                    == (*contig_array.offset(targetCtg as isize)).from_vt
                {
                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                } else {
                    setConnectDelete(
                        ctg,
                        targetCtg,
                        0 as ::core::ffi::c_char,
                        0 as boolean,
                    );
                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                }
            }
        }
        bal_ctg = getTwinCtg(ctg);
        if (*contig_array.offset(bal_ctg as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(bal_ctg as isize)).downwardConnect.is_null()
        {
            continue;
        }
        ite_cnt = (*contig_array.offset(bal_ctg as isize)).downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).mask() as ::core::ffi::c_int != 0
                || (*ite_cnt).singleInScaf() as ::core::ffi::c_int != 0
                || !(*ite_cnt).nextInScaf.is_null()
                || (*ite_cnt).prevInScaf() as ::core::ffi::c_int != 0
                || (*ite_cnt).inherit() as ::core::ffi::c_int != 0
                || ((*ite_cnt).weight as ::core::ffi::c_int) < weakPE
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                targetCtg = (*ite_cnt).contigID;
                if (*contig_array.offset(bal_ctg as isize)).from_vt
                    == (*contig_array.offset(targetCtg as isize)).from_vt
                {
                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                } else {
                    setConnectDelete(
                        bal_ctg,
                        targetCtg,
                        0 as ::core::ffi::c_char,
                        0 as boolean,
                    );
                    ite_cnt = (*ite_cnt).next as *mut CONNECT;
                }
            }
        }
    };
}
unsafe extern "C" fn checkScafConsist(
    mut scafStack1: *mut STACK,
    mut len1: ::core::ffi::c_int,
    mut scafStack2: *mut STACK,
    mut len2: ::core::ffi::c_int,
) -> boolean {
    let mut downwardTo1: *mut DARRAY = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    let mut downwardTo2: *mut DARRAY = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    let mut downwardWt1: *mut DARRAY = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    let mut downwardWt2: *mut DARRAY = createDarray(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    let mut linkCount1: ::core::ffi::c_int = getDSLink2Scaf(
        scafStack1,
        downwardTo1,
        downwardWt1,
        len1,
    );
    let mut linkCount2: ::core::ffi::c_int = getDSLink2Scaf(
        scafStack2,
        downwardTo2,
        downwardWt2,
        len2,
    );
    if linkCount1 == 0 {
        freeDarray(downwardTo1);
        freeDarray(downwardTo2);
        freeDarray(downwardWt1);
        freeDarray(downwardWt2);
        return 1 as boolean;
    }
    let mut flag1: boolean = isLinkReliable(downwardWt1, linkCount1);
    if flag1 == 0 {
        freeDarray(downwardTo1);
        freeDarray(downwardTo2);
        freeDarray(downwardWt1);
        freeDarray(downwardWt2);
        return 1 as boolean;
    }
    let mut scaf: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut wt1: ::core::ffi::c_int = 0;
    let mut wt2: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < linkCount1 {
        wt1 = *(darrayGet(downwardWt1, i as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_int);
        if !(wt1 < weakPE) {
            scaf = *(darrayGet(downwardTo1, i as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_uint);
            wt2 = getWtFromSarray(downwardTo2, downwardWt2, linkCount2, scaf);
            if wt2 < 1 as ::core::ffi::c_int {
                ret = 0 as ::core::ffi::c_int;
                break;
            }
        }
        i += 1;
    }
    if ret == 0 as ::core::ffi::c_int {
        if linkCount1 != 0 && flag1 as ::core::ffi::c_int != 0 {
            recoverLinks(scafStack1);
        }
        if linkCount2 != 0 {
            recoverLinks(scafStack2);
        }
    }
    freeDarray(downwardTo1);
    freeDarray(downwardTo2);
    freeDarray(downwardWt1);
    freeDarray(downwardWt2);
    return ret as boolean;
}
unsafe extern "C" fn setBreakPoints(
    mut ctgArray: *mut DARRAY,
    mut count: ::core::ffi::c_int,
    mut weakest: ::core::ffi::c_int,
    mut start: *mut ::core::ffi::c_int,
    mut finish: *mut ::core::ffi::c_int,
) {
    let mut index: ::core::ffi::c_int = weakest - 1 as ::core::ffi::c_int;
    let mut thisCtg: ::core::ffi::c_uint = 0;
    let mut nextCtg: ::core::ffi::c_uint = *(darrayGet(
        ctgArray,
        weakest as ::core::ffi::c_longlong,
    ) as *mut ::core::ffi::c_uint);
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    *start = weakest;
    while index >= 0 as ::core::ffi::c_int {
        thisCtg = *(darrayGet(ctgArray, index as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint);
        cnt = getCntBetween(thisCtg, nextCtg);
        if (*cnt).maxGap as ::core::ffi::c_int > 2 as ::core::ffi::c_int {
            break;
        }
        *start = index;
        nextCtg = thisCtg;
        index -= 1;
    }
    let mut prevCtg: ::core::ffi::c_uint = *(darrayGet(
        ctgArray,
        (weakest + 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
    ) as *mut ::core::ffi::c_uint);
    *finish = weakest + 1 as ::core::ffi::c_int;
    index = weakest + 2 as ::core::ffi::c_int;
    while index < count {
        thisCtg = *(darrayGet(ctgArray, index as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint);
        cnt = getCntBetween(prevCtg, thisCtg);
        if (*cnt).maxGap as ::core::ffi::c_int > 2 as ::core::ffi::c_int {
            break;
        }
        *finish = index;
        prevCtg = thisCtg;
        index += 1;
    }
}
unsafe extern "C" fn changeScafEnd(
    mut scafStack: *mut STACK,
    mut end: ::core::ffi::c_uint,
) {
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut start: ::core::ffi::c_uint = getTwinCtg(end);
    stackRecover(scafStack);
    loop {
        pt = stackPop(scafStack) as *mut ::core::ffi::c_uint;
        if pt.is_null() {
            break;
        }
        ctg = *pt;
        (*contig_array.offset(ctg as isize)).to_vt = end;
        (*contig_array.offset(getTwinCtg(ctg) as isize)).from_vt = start;
    };
}
unsafe extern "C" fn changeScafBegin(
    mut scafStack: *mut STACK,
    mut start: ::core::ffi::c_uint,
) {
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut end: ::core::ffi::c_uint = getTwinCtg(start);
    stackRecover(scafStack);
    loop {
        pt = stackPop(scafStack) as *mut ::core::ffi::c_uint;
        if pt.is_null() {
            break;
        }
        ctg = *pt;
        (*contig_array.offset(ctg as isize)).from_vt = start;
        (*contig_array.offset(getTwinCtg(ctg) as isize)).to_vt = end;
    };
}
unsafe extern "C" fn detectBreakScaff() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut avgPE: ::core::ffi::c_uint = 0;
    let mut scafLen: ::core::ffi::c_uint = 0;
    let mut len: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut prevCtg: ::core::ffi::c_uint = 0;
    let mut thisCtg: ::core::ffi::c_uint = 0;
    let mut peCounter: ::core::ffi::c_longlong = 0;
    let mut linkCounter: ::core::ffi::c_longlong = 0;
    let mut num3: ::core::ffi::c_int = 0;
    let mut num5: ::core::ffi::c_int = 0;
    let mut weakPoint: ::core::ffi::c_int = 0;
    let mut tempCounter: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut newInsNum: ::core::ffi::c_int = 0;
    let mut bindCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut weakCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut scafStack1: *mut STACK = createStack(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    let mut scafStack2: *mut STACK = createStack(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let ref mut fresh145 = *contig_array.offset(i as isize);
        (*fresh145).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(i as isize)).downwardConnect.is_null())
        {
            bindCnt = getBindCnt(i);
            if !bindCnt.is_null() {
                linkCounter = 0 as ::core::ffi::c_longlong;
                peCounter = linkCounter;
                num3 = peCounter as ::core::ffi::c_int;
                num5 = num3;
                scafLen = (*contig_array.offset(i as isize)).length;
                ctg = i;
                let fresh146 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5, fresh146 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh147 = *contig_array.offset(i as isize);
                (*fresh147).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh148 = *contig_array.offset(getTwinCtg(i) as isize);
                (*fresh148).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                while !bindCnt.is_null() {
                    linkCounter += 1;
                    peCounter += (*bindCnt).maxGap as ::core::ffi::c_longlong;
                    ctg = (*bindCnt).contigID;
                    scafLen = scafLen
                        .wrapping_add(
                            ((*bindCnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add((*contig_array.offset(ctg as isize)).length),
                        );
                    let fresh149 = num5;
                    num5 = num5 + 1;
                    *(darrayPut(scaf5, fresh149 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = ctg;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh150 = *contig_array.offset(ctg as isize);
                    (*fresh150)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh151 = *contig_array.offset(bal_ctg as isize);
                    (*fresh151)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                ctg = getTwinCtg(i);
                bindCnt = getBindCnt(ctg);
                while !bindCnt.is_null() {
                    linkCounter += 1;
                    peCounter += (*bindCnt).maxGap as ::core::ffi::c_longlong;
                    ctg = (*bindCnt).contigID;
                    scafLen = scafLen
                        .wrapping_add(
                            ((*bindCnt).gapLen as ::core::ffi::c_uint)
                                .wrapping_add((*contig_array.offset(ctg as isize)).length),
                        );
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh152 = *contig_array.offset(ctg as isize);
                    (*fresh152)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh153 = *contig_array.offset(bal_ctg as isize);
                    (*fresh153)
                        .set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let fresh154 = num3;
                    num3 = num3 + 1;
                    *(darrayPut(scaf3, fresh154 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = bal_ctg;
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                if !(scafLen < Insert_size as ::core::ffi::c_uint) {
                    avgPE = (peCounter / linkCounter) as ::core::ffi::c_uint;
                    if !(avgPE < 10 as ::core::ffi::c_uint) {
                        tempCounter = 0 as ::core::ffi::c_int;
                        j = num3 - 1 as ::core::ffi::c_int;
                        while j >= 0 as ::core::ffi::c_int {
                            let fresh155 = tempCounter;
                            tempCounter = tempCounter + 1;
                            *(darrayPut(tempArray, fresh155 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) = *(darrayGet(
                                scaf3,
                                j as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            j -= 1;
                        }
                        j = 0 as ::core::ffi::c_int;
                        while j < num5 {
                            let fresh156 = tempCounter;
                            tempCounter = tempCounter + 1;
                            *(darrayPut(tempArray, fresh156 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) = *(darrayGet(
                                scaf5,
                                j as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            j += 1;
                        }
                        prevCtg = *(darrayGet(tempArray, 0 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint);
                        weakCnt = ::core::ptr::null_mut::<CONNECT>();
                        weakPoint = 0 as ::core::ffi::c_int;
                        len = (*contig_array.offset(prevCtg as isize)).length;
                        t = 1 as ::core::ffi::c_int;
                        while t < tempCounter {
                            newInsNum = 0 as ::core::ffi::c_int;
                            thisCtg = *(darrayGet(
                                tempArray,
                                t as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            cnt = (*contig_array.offset(thisCtg as isize))
                                .downwardConnect;
                            while !cnt.is_null() {
                                if (*cnt).newIns() as ::core::ffi::c_int
                                    == 1 as ::core::ffi::c_int
                                {
                                    ctg = (*cnt).contigID;
                                    bal_ctg = getTwinCtg(ctg);
                                    newInsNum += 1;
                                }
                                cnt = (*cnt).next as *mut CONNECT;
                            }
                            bal_cnt = (*contig_array
                                .offset(getTwinCtg(thisCtg) as isize))
                                .downwardConnect;
                            cnt = getCntBetween(prevCtg, thisCtg);
                            if len < Insert_size as ::core::ffi::c_uint {
                                len = len
                                    .wrapping_add(
                                        ((*cnt).gapLen as ::core::ffi::c_uint)
                                            .wrapping_add(
                                                (*contig_array.offset(thisCtg as isize)).length,
                                            ),
                                    );
                                prevCtg = thisCtg;
                            } else {
                                if len
                                    > scafLen.wrapping_sub(Insert_size as ::core::ffi::c_uint)
                                {
                                    break;
                                }
                                len = len
                                    .wrapping_add(
                                        ((*cnt).gapLen as ::core::ffi::c_uint)
                                            .wrapping_add(
                                                (*contig_array.offset(thisCtg as isize)).length,
                                            ),
                                    );
                                if (*contig_array.offset(prevCtg as isize)).from_vt
                                    != (*contig_array.offset(thisCtg as isize)).from_vt
                                    || (*contig_array.offset(prevCtg as isize)).indexInScaf
                                        as ::core::ffi::c_int
                                        > (*contig_array.offset(thisCtg as isize)).indexInScaf
                                            as ::core::ffi::c_int
                                {
                                    prevCtg = thisCtg;
                                } else {
                                    if weakCnt.is_null()
                                        || (*weakCnt).maxGap as ::core::ffi::c_int
                                            > (*cnt).maxGap as ::core::ffi::c_int
                                    {
                                        weakCnt = cnt;
                                        weakPoint = t;
                                    }
                                    prevCtg = thisCtg;
                                }
                            }
                            t += 1;
                        }
                        if !(weakCnt.is_null()
                            || (*weakCnt).maxGap as ::core::ffi::c_int
                                > 2 as ::core::ffi::c_int
                                && (*weakCnt).maxGap as ::core::ffi::c_uint
                                    > avgPE.wrapping_div(5 as ::core::ffi::c_uint))
                        {
                            prevCtg = *(darrayGet(
                                tempArray,
                                (weakPoint - 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            thisCtg = *(darrayGet(
                                tempArray,
                                weakPoint as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            if (*contig_array.offset(prevCtg as isize)).from_vt
                                != (*contig_array.offset(thisCtg as isize)).from_vt
                                || (*contig_array.offset(prevCtg as isize)).indexInScaf
                                    as ::core::ffi::c_int
                                    > (*contig_array.offset(thisCtg as isize)).indexInScaf
                                        as ::core::ffi::c_int
                            {
                                printf(
                                    b"contig %d and %d not on the same scaff\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    prevCtg,
                                    thisCtg,
                                );
                            } else {
                                setConnectWP(prevCtg, thisCtg, 1 as ::core::ffi::c_char);
                                let mut index1: ::core::ffi::c_int = 0;
                                let mut index2: ::core::ffi::c_int = 0;
                                setBreakPoints(
                                    tempArray,
                                    tempCounter,
                                    weakPoint - 1 as ::core::ffi::c_int,
                                    &raw mut index1,
                                    &raw mut index2,
                                );
                                let mut start: ::core::ffi::c_uint = *(darrayGet(
                                    tempArray,
                                    index1 as ::core::ffi::c_longlong,
                                ) as *mut ::core::ffi::c_uint);
                                let mut finish: ::core::ffi::c_uint = *(darrayGet(
                                    tempArray,
                                    index2 as ::core::ffi::c_longlong,
                                ) as *mut ::core::ffi::c_uint);
                                let mut len1: ::core::ffi::c_int = getScaffold(
                                    getTwinCtg(start),
                                    scafStack1,
                                );
                                let mut len2: ::core::ffi::c_int = getScaffold(
                                    finish,
                                    scafStack2,
                                );
                                if !(len1 < Insert_size || len2 < Insert_size) {
                                    switch2twin(scafStack1);
                                    let mut flag1: ::core::ffi::c_int = checkScafConsist(
                                        scafStack1,
                                        len1,
                                        scafStack2,
                                        len2,
                                    ) as ::core::ffi::c_int;
                                    switch2twin(scafStack1);
                                    switch2twin(scafStack2);
                                    let mut flag2: ::core::ffi::c_int = checkScafConsist(
                                        scafStack2,
                                        len2,
                                        scafStack1,
                                        len1,
                                    ) as ::core::ffi::c_int;
                                    if flag1 == 0 || flag2 == 0 {
                                        changeScafBegin(scafStack1, getTwinCtg(start));
                                        changeScafEnd(scafStack2, getTwinCtg(finish));
                                        let mut nextCtg: ::core::ffi::c_uint = *(darrayGet(
                                            tempArray,
                                            (index1 + 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_longlong,
                                        ) as *mut ::core::ffi::c_uint);
                                        thisCtg = *(darrayGet(
                                            tempArray,
                                            index1 as ::core::ffi::c_longlong,
                                        ) as *mut ::core::ffi::c_uint);
                                        cnt = getCntBetween(
                                            getTwinCtg(nextCtg),
                                            getTwinCtg(thisCtg),
                                        );
                                        if !(*cnt).nextInScaf.is_null() {
                                            prevCtg = getTwinCtg((*(*cnt).nextInScaf).contigID);
                                            (*(*cnt).nextInScaf)
                                                .set_prevInScaf(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            cnt = getCntBetween(prevCtg, thisCtg);
                                            (*cnt).nextInScaf = ::core::ptr::null_mut::<connection>();
                                        }
                                        prevCtg = *(darrayGet(
                                            tempArray,
                                            (index2 - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_longlong,
                                        ) as *mut ::core::ffi::c_uint);
                                        thisCtg = *(darrayGet(
                                            tempArray,
                                            index2 as ::core::ffi::c_longlong,
                                        ) as *mut ::core::ffi::c_uint);
                                        cnt = getCntBetween(prevCtg, thisCtg);
                                        if !(*cnt).nextInScaf.is_null() {
                                            nextCtg = (*(*cnt).nextInScaf).contigID;
                                            (*(*cnt).nextInScaf)
                                                .set_prevInScaf(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            cnt = getCntBetween(
                                                getTwinCtg(nextCtg),
                                                getTwinCtg(thisCtg),
                                            );
                                            (*cnt).nextInScaf = ::core::ptr::null_mut::<connection>();
                                        }
                                        prevCtg = *(darrayGet(
                                            tempArray,
                                            index1 as ::core::ffi::c_longlong,
                                        ) as *mut ::core::ffi::c_uint);
                                        t = index1 + 1 as ::core::ffi::c_int;
                                        while t <= index2 {
                                            thisCtg = *(darrayGet(
                                                tempArray,
                                                t as ::core::ffi::c_longlong,
                                            ) as *mut ::core::ffi::c_uint);
                                            cnt = getCntBetween(prevCtg, thisCtg);
                                            (*cnt)
                                                .set_mask(
                                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            (*cnt).nextInScaf = ::core::ptr::null_mut::<connection>();
                                            (*cnt)
                                                .set_prevInScaf(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            cnt = getCntBetween(
                                                getTwinCtg(thisCtg),
                                                getTwinCtg(prevCtg),
                                            );
                                            (*cnt)
                                                .set_mask(
                                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            (*cnt).nextInScaf = ::core::ptr::null_mut::<connection>();
                                            (*cnt)
                                                .set_prevInScaf(
                                                    0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                                );
                                            prevCtg = thisCtg;
                                            t += 1;
                                        }
                                        counter += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    freeStack(scafStack1);
    freeStack(scafStack2);
    fprintf(
        __stderrp,
        b"Report from checkScaf: %d scaffold segments broken.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        counter,
    );
}
unsafe extern "C" fn checkSimple(
    mut ctgArray: *mut DARRAY,
    mut count: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        ctg = *(darrayGet(ctgArray, i as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint);
        let ref mut fresh133 = *contig_array.offset(ctg as isize);
        (*fresh133).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        let ref mut fresh134 = *contig_array.offset(getTwinCtg(ctg) as isize);
        (*fresh134).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < count {
        ctg = *(darrayGet(ctgArray, i as ::core::ffi::c_longlong)
            as *mut ::core::ffi::c_uint);
        if (*contig_array.offset(ctg as isize)).flag() != 0 {
            return 0 as boolean;
        }
        let ref mut fresh135 = *contig_array.offset(ctg as isize);
        (*fresh135).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        let ref mut fresh136 = *contig_array.offset(getTwinCtg(ctg) as isize);
        (*fresh136).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i += 1;
    }
    return 1 as boolean;
}
unsafe extern "C" fn checkCircle() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut cn_temp1: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        cn_temp1 = (*contig_array.offset(i as isize)).downwardConnect;
        while !cn_temp1.is_null() {
            if (*cn_temp1).weak() as ::core::ffi::c_int != 0
                || (*cn_temp1).deleted() as ::core::ffi::c_int != 0
            {
                cn_temp1 = (*cn_temp1).next as *mut CONNECT;
            } else {
                ctg = (*cn_temp1).contigID;
                if !checkConnect(ctg, i).is_null() {
                    counter += 1;
                    maskContig(i, 1 as boolean);
                    maskContig(ctg, 1 as boolean);
                }
                cn_temp1 = (*cn_temp1).next as *mut CONNECT;
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%d circles removed.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
    );
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
