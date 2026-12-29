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
    fn free(_: *mut ::core::ffi::c_void);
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
    fn darrayPut(darray: *mut DARRAY, index: ::core::ffi::c_longlong) -> *mut ::core::ffi::c_void;
    fn darrayGet(darray: *mut DARRAY, index: ::core::ffi::c_longlong) -> *mut ::core::ffi::c_void;
    fn createDarray(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut DARRAY;
    fn freeDarray(darray: *mut DARRAY);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn destroyConnectMem();
    fn cmp_int(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn allocateCN(contigId: ::core::ffi::c_uint, gap: ::core::ffi::c_int) -> *mut CONNECT;
    fn loadPEgrads(infile: *mut ::core::ffi::c_char);
    fn connectByPE_grad(
        fp: *mut FILE,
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
    fn getCntBetween(from_ed: ::core::ffi::c_uint, to_ed: ::core::ffi::c_uint) -> *mut CONNECT;
    fn createCntMemManager();
    fn createCntLookupTable();
    fn deleteCntLookupTable();
    fn putCnt2LookupTable(from_c: ::core::ffi::c_uint, cnt: *mut CONNECT);
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn isSmallerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    fn isLargerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    fn isSameAsTwin(ctg: ::core::ffi::c_uint) -> boolean;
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
    static mut num_trace: ::core::ffi::c_int;
    static mut found_routes: *mut *mut ::core::ffi::c_uint;
    static mut so_far: *mut ::core::ffi::c_uint;
    static mut max_n_routes: ::core::ffi::c_int;
    static mut OverlapPercent: ::core::ffi::c_double;
    static mut ConflPercent: ::core::ffi::c_double;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MAXCinBetween: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const MaxNodeInSub: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
pub const GapLowerBound: ::core::ffi::c_int = -(2000 as ::core::ffi::c_int);
static mut gapCounter: ::core::ffi::c_int = 0;
static mut orienCounter: ::core::ffi::c_int = 0;
static mut throughCounter: ::core::ffi::c_int = 0;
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
    if count == 0 as ::core::ffi::c_int
        && count2 == 0 as ::core::ffi::c_int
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
) {
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut balTargetStart: ::core::ffi::c_uint = getTwinCtg(targetStart);
    let mut balTargetStop: ::core::ffi::c_uint = getTwinCtg(targetStop);
    let mut balSourceStart: ::core::ffi::c_uint = getTwinCtg(sourceStart);
    let mut balSourceStop: ::core::ffi::c_uint = getTwinCtg((*originCnt).contigID);
    (*originCnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    temp_cnt = getCntBetween(balSourceStop, balSourceStart);
    (*temp_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    if gap < GapLowerBound {
        gapCounter += 1;
        return;
    }
    temp_cnt = add1Connect(
        targetStart,
        targetStop,
        gap,
        (*originCnt).weight as ::core::ffi::c_int,
        1 as boolean,
    );
    if !temp_cnt.is_null() {
        (*temp_cnt).set_inherit(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
    temp_cnt = add1Connect(
        balTargetStop,
        balTargetStart,
        gap,
        (*originCnt).weight as ::core::ffi::c_int,
        1 as boolean,
    );
    if !temp_cnt.is_null() {
        (*temp_cnt).set_inherit(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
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
        printf(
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
        printf(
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
        if (*bindCnt).maxGap as ::core::ffi::c_int + weight <= 1000 as ::core::ffi::c_int {
            (*bindCnt).maxGap =
                ((*bindCnt).maxGap as ::core::ffi::c_int + weight) as ::core::ffi::c_ushort;
        } else {
            (*bindCnt).maxGap = 1000 as ::core::ffi::c_ushort;
        }
        if fromCtg == 0 as ::core::ffi::c_uint && toCtg == 0 as ::core::ffi::c_uint {
            printf(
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
        if (*bindCnt).maxGap as ::core::ffi::c_int + weight <= 1000 as ::core::ffi::c_int {
            (*bindCnt).maxGap =
                ((*bindCnt).maxGap as ::core::ffi::c_int + weight) as ::core::ffi::c_ushort;
        } else {
            (*bindCnt).maxGap = 1000 as ::core::ffi::c_ushort;
        }
        if fromCtg == 0 as ::core::ffi::c_uint && toCtg == 0 as ::core::ffi::c_uint {
            printf(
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
    printf(
        b"Warning from add1LongPEcov: not reach the end (%d %d) (B)\n\0" as *const u8
            as *const ::core::ffi::c_char,
        bal_tc,
        bal_fc,
    );
}
unsafe extern "C" fn downSlide() {
    fprintf(
        __stderrp,
        b"[%s]entering this function.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"downSlide\0" as *const u8 as *const ::core::ffi::c_char,
    );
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
    throughCounter = 0 as ::core::ffi::c_int;
    orienCounter = throughCounter;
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
                    len = (len as ::core::ffi::c_uint).wrapping_add(
                        ((*bindCnt).gapLen as ::core::ffi::c_uint).wrapping_add(
                            (*contig_array.offset((*bindCnt).contigID as isize)).length,
                        ),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    if (*contig_array.offset((*bindCnt).contigID as isize)).mask()
                        as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                    {
                        bottomCtg = (*bindCnt).contigID;
                        slideLen = len;
                    }
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                len = (len as ::core::ffi::c_uint).wrapping_add(
                    ((*bindCnt).gapLen as ::core::ffi::c_uint)
                        .wrapping_add((*contig_array.offset((*bindCnt).contigID as isize)).length),
                ) as ::core::ffi::c_int as ::core::ffi::c_int;
                if (*contig_array.offset((*bindCnt).contigID as isize)).mask() as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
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
                            if (*contig_array.offset(i as isize)).indexInScaf as ::core::ffi::c_int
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
                        } else {
                            temp_cnt = getBindCnt(targetCtg);
                            orienConflict = 0 as boolean;
                            if !temp_cnt.is_null() {
                                while !(*temp_cnt).nextInScaf.is_null() {
                                    if (*temp_cnt).contigID == i {
                                        orienConflict = 1 as boolean;
                                        printf(
                                            b"Warning from downSlide: still on the same scaff: %d and %d\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            i,
                                            targetCtg,
                                        );
                                        printf(
                                            b"on scaff %d and %d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (*contig_array.offset(i as isize)).from_vt,
                                            (*contig_array.offset(targetCtg as isize)).from_vt,
                                        );
                                        printf(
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
                                    as ::core::ffi::c_int
                                    == 0 as ::core::ffi::c_int
                                {
                                    topCtg = bal_target;
                                } else {
                                    topCtg = 0 as ::core::ffi::c_uint;
                                }
                                temp_cnt = getBindCnt(bal_target);
                                len = 0 as ::core::ffi::c_int;
                                getThrough = len as boolean;
                                if !temp_cnt.is_null() {
                                    while !(*temp_cnt).nextInScaf.is_null() {
                                        if (*temp_cnt).contigID == bal_i {
                                            printf(
                                                b"Warning from downSlide: (B) still on the same scaff: %d and %d (%d and %d)\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                i,
                                                targetCtg,
                                                bal_target,
                                                bal_i,
                                            );
                                            printf(
                                                b"on scaff %d and %d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (*contig_array.offset(i as isize)).from_vt,
                                                (*contig_array.offset(targetCtg as isize)).from_vt,
                                            );
                                            printf(
                                                b"on bal_scaff %d and %d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                (*contig_array.offset(bal_target as isize)).to_vt,
                                                (*contig_array.offset(bal_i as isize)).to_vt,
                                            );
                                            getThrough = 1 as boolean;
                                            break;
                                        } else {
                                            len = (len as ::core::ffi::c_uint).wrapping_add(
                                                ((*temp_cnt).gapLen as ::core::ffi::c_uint)
                                                    .wrapping_add(
                                                        (*contig_array
                                                            .offset((*temp_cnt).contigID as isize))
                                                        .length,
                                                    ),
                                            )
                                                as ::core::ffi::c_int
                                                as ::core::ffi::c_int;
                                            if (*contig_array.offset((*temp_cnt).contigID as isize))
                                                .mask()
                                                as ::core::ffi::c_int
                                                == 0 as ::core::ffi::c_int
                                            {
                                                topCtg = (*temp_cnt).contigID;
                                                slideLen2 = len;
                                            }
                                            temp_cnt = (*temp_cnt).nextInScaf as *mut CONNECT;
                                        }
                                    }
                                    len = (len as ::core::ffi::c_uint).wrapping_add(
                                        ((*temp_cnt).gapLen as ::core::ffi::c_uint).wrapping_add(
                                            (*contig_array.offset((*temp_cnt).contigID as isize))
                                                .length,
                                        ),
                                    )
                                        as ::core::ffi::c_int
                                        as ::core::ffi::c_int;
                                    if (*contig_array.offset((*temp_cnt).contigID as isize)).mask()
                                        as ::core::ffi::c_int
                                        == 0 as ::core::ffi::c_int
                                        || topCtg == 0 as ::core::ffi::c_uint
                                    {
                                        topCtg = (*temp_cnt).contigID;
                                        slideLen2 = len;
                                    }
                                    if (*temp_cnt).contigID == bal_i {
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
                                    gap = (*ite_cnt).gapLen - slideLen - slideLen2;
                                    if bottomCtg != topCtg
                                        && !(i == bottomCtg && targetCtg == topCtg)
                                    {
                                        createAnalogousCnt(i, ite_cnt, gap, bottomCtg, topCtg);
                                        if (*contig_array.offset(bottomCtg as isize)).mask()
                                            as ::core::ffi::c_int
                                            != 0
                                            || (*contig_array.offset(topCtg as isize)).mask()
                                                as ::core::ffi::c_int
                                                != 0
                                        {
                                            printf(
                                                b"downSlide to masked contig\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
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
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn setNextInScaf(mut cnt: *mut CONNECT, mut nextCnt: *mut CONNECT) -> boolean {
    if cnt.is_null() {
        printf(b"setNextInScaf: empty pointer\n\0" as *const u8 as *const ::core::ffi::c_char);
        return 0 as boolean;
    }
    if nextCnt.is_null() {
        (*cnt).nextInScaf = nextCnt as *mut connection;
        return 1 as boolean;
    }
    if (*cnt).mask() as ::core::ffi::c_int != 0 || (*cnt).deleted() as ::core::ffi::c_int != 0 {
        printf(
            b"setNextInScaf: cnt is masked or deleted\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return 0 as boolean;
    }
    if (*nextCnt).deleted() as ::core::ffi::c_int != 0
        || (*nextCnt).mask() as ::core::ffi::c_int != 0
    {
        printf(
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
        printf(b"setPrevInScaf: empty pointer\n\0" as *const u8 as *const ::core::ffi::c_char);
        return 0 as boolean;
    }
    if flag == 0 {
        (*cnt).set_prevInScaf(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        return 1 as boolean;
    }
    if (*cnt).mask() as ::core::ffi::c_int != 0 || (*cnt).deleted() as ::core::ffi::c_int != 0 {
        printf(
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
        printf(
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
        printf(
            b"substitueDSinScaf: no connect between %d and %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            bal_to_c,
            bal_branch_c,
        );
        return;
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
    if (*contig_array.offset(ctg as isize))
        .downwardConnect
        .is_null()
    {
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
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut valid_in: ::core::ffi::c_int = 0;
    let mut nextCtg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    *exception = 0 as boolean;
    if !preCNT.is_null() && !(*preCNT).nextInScaf.is_null() {
        if (*preCNT).contigID != ctg {
            printf(
                b"pre cnt does not lead to %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ctg,
            );
        }
        nextCtg = (*(*preCNT).nextInScaf).contigID;
        cn_temp = getCntBetween(ctg, nextCtg);
        if !cn_temp.is_null()
            && ((*cn_temp).mask() as ::core::ffi::c_int != 0
                || (*cn_temp).deleted() as ::core::ffi::c_int != 0)
        {
            printf(
                b"getNextContig: arc(%d %d) twin (%d %d) with mask %d deleted %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                ctg,
                nextCtg,
                getTwinCtg(nextCtg),
                getTwinCtg(ctg),
                (*cn_temp).mask() as ::core::ffi::c_int,
                (*cn_temp).deleted() as ::core::ffi::c_int,
            );
            if (*cn_temp).prevInScaf() == 0 {
                printf(b"not even has a prevInScaf\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            cn_temp = getCntBetween(getTwinCtg(nextCtg), getTwinCtg(ctg));
            if (*cn_temp).nextInScaf.is_null() {
                printf(
                    b"its twin cnt not  has a nextInScaf\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            fflush(__stdoutp);
            *exception = 1 as boolean;
        } else {
            return (*preCNT).nextInScaf as *mut CONNECT;
        }
    }
    bal_ctg = getTwinCtg(ctg);
    valid_in = validConnect(bal_ctg, ::core::ptr::null_mut::<CONNECT>());
    if valid_in > 1 as ::core::ffi::c_int {
        return ::core::ptr::null_mut::<CONNECT>();
    }
    if (*contig_array.offset(ctg as isize))
        .downwardConnect
        .is_null()
    {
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
                return ::core::ptr::null_mut::<CONNECT>();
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
    let ref mut fresh46 = *contig_array.offset(ctg as isize);
    (*fresh46).set_mask(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh47 = *contig_array.offset(bal_ctg as isize);
    (*fresh47).set_mask(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
            if (*cn_temp1).mask() == 0
                && (*cn_temp1).deleted() == 0
                && (*cn_temp1).nextInScaf.is_null()
                && (*cn_temp1).singleInScaf() == 0
                && (*cn_temp1).prevInScaf() == 0
            {
                counter += 1;
            }
            if (*cn_temp1).weak() as ::core::ffi::c_int != 0
                && (*cn_temp1).deleted() as ::core::ffi::c_int != 0
                && (*cn_temp1).weight as ::core::ffi::c_int >= cut_off
            {
                (*cn_temp1).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                (*cn_temp1).set_weak(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            } else if (*cn_temp1).deleted() == 0
                && (*cn_temp1).weight as ::core::ffi::c_int > 0 as ::core::ffi::c_int
                && ((*cn_temp1).weight as ::core::ffi::c_int) < cut_off
                && (*cn_temp1).nextInScaf.is_null()
                && (*cn_temp1).prevInScaf() == 0
            {
                (*cn_temp1).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                (*cn_temp1).set_weak(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                if (*cn_temp1).singleInScaf() != 0 {
                    (*cn_temp1).set_singleInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                }
                if (*cn_temp1).mask() == 0 {
                    weaks += 1;
                }
            }
            cn_temp1 = (*cn_temp1).next as *mut CONNECT;
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"[%s]%d connects doesn't meet weight threshold .\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"deleteWeakCnt\0" as *const u8 as *const ::core::ffi::c_char,
        weaks,
    );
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
        printf(
            b"linearC2C: c1(%d) and c2(%d) are the same contig\n\0" as *const u8
                as *const ::core::ffi::c_char,
            c1,
            c2,
        );
        return -(1 as ::core::ffi::c_int);
    }
    bal_c1 = getTwinCtg(c1);
    in_num = validConnect(bal_c1, ::core::ptr::null_mut::<CONNECT>());
    if in_num > 1 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    dsCtgCounter = 1 as ::core::ffi::c_int;
    usCtgCounter = 0 as ::core::ffi::c_int;
    let fresh57 = dsCtgCounter;
    dsCtgCounter = dsCtgCounter + 1;
    downstreamCTG[fresh57 as usize] = c1;
    bal_c2 = getTwinCtg(c2);
    let fresh58 = usCtgCounter;
    usCtgCounter = usCtgCounter + 1;
    upstreamCTG[fresh58 as usize] = bal_c2;
    prevCNT = cnt2c1;
    cnt = prevCNT;
    loop {
        cnt = getNextContig(c1, prevCNT, &raw mut excep);
        if cnt.is_null() {
            break;
        }
        c1 = (*cnt).contigID;
        len = (len as ::core::ffi::c_uint).wrapping_add(
            ((*cnt).gapLen as ::core::ffi::c_uint)
                .wrapping_add((*contig_array.offset(c1 as isize)).length),
        ) as ::core::ffi::c_int as ::core::ffi::c_int;
        if c1 == c2 {
            return 1 as ::core::ffi::c_int;
        }
        if len > max_dis || c1 == starter || c1 == bal_start {
            return 0 as ::core::ffi::c_int;
        }
        let fresh59 = dsCtgCounter;
        dsCtgCounter = dsCtgCounter + 1;
        downstreamCTG[fresh59 as usize] = c1;
        if dsCtgCounter >= MAXCinBetween {
            printf(
                b"%d downstream contigs, start at %d, max_dis %d, current dis %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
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
        len = (len as ::core::ffi::c_uint).wrapping_add(
            ((*cnt).gapLen as ::core::ffi::c_uint)
                .wrapping_add((*contig_array.offset(ctg as isize)).length),
        ) as ::core::ffi::c_int as ::core::ffi::c_int;
        if len > max_dis || ctg == starter || ctg == bal_start {
            return 0 as ::core::ffi::c_int;
        }
        prevCNT = cnt;
        let fresh60 = usCtgCounter;
        usCtgCounter = usCtgCounter + 1;
        upstreamCTG[fresh60 as usize] = ctg;
        if usCtgCounter >= MAXCinBetween {
            printf(
                b"%d upstream contigs, start at %d, max_dis %d, current dis %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                usCtgCounter,
                starter,
                max_dis,
                len,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    if dsCtgCounter + usCtgCounter > MAXCinBetween {
        printf(
            b"%d downstream and %d upstream contigs\n\0" as *const u8 as *const ::core::ffi::c_char,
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
    cn_temp = getCntBetween(c1, c2);
    if !cn_temp.is_null() {
        setConnectMask(c1, c2, 0 as ::core::ffi::c_char);
        setConnectDelete(c1, c2, 0 as ::core::ffi::c_char, 0 as boolean);
        return 1 as ::core::ffi::c_int;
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
    (*cn_temp).next = (*contig_array.offset(c1 as isize)).downwardConnect as *mut connection;
    let ref mut fresh61 = (*contig_array.offset(c1 as isize)).downwardConnect;
    *fresh61 = cn_temp;
    bal_c1 = getTwinCtg(c1);
    bal_c2 = getTwinCtg(c2);
    cn_temp = allocateCN(bal_c1, len);
    if !cntLookupTable.is_null() {
        putCnt2LookupTable(bal_c2, cn_temp);
    }
    (*cn_temp).weight = 0 as ::core::ffi::c_uchar;
    (*cn_temp).next = (*contig_array.offset(bal_c2 as isize)).downwardConnect as *mut connection;
    let ref mut fresh62 = (*contig_array.offset(bal_c2 as isize)).downwardConnect;
    *fresh62 = cn_temp;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn catUsDsContig() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < dsCtgCounter {
        *(darrayPut(solidArray, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint) =
            downstreamCTG[i as usize];
        i += 1;
    }
    i = usCtgCounter - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        let fresh56 = dsCtgCounter;
        dsCtgCounter = dsCtgCounter + 1;
        *(darrayPut(solidArray, fresh56 as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint) =
            getTwinCtg(upstreamCTG[i as usize]);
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
    let mut from_ctg: ::core::ffi::c_uint =
        *(darrayGet(solidArray, 0 as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
    i = 1 as ::core::ffi::c_int;
    while i < solidCounter {
        to_ctg = *(darrayGet(solidArray, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
        cnt = checkConnect(from_ctg, to_ctg);
        if cnt.is_null() {
            printf(
                b"consolidate A: no connect from %d to %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                from_ctg,
                to_ctg,
            );
            j = 0 as ::core::ffi::c_int;
            while j < solidCounter {
                printf(
                    b"%d-->\0" as *const u8 as *const ::core::ffi::c_char,
                    *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint),
                );
                j += 1;
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            return;
        }
        (*cnt).set_singleInScaf(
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
            *(darrayGet(solidArray, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint),
        );
        cnt = checkConnect(from_ctg, to_ctg);
        if cnt.is_null() {
            printf(
                b"consolidate B: no connect from %d to %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                from_ctg,
                to_ctg,
            );
            return;
        }
        (*cnt).set_singleInScaf(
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
unsafe extern "C" fn debugging1(mut ctg1: ::core::ffi::c_uint, mut ctg2: ::core::ffi::c_uint) {
    let mut cn1: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    cn1 = getCntBetween(ctg1, ctg2);
    if !cn1.is_null() {
        printf(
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
            printf(
                b"%d->%d->%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ctg1,
                ctg2,
                (*(*cn1).nextInScaf).contigID,
            );
        }
        if (*cn1).prevInScaf() != 0 {
            printf(
                b"*->%d->%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ctg1,
                ctg2,
            );
        } else if (*cn1).nextInScaf.is_null() {
            printf(
                b"NULL->%d->%d->NULL\n\0" as *const u8 as *const ::core::ffi::c_char,
                ctg1,
                ctg2,
            );
        }
    } else {
        printf(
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
    while flag != 0 {
        flag = 0 as ::core::ffi::c_int;
        i = 1 as ::core::ffi::c_uint;
        while i <= num_ctg {
            if !((*contig_array.offset(i as isize)).mask() != 0) {
                out_num = validConnect(i, ::core::ptr::null_mut::<CONNECT>());
                if !(out_num != 2 as ::core::ffi::c_int) {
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
                        printf(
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
                            in_num = validConnect(bal_ctg, ::core::ptr::null_mut::<CONNECT>());
                            if !(in_num > 2 as ::core::ffi::c_int) {
                                min = (((*cn2).gapLen - (*cn1).gapLen) as ::core::ffi::c_uint)
                                    .wrapping_sub(
                                        (*contig_array.offset((*cn1).contigID as isize)).length,
                                    )
                                    .wrapping_sub(
                                        (ins_size_var / 2 as ::core::ffi::c_int)
                                            as ::core::ffi::c_uint,
                                    ) as ::core::ffi::c_int;
                                max = (((*cn2).gapLen - (*cn1).gapLen) as ::core::ffi::c_uint)
                                    .wrapping_sub(
                                        (*contig_array.offset((*cn1).contigID as isize)).length,
                                    )
                                    .wrapping_add(
                                        (ins_size_var / 2 as ::core::ffi::c_int)
                                            as ::core::ffi::c_uint,
                                    ) as ::core::ffi::c_int;
                                if !(max < 0 as ::core::ffi::c_int) {
                                    setConnectDelete(
                                        i,
                                        (*cn2).contigID,
                                        1 as ::core::ffi::c_char,
                                        0 as boolean,
                                    );
                                    linear = linearC2C(i, cn1, (*cn2).contigID, min, max);
                                    if linear != 1 as ::core::ffi::c_int {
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
                                                )
                                                    as *mut ::core::ffi::c_uint),
                                                *(darrayGet(
                                                    solidArray,
                                                    (solidCounter - 1 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_longlong,
                                                )
                                                    as *mut ::core::ffi::c_uint),
                                            );
                                            if !cn1.is_null()
                                                && !(*cn1).nextInScaf.is_null()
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
                                                        *(darrayGet(
                                                            solidArray,
                                                            0 as ::core::ffi::c_longlong,
                                                        )
                                                            as *mut ::core::ffi::c_uint),
                                                        *(darrayGet(
                                                            solidArray,
                                                            1 as ::core::ffi::c_longlong,
                                                        )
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
                                                        )
                                                            as *mut ::core::ffi::c_uint),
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
            i = i.wrapping_add(1);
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
unsafe extern "C" fn getIndexInArray(mut node: ::core::ffi::c_uint) -> ::core::ffi::c_int {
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
            .wrapping_add(((*nextCnt).gapLen as ::core::ffi::c_uint).wrapping_add(ctg))
            as ::core::ffi::c_int as ::core::ffi::c_int;
        flag = putNodeIntoSubgraph(heap, distance, ctg, counter);
        if (flag as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
            return 0 as boolean;
        }
        if flag as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            counter += 1;
        }
        prevC = nextCnt;
    }
}
unsafe extern "C" fn check_het_overlap(mut tolerance: ::core::ffi::c_double) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut overlap_point: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_uint = 0;
    let mut len_sum: ::core::ffi::c_int = 0;
    let mut over3_len: ::core::ffi::c_int = 0;
    let mut over3_sum: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0 as boolean;
    len_sum = 0 as ::core::ffi::c_int;
    over3_len = 0 as ::core::ffi::c_int;
    over3_sum = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_int;
    while i <= nodeCounter {
        node = ctg4heapArray[i as usize].ctgID;
        len_sum = (len_sum as ::core::ffi::c_uint)
            .wrapping_add((*contig_array.offset(node as isize)).length)
            as ::core::ffi::c_int as ::core::ffi::c_int;
        i += 1;
    }
    if len_sum < 1 as ::core::ffi::c_int {
        return 2 as boolean;
    }
    i = 1 as ::core::ffi::c_int;
    while i < nodeCounter {
        gap = ((ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis
            - ctg4heapArray[i as usize].dis) as ::core::ffi::c_uint)
            .wrapping_sub(
                (*contig_array
                    .offset(ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID as isize))
                .length,
            ) as ::core::ffi::c_int;
        if gap > 0 as ::core::ffi::c_int {
            flag = 0 as boolean;
        } else {
            if flag != 0 {
                over3_len = ((ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis
                    - overlap_point) as ::core::ffi::c_uint)
                    .wrapping_sub(
                        (*contig_array.offset(
                            ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID as isize,
                        ))
                        .length,
                    ) as ::core::ffi::c_int;
                over3_sum += over3_len;
                if over3_sum as ::core::ffi::c_double / len_sum as ::core::ffi::c_double > tolerance
                {
                    return 0 as boolean;
                }
            }
            flag = 1 as boolean;
            overlap_point = ctg4heapArray[i as usize].dis;
        }
        i += 1;
    }
    return 2 as boolean;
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
            flag = putChainIntoSubgraph(heap, distance, currNode, &raw mut nodeCounter, ite_cnt);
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
        let fresh63 = popCounter;
        popCounter = popCounter + 1;
        nodesInSubInOrder[fresh63 as usize] = currNode;
    }
    destroyHeap(heap);
    flag = checkOverlapInBetween(tolerance);
    if flag as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        return 1 as boolean;
    } else {
        flag = check_het_overlap(0.02f64);
    }
    return flag;
}
unsafe extern "C" fn process_ds_contig(mut ctg: ::core::ffi::c_uint) {
    let mut target: ::core::ffi::c_uint = ctg4heapArray[nodeCounter as usize].ctgID;
    let mut excep: boolean = 0;
    let mut route: *mut CONNECT = (*contig_array.offset(ctg as isize)).downwardConnect;
    let mut max_route: *mut CONNECT = route;
    let mut max_dis: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut end_flag: boolean = 0 as boolean;
    while !route.is_null() {
        let mut dis: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut tmp_cnt: *mut CONNECT = route;
        while !tmp_cnt.is_null() {
            dis = (dis as ::core::ffi::c_uint).wrapping_add(
                ((*route).gapLen as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset((*route).contigID as isize)).length),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
            if (*route).contigID == target {
                end_flag = 1 as boolean;
                break;
            } else {
                tmp_cnt = getNextContig((*route).contigID, tmp_cnt, &raw mut excep);
            }
        }
        if dis > max_dis {
            max_dis = dis;
            max_route = route;
        }
        if end_flag != 0 {
            max_route = route;
            break;
        } else {
            route = (*route).next as *mut CONNECT;
        }
    }
    route = (*contig_array.offset(ctg as isize)).downwardConnect;
    while !route.is_null() {
        if route != max_route {
            setConnectMask(ctg, (*route).contigID, 1 as ::core::ffi::c_char);
        }
        route = (*route).next as *mut CONNECT;
    }
}
unsafe extern "C" fn process_us_contig(mut ctg: ::core::ffi::c_uint) {
    let mut target: ::core::ffi::c_uint = ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID;
    let mut excep: boolean = 0;
    let mut route: *mut CONNECT = (*contig_array.offset(ctg as isize)).downwardConnect;
    let mut min_route: *mut CONNECT = route;
    let mut min_dis: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut end_flag: boolean = 0 as boolean;
    while !route.is_null() {
        let mut dis: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut tmp_cnt: *mut CONNECT = route;
        while !tmp_cnt.is_null() {
            dis = (dis as ::core::ffi::c_uint).wrapping_sub(
                ((*route).gapLen as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset((*route).contigID as isize)).length),
            ) as ::core::ffi::c_int as ::core::ffi::c_int;
            if (*route).contigID == target {
                end_flag = 1 as boolean;
                break;
            } else {
                tmp_cnt = getNextContig((*route).contigID, tmp_cnt, &raw mut excep);
            }
        }
        if dis < min_dis {
            min_dis = dis;
            min_route = route;
        }
        if end_flag != 0 {
            min_route = route;
            break;
        } else {
            route = (*route).next as *mut CONNECT;
        }
    }
    route = (*contig_array.offset(ctg as isize)).downwardConnect;
    while !route.is_null() {
        if route != min_route {
            setConnectMask(ctg, (*route).contigID, 1 as ::core::ffi::c_char);
        }
        route = (*route).next as *mut CONNECT;
    }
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
    let mut het_counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).mask() != 0) {
            bal_i = getTwinCtg(i);
            in_num = validConnect(bal_i, ::core::ptr::null_mut::<CONNECT>());
            out_num = validConnect(i, ::core::ptr::null_mut::<CONNECT>());
            if in_num > 1 as ::core::ffi::c_int || out_num > 1 as ::core::ffi::c_int {
                puzzleCounter += 1;
                if (*contig_array.offset(i as isize)).cvg as ::core::ffi::c_int
                    > 2 as ::core::ffi::c_int * cvgAvg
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
                    if flagA == 0 as ::core::ffi::c_int || flagB == 0 as ::core::ffi::c_int {
                        counter += 1;
                        maskContig(i, 1 as boolean);
                    } else {
                        if flagA == 2 as ::core::ffi::c_int {
                            process_us_contig(bal_i);
                        }
                        if flagB == 2 as ::core::ffi::c_int {
                            process_ds_contig(i);
                        }
                    }
                    if flagA == 2 as ::core::ffi::c_int || flagB == 2 as ::core::ffi::c_int {
                        het_counter += 1;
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
    printf(
        b"[%s]%d contigs masked from %d puzzles\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"maskRepeat\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
        puzzleCounter,
    );
    printf(
        b"[%s]%d processed as heterozygous .\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"maskRepeat\0" as *const u8 as *const ::core::ffi::c_char,
        het_counter,
    );
}
unsafe extern "C" fn ordering(
    mut deWeak: boolean,
    mut downS: boolean,
    mut nonlinear: boolean,
    mut infile: *mut ::core::ffi::c_char,
) {
    if downS != 0 {
        downSlide();
        if deWeak != 0 {
            deleteWeakCnt(weakPE);
        }
    } else if deWeak != 0 {
        deleteWeakCnt(weakPE);
    }
    simplifyCnt();
    maskRepeat();
    simplifyCnt();
    if nonlinear != 0 {
        general_linearization(0 as boolean);
    }
    maskPuzzle(2 as ::core::ffi::c_int, 0 as ::core::ffi::c_uint);
    freezing();
}
unsafe extern "C" fn checkOverlapInBetween(mut tolerance: ::core::ffi::c_double) -> boolean {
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
                    .offset(nodesInSubInOrder[(i + 1 as ::core::ffi::c_int) as usize] as isize))
                .length,
            ) as ::core::ffi::c_int;
        if -gap > 0 as ::core::ffi::c_int {
            lenOlp += -gap;
        }
        if lenOlp as ::core::ffi::c_double / lenSum as ::core::ffi::c_double > tolerance {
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
            printf(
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
                (*cnt).set_mask(
                    (1 as ::core::ffi::c_int - flag as ::core::ffi::c_int) as ::core::ffi::c_uchar
                        as ::core::ffi::c_uchar,
                );
            } else {
                (*cnt).set_used((*cnt).checking() as ::core::ffi::c_uchar);
            }
            twinA = getTwinCtg(prevCtg);
            twinB = getTwinCtg(*array.offset(j as isize));
            cnt = getCntBetween(twinB, twinA);
            (*cnt).set_used(
                (1 as ::core::ffi::c_int - flag as ::core::ffi::c_int) as ::core::ffi::c_uchar
                    as ::core::ffi::c_uchar,
            );
            if usedFlag == 0 {
                (*cnt).set_mask(
                    (1 as ::core::ffi::c_int - flag as ::core::ffi::c_int) as ::core::ffi::c_uchar
                        as ::core::ffi::c_uchar,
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
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let ref mut fresh13 = *contig_array.offset(i as isize);
        (*fresh13).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i = i.wrapping_add(1);
    }
    so_far = ckalloc(
        (max_n_routes as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    found_routes = ckalloc(
        (max_n_routes as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_int;
    while j < max_n_routes {
        let ref mut fresh14 = *found_routes.offset(j as isize);
        *fresh14 = ckalloc(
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
                let fresh15 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5, fresh15 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh16 = *contig_array.offset(i as isize);
                (*fresh16).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh17 = *contig_array.offset(getTwinCtg(i) as isize);
                (*fresh17).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                while !bindCnt.is_null() {
                    if (*bindCnt).used() != 0 {
                        break;
                    }
                    setConnectUsed(ctg, (*bindCnt).contigID, 1 as ::core::ffi::c_char);
                    ctg = (*bindCnt).contigID;
                    let fresh18 = num5;
                    num5 = num5 + 1;
                    *(darrayPut(scaf5, fresh18 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = ctg;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh19 = *contig_array.offset(ctg as isize);
                    (*fresh19).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh20 = *contig_array.offset(bal_ctg as isize);
                    (*fresh20).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                    let ref mut fresh21 = *contig_array.offset(ctg as isize);
                    (*fresh21).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh22 = *contig_array.offset(bal_ctg as isize);
                    (*fresh22).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let fresh23 = num3;
                    num3 = num3 + 1;
                    *(darrayPut(scaf3, fresh23 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = bal_ctg;
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                if !(num5 + num3 < 2 as ::core::ffi::c_int) {
                    solidCounter = 0 as ::core::ffi::c_int;
                    tempCounter = solidCounter;
                    j = num3 - 1 as ::core::ffi::c_int;
                    while j >= 0 as ::core::ffi::c_int {
                        let fresh24 = tempCounter;
                        tempCounter = tempCounter + 1;
                        *(darrayPut(tempArray, fresh24 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) =
                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                        j -= 1;
                    }
                    j = 0 as ::core::ffi::c_int;
                    while j < num5 {
                        let fresh25 = tempCounter;
                        tempCounter = tempCounter + 1;
                        *(darrayPut(tempArray, fresh25 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) =
                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                        j += 1;
                    }
                    change = 0 as boolean;
                    t = 0 as ::core::ffi::c_int;
                    while t < tempCounter - 1 as ::core::ffi::c_int {
                        let fresh26 = solidCounter;
                        solidCounter = solidCounter + 1;
                        *(darrayPut(solidArray, fresh26 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) =
                            *(darrayGet(tempArray, t as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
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
                            printf(
                                b"Warning from recoverMask: no connection (%d %d), start at %d\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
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
                                .wrapping_add((*contig_array.offset(finish as isize)).length)
                                as ::core::ffi::c_int;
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
                                    printf(
                                        b"->%d\0" as *const u8 as *const ::core::ffi::c_char,
                                        *(darrayGet(tempArray, j as ::core::ffi::c_longlong)
                                            as *mut ::core::ffi::c_uint),
                                    );
                                    j += 1;
                                }
                                printf(
                                    b": start at %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    i,
                                );
                            }
                            if num_route == 1 as ::core::ffi::c_int {
                                j = 0 as ::core::ffi::c_int;
                                while j < max_steps {
                                    if *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize)
                                        == 0 as ::core::ffi::c_uint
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
                                                || *(*found_routes
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize)
                                                    == 0 as ::core::ffi::c_uint
                                            {
                                                break;
                                            }
                                            let fresh27 = solidCounter;
                                            solidCounter = solidCounter + 1;
                                            *(darrayPut(
                                                solidArray,
                                                fresh27 as ::core::ffi::c_longlong,
                                            )
                                                as *mut ::core::ffi::c_uint) = *(*found_routes
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(j as isize);
                                            let ref mut fresh28 = *contig_array.offset(
                                                *(*found_routes
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(j as isize)
                                                    as isize,
                                            );
                                            (*fresh28).set_flag(
                                                1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                            );
                                            let ref mut fresh29 = *contig_array.offset(getTwinCtg(
                                                *(*found_routes
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(j as isize),
                                            )
                                                as isize);
                                            (*fresh29).set_flag(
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
                                    }
                                }
                            }
                        }
                        t += 1;
                    }
                    let fresh30 = solidCounter;
                    solidCounter = solidCounter + 1;
                    *(darrayPut(solidArray, fresh30 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = *(darrayGet(
                        tempArray,
                        (tempCounter - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
                    )
                        as *mut ::core::ffi::c_uint);
                    if change != 0 {
                        consolidate();
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fflush(__stdoutp);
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
unsafe extern "C" fn unBindLink(mut CB: ::core::ffi::c_uint, mut CC: ::core::ffi::c_uint) {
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
        (*(*cnt1).nextInScaf).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        (*cnt1).nextInScaf = ::core::ptr::null_mut::<connection>();
        let mut cnt3: *mut CONNECT = getCntBetween(getTwinCtg(CD), getTwinCtg(CC));
        if !cnt3.is_null() {
            (*cnt3).nextInScaf = ::core::ptr::null_mut::<connection>();
        }
        (*cnt2).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    }
    if !(*cnt2).nextInScaf.is_null() {
        let mut bal_CA: ::core::ffi::c_uint = (*(*cnt2).nextInScaf).contigID;
        (*(*cnt2).nextInScaf).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
        let ref mut fresh31 = *contig_array.offset(i as isize);
        (*fresh31).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                let fresh32 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5, fresh32 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh33 = *contig_array.offset(i as isize);
                (*fresh33).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh34 = *contig_array.offset(getTwinCtg(i) as isize);
                (*fresh34).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                        let fresh35 = num5;
                        num5 = num5 + 1;
                        *(darrayPut(scaf5, fresh35 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = ctg;
                        bal_ctg = getTwinCtg(ctg);
                        let ref mut fresh36 = *contig_array.offset(ctg as isize);
                        (*fresh36).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                        let ref mut fresh37 = *contig_array.offset(bal_ctg as isize);
                        (*fresh37).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                        let ref mut fresh38 = *contig_array.offset(ctg as isize);
                        (*fresh38).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                        let ref mut fresh39 = *contig_array.offset(bal_ctg as isize);
                        (*fresh39).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                        let fresh40 = num3;
                        num3 = num3 + 1;
                        *(darrayPut(scaf3, fresh40 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) = bal_ctg;
                        prevCNT = cnt;
                        cnt = nextCnt;
                    }
                }
                if !(num5 + num3 < 2 as ::core::ffi::c_int) {
                    solidCounter = 0 as ::core::ffi::c_int;
                    j = num3 - 1 as ::core::ffi::c_int;
                    while j >= 0 as ::core::ffi::c_int {
                        let fresh41 = solidCounter;
                        solidCounter = solidCounter + 1;
                        *(darrayPut(solidArray, fresh41 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) =
                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                        j -= 1;
                    }
                    j = 0 as ::core::ffi::c_int;
                    while j < num5 {
                        let fresh42 = solidCounter;
                        solidCounter = solidCounter + 1;
                        *(darrayPut(solidArray, fresh42 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint) =
                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                        j += 1;
                    }
                    let mut firstCtg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    let mut lastCtg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    let mut firstTwin: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    let mut lastTwin: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                    t = 0 as ::core::ffi::c_int;
                    while t < solidCounter {
                        if (*contig_array.offset(
                            *(darrayGet(solidArray, t as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) as isize,
                        ))
                        .mask()
                            == 0
                        {
                            firstCtg = *(darrayGet(solidArray, t as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                            break;
                        } else {
                            t += 1;
                        }
                    }
                    t = solidCounter - 1 as ::core::ffi::c_int;
                    while t >= 0 as ::core::ffi::c_int {
                        if (*contig_array.offset(
                            *(darrayGet(solidArray, t as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) as isize,
                        ))
                        .mask()
                            == 0
                        {
                            lastCtg = *(darrayGet(solidArray, t as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                            break;
                        } else {
                            t -= 1;
                        }
                    }
                    if firstCtg == 0 as ::core::ffi::c_uint || lastCtg == 0 as ::core::ffi::c_uint {
                        printf(
                            b"scaffold start at %d, stop at %d, freezing began with %d\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            firstCtg,
                            lastCtg,
                            i,
                        );
                        j = 0 as ::core::ffi::c_int;
                        while j < solidCounter {
                            printf(
                                b"->%d(%d %d)\0" as *const u8 as *const ::core::ffi::c_char,
                                *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint),
                                (*contig_array.offset(
                                    *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ))
                                .mask() as ::core::ffi::c_int,
                                (*contig_array.offset(
                                    *(darrayGet(solidArray, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ))
                                .flag() as ::core::ffi::c_int,
                            );
                            j += 1;
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    } else {
                        firstTwin = getTwinCtg(firstCtg);
                        lastTwin = getTwinCtg(lastCtg);
                    }
                    t = 0 as ::core::ffi::c_int;
                    while t < solidCounter {
                        let mut ctg_0: ::core::ffi::c_uint =
                            *(darrayGet(solidArray, t as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                        if (*contig_array.offset(ctg_0 as isize)).from_vt > 0 as ::core::ffi::c_uint
                        {
                            let ref mut fresh43 = *contig_array.offset(ctg_0 as isize);
                            (*fresh43).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                            let ref mut fresh44 = *contig_array.offset(getTwinCtg(ctg_0) as isize);
                            (*fresh44).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                            printf(
                                b"Repeat: contig %d (%d) appears more than once\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                ctg_0,
                                getTwinCtg(ctg_0),
                            );
                        } else {
                            (*contig_array.offset(ctg_0 as isize)).from_vt = firstCtg;
                            (*contig_array.offset(ctg_0 as isize)).to_vt = lastCtg;
                            (*contig_array.offset(ctg_0 as isize)).indexInScaf =
                                (t + 1 as ::core::ffi::c_int) as ::core::ffi::c_ushort;
                            (*contig_array.offset(getTwinCtg(ctg_0) as isize)).from_vt = lastTwin;
                            (*contig_array.offset(getTwinCtg(ctg_0) as isize)).to_vt = firstTwin;
                            (*contig_array.offset(getTwinCtg(ctg_0) as isize)).indexInScaf =
                                (solidCounter - t) as ::core::ffi::c_ushort;
                        }
                        t += 1;
                    }
                    consolidate();
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fflush(__stdoutp);
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if (*contig_array.offset(i as isize)).flag() != 0 {
            let ref mut fresh45 = *contig_array.offset(i as isize);
            (*fresh45).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
pub unsafe extern "C" fn output1gap(mut fo: *mut FILE, mut max_steps: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut seg: ::core::ffi::c_int = 0;
    seg = 0 as ::core::ffi::c_int;
    len = seg;
    i = 0 as ::core::ffi::c_int;
    while i < max_steps - 1 as ::core::ffi::c_int {
        if *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
            .offset((i + 1 as ::core::ffi::c_int) as isize)
            == 0 as ::core::ffi::c_uint
        {
            break;
        }
        len = (len as ::core::ffi::c_uint).wrapping_add(
            (*contig_array.offset(
                *(*found_routes.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize)
                    as isize,
            ))
            .length,
        ) as ::core::ffi::c_int as ::core::ffi::c_int;
        seg += 1;
        i += 1;
    }
    fprintf(
        fo,
        b"GAP %d %d\0" as *const u8 as *const ::core::ffi::c_char,
        len,
        seg,
    );
    i = 0 as ::core::ffi::c_int;
    while i < max_steps - 1 as ::core::ffi::c_int {
        if *(*found_routes.offset(0 as ::core::ffi::c_int as isize))
            .offset((i + 1 as ::core::ffi::c_int) as isize)
            == 0 as ::core::ffi::c_uint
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
unsafe extern "C" fn printCnts(mut fp: *mut FILE, mut ctg: ::core::ffi::c_uint) -> boolean {
    let mut cnt: *mut CONNECT = (*contig_array.offset(ctg as isize)).downwardConnect;
    let mut flag: boolean = 0 as boolean;
    let mut ret: boolean = 0 as boolean;
    let mut bal_ctg: ::core::ffi::c_uint = getTwinCtg(ctg);
    let mut linkCtg: ::core::ffi::c_uint = 0;
    if isSameAsTwin(ctg) != 0 {
        return ret;
    }
    let mut bindCnt: *mut CONNECT = getBindCnt(ctg);
    if !bindCnt.is_null()
        && (*bindCnt).bySmall() as ::core::ffi::c_int != 0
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
pub unsafe extern "C" fn scaffolding(
    mut len_cut: ::core::ffi::c_uint,
    mut outfile: *mut ::core::ffi::c_char,
) {
    let mut prev_ctg: ::core::ffi::c_uint = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut length_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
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
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prevCNT: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut nextCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut excep: boolean = 0;
    let mut weak: boolean = 0;
    weakCounter = 0 as ::core::ffi::c_int;
    so_far = ckalloc(
        (max_n_routes as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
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
            .wrapping_add(overlaplen as ::core::ffi::c_uint)
            >= len_cut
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
                        printf(
                            b"scaffolding: exception --- prev cnt from %u\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*prevCNT).contigID,
                        );
                    }
                    if !nextCnt.is_null() && (*nextCnt).used() as ::core::ffi::c_int != 0 {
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
                    len = (len as ::core::ffi::c_uint).wrapping_add(
                        ((*cnt).gapLen as ::core::ffi::c_uint)
                            .wrapping_add((*contig_array.offset(ctg as isize)).length),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh6 = *contig_array.offset(ctg as isize);
                    (*fresh6).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh7 = *contig_array.offset(bal_ctg as isize);
                    (*fresh7).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                        printf(
                            b"scaffolding: exception -- prev cnt from %u\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*prevCNT).contigID,
                        );
                    }
                    if !nextCnt.is_null() && (*nextCnt).used() as ::core::ffi::c_int != 0 {
                        break;
                    }
                    setConnectUsed(ctg, (*cnt).contigID, 1 as ::core::ffi::c_char);
                    ctg = (*cnt).contigID;
                    len = (len as ::core::ffi::c_uint).wrapping_add(
                        ((*cnt).gapLen as ::core::ffi::c_uint)
                            .wrapping_add((*contig_array.offset(ctg as isize)).length),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh8 = *contig_array.offset(ctg as isize);
                    (*fresh8).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh9 = *contig_array.offset(bal_ctg as isize);
                    (*fresh9).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    *(darrayPut(gap3, num3 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_int) = (*cnt).gapLen;
                    let fresh10 = num3;
                    num3 = num3 + 1;
                    *(darrayPut(scaf3, fresh10 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = bal_ctg;
                    prevCNT = cnt;
                    cnt = nextCnt;
                }
                len += overlaplen;
                sum += len as ::core::ffi::c_longlong;
                let fresh11 = count;
                count = count.wrapping_add(1);
                *length_array.offset(fresh11 as isize) = len as ::core::ffi::c_uint;
                if !(num5 + num3 < 1 as ::core::ffi::c_int) {
                    fprintf(
                        fp,
                        b">scaffold%d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        count,
                        num5 + num3,
                        len,
                    );
                    fprintf(
                        fo,
                        b">scaffold%d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        count,
                        num5 + num3,
                        len,
                    );
                    prev_ctg = 0 as ::core::ffi::c_uint;
                    len = prev_ctg as ::core::ffi::c_int;
                    j = num3 - 1 as ::core::ffi::c_int;
                    while j >= 0 as ::core::ffi::c_int {
                        if isLargerThanTwin(
                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint),
                        ) == 0
                        {
                            fprintf(
                                fp,
                                b"%-10d %-10d +   %d \0" as *const u8 as *const ::core::ffi::c_char,
                                *index_array.offset(
                                    *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ),
                                len,
                                (*contig_array.offset(
                                    *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ))
                                .length
                                .wrapping_add(overlaplen as ::core::ffi::c_uint),
                            );
                            weak = printCnts(
                                fp,
                                *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint),
                            );
                        } else {
                            fprintf(
                                fp,
                                b"%-10d %-10d -   %d \0" as *const u8 as *const ::core::ffi::c_char,
                                *index_array.offset(getTwinCtg(
                                    *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint),
                                ) as isize),
                                len,
                                (*contig_array.offset(
                                    *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ))
                                .length
                                .wrapping_add(overlaplen as ::core::ffi::c_uint),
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
                            b"%-10d %-10d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint),
                            len,
                        );
                        len = (len as ::core::ffi::c_uint).wrapping_add(
                            (*contig_array.offset(
                                *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint)
                                    as isize,
                            ))
                            .length
                            .wrapping_add(
                                *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_int)
                                    as ::core::ffi::c_uint,
                            ),
                        ) as ::core::ffi::c_int as ::core::ffi::c_int;
                        prev_ctg = *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint);
                        gap = (if *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_int)
                            > 0 as ::core::ffi::c_int
                        {
                            *(darrayGet(gap3, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_int)
                        } else {
                            0 as ::core::ffi::c_int
                        }) as ::core::ffi::c_short;
                        j -= 1;
                    }
                    j = 0 as ::core::ffi::c_int;
                    while j < num5 {
                        if isLargerThanTwin(
                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint),
                        ) == 0
                        {
                            fprintf(
                                fp,
                                b"%-10d %-10d +   %d \0" as *const u8 as *const ::core::ffi::c_char,
                                *index_array.offset(
                                    *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ),
                                len,
                                (*contig_array.offset(
                                    *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ))
                                .length
                                .wrapping_add(overlaplen as ::core::ffi::c_uint),
                            );
                            weak = printCnts(
                                fp,
                                *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint),
                            );
                        } else {
                            fprintf(
                                fp,
                                b"%-10d %-10d -   %d \0" as *const u8 as *const ::core::ffi::c_char,
                                *index_array.offset(getTwinCtg(
                                    *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint),
                                ) as isize),
                                len,
                                (*contig_array.offset(
                                    *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ))
                                .length
                                .wrapping_add(overlaplen as ::core::ffi::c_uint),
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
                            b"%-10d %-10d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint),
                            len,
                        );
                        if j < num5 - 1 as ::core::ffi::c_int {
                            len = (len as ::core::ffi::c_uint).wrapping_add(
                                (*contig_array.offset(
                                    *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint)
                                        as isize,
                                ))
                                .length
                                .wrapping_add(
                                    *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_int)
                                        as ::core::ffi::c_uint,
                                ),
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_int;
                            prev_ctg = *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                            gap = (if *(darrayGet(gap5, j as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_int)
                                > 0 as ::core::ffi::c_int
                            {
                                *(darrayGet(gap5, j as ::core::ffi::c_longlong)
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
    freeDarray(scaf3);
    freeDarray(scaf5);
    freeDarray(gap3);
    freeDarray(gap5);
    fclose(fp);
    fclose(fo);
    printf(
        b"[%s]scaffold(s) created : %d , total length : %lld.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"scaffolding\0" as *const u8 as *const ::core::ffi::c_char,
        count,
        sum,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint)
            < len_cut
            || (*contig_array.offset(i as isize)).flag() as ::core::ffi::c_int != 0)
        {
            let fresh12 = count;
            count = count.wrapping_add(1);
            *length_array.offset(fresh12 as isize) = (*contig_array.offset(i as isize)).length;
            sum += (*contig_array.offset(i as isize)).length as ::core::ffi::c_longlong;
            if isSmallerThanTwin(i) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    printf(
        b"[%s]total number of scaffold(s) and singleton(s) : %d, total length : %lld.\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        b"scaffolding\0" as *const u8 as *const ::core::ffi::c_char,
        count,
        sum,
    );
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
    flag = 0 as ::core::ffi::c_int;
    sum = flag as ::core::ffi::c_longlong;
    j = count.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    while j >= 0 as ::core::ffi::c_int {
        sum += *length_array.offset(j as isize) as ::core::ffi::c_longlong;
        if flag == 0 && sum >= N50 {
            printf(
                b"[%s]N50 : %d bp, \0" as *const u8 as *const ::core::ffi::c_char,
                b"scaffolding\0" as *const u8 as *const ::core::ffi::c_char,
                *length_array.offset(j as isize),
            );
            flag += 1;
        }
        if sum >= N90 {
            printf(
                b" N90 : %d bp\n\0" as *const u8 as *const ::core::ffi::c_char,
                *length_array.offset(j as isize),
            );
            break;
        } else {
            j -= 1;
        }
    }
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
pub unsafe extern "C" fn outputLinks(mut fp: *mut FILE, mut insertS: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut bal_toCtg: ::core::ffi::c_uint = 0;
    let mut cnts: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    fprintf(
        fp,
        b"id contigID\tgapLen\tweight\tinsertS\n\0" as *const u8 as *const ::core::ffi::c_char,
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
                    b"%-10d %-10d\t%d\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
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
    fprintf(
        __stderrp,
        b"[%s]entering this function.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"PE2Links\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut linkF: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut j: ::core::ffi::c_uint = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.links\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    linkF = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if pes.is_null() {
        loadPEgrads(infile);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.readOnContig\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    lineLen = 1024 as ::core::ffi::c_int;
    line = ckalloc(
        (lineLen as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    fgets(line, lineLen, fp);
    *line.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        createCntMemManager();
        createCntLookupTable();
        newCntCounter = 0 as ::core::ffi::c_longlong;
        flag += connectByPE_grad(fp, i, line);
        if flag == 0 {
            destroyConnectMem();
            deleteCntLookupTable();
            j = 1 as ::core::ffi::c_uint;
            while j <= num_ctg {
                let ref mut fresh76 = (*contig_array.offset(j as isize)).downwardConnect;
                *fresh76 = ::core::ptr::null_mut::<CONNECT>();
                j = j.wrapping_add(1);
            }
        } else {
            flag = 0 as ::core::ffi::c_int;
            outputLinks(linkF, (*pes.offset(i as isize)).insertS);
            destroyConnectMem();
            deleteCntLookupTable();
            j = 1 as ::core::ffi::c_uint;
            while j <= num_ctg {
                let ref mut fresh77 = (*contig_array.offset(j as isize)).downwardConnect;
                *fresh77 = ::core::ptr::null_mut::<CONNECT>();
                j = j.wrapping_add(1);
            }
        }
        i += 1;
    }
    free(line as *mut ::core::ffi::c_void);
    fclose(fp);
    fclose(linkF);
    printf(
        b"[%s]all PEs attached\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"PE2Links\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn inputLinks(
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
        add1Connect(ctg, toCtg, gap, wt, 0 as boolean);
        add1Connect(bal_toCtg, bal_ctg, gap, wt, 0 as boolean);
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
                < (*contig_array.offset(toCtg as isize)).indexInScaf as ::core::ffi::c_int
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
        if ins != insertS {
            break;
        }
        if insertS > 1000 as ::core::ffi::c_int
            && (*contig_array.offset(ctg as isize)).from_vt
                == (*contig_array.offset(toCtg as isize)).from_vt
            && ((*contig_array.offset(ctg as isize)).indexInScaf as ::core::ffi::c_int)
                < (*contig_array.offset(toCtg as isize)).indexInScaf as ::core::ffi::c_int
        {
            add1LongPEcov(ctg, toCtg, wt);
            onScafCounter = onScafCounter.wrapping_add(1);
        }
        bal_ctg = getTwinCtg(ctg);
        bal_toCtg = getTwinCtg(toCtg);
        add1Connect(ctg, toCtg, gap, wt, 0 as boolean);
        add1Connect(bal_toCtg, bal_ctg, gap, wt, 0 as boolean);
        counter = counter.wrapping_add(1);
        if (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(toCtg as isize)).mask() as ::core::ffi::c_int != 0
        {
            maskCounter = maskCounter.wrapping_add(1);
        }
    }
    return counter as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn Links2Scaf(mut infile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut lib_n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cutoff_sum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag2: ::core::ffi::c_int = 0;
    let mut downS: boolean = 0;
    let mut nonLinear: boolean = 0 as boolean;
    let mut smallPE: boolean = 0 as boolean;
    let mut isPrevSmall: boolean = 0 as boolean;
    let mut markSmall: boolean = 0;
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
        (lineLen as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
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
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        flag2 = inputLinks(fp, (*pes.offset(i as isize)).insertS, line);
        if flag2 != 0 {
            lib_n += 1;
            cutoff_sum += (*pes.offset(i as isize)).pair_num_cut;
            weakPE = cutoff_sum;
        }
        flag += flag2;
        if !(flag == 0) {
            if i == gradsCounter - 1 as ::core::ffi::c_int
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
                } else if (*pes.offset(i as isize)).insertS >= 300 as ::core::ffi::c_int {
                    ins_size_var = 30 as ::core::ffi::c_int;
                } else {
                    ins_size_var = 20 as ::core::ffi::c_int;
                }
                printf(
                    b"[%s]weight threshold for a connection in grad %d : %d, %d.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"Links2Scaf\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    weakPE,
                    cutoff_sum,
                );
                if i == gradsCounter - 1 as ::core::ffi::c_int {
                    nonLinear = 1 as boolean;
                }
                if i == gradsCounter - 1 as ::core::ffi::c_int
                    && isPrevSmall == 0
                    && smallPE as ::core::ffi::c_int != 0
                {
                    detectBreakScaf();
                }
                ordering(1 as boolean, downS, nonLinear, infile);
                if i == gradsCounter - 1 as ::core::ffi::c_int {
                    recoverMask();
                }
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
    let ref mut fresh51 = *contig_array.offset(node as isize);
    (*fresh51).set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
    nodeCounter = if nodeCounter > MaxNodeInSub {
        MaxNodeInSub
    } else {
        nodeCounter
    };
    i = 1 as ::core::ffi::c_int;
    while i <= nodeCounter {
        node = ctg4heapArray[i as usize].ctgID as ::core::ffi::c_int;
        if node > 0 as ::core::ffi::c_int {
            let ref mut fresh48 = *contig_array.offset(node as isize);
            (*fresh48).set_inSubGraph(flag as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
        let mut temp_len: ::core::ffi::c_int =
            (*contig_array.offset(tempNode as isize)).length as ::core::ffi::c_int;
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
    if dis < DmaxDis {
        return 0 as boolean;
    } else {
        return 1 as boolean;
    };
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
        ctgInHeap = (&raw mut ctg4heapArray as *mut CTGinHEAP).offset(indexInArray as isize)
            as *mut CTGinHEAP;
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
                || (*contig_array.offset(getTwinCtg((*us_cnt).contigID) as isize)).inSubGraph()
                    as ::core::ffi::c_int
                    != 0
            {
                us_cnt = (*us_cnt).next as *mut CONNECT;
            } else {
                tempNode = getTwinCtg((*us_cnt).contigID);
                if (*contig_array.offset(tempNode as isize)).inSubGraph() != 0 {
                    us_cnt = (*us_cnt).next as *mut CONNECT;
                } else {
                    dis = dis0
                        - (*us_cnt).gapLen
                        - (*contig_array.offset(twin as isize)).length as ::core::ffi::c_int;
                    ret = dispatch1node(dis, tempNode, maxNodes, dheap, uheap, DmaxDis, UmaxDis);
                    if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                        return 0 as boolean;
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
                    .set_us_shut4dheap(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                    as ::core::ffi::c_int
                    != 0
            {
                ds_cnt = (*ds_cnt).next as *mut CONNECT;
            } else {
                tempNode = (*ds_cnt).contigID;
                dis = dis0
                    + (*ds_cnt).gapLen
                    + (*contig_array.offset(tempNode as isize)).length as ::core::ffi::c_int;
                ret = dispatch1node(dis, tempNode, maxNodes, dheap, uheap, DmaxDis, UmaxDis);
                if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    return 0 as boolean;
                } else if (ret as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
                    *Uwait = 0 as boolean;
                }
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
    let mut temp_len: ::core::ffi::c_int =
        (*contig_array.offset(currNode as isize)).length as ::core::ffi::c_int;
    if -dis + temp_len < UmaxDis {
        return 0 as boolean;
    } else {
        return 1 as boolean;
    };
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
        ctgInHeap = (&raw mut ctg4heapArray as *mut CTGinHEAP).offset(indexInArray as isize)
            as *mut CTGinHEAP;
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
                    as ::core::ffi::c_int
                    != 0
            {
                ds_cnt = (*ds_cnt).next as *mut CONNECT;
            } else {
                tempNode = (*ds_cnt).contigID;
                dis = ((dis0 + (*ds_cnt).gapLen) as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(tempNode as isize)).length)
                    as ::core::ffi::c_int;
                ret = dispatch1node(dis, tempNode, maxNodes, dheap, uheap, DmaxDis, UmaxDis);
                if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    return 0 as boolean;
                } else if ret as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                    *Dwait = 0 as boolean;
                }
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
                    .set_ds_shut4uheap(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                || (*contig_array.offset(getTwinCtg((*us_cnt).contigID) as isize)).inSubGraph()
                    as ::core::ffi::c_int
                    != 0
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
                    ret = dispatch1node(dis, tempNode, maxNodes, dheap, uheap, DmaxDis, UmaxDis);
                    if ret as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                        return 0 as boolean;
                    } else if ret as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                        *Dwait = 1 as boolean;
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
    }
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
        return 1 as ::core::ffi::c_int;
    } else if (*A).dis == (*B).dis {
        return 0 as ::core::ffi::c_int;
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
unsafe extern "C" fn checkEligible() -> boolean {
    let mut firstNode: ::core::ffi::c_uint = ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID;
    let mut twin: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0 as boolean;
    twin = getTwinCtg(firstNode);
    let mut ite_cnt: *mut CONNECT = (*contig_array.offset(twin as isize)).downwardConnect;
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
        ite_cnt = (*contig_array.offset(ctg4heapArray[i as usize].ctgID as isize)).downwardConnect;
        while !ite_cnt.is_null() {
            if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
                || (*ite_cnt).mask() as ::core::ffi::c_int != 0
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                if (*contig_array.offset((*ite_cnt).contigID as isize)).inSubGraph() == 0 {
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
                if (*contig_array.offset(getTwinCtg((*ite_cnt).contigID) as isize)).inSubGraph()
                    == 0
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
unsafe extern "C" fn arrangeNodes_general() {
    let mut i: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut bal_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut prev_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut next_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut node1: ::core::ffi::c_uint = 0;
    let mut node2: ::core::ffi::c_uint = 0;
    let mut bal_nd1: ::core::ffi::c_uint = 0;
    let mut bal_nd2: ::core::ffi::c_uint = 0;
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
                (*ite_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                || (*contig_array.offset(getTwinCtg((*ite_cnt).contigID) as isize)).inSubGraph()
                    == 0
            {
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            } else {
                (*ite_cnt).set_deleted(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                setNextInScaf(ite_cnt, ::core::ptr::null_mut::<CONNECT>());
                setPrevInScaf(ite_cnt, 0 as boolean);
                ite_cnt = (*ite_cnt).next as *mut CONNECT;
            }
        }
        i += 1;
    }
    next_cnt = ::core::ptr::null_mut::<CONNECT>();
    prev_cnt = next_cnt;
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
        if !temp_cnt.is_null() {
            (*temp_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*temp_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            bal_cnt = getCntBetween(bal_nd2, bal_nd1);
            (*bal_cnt).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*bal_cnt).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        } else {
            temp_cnt = allocateCN(node2, gap);
            if !cntLookupTable.is_null() {
                putCnt2LookupTable(node1, temp_cnt);
            }
            (*temp_cnt).next =
                (*contig_array.offset(node1 as isize)).downwardConnect as *mut connection;
            let ref mut fresh49 = (*contig_array.offset(node1 as isize)).downwardConnect;
            *fresh49 = temp_cnt;
            bal_cnt = allocateCN(bal_nd1, gap);
            if !cntLookupTable.is_null() {
                putCnt2LookupTable(bal_nd2, bal_cnt);
            }
            (*bal_cnt).next =
                (*contig_array.offset(bal_nd2 as isize)).downwardConnect as *mut connection;
            let ref mut fresh50 = (*contig_array.offset(bal_nd2 as isize)).downwardConnect;
            *fresh50 = bal_cnt;
        }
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
        i += 1;
    }
    bal_nd2 = getTwinCtg(ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID);
    ite_cnt = (*contig_array.offset(bal_nd2 as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*ite_cnt).mask() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            if (*ite_cnt).prevInScaf() != 0 {
                break;
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    if !ite_cnt.is_null() {
        bal_nd1 = (*ite_cnt).contigID;
        node1 = getTwinCtg(bal_nd1);
        node2 = ctg4heapArray[1 as ::core::ffi::c_int as usize].ctgID;
        temp_cnt = checkConnect(node1, node2);
        bal_cnt = ite_cnt;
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
    }
    node1 = ctg4heapArray[nodeCounter as usize].ctgID;
    ite_cnt = (*contig_array.offset(node1 as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).deleted() as ::core::ffi::c_int != 0
            || (*ite_cnt).mask() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            if (*ite_cnt).prevInScaf() != 0 {
                break;
            }
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
    if !ite_cnt.is_null() {
        node2 = (*ite_cnt).contigID;
        bal_nd1 = getTwinCtg(node1);
        bal_nd2 = getTwinCtg(node2);
        temp_cnt = ite_cnt;
        bal_cnt = checkConnect(bal_nd2, bal_nd1);
        next_cnt = checkConnect(
            getTwinCtg(ctg4heapArray[nodeCounter as usize].ctgID),
            getTwinCtg(ctg4heapArray[(nodeCounter - 1 as ::core::ffi::c_int) as usize].ctgID),
        );
        prev_cnt = checkConnect(
            ctg4heapArray[(nodeCounter - 1 as ::core::ffi::c_int) as usize].ctgID,
            ctg4heapArray[nodeCounter as usize].ctgID,
        );
        setNextInScaf(prev_cnt, temp_cnt);
        setNextInScaf(bal_cnt, next_cnt);
        setPrevInScaf(next_cnt, 1 as boolean);
    }
}
#[no_mangle]
pub unsafe extern "C" fn checkOverlapInBetween_general(
    mut tolerance: ::core::ffi::c_double,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut gap: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_uint = 0;
    let mut lenSum: ::core::ffi::c_int = 0;
    let mut lenOlp: ::core::ffi::c_int = 0;
    lenOlp = 0 as ::core::ffi::c_int;
    lenSum = lenOlp;
    i = 1 as ::core::ffi::c_int;
    while i <= nodeCounter {
        node = ctg4heapArray[i as usize].ctgID;
        lenSum = (lenSum as ::core::ffi::c_uint)
            .wrapping_add((*contig_array.offset(node as isize)).length)
            as ::core::ffi::c_int as ::core::ffi::c_int;
        i += 1;
    }
    if lenSum < 1 as ::core::ffi::c_int {
        return 1 as boolean;
    }
    i = 1 as ::core::ffi::c_int;
    while i < nodeCounter {
        gap = ((ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].dis
            - ctg4heapArray[i as usize].dis) as ::core::ffi::c_uint)
            .wrapping_sub(
                (*contig_array
                    .offset(ctg4heapArray[(i + 1 as ::core::ffi::c_int) as usize].ctgID as isize))
                .length,
            ) as ::core::ffi::c_int;
        if -gap > 0 as ::core::ffi::c_int {
            lenOlp += -gap;
        }
        i += 1;
    }
    let mut olp_pect: ::core::ffi::c_double =
        lenOlp as ::core::ffi::c_double / lenSum as ::core::ffi::c_double;
    fprintf(
        __stderrp,
        b"[%s]existing with olp_pect %.3f.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"checkOverlapInBetween_general\0" as *const u8 as *const ::core::ffi::c_char,
        olp_pect,
    );
    if olp_pect > tolerance {
        return 0 as boolean;
    }
    return 1 as boolean;
}
unsafe extern "C" fn checkConflictCnt_general(mut tolerance: ::core::ffi::c_double) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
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
                objectCounter += (*cnt).weight as ::core::ffi::c_int;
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
unsafe extern "C" fn general_linearization(mut strict: boolean) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut subCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0;
    let mut conflCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut overlapCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut eligibleCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut overlapTolerance: ::core::ffi::c_double = 0.;
    let mut conflTolerance: ::core::ffi::c_double = 0.;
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
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut CTGinHEAP as *mut ::core::ffi::c_void,
                        nodeCounter as size_t,
                        ::core::mem::size_of::<CTGinHEAP>() as size_t,
                        Some(
                            cmp_ctg
                                as unsafe extern "C" fn(
                                    *const ::core::ffi::c_void,
                                    *const ::core::ffi::c_void,
                                )
                                    -> ::core::ffi::c_int,
                        ),
                    );
                    flag = checkEligible();
                    if flag == 0 {
                        eligibleCounter += 1;
                        setInGraph(0 as boolean);
                    } else {
                        if strict != 0 {
                            overlapTolerance = OverlapPercent;
                            conflTolerance = ConflPercent;
                        } else {
                            overlapTolerance =
                                2 as ::core::ffi::c_int as ::core::ffi::c_double * OverlapPercent;
                            conflTolerance =
                                2 as ::core::ffi::c_int as ::core::ffi::c_double * ConflPercent;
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
        __stdoutp,
        b"[%s]Picked  %d subgraphs,%d have conflicting connections,%d have significant overlapping, %d eligible\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        b"general_linearization\0" as *const u8 as *const ::core::ffi::c_char,
        subCounter,
        conflCounter,
        overlapCounter,
        eligibleCounter,
    );
}
unsafe extern "C" fn putItem2Sarray(
    mut scaf: ::core::ffi::c_uint,
    mut wt: ::core::ffi::c_int,
    mut SCAF: *mut DARRAY,
    mut WT: *mut DARRAY,
    mut counter: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut scafP: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut wtP: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    i = 0 as ::core::ffi::c_int;
    while i < counter {
        scafP = darrayGet(SCAF, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint;
        if *scafP == scaf {
            wtP = darrayGet(WT, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint;
            *wtP = (*wtP).wrapping_add(wt as ::core::ffi::c_uint);
            return 0 as boolean;
        }
        i += 1;
    }
    scafP = darrayPut(SCAF, counter as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint;
    wtP = darrayPut(WT, counter as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint;
    *scafP = scaf;
    *wtP = wt as ::core::ffi::c_uint;
    return 1 as boolean;
}
unsafe extern "C" fn getDSLink2Scaf(
    mut scafStack: *mut STACK,
    mut SCAF: *mut DARRAY,
    mut WT: *mut DARRAY,
) -> ::core::ffi::c_int {
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut targetCtg: ::core::ffi::c_uint = 0;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut inc: boolean = 0;
    stackRecover(scafStack);
    loop {
        pt = stackPop(scafStack) as *mut ::core::ffi::c_uint;
        if pt.is_null() {
            break;
        }
        ctg = *pt;
        if (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(ctg as isize))
                .downwardConnect
                .is_null()
        {
            continue;
        }
        ite_cnt = (*contig_array.offset(ctg as isize)).downwardConnect;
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
                if (*contig_array.offset(ctg as isize)).from_vt
                    == (*contig_array.offset(targetCtg as isize)).from_vt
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
    let mut len: ::core::ffi::c_int =
        (*contig_array.offset(start as isize)).length as ::core::ffi::c_int;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut ctg: ::core::ffi::c_uint = 0;
    emptyStack(scafStack);
    pt = stackPush(scafStack) as *mut ::core::ffi::c_uint;
    *pt = start;
    let mut bindCnt: *mut CONNECT = getBindCnt(start);
    while !bindCnt.is_null() {
        ctg = (*bindCnt).contigID;
        pt = stackPush(scafStack) as *mut ::core::ffi::c_uint;
        *pt = ctg;
        len = (len as ::core::ffi::c_uint).wrapping_add((*contig_array.offset(ctg as isize)).length)
            as ::core::ffi::c_int as ::core::ffi::c_int;
        bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
    }
    stackBackup(scafStack);
    return len;
}
unsafe extern "C" fn isLinkReliable(mut WT: *mut DARRAY, mut count: ::core::ffi::c_int) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        if *(darrayGet(WT, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_int) >= weakPE {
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
        if *(darrayGet(SCAF, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint) == scaf {
            return *(darrayGet(WT, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_int);
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn switch2twin(mut scafStack: *mut STACK) {
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    stackRecover(scafStack);
    loop {
        pt = stackPop(scafStack) as *mut ::core::ffi::c_uint;
        if pt.is_null() {
            break;
        }
        *pt = getTwinCtg(*pt);
    }
}
unsafe extern "C" fn checkScafConsist(
    mut scafStack1: *mut STACK,
    mut scafStack2: *mut STACK,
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
    let mut linkCount1: ::core::ffi::c_int = getDSLink2Scaf(scafStack1, downwardTo1, downwardWt1);
    let mut linkCount2: ::core::ffi::c_int = getDSLink2Scaf(scafStack2, downwardTo2, downwardWt2);
    if linkCount1 == 0 || linkCount2 == 0 {
        freeDarray(downwardTo1);
        freeDarray(downwardTo2);
        freeDarray(downwardWt1);
        freeDarray(downwardWt2);
        return 1 as boolean;
    }
    let mut flag1: boolean = isLinkReliable(downwardWt1, linkCount1);
    let mut flag2: boolean = isLinkReliable(downwardWt2, linkCount2);
    if flag1 == 0 || flag2 == 0 {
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
        wt1 = *(darrayGet(downwardWt1, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_int);
        if !(wt1 < weakPE) {
            scaf =
                *(darrayGet(downwardTo1, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
            wt2 = getWtFromSarray(downwardTo2, downwardWt2, linkCount2, scaf);
            if wt2 < 1 as ::core::ffi::c_int {
                ret = 0 as ::core::ffi::c_int;
                break;
            }
        }
        i += 1;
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
    let mut nextCtg: ::core::ffi::c_uint =
        *(darrayGet(ctgArray, weakest as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    *start = weakest;
    while index >= 0 as ::core::ffi::c_int {
        thisCtg =
            *(darrayGet(ctgArray, index as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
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
        thisCtg =
            *(darrayGet(ctgArray, index as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
        cnt = getCntBetween(prevCtg, thisCtg);
        if (*cnt).maxGap as ::core::ffi::c_int > 2 as ::core::ffi::c_int {
            break;
        }
        *finish = index;
        prevCtg = thisCtg;
        index += 1;
    }
}
unsafe extern "C" fn changeScafEnd(mut scafStack: *mut STACK, mut end: ::core::ffi::c_uint) {
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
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
    }
}
unsafe extern "C" fn changeScafBegin(mut scafStack: *mut STACK, mut start: ::core::ffi::c_uint) {
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut pt: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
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
    }
}
unsafe extern "C" fn detectBreakScaf() {
    fprintf(
        __stderrp,
        b"[%s]entering this function.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"detectBreakScaf\0" as *const u8 as *const ::core::ffi::c_char,
    );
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
    let mut bindCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut weakCnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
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
        let ref mut fresh64 = *contig_array.offset(i as isize);
        (*fresh64).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
                let fresh65 = num5;
                num5 = num5 + 1;
                *(darrayPut(scaf5, fresh65 as ::core::ffi::c_longlong)
                    as *mut ::core::ffi::c_uint) = i;
                let ref mut fresh66 = *contig_array.offset(i as isize);
                (*fresh66).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh67 = *contig_array.offset(getTwinCtg(i) as isize);
                (*fresh67).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                while !bindCnt.is_null() {
                    if (*bindCnt).bySmall() == 0 {
                        break;
                    }
                    linkCounter += 1;
                    peCounter += (*bindCnt).maxGap as ::core::ffi::c_longlong;
                    ctg = (*bindCnt).contigID;
                    scafLen = scafLen.wrapping_add((*contig_array.offset(ctg as isize)).length);
                    let fresh68 = num5;
                    num5 = num5 + 1;
                    *(darrayPut(scaf5, fresh68 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = ctg;
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh69 = *contig_array.offset(ctg as isize);
                    (*fresh69).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh70 = *contig_array.offset(bal_ctg as isize);
                    (*fresh70).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                ctg = getTwinCtg(i);
                bindCnt = getBindCnt(ctg);
                while !bindCnt.is_null() {
                    if (*bindCnt).bySmall() == 0 {
                        break;
                    }
                    linkCounter += 1;
                    peCounter += (*bindCnt).maxGap as ::core::ffi::c_longlong;
                    ctg = (*bindCnt).contigID;
                    scafLen = scafLen.wrapping_add((*contig_array.offset(ctg as isize)).length);
                    bal_ctg = getTwinCtg(ctg);
                    let ref mut fresh71 = *contig_array.offset(ctg as isize);
                    (*fresh71).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let ref mut fresh72 = *contig_array.offset(bal_ctg as isize);
                    (*fresh72).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                    let fresh73 = num3;
                    num3 = num3 + 1;
                    *(darrayPut(scaf3, fresh73 as ::core::ffi::c_longlong)
                        as *mut ::core::ffi::c_uint) = bal_ctg;
                    bindCnt = (*bindCnt).nextInScaf as *mut CONNECT;
                }
                if !(linkCounter < 1 as ::core::ffi::c_longlong
                    || scafLen < 5000 as ::core::ffi::c_uint)
                {
                    avgPE = (peCounter / linkCounter) as ::core::ffi::c_uint;
                    if !(avgPE < 10 as ::core::ffi::c_uint) {
                        tempCounter = 0 as ::core::ffi::c_int;
                        j = num3 - 1 as ::core::ffi::c_int;
                        while j >= 0 as ::core::ffi::c_int {
                            let fresh74 = tempCounter;
                            tempCounter = tempCounter + 1;
                            *(darrayPut(tempArray, fresh74 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) =
                                *(darrayGet(scaf3, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint);
                            j -= 1;
                        }
                        j = 0 as ::core::ffi::c_int;
                        while j < num5 {
                            let fresh75 = tempCounter;
                            tempCounter = tempCounter + 1;
                            *(darrayPut(tempArray, fresh75 as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint) =
                                *(darrayGet(scaf5, j as ::core::ffi::c_longlong)
                                    as *mut ::core::ffi::c_uint);
                            j += 1;
                        }
                        prevCtg = *(darrayGet(tempArray, 0 as ::core::ffi::c_longlong)
                            as *mut ::core::ffi::c_uint);
                        weakCnt = ::core::ptr::null_mut::<CONNECT>();
                        weakPoint = 0 as ::core::ffi::c_int;
                        len = (*contig_array.offset(prevCtg as isize)).length;
                        t = 1 as ::core::ffi::c_int;
                        while t < tempCounter {
                            thisCtg = *(darrayGet(tempArray, t as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
                            if len < 2000 as ::core::ffi::c_uint {
                                len = len
                                    .wrapping_add((*contig_array.offset(thisCtg as isize)).length);
                                prevCtg = thisCtg;
                            } else {
                                if len > scafLen.wrapping_sub(2000 as ::core::ffi::c_uint) {
                                    break;
                                }
                                len = len
                                    .wrapping_add((*contig_array.offset(thisCtg as isize)).length);
                                if (*contig_array.offset(prevCtg as isize)).from_vt
                                    != (*contig_array.offset(thisCtg as isize)).from_vt
                                    || (*contig_array.offset(prevCtg as isize)).indexInScaf
                                        as ::core::ffi::c_int
                                        > (*contig_array.offset(thisCtg as isize)).indexInScaf
                                            as ::core::ffi::c_int
                                {
                                    prevCtg = thisCtg;
                                } else {
                                    cnt = getCntBetween(prevCtg, thisCtg);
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
                            || (*weakCnt).maxGap as ::core::ffi::c_int > 2 as ::core::ffi::c_int
                                && (*weakCnt).maxGap as ::core::ffi::c_uint
                                    > avgPE.wrapping_div(5 as ::core::ffi::c_uint))
                        {
                            prevCtg = *(darrayGet(
                                tempArray,
                                (weakPoint - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
                            ) as *mut ::core::ffi::c_uint);
                            thisCtg = *(darrayGet(tempArray, weakPoint as ::core::ffi::c_longlong)
                                as *mut ::core::ffi::c_uint);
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
                                let mut start: ::core::ffi::c_uint =
                                    *(darrayGet(tempArray, index1 as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint);
                                let mut finish: ::core::ffi::c_uint =
                                    *(darrayGet(tempArray, index2 as ::core::ffi::c_longlong)
                                        as *mut ::core::ffi::c_uint);
                                let mut len1: ::core::ffi::c_int =
                                    getScaffold(getTwinCtg(start), scafStack1);
                                let mut len2: ::core::ffi::c_int = getScaffold(finish, scafStack2);
                                if !(len1 < 2000 as ::core::ffi::c_int
                                    || len2 < 2000 as ::core::ffi::c_int)
                                {
                                    switch2twin(scafStack1);
                                    let mut flag1: ::core::ffi::c_int =
                                        checkScafConsist(scafStack1, scafStack2)
                                            as ::core::ffi::c_int;
                                    switch2twin(scafStack1);
                                    switch2twin(scafStack2);
                                    let mut flag2: ::core::ffi::c_int =
                                        checkScafConsist(scafStack2, scafStack1)
                                            as ::core::ffi::c_int;
                                    if flag1 == 0 || flag2 == 0 {
                                        changeScafBegin(scafStack1, getTwinCtg(start));
                                        changeScafEnd(scafStack2, getTwinCtg(finish));
                                        let mut nextCtg: ::core::ffi::c_uint = *(darrayGet(
                                            tempArray,
                                            (index1 + 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_longlong,
                                        )
                                            as *mut ::core::ffi::c_uint);
                                        thisCtg = *(darrayGet(
                                            tempArray,
                                            index1 as ::core::ffi::c_longlong,
                                        )
                                            as *mut ::core::ffi::c_uint);
                                        cnt =
                                            getCntBetween(getTwinCtg(nextCtg), getTwinCtg(thisCtg));
                                        if !(*cnt).nextInScaf.is_null() {
                                            prevCtg = getTwinCtg((*(*cnt).nextInScaf).contigID);
                                            (*(*cnt).nextInScaf).set_prevInScaf(
                                                0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                            );
                                            cnt = getCntBetween(prevCtg, thisCtg);
                                            (*cnt).nextInScaf =
                                                ::core::ptr::null_mut::<connection>();
                                        }
                                        prevCtg = *(darrayGet(
                                            tempArray,
                                            (index2 - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_longlong,
                                        )
                                            as *mut ::core::ffi::c_uint);
                                        thisCtg = *(darrayGet(
                                            tempArray,
                                            index2 as ::core::ffi::c_longlong,
                                        )
                                            as *mut ::core::ffi::c_uint);
                                        cnt = getCntBetween(prevCtg, thisCtg);
                                        if !(*cnt).nextInScaf.is_null() {
                                            nextCtg = (*(*cnt).nextInScaf).contigID;
                                            (*(*cnt).nextInScaf).set_prevInScaf(
                                                0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                            );
                                            cnt = getCntBetween(
                                                getTwinCtg(nextCtg),
                                                getTwinCtg(thisCtg),
                                            );
                                            (*cnt).nextInScaf =
                                                ::core::ptr::null_mut::<connection>();
                                        }
                                        prevCtg = *(darrayGet(
                                            tempArray,
                                            index1 as ::core::ffi::c_longlong,
                                        )
                                            as *mut ::core::ffi::c_uint);
                                        t = index1 + 1 as ::core::ffi::c_int;
                                        while t <= index2 {
                                            thisCtg = *(darrayGet(
                                                tempArray,
                                                t as ::core::ffi::c_longlong,
                                            )
                                                as *mut ::core::ffi::c_uint);
                                            cnt = getCntBetween(prevCtg, thisCtg);
                                            (*cnt).set_mask(
                                                1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                            );
                                            (*cnt).nextInScaf =
                                                ::core::ptr::null_mut::<connection>();
                                            (*cnt).set_prevInScaf(
                                                0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                            );
                                            cnt = getCntBetween(
                                                getTwinCtg(thisCtg),
                                                getTwinCtg(prevCtg),
                                            );
                                            (*cnt).set_mask(
                                                1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                            );
                                            (*cnt).nextInScaf =
                                                ::core::ptr::null_mut::<connection>();
                                            (*cnt).set_prevInScaf(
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
        b"[%s]existing this function.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"detectBreakScaf\0" as *const u8 as *const ::core::ffi::c_char,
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
        ctg = *(darrayGet(ctgArray, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
        let ref mut fresh52 = *contig_array.offset(ctg as isize);
        (*fresh52).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        let ref mut fresh53 = *contig_array.offset(getTwinCtg(ctg) as isize);
        (*fresh53).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < count {
        ctg = *(darrayGet(ctgArray, i as ::core::ffi::c_longlong) as *mut ::core::ffi::c_uint);
        if (*contig_array.offset(ctg as isize)).flag() != 0 {
            return 0 as boolean;
        }
        let ref mut fresh54 = *contig_array.offset(ctg as isize);
        (*fresh54).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        let ref mut fresh55 = *contig_array.offset(getTwinCtg(ctg) as isize);
        (*fresh55).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
