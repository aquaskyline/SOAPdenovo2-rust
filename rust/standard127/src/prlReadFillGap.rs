use ::c2rust_bitfields;
unsafe fn atomic_load_acquire(pointer: *mut ::core::ffi::c_uchar) -> ::core::ffi::c_uchar {
    (&*(pointer as *const ::core::sync::atomic::AtomicU8)).load(::core::sync::atomic::Ordering::Acquire)
}
unsafe fn atomic_store_release(pointer: *mut ::core::ffi::c_uchar, value: ::core::ffi::c_uchar) {
    (&*(pointer as *mut ::core::sync::atomic::AtomicU8)).store(value, ::core::sync::atomic::Ordering::Release)
}
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        _: *mut ::core::ffi::c_char,
        __size: ::core::ffi::c_int,
        _: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __mode: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __nitems: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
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
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strtok(
        __str: *mut ::core::ffi::c_char,
        __sep: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn bcopy(_: *const ::core::ffi::c_void, _: *mut ::core::ffi::c_void, __n: size_t);
    fn free(_: *mut ::core::ffi::c_void);
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
    fn pthread_create(
        _: *mut pthread_t,
        _: *const pthread_attr_t,
        _: Option<
            unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        >,
        _: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn pthread_attr_init(_: *mut pthread_attr_t) -> ::core::ffi::c_int;
    fn pthread_attr_setstacksize(_: *mut pthread_attr_t, _: size_t) -> ::core::ffi::c_int;
    fn pthread_attr_destroy(_: *mut pthread_attr_t) -> ::core::ffi::c_int;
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
    fn createDarray(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut DARRAY;
    fn freeDarray(darray: *mut DARRAY);
    fn emptyDarray(darray: *mut DARRAY);
    fn gzopen(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> gzFile;
    fn gzread(file: gzFile, buf: voidp, len: ::core::ffi::c_uint) -> ::core::ffi::c_int;
    fn gzclose(file: gzFile) -> ::core::ffi::c_int;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn isSmallerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    fn isLargerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    fn KmerLeftBitMoveBy2(word: Kmer) -> Kmer;
    fn localGraph(
        rdArray: *mut READNEARBY,
        num: ::core::ffi::c_int,
        ctg1: *mut CTGinSCAF,
        ctg2: *mut CTGinSCAF,
        origOverlap: ::core::ffi::c_int,
        kmerCtg1: *mut Kmer,
        kmerCtg2: *mut Kmer,
        overlap: ::core::ffi::c_int,
        gapSeqArray: *mut DARRAY,
        seqCtg1: *mut ::core::ffi::c_char,
        seqCtg2: *mut ::core::ffi::c_char,
        seqGap: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut orig2new: boolean;
    static mut COMPATIBLE_MODE: ::core::ffi::c_int;
    static mut readSeqInGap: *mut DARRAY;
    static mut darrayBuf: *mut *mut DARRAY;
    static mut fillGap: ::core::ffi::c_int;
    static mut GLDiff: ::core::ffi::c_int;
    static mut gapNum: ::core::ffi::c_int;
    static mut scaffNum: ::core::ffi::c_int;
    static mut contig_index_array: *mut ::core::ffi::c_int;
    static mut visual: ::core::ffi::c_int;
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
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
pub type useconds_t = __darwin_useconds_t;
pub type pthread_attr_t = __darwin_pthread_attr_t;
pub type pthread_mutex_t = __darwin_pthread_mutex_t;
pub type pthread_mutexattr_t = __darwin_pthread_mutexattr_t;
pub type pthread_t = __darwin_pthread_t;
pub type boolean = ::core::ffi::c_char;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct read_nearby {
    pub len: ::core::ffi::c_int,
    pub dis: ::core::ffi::c_int,
    pub seqStarter: ::core::ffi::c_longlong,
}
pub type READNEARBY = read_nearby;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parameter {
    pub threadID: ::core::ffi::c_uchar,
    pub hash_table: *mut *mut ::core::ffi::c_void,
    pub mainSignal: *mut ::core::ffi::c_uchar,
    pub selfSignal: *mut ::core::ffi::c_uchar,
}
pub type PARAMETER = parameter;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct ctg4scaf {
    pub ctgID: ::core::ffi::c_uint,
    pub start: ::core::ffi::c_int,
    pub end: ::core::ffi::c_int,
    #[bitfield(name = "cutHead", ty = "::core::ffi::c_uint", bits = "0..=7")]
    #[bitfield(name = "cutTail", ty = "::core::ffi::c_uint", bits = "8..=14")]
    #[bitfield(name = "scaftig_start", ty = "::core::ffi::c_uint", bits = "15..=15")]
    #[bitfield(name = "mask", ty = "::core::ffi::c_uint", bits = "16..=16")]
    #[bitfield(name = "gapSeqLen", ty = "::core::ffi::c_uint", bits = "17..=31")]
    pub cutHead_cutTail_scaftig_start_mask_gapSeqLen: [u8; 4],
    pub gapSeqOffset: ::core::ffi::c_int,
}
pub type CTGinSCAF = ctg4scaf;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const RDBLOCKSIZE: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const CTGappend: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
static mut MAXKMER: Kmer = kmer {
    high1: 0,
    low1: 0,
    high2: 0,
    low2: 0,
};
static mut Ncounter: ::core::ffi::c_int = 0;
static mut allGaps: ::core::ffi::c_int = 0;
static mut counters: *mut ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>()
    as *mut ::core::ffi::c_int;
static mut mutex: pthread_mutex_t = _opaque_pthread_mutex_t {
    __sig: 0,
    __opaque: [0; 56],
};
static mut scafBufSize: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
static mut flagBuf: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut thrdNoBuf: *mut ::core::ffi::c_uchar = ::core::ptr::null::<
    ::core::ffi::c_uchar,
>() as *mut ::core::ffi::c_uchar;
static mut ctgStackBuffer: *mut *mut STACK = ::core::ptr::null::<*mut STACK>()
    as *mut *mut STACK;
static mut scafCounter: ::core::ffi::c_int = 0;
static mut scafInBuf: ::core::ffi::c_int = 0;
static mut scaffBuffer: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
unsafe extern "C" fn attach1read2contig(
    mut ctgID: ::core::ffi::c_uint,
    mut len: ::core::ffi::c_int,
    mut pos: ::core::ffi::c_int,
    mut starter: ::core::ffi::c_longlong,
) {
    let mut ctg: ::core::ffi::c_uint = *index_array.offset(ctgID as isize);
    if isLargerThanTwin(ctg) != 0 {
        ctg = getTwinCtg(ctg);
        pos = (*contig_array.offset(ctg as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint)
            .wrapping_sub(pos as ::core::ffi::c_uint)
            .wrapping_sub(len as ::core::ffi::c_uint) as ::core::ffi::c_int;
    }
    if (*contig_array.offset(ctg as isize)).closeReads.is_null() {
        let ref mut fresh24 = (*contig_array.offset(ctg as isize)).closeReads;
        *fresh24 = createStack(
            RDBLOCKSIZE,
            ::core::mem::size_of::<READNEARBY>() as size_t,
        );
    }
    let mut rd: *mut READNEARBY = stackPush(
        (*contig_array.offset(ctg as isize)).closeReads,
    ) as *mut READNEARBY;
    (*rd).len = len;
    (*rd).dis = pos;
    (*rd).seqStarter = starter;
}
unsafe extern "C" fn convertIndex() {
    let mut length_array: *mut ::core::ffi::c_int = ckalloc(
        (num_ctg.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        *length_array.offset(i as isize) = 0 as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if *index_array.offset(i as isize) > 0 as ::core::ffi::c_uint {
            *length_array.offset(*index_array.offset(i as isize) as isize) = i
                as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        *index_array.offset(i as isize) = *length_array.offset(i as isize)
            as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    free(length_array as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn getRead1by1_gz(
    mut fp: *mut gzFile,
    mut readSeqInGap_0: *mut DARRAY,
) -> ::core::ffi::c_longlong {
    let mut readCounter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    if fp.is_null() {
        return readCounter;
    }
    let mut len: ::core::ffi::c_int = 0;
    let mut ctgID: ::core::ffi::c_int = 0;
    let mut pos: ::core::ffi::c_int = 0;
    let mut starter: ::core::ffi::c_longlong = 0;
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut freadBuf: *mut ::core::ffi::c_char = ckalloc(
        ((maxReadLen / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    while gzread(
        fp as gzFile,
        &raw mut len as voidp,
        ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
    ) == 4 as ::core::ffi::c_int
    {
        if gzread(
            fp as gzFile,
            &raw mut ctgID as voidp,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        ) != 4 as ::core::ffi::c_int
        {
            break;
        }
        if gzread(
            fp as gzFile,
            &raw mut pos as voidp,
            ::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_uint,
        ) != 4 as ::core::ffi::c_int
        {
            break;
        }
        if gzread(
            fp as gzFile,
            freadBuf as voidp,
            (::core::mem::size_of::<::core::ffi::c_char>() as usize)
                .wrapping_mul(
                    (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint as usize,
                ) as ::core::ffi::c_uint,
        ) as ::core::ffi::c_uint
            != (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            break;
        }
        starter = (*readSeqInGap_0).item_c;
        if darrayPut(
                readSeqInGap_0,
                starter + (len / 4 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
            )
            .is_null()
        {
            break;
        }
        pt = darrayPut(readSeqInGap_0, starter) as *mut ::core::ffi::c_char;
        bcopy(
            freadBuf as *const ::core::ffi::c_void,
            pt as *mut ::core::ffi::c_void,
            (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
        );
        attach1read2contig(ctgID as ::core::ffi::c_uint, len, pos, starter);
        readCounter += 1;
    }
    free(freadBuf as *mut ::core::ffi::c_void);
    return readCounter;
}
unsafe extern "C" fn getRead1by1(
    mut fp: *mut FILE,
    mut readSeqInGap_0: *mut DARRAY,
) -> ::core::ffi::c_longlong {
    let mut readCounter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    if fp.is_null() {
        return readCounter;
    }
    let mut len: ::core::ffi::c_int = 0;
    let mut ctgID: ::core::ffi::c_int = 0;
    let mut pos: ::core::ffi::c_int = 0;
    let mut starter: ::core::ffi::c_longlong = 0;
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut freadBuf: *mut ::core::ffi::c_char = ckalloc(
        ((maxReadLen / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    while fread(
        &raw mut len as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        1 as size_t,
        fp,
    ) == 1 as ::core::ffi::c_ulong
    {
        if fread(
            &raw mut ctgID as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
            1 as size_t,
            fp,
        ) != 1 as ::core::ffi::c_ulong
        {
            break;
        }
        if fread(
            &raw mut pos as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
            1 as size_t,
            fp,
        ) != 1 as ::core::ffi::c_ulong
        {
            break;
        }
        if fread(
            freadBuf as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
            (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
            fp,
        )
            != (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint as ::core::ffi::c_ulong
        {
            break;
        }
        starter = (*readSeqInGap_0).item_c;
        if darrayPut(
                readSeqInGap_0,
                starter + (len / 4 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
            )
            .is_null()
        {
            break;
        }
        pt = darrayPut(readSeqInGap_0, starter) as *mut ::core::ffi::c_char;
        bcopy(
            freadBuf as *const ::core::ffi::c_void,
            pt as *mut ::core::ffi::c_void,
            (len / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
        );
        attach1read2contig(ctgID as ::core::ffi::c_uint, len, pos, starter);
        readCounter += 1;
    }
    free(freadBuf as *mut ::core::ffi::c_void);
    return readCounter;
}
unsafe extern "C" fn loadReads4gap(mut graphfile: *mut ::core::ffi::c_char) -> boolean {
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut name: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut readCounter: ::core::ffi::c_longlong = 0;
    if COMPATIBLE_MODE == 1 as ::core::ffi::c_int {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.readInGap\0" as *const u8 as *const ::core::ffi::c_char,
            graphfile,
        );
        fp1 = fopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
    } else {
        sprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            b"%s.readInGap.gz\0" as *const u8 as *const ::core::ffi::c_char,
            graphfile,
        );
        fp = gzopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut gzFile;
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.longReadInGap\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp2 = fopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if COMPATIBLE_MODE == 1 as ::core::ffi::c_int && fp1.is_null() && fp2.is_null() {
        fprintf(
            __stderrp,
            b"Can't open %s.readInGap and %s.longReadInGap!\n\0" as *const u8
                as *const ::core::ffi::c_char,
            graphfile,
            graphfile,
        );
        return 0 as boolean;
    } else if COMPATIBLE_MODE == 0 as ::core::ffi::c_int && fp.is_null() && fp2.is_null()
    {
        fprintf(
            __stderrp,
            b"Can't open %s.readInGap.gz and %s.longReadInGap!\n\0" as *const u8
                as *const ::core::ffi::c_char,
            graphfile,
            graphfile,
        );
        return 0 as boolean;
    }
    if orig2new == 0 {
        convertIndex();
        orig2new = 1 as boolean;
    }
    readSeqInGap = createDarray(
        1000000 as ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
    );
    if COMPATIBLE_MODE == 1 as ::core::ffi::c_int && !fp1.is_null() {
        readCounter = getRead1by1(fp1, readSeqInGap);
        fprintf(
            __stderrp,
            b"Loaded %lld reads from %s.readInGap.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            readCounter,
            graphfile,
        );
        fclose(fp1);
    } else if COMPATIBLE_MODE == 0 as ::core::ffi::c_int && !fp.is_null() {
        readCounter = getRead1by1_gz(fp, readSeqInGap);
        fprintf(
            __stderrp,
            b"Loaded %lld reads from %s.readInGap.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            readCounter,
            graphfile,
        );
        gzclose(fp as gzFile);
    }
    if !fp2.is_null() {
        readCounter = getRead1by1(fp2, readSeqInGap);
        fprintf(
            __stderrp,
            b"Loaded %lld reads from %s.LongReadInGap.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            readCounter,
            graphfile,
        );
        fclose(fp2);
    }
    return 1 as boolean;
}
unsafe extern "C" fn initiateCtgInScaf(mut actg: *mut CTGinSCAF) {
    (*actg).set_cutTail(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*actg).set_cutHead(overlaplen as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*actg).set_gapSeqLen(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
}
unsafe extern "C" fn procGap(
    mut line: *mut ::core::ffi::c_char,
    mut ctgsStack: *mut STACK,
) -> ::core::ffi::c_int {
    let mut tp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut length: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut seg: ::core::ffi::c_int = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut ctgPt: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    tp = strtok(line, b" \0" as *const u8 as *const ::core::ffi::c_char);
    tp = strtok(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b" \0" as *const u8 as *const ::core::ffi::c_char,
    );
    length = atoi(tp);
    tp = strtok(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b" \0" as *const u8 as *const ::core::ffi::c_char,
    );
    seg = atoi(tp);
    if seg == 0 {
        return length;
    }
    i = 0 as ::core::ffi::c_int;
    while i < seg {
        tp = strtok(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            b" \0" as *const u8 as *const ::core::ffi::c_char,
        );
        ctg = atoi(tp) as ::core::ffi::c_uint;
        MarkCtgOccu(ctg);
        ctgPt = stackPush(ctgsStack) as *mut CTGinSCAF;
        initiateCtgInScaf(ctgPt);
        (*ctgPt).ctgID = ctg;
        (*ctgPt).start = 0 as ::core::ffi::c_int;
        (*ctgPt).end = 0 as ::core::ffi::c_int;
        (*ctgPt).set_scaftig_start(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        (*ctgPt).set_mask(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
        i += 1;
    }
    return length;
}
unsafe extern "C" fn cmp_reads(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut READNEARBY = ::core::ptr::null_mut::<READNEARBY>();
    let mut B: *mut READNEARBY = ::core::ptr::null_mut::<READNEARBY>();
    A = a as *mut READNEARBY;
    B = b as *mut READNEARBY;
    if (*A).dis > (*B).dis {
        return 1 as ::core::ffi::c_int
    } else if (*A).dis == (*B).dis {
        if (*A).seqStarter > (*B).seqStarter {
            return 1 as ::core::ffi::c_int
        } else if (*A).seqStarter < (*B).seqStarter {
            return -(1 as ::core::ffi::c_int)
        }
        return 0 as ::core::ffi::c_int;
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
unsafe extern "C" fn cutRdArray(
    mut rdArray: *mut READNEARBY,
    mut gapStart: ::core::ffi::c_int,
    mut gapEnd: ::core::ffi::c_int,
    mut count: *mut ::core::ffi::c_int,
    mut arrayLen: ::core::ffi::c_int,
    mut cutArray: *mut READNEARBY,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < arrayLen {
        if (*rdArray.offset(i as isize)).dis > gapEnd {
            break;
        }
        if (*rdArray.offset(i as isize)).dis + (*rdArray.offset(i as isize)).len
            >= gapStart
        {
            (*cutArray.offset(num as isize)).dis = (*rdArray.offset(i as isize)).dis;
            (*cutArray.offset(num as isize)).len = (*rdArray.offset(i as isize)).len;
            let fresh22 = num;
            num = num + 1;
            (*cutArray.offset(fresh22 as isize)).seqStarter = (*rdArray
                .offset(i as isize))
                .seqStarter;
        }
        i += 1;
    }
    *count = num;
}
unsafe extern "C" fn outputTightStr2Visual(
    mut foc2: *mut FILE,
    mut ctg: ::core::ffi::c_int,
    mut num: *mut ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
    mut outputlen: ::core::ffi::c_int,
    mut revS: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut n: ::core::ffi::c_int = *num;
    let mut tightStr: *mut ::core::ffi::c_char = (*contig_array.offset(ctg as isize))
        .seq;
    if n == 1 as ::core::ffi::c_int {
        fprintf(
            foc2,
            b">%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *index_array.offset(ctg as isize),
        );
    } else {
        fprintf(
            foc2,
            b">%d-%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *index_array.offset(ctg as isize),
            n - 1 as ::core::ffi::c_int,
        );
    }
    if revS == 0 {
        end = if start + outputlen <= length { start + outputlen } else { length };
        i = start;
        while i < end {
            fprintf(
                foc2,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"ACTG\0",
                )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(foc2, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
        if column % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            fprintf(foc2, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    } else {
        end = if length - start - outputlen - 1 as ::core::ffi::c_int
            >= 0 as ::core::ffi::c_int
        {
            length - start - outputlen
        } else {
            0 as ::core::ffi::c_int
        };
        i = end;
        while i <= length - 1 as ::core::ffi::c_int - start {
            fprintf(
                foc2,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"ACTG\0",
                )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(foc2, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
        if column % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            fprintf(foc2, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn outputTightStr(
    mut fp: *mut FILE,
    mut tightStr: *mut ::core::ffi::c_char,
    mut start: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
    mut outputlen: ::core::ffi::c_int,
    mut revS: ::core::ffi::c_int,
    mut col: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = *col;
    if revS == 0 {
        end = if start + outputlen <= length { start + outputlen } else { length };
        i = start;
        while i < end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"ACTG\0",
                )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    } else {
        end = if length - start - outputlen - 1 as ::core::ffi::c_int
            >= 0 as ::core::ffi::c_int
        {
            length - start - outputlen
        } else {
            0 as ::core::ffi::c_int
        };
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"TGAC\0",
                )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i -= 1;
        }
    }
    *col = column;
}
unsafe extern "C" fn outputTightStr2(
    mut tightStr: *mut ::core::ffi::c_char,
    mut scaff: *mut ::core::ffi::c_char,
    mut start: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
    mut outputlen: ::core::ffi::c_int,
    mut revS: ::core::ffi::c_int,
    mut col: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = *col;
    let mut a: ::core::ffi::c_char = 0;
    if revS == 0 {
        end = if start + outputlen <= length { start + outputlen } else { length };
        i = start;
        while i < end {
            a = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"ACTG\0",
            )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize];
            let fresh13 = column;
            column = column + 1;
            *scaff.offset(fresh13 as isize) = a;
            i += 1;
        }
    } else {
        end = if length - start - outputlen - 1 as ::core::ffi::c_int
            >= 0 as ::core::ffi::c_int
        {
            length - start - outputlen
        } else {
            0 as ::core::ffi::c_int
        };
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= end {
            a = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"TGAC\0",
            )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize];
            let fresh14 = column;
            column = column + 1;
            *scaff.offset(fresh14 as isize) = a;
            i -= 1;
        }
    }
    *col = column;
}
unsafe extern "C" fn outputTightStrLowerCase2Visual(
    mut foc2: *mut FILE,
    mut gapNum_0: ::core::ffi::c_int,
    mut tightStr: *mut ::core::ffi::c_char,
    mut start: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
    mut outputlen: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    end = if start + outputlen <= length { start + outputlen } else { length };
    fprintf(foc2, b">%d-0\n\0" as *const u8 as *const ::core::ffi::c_char, gapNum_0);
    i = start;
    while i < end {
        fprintf(
            foc2,
            b"%c\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"actg\0",
            )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int,
        );
        column += 1;
        if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            fprintf(foc2, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i += 1;
    }
    if column % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        fprintf(foc2, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
unsafe extern "C" fn outputTightStrLowerCase(
    mut fp: *mut FILE,
    mut tightStr: *mut ::core::ffi::c_char,
    mut start: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
    mut outputlen: ::core::ffi::c_int,
    mut revS: ::core::ffi::c_int,
    mut col: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = *col;
    if revS == 0 {
        end = if start + outputlen <= length { start + outputlen } else { length };
        i = start;
        while i < end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"actg\0",
                )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    } else {
        end = if length - start - outputlen - 1 as ::core::ffi::c_int
            >= 0 as ::core::ffi::c_int
        {
            length - start - outputlen
        } else {
            0 as ::core::ffi::c_int
        };
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<
                    [u8; 5],
                    [::core::ffi::c_char; 5],
                >(
                    *b"tgac\0",
                )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i -= 1;
        }
    }
    *col = column;
}
unsafe extern "C" fn outputTightStrLowerCase2(
    mut tightStr: *mut ::core::ffi::c_char,
    mut scaff: *mut ::core::ffi::c_char,
    mut start: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
    mut outputlen: ::core::ffi::c_int,
    mut revS: ::core::ffi::c_int,
    mut col: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = *col;
    let mut a: ::core::ffi::c_char = 0;
    if revS == 0 {
        end = if start + outputlen <= length { start + outputlen } else { length };
        i = start;
        while i < end {
            a = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"actg\0",
            )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize];
            let fresh11 = column;
            column = column + 1;
            *scaff.offset(fresh11 as isize) = a;
            i += 1;
        }
    } else {
        end = if length - start - outputlen - 1 as ::core::ffi::c_int
            >= 0 as ::core::ffi::c_int
        {
            length - start - outputlen
        } else {
            0 as ::core::ffi::c_int
        };
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= end {
            a = ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"tgac\0",
            )[getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize];
            let fresh12 = column;
            column = column + 1;
            *scaff.offset(fresh12 as isize) = a;
            i -= 1;
        }
    }
    *col = column;
}
unsafe extern "C" fn outputNs(
    mut fp: *mut FILE,
    mut gapN: ::core::ffi::c_int,
    mut col: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = *col;
    i = 0 as ::core::ffi::c_int;
    while i < gapN {
        fprintf(fp, b"N\0" as *const u8 as *const ::core::ffi::c_char);
        column += 1;
        if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i += 1;
    }
    *col = column;
}
unsafe extern "C" fn outputNs2(
    mut scaff: *mut ::core::ffi::c_char,
    mut gapN: ::core::ffi::c_int,
    mut col: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = *col;
    i = 0 as ::core::ffi::c_int;
    while i < gapN {
        *scaff.offset(column as isize) = 'N' as i32 as ::core::ffi::c_char;
        column += 1;
        i += 1;
    }
    *col = column;
}
unsafe extern "C" fn output1gap(
    mut fo: *mut FILE,
    mut scafIndex: ::core::ffi::c_int,
    mut prevCtg: *mut CTGinSCAF,
    mut actg: *mut CTGinSCAF,
    mut gapSeqArray: *mut DARRAY,
) {
    let mut ctg1: ::core::ffi::c_uint = 0;
    let mut bal_ctg1: ::core::ffi::c_uint = 0;
    let mut length1: ::core::ffi::c_uint = 0;
    let mut start1: ::core::ffi::c_int = 0;
    let mut outputlen1: ::core::ffi::c_int = 0;
    let mut ctg2: ::core::ffi::c_uint = 0;
    let mut bal_ctg2: ::core::ffi::c_uint = 0;
    let mut length2: ::core::ffi::c_uint = 0;
    let mut start2: ::core::ffi::c_int = 0;
    let mut outputlen2: ::core::ffi::c_int = 0;
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut column: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    ctg1 = (*prevCtg).ctgID;
    bal_ctg1 = getTwinCtg(ctg1);
    start1 = (*prevCtg).cutHead() as ::core::ffi::c_int;
    length1 = (*contig_array.offset(ctg1 as isize))
        .length
        .wrapping_add(overlaplen as ::core::ffi::c_uint);
    if length1
        .wrapping_sub((*prevCtg).cutTail())
        .wrapping_sub(start1 as ::core::ffi::c_uint) > CTGappend as ::core::ffi::c_uint
    {
        outputlen1 = CTGappend;
        start1 = length1
            .wrapping_sub((*prevCtg).cutTail())
            .wrapping_sub(outputlen1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    } else {
        outputlen1 = length1
            .wrapping_sub((*prevCtg).cutTail())
            .wrapping_sub(start1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    }
    ctg2 = (*actg).ctgID;
    bal_ctg2 = getTwinCtg(ctg2);
    start2 = (*actg).cutHead() as ::core::ffi::c_int;
    length2 = (*contig_array.offset(ctg2 as isize))
        .length
        .wrapping_add(overlaplen as ::core::ffi::c_uint);
    if length2
        .wrapping_sub((*actg).cutTail())
        .wrapping_sub(start2 as ::core::ffi::c_uint) > CTGappend as ::core::ffi::c_uint
    {
        outputlen2 = CTGappend;
    } else {
        outputlen2 = length2
            .wrapping_sub((*actg).cutTail())
            .wrapping_sub(start2 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    }
    if isLargerThanTwin(ctg1) != 0 {
        fprintf(
            fo,
            b">S%d_C%d_L%d_G%d\0" as *const u8 as *const ::core::ffi::c_char,
            scafIndex,
            *index_array.offset(bal_ctg1 as isize),
            outputlen1,
            (*prevCtg).gapSeqLen() as ::core::ffi::c_int,
        );
    } else {
        fprintf(
            fo,
            b">S%d_C%d_L%d_G%d\0" as *const u8 as *const ::core::ffi::c_char,
            scafIndex,
            *index_array.offset(ctg1 as isize),
            outputlen1,
            (*prevCtg).gapSeqLen() as ::core::ffi::c_int,
        );
    }
    if isLargerThanTwin(ctg2) != 0 {
        fprintf(
            fo,
            b"_C%d_L%d\t\0" as *const u8 as *const ::core::ffi::c_char,
            *index_array.offset(bal_ctg2 as isize),
            outputlen2,
        );
    } else {
        fprintf(
            fo,
            b"_C%d_L%d\t\0" as *const u8 as *const ::core::ffi::c_char,
            *index_array.offset(ctg2 as isize),
            outputlen2,
        );
    }
    fprintf(fo, b"%d\n\0" as *const u8 as *const ::core::ffi::c_char, start2);
    if !(*contig_array.offset(ctg1 as isize)).seq.is_null() {
        outputTightStr(
            fo,
            (*contig_array.offset(ctg1 as isize)).seq,
            start1,
            length1 as ::core::ffi::c_int,
            outputlen1,
            0 as ::core::ffi::c_int,
            &raw mut column,
        );
    } else if !(*contig_array.offset(bal_ctg1 as isize)).seq.is_null() {
        outputTightStr(
            fo,
            (*contig_array.offset(bal_ctg1 as isize)).seq,
            start1,
            length1 as ::core::ffi::c_int,
            outputlen1,
            1 as ::core::ffi::c_int,
            &raw mut column,
        );
    }
    pt = darrayPut(gapSeqArray, (*prevCtg).gapSeqOffset as ::core::ffi::c_longlong)
        as *mut ::core::ffi::c_char;
    outputTightStrLowerCase(
        fo,
        pt,
        0 as ::core::ffi::c_int,
        (*prevCtg).gapSeqLen() as ::core::ffi::c_int,
        (*prevCtg).gapSeqLen() as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        &raw mut column,
    );
    if !(*contig_array.offset(ctg2 as isize)).seq.is_null() {
        outputTightStr(
            fo,
            (*contig_array.offset(ctg2 as isize)).seq,
            start2,
            length2 as ::core::ffi::c_int,
            outputlen2,
            0 as ::core::ffi::c_int,
            &raw mut column,
        );
    } else if !(*contig_array.offset(bal_ctg2 as isize)).seq.is_null() {
        outputTightStr(
            fo,
            (*contig_array.offset(bal_ctg2 as isize)).seq,
            start2,
            length2 as ::core::ffi::c_int,
            outputlen2,
            1 as ::core::ffi::c_int,
            &raw mut column,
        );
    }
    if column % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
unsafe extern "C" fn outputGapSeq(
    mut fo: *mut FILE,
    mut index: ::core::ffi::c_int,
    mut ctgsStack: *mut STACK,
    mut gapSeqArray: *mut DARRAY,
) {
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut prevCtg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    stackRecover(ctgsStack);
    loop {
        actg = stackPop(ctgsStack) as *mut CTGinSCAF;
        if actg.is_null() {
            break;
        }
        if !prevCtg.is_null()
            && (*prevCtg).gapSeqLen() as ::core::ffi::c_int > 0 as ::core::ffi::c_int
        {
            output1gap(fo, index, prevCtg, actg, gapSeqArray);
        }
        prevCtg = actg;
    };
}
unsafe extern "C" fn outputScafSeq(
    mut fo: *mut FILE,
    mut foc: *mut FILE,
    mut foc2: *mut FILE,
    mut fo3: *mut FILE,
    mut index: ::core::ffi::c_int,
    mut ctgsStack: *mut STACK,
    mut gapSeqArray: *mut DARRAY,
) {
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut prevCtg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut ctg_out: ::core::ffi::c_uint = 0;
    let mut length: ::core::ffi::c_uint = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut outputlen: ::core::ffi::c_int = 0;
    let mut gapN: ::core::ffi::c_int = 0;
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut column: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cvgSum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut lenSum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut lu_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut lu_end: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ctg_start_pos: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut strand: ::core::ffi::c_char = 0;
    let mut pos_start: *mut ::core::ffi::c_uint = ::core::ptr::null_mut();
    let mut pos_end: *mut ::core::ffi::c_uint = ::core::ptr::null_mut();
    let mut index_contig: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut orien_array: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if visual != 0 {
        pos_start = ckalloc((1000000 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>()) as ::core::ffi::c_ulonglong) as *mut ::core::ffi::c_uint;
        pos_end = ckalloc((1000000 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>()) as ::core::ffi::c_ulonglong) as *mut ::core::ffi::c_uint;
        index_contig = ckalloc((1000000 as usize).wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>()) as ::core::ffi::c_ulonglong) as *mut *mut ::core::ffi::c_char;
        i = 0 as ::core::ffi::c_int;
        while i < 1000000 as ::core::ffi::c_int {
            let ref mut fresh8 = *index_contig.offset(i as isize);
            *fresh8 = ckalloc((20 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>()) as ::core::ffi::c_ulonglong) as *mut ::core::ffi::c_char;
            i += 1;
        }
        orien_array = ckalloc((1000000 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>()) as ::core::ffi::c_ulonglong) as *mut ::core::ffi::c_char;
    }
    stackRecover(ctgsStack);
    loop {
        actg = stackPop(ctgsStack) as *mut CTGinSCAF;
        if actg.is_null() {
            break;
        }
        if !((*contig_array.offset((*actg).ctgID as isize)).cvg as ::core::ffi::c_int
            > 0 as ::core::ffi::c_int)
        {
            continue;
        }
        lenSum = (lenSum as ::core::ffi::c_uint)
            .wrapping_add((*contig_array.offset((*actg).ctgID as isize)).length)
            as ::core::ffi::c_int as ::core::ffi::c_int;
        cvgSum
            += (*contig_array.offset((*actg).ctgID as isize))
                .length
                .wrapping_mul(
                    (*contig_array.offset((*actg).ctgID as isize)).cvg
                        as ::core::ffi::c_uint,
                ) as ::core::ffi::c_longlong;
    }
    if lenSum > 0 as ::core::ffi::c_int {
        fprintf(
            fo,
            b">scaffold%d %4.1f\n\0" as *const u8 as *const ::core::ffi::c_char,
            index,
            cvgSum as ::core::ffi::c_double / lenSum as ::core::ffi::c_double,
        );
    } else {
        fprintf(
            fo,
            b">scaffold%d 0.0\n\0" as *const u8 as *const ::core::ffi::c_char,
            index,
        );
    }
    fprintf(foc, b">scaffold%d\n\0" as *const u8 as *const ::core::ffi::c_char, index);
    stackRecover(ctgsStack);
    loop {
        actg = stackPop(ctgsStack) as *mut CTGinSCAF;
        if actg.is_null() {
            break;
        }
        ctg = (*actg).ctgID;
        bal_ctg = getTwinCtg(ctg);
        length = (*contig_array.offset(ctg as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint);
        if !prevCtg.is_null() && (*actg).scaftig_start() as ::core::ffi::c_int != 0 {
            gapN = (((*actg).start - (*prevCtg).start) as ::core::ffi::c_uint)
                .wrapping_sub((*contig_array.offset((*prevCtg).ctgID as isize)).length)
                as ::core::ffi::c_int;
            gapN = if gapN > 0 as ::core::ffi::c_int {
                gapN
            } else {
                1 as ::core::ffi::c_int
            };
            outputNs(fo, gapN, &raw mut column);
            ctg_start_pos = ctg_start_pos.wrapping_add(gapN as ::core::ffi::c_uint);
            Ncounter += 1;
        }
        if prevCtg.is_null() {
            start = 0 as ::core::ffi::c_int;
        } else {
            start = (*actg).cutHead() as ::core::ffi::c_int;
        }
        outputlen = length
            .wrapping_sub(start as ::core::ffi::c_uint)
            .wrapping_sub((*actg).cutTail()) as ::core::ffi::c_int;
        if !(*contig_array.offset(ctg as isize)).seq.is_null() {
            outputTightStr(
                fo,
                (*contig_array.offset(ctg as isize)).seq,
                start,
                length as ::core::ffi::c_int,
                outputlen,
                0 as ::core::ffi::c_int,
                &raw mut column,
            );
            lu_end = (if (start + outputlen) as ::core::ffi::c_uint > length {
                length
            } else {
                (start + outputlen) as ::core::ffi::c_uint
            }) as ::core::ffi::c_int;
            lu_len = lu_end - start;
            strand = '+' as i32 as ::core::ffi::c_char;
            fprintf(
                foc,
                b"%d\t\0" as *const u8 as *const ::core::ffi::c_char,
                *index_array.offset(ctg as isize),
            );
        } else if !(*contig_array.offset(bal_ctg as isize)).seq.is_null() {
            outputTightStr(
                fo,
                (*contig_array.offset(bal_ctg as isize)).seq,
                start,
                length as ::core::ffi::c_int,
                outputlen,
                1 as ::core::ffi::c_int,
                &raw mut column,
            );
            lu_end = (if length
                .wrapping_sub(start as ::core::ffi::c_uint)
                .wrapping_sub(outputlen as ::core::ffi::c_uint)
                .wrapping_sub(1 as ::core::ffi::c_uint) >= 0 as ::core::ffi::c_uint
            {
                length
                    .wrapping_sub(start as ::core::ffi::c_uint)
                    .wrapping_sub(outputlen as ::core::ffi::c_uint)
            } else {
                0 as ::core::ffi::c_uint
            }) as ::core::ffi::c_int;
            lu_len = length
                .wrapping_sub(start as ::core::ffi::c_uint)
                .wrapping_sub(lu_end as ::core::ffi::c_uint) as ::core::ffi::c_int;
            strand = '-' as i32 as ::core::ffi::c_char;
            fprintf(
                foc,
                b"%d\t\0" as *const u8 as *const ::core::ffi::c_char,
                *index_array.offset(bal_ctg as isize),
            );
        }
        fprintf(
            foc,
            b"%u\t%c\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            ctg_start_pos,
            strand as ::core::ffi::c_int,
            lu_len,
        );
        ctg_start_pos = ctg_start_pos.wrapping_add(lu_len as ::core::ffi::c_uint);
        if ((*actg).gapSeqLen() as ::core::ffi::c_int) < 1 as ::core::ffi::c_int {
            prevCtg = actg;
        } else {
            pt = darrayPut(gapSeqArray, (*actg).gapSeqOffset as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_char;
            outputTightStrLowerCase(
                fo,
                pt,
                0 as ::core::ffi::c_int,
                (*actg).gapSeqLen() as ::core::ffi::c_int,
                (*actg).gapSeqLen() as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                &raw mut column,
            );
            ctg_start_pos = ctg_start_pos.wrapping_add((*actg).gapSeqLen());
            prevCtg = actg;
        }
    }
    if column % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if visual != 0 {
        scaffBuffer = ckalloc(
            (ctg_start_pos.wrapping_add(5 as ::core::ffi::c_uint) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        prevCtg = ::core::ptr::null_mut::<CTGinSCAF>();
        column = 0 as ::core::ffi::c_int;
        ctg_start_pos = 0 as ::core::ffi::c_uint;
        lenSum = 0 as ::core::ffi::c_int;
        stackRecover(ctgsStack);
        loop {
            actg = stackPop(ctgsStack) as *mut CTGinSCAF;
            if actg.is_null() {
                break;
            }
            ctg = (*actg).ctgID;
            bal_ctg = getTwinCtg(ctg);
            length = (*contig_array.offset(ctg as isize))
                .length
                .wrapping_add(overlaplen as ::core::ffi::c_uint);
            if !prevCtg.is_null() && (*actg).scaftig_start() as ::core::ffi::c_int != 0 {
                gapN = (((*actg).start - (*prevCtg).start) as ::core::ffi::c_uint)
                    .wrapping_sub(
                        (*contig_array.offset((*prevCtg).ctgID as isize)).length,
                    ) as ::core::ffi::c_int;
                gapN = if gapN > 0 as ::core::ffi::c_int {
                    gapN
                } else {
                    1 as ::core::ffi::c_int
                };
                outputNs2(scaffBuffer, gapN, &raw mut column);
                ctg_start_pos = ctg_start_pos.wrapping_add(gapN as ::core::ffi::c_uint);
            }
            if prevCtg.is_null() {
                start = 0 as ::core::ffi::c_int;
            } else {
                start = (*actg).cutHead() as ::core::ffi::c_int;
            }
            outputlen = length
                .wrapping_sub(start as ::core::ffi::c_uint)
                .wrapping_sub((*actg).cutTail()) as ::core::ffi::c_int;
            if !(*contig_array.offset(ctg as isize)).seq.is_null() {
                let ref mut fresh9 = *contig_index_array
                    .offset(*index_array.offset(ctg as isize) as isize);
                *fresh9 += 1;
                t = *fresh9;
                outputTightStr2(
                    (*contig_array.offset(ctg as isize)).seq,
                    scaffBuffer,
                    start,
                    length as ::core::ffi::c_int,
                    outputlen,
                    0 as ::core::ffi::c_int,
                    &raw mut column,
                );
                lu_end = (if (start + outputlen) as ::core::ffi::c_uint > length {
                    length
                } else {
                    (start + outputlen) as ::core::ffi::c_uint
                }) as ::core::ffi::c_int;
                lu_len = lu_end - start;
                strand = '+' as i32 as ::core::ffi::c_char;
                lenSum += 1;
                if ctg_start_pos.wrapping_sub(start as ::core::ffi::c_uint)
                    >= 0 as ::core::ffi::c_uint
                {
                    *pos_start.offset(lenSum as isize) = ctg_start_pos
                        .wrapping_sub(start as ::core::ffi::c_uint);
                    *pos_end.offset(lenSum as isize) = ctg_start_pos
                        .wrapping_add(length)
                        .wrapping_sub(start as ::core::ffi::c_uint);
                    *orien_array.offset(lenSum as isize) = '+' as i32
                        as ::core::ffi::c_char;
                    if t == 1 as ::core::ffi::c_int {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(ctg as isize),
                        );
                    } else {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u-%d\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(ctg as isize),
                            t - 1 as ::core::ffi::c_int,
                        );
                    }
                    fprintf(
                        fo3,
                        b"{AFG\nacc:%s\nclr:0,%d\n}\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *index_contig.offset(lenSum as isize),
                        length,
                    );
                    outputTightStr2Visual(
                        foc2,
                        ctg as ::core::ffi::c_int,
                        contig_index_array
                            .offset(*index_array.offset(ctg as isize) as isize)
                            as *mut ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                        length as ::core::ffi::c_int,
                        length as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                } else {
                    *pos_start.offset(lenSum as isize) = 0 as ::core::ffi::c_uint;
                    *pos_end.offset(lenSum as isize) = ctg_start_pos
                        .wrapping_add(length)
                        .wrapping_sub(start as ::core::ffi::c_uint);
                    *orien_array.offset(lenSum as isize) = '+' as i32
                        as ::core::ffi::c_char;
                    if t == 1 as ::core::ffi::c_int {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(ctg as isize),
                        );
                    } else {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u-%d\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(ctg as isize),
                            t - 1 as ::core::ffi::c_int,
                        );
                    }
                    fprintf(
                        fo3,
                        b"{AFG\nacc:%s\nclr:0,%d\n}\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *index_contig.offset(lenSum as isize),
                        length,
                    );
                    outputTightStr2Visual(
                        foc2,
                        ctg as ::core::ffi::c_int,
                        contig_index_array
                            .offset(*index_array.offset(ctg as isize) as isize)
                            as *mut ::core::ffi::c_int,
                        (start as ::core::ffi::c_uint).wrapping_sub(ctg_start_pos)
                            as ::core::ffi::c_int,
                        length as ::core::ffi::c_int,
                        length
                            .wrapping_sub(start as ::core::ffi::c_uint)
                            .wrapping_add(ctg_start_pos) as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
            } else if !(*contig_array.offset(bal_ctg as isize)).seq.is_null() {
                let ref mut fresh10 = *contig_index_array
                    .offset(*index_array.offset(bal_ctg as isize) as isize);
                *fresh10 += 1;
                t = *fresh10;
                outputTightStr2(
                    (*contig_array.offset(bal_ctg as isize)).seq,
                    scaffBuffer,
                    start,
                    length as ::core::ffi::c_int,
                    outputlen,
                    1 as ::core::ffi::c_int,
                    &raw mut column,
                );
                lu_end = (if length
                    .wrapping_sub(start as ::core::ffi::c_uint)
                    .wrapping_sub(outputlen as ::core::ffi::c_uint)
                    .wrapping_sub(1 as ::core::ffi::c_uint) >= 0 as ::core::ffi::c_uint
                {
                    length
                        .wrapping_sub(start as ::core::ffi::c_uint)
                        .wrapping_sub(outputlen as ::core::ffi::c_uint)
                } else {
                    0 as ::core::ffi::c_uint
                }) as ::core::ffi::c_int;
                lu_len = length
                    .wrapping_sub(start as ::core::ffi::c_uint)
                    .wrapping_sub(lu_end as ::core::ffi::c_uint) as ::core::ffi::c_int;
                strand = '-' as i32 as ::core::ffi::c_char;
                lenSum += 1;
                if ctg_start_pos.wrapping_sub(start as ::core::ffi::c_uint)
                    >= 0 as ::core::ffi::c_uint
                {
                    *pos_start.offset(lenSum as isize) = ctg_start_pos
                        .wrapping_sub(start as ::core::ffi::c_uint);
                    *pos_end.offset(lenSum as isize) = ctg_start_pos
                        .wrapping_add(length)
                        .wrapping_sub(start as ::core::ffi::c_uint);
                    *orien_array.offset(lenSum as isize) = '-' as i32
                        as ::core::ffi::c_char;
                    if t == 1 as ::core::ffi::c_int {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(bal_ctg as isize),
                        );
                    } else {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u-%d\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(bal_ctg as isize),
                            t - 1 as ::core::ffi::c_int,
                        );
                    }
                    fprintf(
                        fo3,
                        b"{AFG\nacc:%s\nclr:0,%d\n}\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *index_contig.offset(lenSum as isize),
                        length,
                    );
                    outputTightStr2Visual(
                        foc2,
                        bal_ctg as ::core::ffi::c_int,
                        contig_index_array
                            .offset(*index_array.offset(bal_ctg as isize) as isize)
                            as *mut ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                        length as ::core::ffi::c_int,
                        length as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                    );
                } else {
                    *pos_start.offset(lenSum as isize) = ctg_start_pos;
                    *pos_end.offset(lenSum as isize) = ctg_start_pos
                        .wrapping_add(lu_len as ::core::ffi::c_uint);
                    *orien_array.offset(lenSum as isize) = '-' as i32
                        as ::core::ffi::c_char;
                    if t == 1 as ::core::ffi::c_int {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(bal_ctg as isize),
                        );
                    } else {
                        sprintf(
                            *index_contig.offset(lenSum as isize),
                            b"%u-%d\0" as *const u8 as *const ::core::ffi::c_char,
                            *index_array.offset(bal_ctg as isize),
                            t - 1 as ::core::ffi::c_int,
                        );
                    }
                    fprintf(
                        fo3,
                        b"{AFG\nacc:%s\nclr:0,%d\n}\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *index_contig.offset(lenSum as isize),
                        length,
                    );
                    outputTightStr2Visual(
                        foc2,
                        bal_ctg as ::core::ffi::c_int,
                        contig_index_array
                            .offset(*index_array.offset(bal_ctg as isize) as isize)
                            as *mut ::core::ffi::c_int,
                        start,
                        length as ::core::ffi::c_int,
                        outputlen,
                        1 as ::core::ffi::c_int,
                    );
                }
            }
            ctg_start_pos = ctg_start_pos.wrapping_add(lu_len as ::core::ffi::c_uint);
            if ((*actg).gapSeqLen() as ::core::ffi::c_int) < 1 as ::core::ffi::c_int {
                prevCtg = actg;
            } else {
                pt = darrayPut(
                    gapSeqArray,
                    (*actg).gapSeqOffset as ::core::ffi::c_longlong,
                ) as *mut ::core::ffi::c_char;
                outputTightStrLowerCase2(
                    pt,
                    scaffBuffer,
                    0 as ::core::ffi::c_int,
                    (*actg).gapSeqLen() as ::core::ffi::c_int,
                    (*actg).gapSeqLen() as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    &raw mut column,
                );
                outputTightStrLowerCase2Visual(
                    foc2,
                    gapNum,
                    pt,
                    0 as ::core::ffi::c_int,
                    (*actg).gapSeqLen() as ::core::ffi::c_int,
                    (*actg).gapSeqLen() as ::core::ffi::c_int,
                );
                fprintf(
                    fo3,
                    b"{AFG\nacc:%d-0\nclr:0,%d\n}\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    gapNum,
                    (*actg).gapSeqLen() as ::core::ffi::c_int,
                );
                lenSum += 1;
                *pos_start.offset(lenSum as isize) = ctg_start_pos;
                *pos_end.offset(lenSum as isize) = ctg_start_pos
                    .wrapping_add((*actg).gapSeqLen());
                *orien_array.offset(lenSum as isize) = '+' as i32 as ::core::ffi::c_char;
                sprintf(
                    *index_contig.offset(lenSum as isize),
                    b"%d-0\0" as *const u8 as *const ::core::ffi::c_char,
                    gapNum,
                );
                gapNum += 1;
                ctg_start_pos = ctg_start_pos.wrapping_add((*actg).gapSeqLen());
                prevCtg = actg;
            }
        }
        scaffNum += 1;
        fprintf(
            fo3,
            b"{CCO\nacc:%d\npla:P\nlen:%u\ncns:\n\0" as *const u8
                as *const ::core::ffi::c_char,
            scaffNum,
            ctg_start_pos,
        );
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_uint) < ctg_start_pos {
            if i != 0 as ::core::ffi::c_int
                && i % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && (i as ::core::ffi::c_uint)
                    < ctg_start_pos.wrapping_sub(1 as ::core::ffi::c_uint)
            {
                fprintf(fo3, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(
                fo3,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                *scaffBuffer.offset(i as isize) as ::core::ffi::c_int,
            );
            i += 1;
        }
        fprintf(fo3, b"\n.\nqlt:\n\0" as *const u8 as *const ::core::ffi::c_char);
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_uint) < ctg_start_pos {
            if i != 0 as ::core::ffi::c_int
                && i % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && (i as ::core::ffi::c_uint)
                    < ctg_start_pos.wrapping_sub(1 as ::core::ffi::c_uint)
            {
                fprintf(fo3, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fprintf(fo3, b"D\0" as *const u8 as *const ::core::ffi::c_char);
            i += 1;
        }
        fprintf(
            fo3,
            b"\n.\nnpc:%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            lenSum,
        );
        i = 1 as ::core::ffi::c_int;
        while i <= lenSum {
            if *orien_array.offset(i as isize) as ::core::ffi::c_int == '+' as i32 {
                fprintf(
                    fo3,
                    b"{MPS\ntyp:R\nmid:%s\nsrc:\n.\npos:%u,%u\ndln:0\ndel:\n}\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    *index_contig.offset(i as isize),
                    *pos_start.offset(i as isize),
                    *pos_end.offset(i as isize),
                );
            }
            if *orien_array.offset(i as isize) as ::core::ffi::c_int == '-' as i32 {
                fprintf(
                    fo3,
                    b"{MPS\ntyp:R\nmid:%s\nsrc:\n.\npos:%u,%u\ndln:0\ndel:\n}\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    *index_contig.offset(i as isize),
                    *pos_end.offset(i as isize),
                    *pos_start.offset(i as isize),
                );
            }
            i += 1;
        }
        fprintf(fo3, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
        free(scaffBuffer as *mut ::core::ffi::c_void);
    }
    if visual != 0 {
        free(pos_start as *mut ::core::ffi::c_void);
        free(pos_end as *mut ::core::ffi::c_void);
        free(orien_array as *mut ::core::ffi::c_void);
        i = 0 as ::core::ffi::c_int;
        while i < 1000000 as ::core::ffi::c_int {
            free(*index_contig.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
        free(index_contig as *mut ::core::ffi::c_void);
    }
}
unsafe extern "C" fn check1scaf(
    mut t: ::core::ffi::c_int,
    mut thrdID: ::core::ffi::c_int,
) {
    if *flagBuf.offset(t as isize) != 0 {
        return;
    }
    let mut late: boolean = 0 as boolean;
    pthread_mutex_lock(&raw mut mutex);
    if *flagBuf.offset(t as isize) == 0 {
        *flagBuf.offset(t as isize) = 1 as boolean;
        *thrdNoBuf.offset(t as isize) = thrdID as ::core::ffi::c_uchar;
    } else {
        late = 1 as boolean;
    }
    pthread_mutex_unlock(&raw mut mutex);
    if late != 0 {
        return;
    }
    let ref mut fresh19 = *counters.offset(thrdID as isize);
    *fresh19 += 1;
    fill1scaf(
        scafCounter + t + 1 as ::core::ffi::c_int,
        *ctgStackBuffer.offset(t as isize),
        thrdID,
    );
}
unsafe extern "C" fn fill1scaf(
    mut index: ::core::ffi::c_int,
    mut ctgsStack: *mut STACK,
    mut thrdID: ::core::ffi::c_int,
) {
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut prevCtg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut rdArray: *mut READNEARBY = ::core::ptr::null_mut::<READNEARBY>();
    let mut rdArray4gap: *mut READNEARBY = ::core::ptr::null_mut::<READNEARBY>();
    let mut rd: *mut READNEARBY = ::core::ptr::null_mut::<READNEARBY>();
    let mut numRd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count: ::core::ffi::c_int = 0;
    let mut maxGLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut rdStack: *mut STACK = ::core::ptr::null_mut::<STACK>();
    loop {
        actg = stackPop(ctgsStack) as *mut CTGinSCAF;
        if actg.is_null() {
            break;
        }
        if !prevCtg.is_null() {
            maxGLen = if maxGLen < (*actg).start - (*prevCtg).end {
                (*actg).start - (*prevCtg).end
            } else {
                maxGLen
            };
        }
        ctg = (*actg).ctgID;
        bal_ctg = getTwinCtg(ctg);
        if (*actg).mask() != 0 {
            prevCtg = actg;
        } else {
            if !(*contig_array.offset(ctg as isize)).closeReads.is_null() {
                numRd += (*(*contig_array.offset(ctg as isize)).closeReads).item_c;
            } else if !(*contig_array.offset(bal_ctg as isize)).closeReads.is_null() {
                numRd += (*(*contig_array.offset(bal_ctg as isize)).closeReads).item_c;
            }
            prevCtg = actg;
        }
    }
    if numRd < 1 as ::core::ffi::c_int {
        return;
    }
    rdArray = ckalloc(
        (numRd as usize).wrapping_mul(::core::mem::size_of::<READNEARBY>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut READNEARBY;
    rdArray4gap = ckalloc(
        (numRd as usize).wrapping_mul(::core::mem::size_of::<READNEARBY>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut READNEARBY;
    let mut numRd2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    stackRecover(ctgsStack);
    loop {
        actg = stackPop(ctgsStack) as *mut CTGinSCAF;
        if actg.is_null() {
            break;
        }
        ctg = (*actg).ctgID;
        bal_ctg = getTwinCtg(ctg);
        if (*actg).mask() != 0 {
            continue;
        }
        if !(*contig_array.offset(ctg as isize)).closeReads.is_null() {
            rdStack = (*contig_array.offset(ctg as isize)).closeReads;
        } else {
            if (*contig_array.offset(bal_ctg as isize)).closeReads.is_null() {
                continue;
            }
            rdStack = (*contig_array.offset(bal_ctg as isize)).closeReads;
        }
        stackBackup(rdStack);
        loop {
            rd = stackPop(rdStack) as *mut READNEARBY;
            if rd.is_null() {
                break;
            }
            (*rdArray.offset(numRd2 as isize)).len = (*rd).len;
            (*rdArray.offset(numRd2 as isize)).seqStarter = (*rd).seqStarter;
            if isSmallerThanTwin(ctg) != 0 {
                let fresh20 = numRd2;
                numRd2 = numRd2 + 1;
                (*rdArray.offset(fresh20 as isize)).dis = (*actg).start - overlaplen
                    + (*rd).dis;
            } else {
                let fresh21 = numRd2;
                numRd2 = numRd2 + 1;
                (*rdArray.offset(fresh21 as isize)).dis = (((*actg).start - overlaplen)
                    as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(ctg as isize)).length)
                    .wrapping_sub((*rd).len as ::core::ffi::c_uint)
                    .wrapping_sub((*rd).dis as ::core::ffi::c_uint)
                    as ::core::ffi::c_int;
            }
        }
        stackRecover(rdStack);
    }
    if numRd2 != numRd {
        fprintf(
            __stderrp,
            b"##reads numbers doesn't match, %d vs %d when scaffold %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            numRd,
            numRd2,
            index,
        );
    }
    qsort(
        rdArray as *mut ::core::ffi::c_void,
        numRd as size_t,
        ::core::mem::size_of::<READNEARBY>() as size_t,
        Some(
            cmp_reads
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    let mut gapStart: ::core::ffi::c_int = 0;
    let mut gapEnd: ::core::ffi::c_int = 0;
    let mut numIn: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag: boolean = 0;
    let mut buffer_size: ::core::ffi::c_int = if maxReadLen > 100 as ::core::ffi::c_int {
        maxReadLen
    } else {
        100 as ::core::ffi::c_int
    };
    let mut maxGSLen: ::core::ffi::c_int = if maxGLen + GLDiff < 10 as ::core::ffi::c_int
    {
        10 as ::core::ffi::c_int
    } else {
        maxGLen + GLDiff
    };
    let mut seqGap: *mut ::core::ffi::c_char = ckalloc(
        (maxGSLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    let mut kmerCtg1: *mut Kmer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    let mut kmerCtg2: *mut Kmer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    let mut seqCtg1: *mut ::core::ffi::c_char = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    let mut seqCtg2: *mut ::core::ffi::c_char = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    prevCtg = ::core::ptr::null_mut::<CTGinSCAF>();
    stackRecover(ctgsStack);
    loop {
        actg = stackPop(ctgsStack) as *mut CTGinSCAF;
        if actg.is_null() {
            break;
        }
        if prevCtg.is_null() || (*actg).scaftig_start() == 0 {
            prevCtg = actg;
        } else {
            gapStart = (*prevCtg).end - 100 as ::core::ffi::c_int;
            gapEnd = (*actg).start - overlaplen + 100 as ::core::ffi::c_int;
            cutRdArray(rdArray, gapStart, gapEnd, &raw mut count, numRd, rdArray4gap);
            numIn += count;
            let mut overlap: ::core::ffi::c_int = 0;
            overlap = overlaplen;
            while overlap > 14 as ::core::ffi::c_int {
                flag = localGraph(
                    rdArray4gap,
                    count,
                    prevCtg,
                    actg,
                    overlaplen,
                    kmerCtg1,
                    kmerCtg2,
                    overlap,
                    *darrayBuf.offset(thrdID as isize),
                    seqCtg1,
                    seqCtg2,
                    seqGap,
                ) as boolean;
                if flag as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                    break;
                }
                overlap -= 2 as ::core::ffi::c_int;
            }
            prevCtg = actg;
        }
    }
    free(seqGap as *mut ::core::ffi::c_void);
    free(kmerCtg1 as *mut ::core::ffi::c_void);
    free(kmerCtg2 as *mut ::core::ffi::c_void);
    free(seqCtg1 as *mut ::core::ffi::c_void);
    free(seqCtg2 as *mut ::core::ffi::c_void);
    free(rdArray as *mut ::core::ffi::c_void);
    free(rdArray4gap as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn reverseStack(mut dStack: *mut STACK, mut sStack: *mut STACK) {
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut ctgPt: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    emptyStack(dStack);
    loop {
        actg = stackPop(sStack) as *mut CTGinSCAF;
        if actg.is_null() {
            break;
        }
        ctgPt = stackPush(dStack) as *mut CTGinSCAF;
        (*ctgPt).ctgID = (*actg).ctgID;
        (*ctgPt).start = (*actg).start;
        (*ctgPt).end = (*actg).end;
        (*ctgPt).set_scaftig_start((*actg).scaftig_start() as ::core::ffi::c_uint);
        (*ctgPt).set_mask((*actg).mask() as ::core::ffi::c_uint);
        (*ctgPt).set_cutHead((*actg).cutHead() as ::core::ffi::c_uint);
        (*ctgPt).set_cutTail((*actg).cutTail() as ::core::ffi::c_uint);
        (*ctgPt).set_gapSeqLen((*actg).gapSeqLen() as ::core::ffi::c_uint);
        (*ctgPt).gapSeqOffset = (*actg).gapSeqOffset;
    }
    stackBackup(dStack);
}
unsafe extern "C" fn maxKmer() -> Kmer {
    let mut word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    word.low2 = 0 as ::core::ffi::c_ulonglong;
    word.high2 = word.low2;
    word.low1 = word.high2;
    word.high1 = word.low1;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < overlaplen {
        word = KmerLeftBitMoveBy2(word);
        word.low2 |= 0x3 as ::core::ffi::c_ulonglong;
        i += 1;
    }
    return word;
}
unsafe extern "C" fn initStackBuf(
    mut ctgStackBuffer_0: *mut *mut STACK,
    mut scafBufSize_0: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < scafBufSize_0 {
        *flagBuf.offset(i as isize) = 1 as boolean;
        let ref mut fresh23 = *ctgStackBuffer_0.offset(i as isize);
        *fresh23 = createStack(
            100 as ::core::ffi::c_int,
            ::core::mem::size_of::<CTGinSCAF>() as size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn freeStackBuf(
    mut ctgStackBuffer_0: *mut *mut STACK,
    mut scafBufSize_0: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < scafBufSize_0 {
        freeStack(*ctgStackBuffer_0.offset(i as isize));
        i += 1;
    }
}
unsafe extern "C" fn threadRoutine(mut para: *mut ::core::ffi::c_void) {
    let mut prm: *mut PARAMETER = ::core::ptr::null_mut::<PARAMETER>();
    let mut i: ::core::ffi::c_int = 0;
    prm = para as *mut PARAMETER;
    loop {
        if atomic_load_acquire((*prm).selfSignal)
            as ::core::ffi::c_int == 1 as ::core::ffi::c_int
        {
            emptyDarray(*darrayBuf.offset((*prm).threadID as isize));
            i = 0 as ::core::ffi::c_int;
            while i < scafInBuf {
                check1scaf(i, (*prm).threadID as ::core::ffi::c_int);
                i += 1;
            }
            atomic_store_release(
                (*prm).selfSignal,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            );
        } else if atomic_load_acquire((*prm).selfSignal)
            as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        {
            atomic_store_release(
                (*prm).selfSignal,
                0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            );
            break;
        }
        usleep(1 as useconds_t);
    };
}
unsafe extern "C" fn creatThrds(mut threads: *mut pthread_t, mut paras: *mut PARAMETER) {
    let mut i: ::core::ffi::c_uchar = 0;
    let mut temp: ::core::ffi::c_int = 0;
    let mut attr: pthread_attr_t = ::core::mem::zeroed();
    pthread_attr_init(&raw mut attr);
    pthread_attr_setstacksize(&raw mut attr, 64 * 1024 * 1024);
    i = 0 as ::core::ffi::c_uchar;
    while (i as ::core::ffi::c_int) < thrd_num {
        temp = pthread_create(
            threads.offset(i as isize) as *mut pthread_t,
            &raw const attr,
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
    pthread_attr_destroy(&raw mut attr);
    fprintf(
        __stderrp,
        b"%d thread(s) initialized.\n\0" as *const u8 as *const ::core::ffi::c_char,
        thrd_num,
    );
}
unsafe extern "C" fn sendWorkSignal(
    mut SIG: ::core::ffi::c_uchar,
    mut thrdSignals: *mut ::core::ffi::c_uchar,
) {
    let mut t: ::core::ffi::c_int = 0;
    t = 0 as ::core::ffi::c_int;
    while t < thrd_num {
        atomic_store_release(
            thrdSignals.offset((t + 1 as ::core::ffi::c_int) as isize)
                as *mut ::core::ffi::c_uchar,
            SIG,
        );
        t += 1;
    }
    loop {
        usleep(10 as useconds_t);
        t = 0 as ::core::ffi::c_int;
        while t < thrd_num {
            if atomic_load_acquire(
                thrdSignals.offset((t + 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_uchar,
            ) != 0
            {
                break;
            }
            t += 1;
        }
        if t == thrd_num {
            break;
        }
    };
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
unsafe extern "C" fn outputSeqs(
    mut fo: *mut FILE,
    mut foc: *mut FILE,
    mut foc2: *mut FILE,
    mut fo2: *mut FILE,
    mut fo3: *mut FILE,
    mut scafInBuf_0: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut thrdID: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < scafInBuf_0 {
        thrdID = *thrdNoBuf.offset(i as isize) as ::core::ffi::c_int;
        outputScafSeq(
            fo,
            foc,
            foc2,
            fo3,
            scafCounter + i + 1 as ::core::ffi::c_int,
            *ctgStackBuffer.offset(i as isize),
            *darrayBuf.offset(thrdID as isize),
        );
        outputGapSeq(
            fo2,
            scafCounter + i + 1 as ::core::ffi::c_int,
            *ctgStackBuffer.offset(i as isize),
            *darrayBuf.offset(thrdID as isize),
        );
        i += 1;
    }
}
unsafe extern "C" fn MaskContig(mut ctg: ::core::ffi::c_uint) {
    let ref mut fresh17 = *contig_array.offset(ctg as isize);
    (*fresh17).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh18 = *contig_array.offset(getTwinCtg(ctg) as isize);
    (*fresh18).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
}
unsafe extern "C" fn MarkCtgOccu(mut ctg: ::core::ffi::c_uint) {
    let ref mut fresh15 = *contig_array.offset(ctg as isize);
    (*fresh15).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh16 = *contig_array.offset(getTwinCtg(ctg) as isize);
    (*fresh16).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
    let ref mut fresh6 = *contig_array.offset(ctg as isize);
    (*fresh6).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh7 = *contig_array.offset(bal_ctg as isize);
    (*fresh7).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    if len % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
#[no_mangle]
pub unsafe extern "C" fn prlReadsCloseGap(mut graphfile: *mut ::core::ffi::c_char) {
    thrd_num = 1 as ::core::ffi::c_int;
    if fillGap != 0 {
        let mut flag: boolean = 0;
        fprintf(
            __stderrp,
            b"\nStart to load reads for gap filling. %d length discrepancy is allowed.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            GLDiff,
        );
        fprintf(__stderrp, b"...\n\0" as *const u8 as *const ::core::ffi::c_char);
        flag = loadReads4gap(graphfile);
        if flag == 0 {
            return;
        }
    }
    if orig2new != 0 {
        convertIndex();
        orig2new = 0 as boolean;
    }
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo3: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut foc: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut foc2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut ctgStack: *mut STACK = ::core::ptr::null_mut::<STACK>();
    let mut aStack: *mut STACK = ::core::ptr::null_mut::<STACK>();
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut offset: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut counter: ::core::ffi::c_int = 0;
    let mut overallLen: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut starter: ::core::ffi::c_int = 0;
    let mut prev_start: ::core::ffi::c_int = 0;
    let mut gapLen: ::core::ffi::c_int = 0;
    let mut catchable: ::core::ffi::c_int = 0;
    let mut scafnum: ::core::ffi::c_int = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut prev_ctg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut IsPrevGap: boolean = 0;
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
    ctg = 1 as ::core::ffi::c_uint;
    while ctg <= num_ctg {
        let ref mut fresh0 = *contig_array.offset(ctg as isize);
        (*fresh0).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        ctg = ctg.wrapping_add(1);
    }
    MAXKMER = maxKmer();
    ctgStack = createStack(
        1000 as ::core::ffi::c_int,
        ::core::mem::size_of::<CTGinSCAF>() as size_t,
    );
    sprintf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%s.scaf_gap\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut line as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%s.scafSeq\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fo = ckopen(
        &raw mut line as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%s.contigPosInscaff\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    foc = ckopen(
        &raw mut line as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if visual != 0 {
        sprintf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%s.contig4asm\0" as *const u8 as *const ::core::ffi::c_char,
            graphfile,
        );
        foc2 = ckopen(
            &raw mut line as *mut ::core::ffi::c_char,
            b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        sprintf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%s.asm\0" as *const u8 as *const ::core::ffi::c_char,
            graphfile,
        );
        fo3 = ckopen(
            &raw mut line as *mut ::core::ffi::c_char,
            b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    sprintf(
        &raw mut line as *mut ::core::ffi::c_char,
        b"%s.gapSeq\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fo2 = ckopen(
        &raw mut line as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pthread_mutex_init(&raw mut mutex, ::core::ptr::null::<pthread_mutexattr_t>());
    flagBuf = ckalloc(
        (scafBufSize as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    thrdNoBuf = ckalloc(
        (scafBufSize as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uchar>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uchar;
    memset(
        thrdNoBuf as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (scafBufSize as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    );
    ctgStackBuffer = ckalloc(
        (scafBufSize as usize)
            .wrapping_mul(::core::mem::size_of::<*mut STACK>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut STACK;
    initStackBuf(ctgStackBuffer, scafBufSize);
    darrayBuf = ckalloc(
        (thrd_num as usize).wrapping_mul(::core::mem::size_of::<*mut DARRAY>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut DARRAY;
    counters = ckalloc(
        (thrd_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    contig_index_array = ckalloc(
        (num_ctg.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i as ::core::ffi::c_uint <= num_ctg {
        *contig_index_array.offset(i as isize) = 0 as ::core::ffi::c_int;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        *counters.offset(i as isize) = 0 as ::core::ffi::c_int;
        let ref mut fresh1 = *darrayBuf.offset(i as isize);
        *fresh1 = createDarray(
            100000 as ::core::ffi::c_int,
            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        );
        *thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_int) as isize) = 0
            as ::core::ffi::c_uchar;
        (*paras.as_mut_ptr().offset(i as isize)).threadID = i as ::core::ffi::c_uchar;
        let ref mut fresh2 = (*paras.as_mut_ptr().offset(i as isize)).mainSignal;
        *fresh2 = thrdSignal.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uchar;
        let ref mut fresh3 = (*paras.as_mut_ptr().offset(i as isize)).selfSignal;
        *fresh3 = thrdSignal.as_mut_ptr().offset((i + 1 as ::core::ffi::c_int) as isize)
            as *mut ::core::ffi::c_uchar;
        i += 1;
    }
    if fillGap != 0 {
        creatThrds(threads.as_mut_ptr(), paras.as_mut_ptr());
    }
    allGaps = 0 as ::core::ffi::c_int;
    scafInBuf = allGaps;
    scafCounter = scafInBuf;
    Ncounter = scafCounter;
    while !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            if index != 0 {
                aStack = *ctgStackBuffer.offset(scafInBuf as isize);
                let fresh4 = scafInBuf;
                scafInBuf = scafInBuf + 1;
                *flagBuf.offset(fresh4 as isize) = 0 as boolean;
                reverseStack(aStack, ctgStack);
                if scafInBuf == scafBufSize {
                    if fillGap != 0 {
                        sendWorkSignal(
                            1 as ::core::ffi::c_uchar,
                            thrdSignal.as_mut_ptr(),
                        );
                    }
                    outputSeqs(fo, foc, foc2, fo2, fo3, scafInBuf);
                    scafCounter += scafInBuf;
                    scafInBuf = 0 as ::core::ffi::c_int;
                }
                if index % 1000 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    fprintf(
                        __stderrp,
                        b"%d scaffolds processed.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        index,
                    );
                }
            }
            emptyStack(ctgStack);
            prev_ctg = 0 as ::core::ffi::c_uint;
            offset = prev_ctg as ::core::ffi::c_int;
            IsPrevGap = offset as boolean;
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(9 as ::core::ffi::c_int as isize),
                b"%d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut index,
                &raw mut counter,
                &raw mut overallLen,
            );
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == 'G' as i32
        {
            if fillGap != 0 {
                gapLen = procGap(&raw mut line as *mut ::core::ffi::c_char, ctgStack);
                IsPrevGap = 1 as boolean;
            }
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            >= '0' as i32
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int <= '9' as i32
        {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctg,
                &raw mut starter,
            );
            actg = stackPush(ctgStack) as *mut CTGinSCAF;
            (*actg).ctgID = ctg;
            if (*contig_array.offset(ctg as isize)).flag() != 0 {
                MaskContig(ctg);
            } else {
                MarkCtgOccu(ctg);
            }
            initiateCtgInScaf(actg);
            if prev_ctg == 0 {
                (*actg).set_cutHead(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            } else if IsPrevGap == 0 {
                allGaps += 1;
            }
            if IsPrevGap == 0 {
                if prev_ctg != 0
                    && (starter - prev_start
                        - (*contig_array.offset(prev_ctg as isize)).length
                            as ::core::ffi::c_int) < overlaplen * 4 as ::core::ffi::c_int
                {
                    catchable = 0 as ::core::ffi::c_int;
                    if catchable != 0 {
                        allGaps -= 1;
                        (*actg)
                            .set_scaftig_start(
                                0 as ::core::ffi::c_uint as ::core::ffi::c_uint,
                            );
                        (*actg)
                            .set_cutHead(
                                catchable as ::core::ffi::c_uint as ::core::ffi::c_uint,
                            );
                        offset = (offset as ::core::ffi::c_uint)
                            .wrapping_add(
                                ((starter - prev_start) as ::core::ffi::c_uint)
                                    .wrapping_sub(
                                        (*contig_array.offset(prev_ctg as isize)).length,
                                    )
                                    .wrapping_neg()
                                    .wrapping_add(
                                        (overlaplen - catchable) as ::core::ffi::c_uint,
                                    ),
                            ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    } else {
                        (*actg)
                            .set_scaftig_start(
                                1 as ::core::ffi::c_uint as ::core::ffi::c_uint,
                            );
                    }
                } else {
                    (*actg)
                        .set_scaftig_start(
                            1 as ::core::ffi::c_uint as ::core::ffi::c_uint,
                        );
                }
            } else {
                offset = (offset as ::core::ffi::c_uint)
                    .wrapping_add(
                        ((starter - prev_start) as ::core::ffi::c_uint)
                            .wrapping_sub(
                                (*contig_array.offset(prev_ctg as isize)).length,
                            )
                            .wrapping_neg()
                            .wrapping_add(gapLen as ::core::ffi::c_uint),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                (*actg)
                    .set_scaftig_start(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            }
            (*actg).start = starter + offset;
            (*actg).end = ((*actg).start as ::core::ffi::c_uint)
                .wrapping_add((*contig_array.offset(ctg as isize)).length)
                .wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
            (*actg)
                .set_mask(
                    (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_uint
                        as ::core::ffi::c_uint,
                );
            IsPrevGap = 0 as boolean;
            prev_ctg = ctg;
            prev_start = starter;
        }
    }
    if index != 0 {
        aStack = *ctgStackBuffer.offset(scafInBuf as isize);
        let fresh5 = scafInBuf;
        scafInBuf = scafInBuf + 1;
        *flagBuf.offset(fresh5 as isize) = 0 as boolean;
        reverseStack(aStack, ctgStack);
        if fillGap != 0 {
            sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        }
        outputSeqs(fo, foc, foc2, fo2, fo3, scafInBuf);
    }
    if visual != 0 {
        scafnum = scaffNum;
        i = 1 as ::core::ffi::c_int;
        while i <= scafnum {
            scaffNum += 1;
            fprintf(
                fo3,
                b"{SCF\nacc:%d\nnoc:0\n{CTP\nct1:%d\nct2:%d\nmea:0\nstd:0\nori:N\n}\n}\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                scaffNum,
                i,
                i,
            );
            i += 1;
        }
    }
    if fillGap != 0 {
        sendWorkSignal(2 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        thread_wait(threads.as_mut_ptr());
    }
    ctg = 1 as ::core::ffi::c_uint;
    while ctg <= num_ctg {
        if !((*contig_array.offset(ctg as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint) < 100 as ::core::ffi::c_uint
            || (*contig_array.offset(ctg as isize)).flag() as ::core::ffi::c_int != 0)
        {
            output_ctg(ctg, fo);
        }
        ctg = ctg.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"\nDone with %d scaffolds, %d gaps finished, %d gaps overall.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        index,
        allGaps - Ncounter,
        allGaps,
    );
    index = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        freeDarray(*darrayBuf.offset(i as isize));
        index += *counters.offset(i as isize);
        i += 1;
    }
    if fillGap != 0 {
        fprintf(
            __stderrp,
            b"Threads processed %d scaffolds.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            index,
        );
    }
    free(darrayBuf as *mut ::core::ffi::c_void);
    if !readSeqInGap.is_null() {
        freeDarray(readSeqInGap);
    }
    fclose(fp);
    fclose(fo);
    fclose(foc);
    fclose(fo2);
    if visual != 0 {
        fclose(foc2);
        fclose(fo3);
    }
    freeStack(ctgStack);
    freeStackBuf(ctgStackBuffer, scafBufSize);
    free(flagBuf as *mut ::core::ffi::c_void);
    free(thrdNoBuf as *mut ::core::ffi::c_void);
    free(ctgStackBuffer as *mut ::core::ffi::c_void);
}
pub const __ATOMIC_ACQUIRE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __ATOMIC_RELEASE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
