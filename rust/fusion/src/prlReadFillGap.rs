use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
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
    fn usleep(_: useconds_t) -> ::core::ffi::c_int;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn pthread_mutex_init(
        _: *mut pthread_mutex_t,
        _: *const pthread_mutexattr_t,
    ) -> ::core::ffi::c_int;
    fn stackBackup(astack: *mut STACK);
    fn stackRecover(astack: *mut STACK);
    fn stackPush(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn stackPop(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn freeStack(astack: *mut STACK);
    fn emptyStack(astack: *mut STACK);
    fn createStack(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut STACK;
    fn darrayPut(darray: *mut DARRAY, index: ::core::ffi::c_longlong) -> *mut ::core::ffi::c_void;
    fn freeDarray(darray: *mut DARRAY);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn isLargerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut orig2new: boolean;
    static mut readSeqInGap: *mut DARRAY;
    static mut darrayBuf: *mut *mut DARRAY;
    static mut fillGap: ::core::ffi::c_int;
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
pub type useconds_t = __darwin_useconds_t;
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
pub type Kmer = ::core::ffi::c_ulonglong;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const CTGappend: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
static mut MAXKMER: Kmer = 0;
static mut Ncounter: ::core::ffi::c_int = 0;
static mut allGaps: ::core::ffi::c_int = 0;
static mut counters: *mut ::core::ffi::c_int =
    ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
static mut mutex: pthread_mutex_t = _opaque_pthread_mutex_t {
    __sig: 0,
    __opaque: [0; 56],
};
static mut scafBufSize: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
static mut flagBuf: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut thrdNoBuf: *mut ::core::ffi::c_uchar =
    ::core::ptr::null::<::core::ffi::c_uchar>() as *mut ::core::ffi::c_uchar;
static mut ctgStackBuffer: *mut *mut STACK = ::core::ptr::null::<*mut STACK>() as *mut *mut STACK;
static mut scafCounter: ::core::ffi::c_int = 0;
static mut scafInBuf: ::core::ffi::c_int = 0;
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
            *length_array.offset(*index_array.offset(i as isize) as isize) =
                i as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        *index_array.offset(i as isize) = *length_array.offset(i as isize) as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    free(length_array as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn initiateCtgInScaf(mut actg: *mut CTGinSCAF) {
    (*actg).set_cutTail(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*actg).set_cutHead(overlaplen as ::core::ffi::c_uint as ::core::ffi::c_uint);
    (*actg).set_gapSeqLen(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
}
unsafe extern "C" fn outputTightStr(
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
        end = if start + outputlen <= length {
            start + outputlen
        } else {
            length
        };
        i = start;
        while i < end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"ACTG\0")
                    [getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    } else {
        end = if length - start - outputlen - 1 as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
            length - start - outputlen
        } else {
            0 as ::core::ffi::c_int
        };
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"TGAC\0")
                    [getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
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
        end = if start + outputlen <= length {
            start + outputlen
        } else {
            length
        };
        i = start;
        while i < end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"actg\0")
                    [getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
                    as ::core::ffi::c_int,
            );
            column += 1;
            if column % 100 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    } else {
        end = if length - start - outputlen - 1 as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
            length - start - outputlen
        } else {
            0 as ::core::ffi::c_int
        };
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= end {
            fprintf(
                fp,
                b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"tgac\0")
                    [getCharInTightString(tightStr, i) as ::core::ffi::c_int as usize]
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
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut column: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    ctg1 = (*prevCtg).ctgID;
    bal_ctg1 = getTwinCtg(ctg1);
    start1 = (*prevCtg).cutHead() as ::core::ffi::c_int;
    length1 = (*contig_array.offset(ctg1 as isize))
        .length
        .wrapping_add(overlaplen as ::core::ffi::c_uint);
    if length1
        .wrapping_sub((*prevCtg).cutTail())
        .wrapping_sub(start1 as ::core::ffi::c_uint)
        > CTGappend as ::core::ffi::c_uint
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
        .wrapping_sub(start2 as ::core::ffi::c_uint)
        > CTGappend as ::core::ffi::c_uint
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
            b"_C%d_L%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *index_array.offset(bal_ctg2 as isize),
            outputlen2,
        );
    } else {
        fprintf(
            fo,
            b"_C%d_L%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *index_array.offset(ctg2 as isize),
            outputlen2,
        );
    }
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
    pt = darrayPut(
        gapSeqArray,
        (*prevCtg).gapSeqOffset as ::core::ffi::c_longlong,
    ) as *mut ::core::ffi::c_char;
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
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
    }
}
unsafe extern "C" fn outputScafSeq(
    mut fo: *mut FILE,
    mut index: ::core::ffi::c_int,
    mut ctgsStack: *mut STACK,
    mut gapSeqArray: *mut DARRAY,
) {
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut prevCtg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut length: ::core::ffi::c_uint = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut outputlen: ::core::ffi::c_int = 0;
    let mut gapN: ::core::ffi::c_int = 0;
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut column: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cvgSum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut lenSum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
        cvgSum += (*contig_array.offset((*actg).ctgID as isize))
            .length
            .wrapping_mul((*contig_array.offset((*actg).ctgID as isize)).cvg as ::core::ffi::c_uint)
            as ::core::ffi::c_longlong;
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
        }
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
            prevCtg = actg;
        }
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
    let mut word: Kmer = 0 as Kmer;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < overlaplen {
        word <<= 2 as ::core::ffi::c_int;
        word = word.wrapping_add(0x3 as Kmer);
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
        let ref mut fresh9 = *ctgStackBuffer_0.offset(i as isize);
        *fresh9 = createStack(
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
    }
}
unsafe extern "C" fn outputSeqs(
    mut fo: *mut FILE,
    mut fo2: *mut FILE,
    mut scafInBuf_0: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut thrdID: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < scafInBuf_0 {
        thrdID = *thrdNoBuf.offset(i as isize) as ::core::ffi::c_int;
        outputScafSeq(
            fo,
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
    let ref mut fresh7 = *contig_array.offset(ctg as isize);
    (*fresh7).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh8 = *contig_array.offset(getTwinCtg(ctg) as isize);
    (*fresh8).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
}
unsafe extern "C" fn MarkCtgOccu(mut ctg: ::core::ffi::c_uint) {
    let ref mut fresh5 = *contig_array.offset(ctg as isize);
    (*fresh5).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh6 = *contig_array.offset(getTwinCtg(ctg) as isize);
    (*fresh6).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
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
    let ref mut fresh3 = *contig_array.offset(ctg as isize);
    (*fresh3).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    let ref mut fresh4 = *contig_array.offset(bal_ctg as isize);
    (*fresh4).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn prlReadsCloseGap(mut graphfile: *mut ::core::ffi::c_char) {
    if orig2new != 0 {
        convertIndex();
        orig2new = 0 as boolean;
    }
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo2: *mut FILE = ::core::ptr::null_mut::<FILE>();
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
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut prev_ctg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut IsPrevGap: boolean = 0;
    let vla = thrd_num as usize;
    let mut threads: Vec<pthread_t> =
        ::std::vec::from_elem(::core::ptr::null_mut::<_opaque_pthread_t>(), vla);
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
        (scafBufSize as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uchar>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uchar;
    memset(
        thrdNoBuf as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (scafBufSize as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    );
    ctgStackBuffer = ckalloc(
        (scafBufSize as usize).wrapping_mul(::core::mem::size_of::<*mut STACK>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut STACK;
    initStackBuf(ctgStackBuffer, scafBufSize);
    darrayBuf = ckalloc(
        (thrd_num as usize).wrapping_mul(::core::mem::size_of::<*mut DARRAY>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut DARRAY;
    counters = ckalloc(
        (thrd_num as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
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
                let fresh1 = scafInBuf;
                scafInBuf = scafInBuf + 1;
                *flagBuf.offset(fresh1 as isize) = 0 as boolean;
                reverseStack(aStack, ctgStack);
                if scafInBuf == scafBufSize {
                    outputSeqs(fo, fo2, scafInBuf);
                    scafCounter += scafInBuf;
                    scafInBuf = 0 as ::core::ffi::c_int;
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
        } else if !(line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'G' as i32) {
            if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int >= '0' as i32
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
                        && (starter
                            - prev_start
                            - (*contig_array.offset(prev_ctg as isize)).length
                                as ::core::ffi::c_int)
                            < overlaplen * 4 as ::core::ffi::c_int
                    {
                        catchable = 0 as ::core::ffi::c_int;
                        if catchable != 0 {
                            allGaps -= 1;
                            (*actg)
                                .set_scaftig_start(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
                            (*actg).set_cutHead(
                                catchable as ::core::ffi::c_uint as ::core::ffi::c_uint,
                            );
                            offset = (offset as ::core::ffi::c_uint).wrapping_add(
                                ((starter - prev_start) as ::core::ffi::c_uint)
                                    .wrapping_sub((*contig_array.offset(prev_ctg as isize)).length)
                                    .wrapping_neg()
                                    .wrapping_add((overlaplen - catchable) as ::core::ffi::c_uint),
                            ) as ::core::ffi::c_int
                                as ::core::ffi::c_int;
                        } else {
                            (*actg)
                                .set_scaftig_start(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
                        }
                    } else {
                        (*actg).set_scaftig_start(1 as ::core::ffi::c_uint as ::core::ffi::c_uint);
                    }
                } else {
                    offset = (offset as ::core::ffi::c_uint).wrapping_add(
                        ((starter - prev_start) as ::core::ffi::c_uint)
                            .wrapping_sub((*contig_array.offset(prev_ctg as isize)).length)
                            .wrapping_neg()
                            .wrapping_add(gapLen as ::core::ffi::c_uint),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
                    (*actg).set_scaftig_start(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
                }
                (*actg).start = starter + offset;
                (*actg).end = ((*actg).start as ::core::ffi::c_uint)
                    .wrapping_add((*contig_array.offset(ctg as isize)).length)
                    .wrapping_sub(1 as ::core::ffi::c_uint)
                    as ::core::ffi::c_int;
                (*actg).set_mask(
                    (*contig_array.offset(ctg as isize)).mask() as ::core::ffi::c_uint
                        as ::core::ffi::c_uint,
                );
                IsPrevGap = 0 as boolean;
                prev_ctg = ctg;
                prev_start = starter;
            }
        }
    }
    if index != 0 {
        aStack = *ctgStackBuffer.offset(scafInBuf as isize);
        let fresh2 = scafInBuf;
        scafInBuf = scafInBuf + 1;
        *flagBuf.offset(fresh2 as isize) = 0 as boolean;
        reverseStack(aStack, ctgStack);
        if fillGap != 0 {
            sendWorkSignal(1 as ::core::ffi::c_uchar, thrdSignal.as_mut_ptr());
        }
        outputSeqs(fo, fo2, scafInBuf);
    }
    ctg = 1 as ::core::ffi::c_uint;
    while ctg <= num_ctg {
        if !((*contig_array.offset(ctg as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint)
            < 100 as ::core::ffi::c_uint
            || (*contig_array.offset(ctg as isize)).flag() as ::core::ffi::c_int != 0)
        {
            output_ctg(ctg, fo);
        }
        ctg = ctg.wrapping_add(1);
    }
    index = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        freeDarray(*darrayBuf.offset(i as isize));
        index += *counters.offset(i as isize);
        i += 1;
    }
    if fillGap != 0 {
        free(darrayBuf as *mut ::core::ffi::c_void);
    }
    if !readSeqInGap.is_null() {
        freeDarray(readSeqInGap);
    }
    fclose(fp);
    fclose(fo);
    fclose(fo2);
    freeStack(ctgStack);
    freeStackBuf(ctgStackBuffer, scafBufSize);
    free(flagBuf as *mut ::core::ffi::c_void);
    free(thrdNoBuf as *mut ::core::ffi::c_void);
    free(ctgStackBuffer as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
