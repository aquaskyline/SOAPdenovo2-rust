use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn sqrt(_: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn free(_: *mut ::core::ffi::c_void);
    fn abs(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn createStack(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut STACK;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn allocateCN(contigId: ::core::ffi::c_uint, gap: ::core::ffi::c_int) -> *mut CONNECT;
    fn getCntBetween(from_ed: ::core::ffi::c_uint, to_ed: ::core::ffi::c_uint) -> *mut CONNECT;
    fn putCnt2LookupTable(from_c: ::core::ffi::c_uint, cnt: *mut CONNECT);
    fn alloc_pe_mem(gradsCounter_0: ::core::ffi::c_int);
    static mut overlaplen: ::core::ffi::c_int;
    static mut n_solexa: ::core::ffi::c_longlong;
    static mut pes: *mut PE_INFO;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut lineLen: ::core::ffi::c_int;
    static mut newCntCounter: ::core::ffi::c_longlong;
    static mut cntLookupTable: *mut *mut CONNECT;
    static mut close_threshold: ::core::ffi::c_double;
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
pub struct pe_info {
    pub insertS: ::core::ffi::c_int,
    pub PE_bound: ::core::ffi::c_longlong,
    pub rank: ::core::ffi::c_int,
    pub pair_num_cut: ::core::ffi::c_int,
}
pub type PE_INFO = pe_info;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const CNBLOCKSIZE: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
pub const GAPARRSIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const BIG_NEG: ::core::ffi::c_int = -(10000000 as ::core::ffi::c_int);
pub const BIG_POS: ::core::ffi::c_int = 10000000 as ::core::ffi::c_int;
static mut isStack: *mut STACK = ::core::ptr::null::<STACK>() as *mut STACK;
static mut ignorePE5: ::core::ffi::c_int = 0;
static mut ignorePE4: ::core::ffi::c_int = 0;
static mut ignorePE3: ::core::ffi::c_int = 0;
static mut ignorePE1: ::core::ffi::c_int = 0;
static mut ignorePE2: ::core::ffi::c_int = 0;
static mut static_flag: ::core::ffi::c_int = 0;
static mut onsameCtgPE: ::core::ffi::c_int = 0;
static mut peSUM: ::core::ffi::c_ulonglong = 0;
static mut existCounter: ::core::ffi::c_int = 0;
unsafe extern "C" fn cmp_pe(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut PE_INFO = ::core::ptr::null_mut::<PE_INFO>();
    let mut B: *mut PE_INFO = ::core::ptr::null_mut::<PE_INFO>();
    A = a as *mut PE_INFO;
    B = b as *mut PE_INFO;
    if (*A).rank > (*B).rank {
        return 1 as ::core::ffi::c_int;
    } else if (*A).rank == (*B).rank {
        return 0 as ::core::ffi::c_int;
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn loadPEgrads(mut infile: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut i: ::core::ffi::c_int = 0;
    let mut rankSet: boolean = 1 as boolean;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.peGrads\0" as *const u8 as *const ::core::ffi::c_char,
        infile,
    );
    fp = fopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp.is_null() {
        printf(
            b"can not open file %s .\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut name as *mut ::core::ffi::c_char,
        );
        gradsCounter = 0 as ::core::ffi::c_int;
        return;
    }
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if !(line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'g' as i32) {
            continue;
        }
        sscanf(
            (&raw mut line as *mut ::core::ffi::c_char).offset(10 as ::core::ffi::c_int as isize),
            b"%d %lld %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut gradsCounter,
            &raw mut n_solexa,
            &raw mut maxReadLen,
        );
        printf(
            b"[%s]reads statistic : %lld reads with max len %d in %d grads .\n\0" as *const u8
                as *const ::core::ffi::c_char,
            b"loadPEgrads\0" as *const u8 as *const ::core::ffi::c_char,
            n_solexa,
            maxReadLen,
            gradsCounter,
        );
        break;
    }
    alloc_pe_mem(gradsCounter);
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
            fp,
        );
        (*pes.offset(i as isize)).rank = 0 as ::core::ffi::c_int;
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%d %lld %d %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*pes.offset(i as isize)).insertS,
            &raw mut (*pes.offset(i as isize)).PE_bound,
            &raw mut (*pes.offset(i as isize)).rank,
            &raw mut (*pes.offset(i as isize)).pair_num_cut,
        );
        if (*pes.offset(i as isize)).rank < 1 as ::core::ffi::c_int {
            rankSet = 0 as boolean;
        }
        i += 1;
    }
    fclose(fp);
    if rankSet != 0 {
        qsort(
            pes.offset(0 as ::core::ffi::c_int as isize) as *mut PE_INFO
                as *mut ::core::ffi::c_void,
            gradsCounter as size_t,
            ::core::mem::size_of::<PE_INFO>() as size_t,
            Some(
                cmp_pe
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );
        return;
    }
    let mut lastRank: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        if i == 0 as ::core::ffi::c_int {
            lastRank += 1;
            (*pes.offset(i as isize)).rank = lastRank;
        } else if (*pes.offset(i as isize)).insertS < 300 as ::core::ffi::c_int {
            (*pes.offset(i as isize)).rank = lastRank;
        } else if (*pes.offset(i as isize)).insertS < 800 as ::core::ffi::c_int {
            if (*pes.offset((i - 1 as ::core::ffi::c_int) as isize)).insertS
                < 300 as ::core::ffi::c_int
            {
                lastRank += 1;
                (*pes.offset(i as isize)).rank = lastRank;
            } else {
                (*pes.offset(i as isize)).rank = lastRank;
            }
        } else if (*pes.offset(i as isize)).insertS < 3000 as ::core::ffi::c_int {
            if (*pes.offset((i - 1 as ::core::ffi::c_int) as isize)).insertS
                < 800 as ::core::ffi::c_int
            {
                lastRank += 1;
                (*pes.offset(i as isize)).rank = lastRank;
            } else {
                (*pes.offset(i as isize)).rank = lastRank;
            }
        } else if (*pes.offset(i as isize)).insertS < 7000 as ::core::ffi::c_int {
            if (*pes.offset((i - 1 as ::core::ffi::c_int) as isize)).insertS
                < 3000 as ::core::ffi::c_int
            {
                lastRank += 1;
                (*pes.offset(i as isize)).rank = lastRank;
            } else {
                (*pes.offset(i as isize)).rank = lastRank;
            }
        } else if (*pes.offset((i - 1 as ::core::ffi::c_int) as isize)).insertS
            < 7000 as ::core::ffi::c_int
        {
            lastRank += 1;
            (*pes.offset(i as isize)).rank = lastRank;
        } else {
            (*pes.offset(i as isize)).rank = lastRank;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn add1Connect(
    mut e1: ::core::ffi::c_uint,
    mut e2: ::core::ffi::c_uint,
    mut gap: ::core::ffi::c_int,
    mut weight: ::core::ffi::c_int,
    mut inherit: boolean,
) -> *mut CONNECT {
    if e1 == e2 || e1 == getTwinCtg(e2) {
        return ::core::ptr::null_mut::<CONNECT>();
    }
    let mut connect: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut sum: ::core::ffi::c_longlong = 0;
    if weight > 255 as ::core::ffi::c_int {
        weight = 255 as ::core::ffi::c_int;
    }
    connect = getCntBetween(e1, e2);
    if !connect.is_null() {
        if weight == 0 {
            return connect;
        }
        existCounter += 1;
        if inherit == 0 {
            sum = ((*connect).weightNotInherit as ::core::ffi::c_int * (*connect).gapLen
                + gap * weight) as ::core::ffi::c_longlong;
            (*connect).gapLen =
                (sum / ((*connect).weightNotInherit as ::core::ffi::c_int + weight)
                    as ::core::ffi::c_longlong) as ::core::ffi::c_int;
            if (*connect).weightNotInherit as ::core::ffi::c_int + weight
                <= 255 as ::core::ffi::c_int
            {
                (*connect).weightNotInherit = ((*connect).weightNotInherit as ::core::ffi::c_int
                    + weight) as ::core::ffi::c_uchar;
            } else if ((*connect).weightNotInherit as ::core::ffi::c_int)
                < 255 as ::core::ffi::c_int
            {
                (*connect).weightNotInherit = 255 as ::core::ffi::c_uchar;
            }
        } else {
            sum = ((*connect).weight as ::core::ffi::c_int * (*connect).gapLen + gap * weight)
                as ::core::ffi::c_longlong;
            (*connect).gapLen = (sum
                / ((*connect).weight as ::core::ffi::c_int + weight) as ::core::ffi::c_longlong)
                as ::core::ffi::c_int;
            if (*connect).inherit() == 0 {
                (*connect).maxSingleWeight = (*connect).weightNotInherit;
            }
            (*connect).set_inherit(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*connect).maxSingleWeight =
                (if (*connect).maxSingleWeight as ::core::ffi::c_int > weight {
                    (*connect).maxSingleWeight as ::core::ffi::c_int
                } else {
                    weight
                }) as ::core::ffi::c_uchar;
        }
        if (*connect).weight as ::core::ffi::c_int + weight <= 255 as ::core::ffi::c_int {
            (*connect).weight =
                ((*connect).weight as ::core::ffi::c_int + weight) as ::core::ffi::c_uchar;
        } else if ((*connect).weight as ::core::ffi::c_int) < 255 as ::core::ffi::c_int {
            (*connect).weight = 255 as ::core::ffi::c_uchar;
        }
    } else {
        newCntCounter += 1;
        connect = allocateCN(e2, gap);
        if !cntLookupTable.is_null() {
            putCnt2LookupTable(e1, connect);
        }
        (*connect).weight = weight as ::core::ffi::c_uchar;
        if (*contig_array.offset(e1 as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(e2 as isize)).mask() as ::core::ffi::c_int != 0
        {
            (*connect).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        }
        (*connect).next = (*contig_array.offset(e1 as isize)).downwardConnect as *mut connection;
        let ref mut fresh1 = (*contig_array.offset(e1 as isize)).downwardConnect;
        *fresh1 = connect;
        if inherit == 0 {
            (*connect).weightNotInherit = weight as ::core::ffi::c_uchar;
        } else {
            (*connect).weightNotInherit = 0 as ::core::ffi::c_uchar;
            (*connect).set_inherit(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*connect).maxSingleWeight = weight as ::core::ffi::c_uchar;
        }
    }
    return connect;
}
#[no_mangle]
pub unsafe extern "C" fn add1AccuConnect(
    mut e1: ::core::ffi::c_uint,
    mut e2: ::core::ffi::c_uint,
    mut gap: ::core::ffi::c_int,
    mut weight: ::core::ffi::c_int,
) -> *mut CONNECT {
    if e1 == e2 || e1 == getTwinCtg(e2) {
        return ::core::ptr::null_mut::<CONNECT>();
    }
    let mut connect: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    if weight > 255 as ::core::ffi::c_int {
        weight = 255 as ::core::ffi::c_int;
    }
    connect = getCntBetween(e1, e2);
    if !connect.is_null() {
        if weight == 0 {
            return connect;
        }
        existCounter += 1;
        let mut i: ::core::ffi::c_int = (*connect).weightNotInherit as ::core::ffi::c_int;
        if (*connect).weightNotInherit as ::core::ffi::c_int + weight <= 255 as ::core::ffi::c_int {
            (*connect).weightNotInherit = ((*connect).weightNotInherit as ::core::ffi::c_int
                + weight) as ::core::ffi::c_uchar;
        } else if ((*connect).weightNotInherit as ::core::ffi::c_int) < 255 as ::core::ffi::c_int {
            (*connect).weightNotInherit = 255 as ::core::ffi::c_uchar;
        }
        while i < (*connect).weightNotInherit as ::core::ffi::c_int {
            *(*connect).PE.offset(i as isize) = gap;
            fprintf(
                __stderrp,
                b"inputting a PE with estimated gap size %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                gap,
            );
            i += 1;
        }
        if (*connect).weight as ::core::ffi::c_int + weight <= 255 as ::core::ffi::c_int {
            (*connect).weight =
                ((*connect).weight as ::core::ffi::c_int + weight) as ::core::ffi::c_uchar;
        } else if ((*connect).weight as ::core::ffi::c_int) < 255 as ::core::ffi::c_int {
            (*connect).weight = 255 as ::core::ffi::c_uchar;
        }
    } else {
        newCntCounter += 1;
        connect = allocateCN(e2, gap);
        if !cntLookupTable.is_null() {
            putCnt2LookupTable(e1, connect);
        }
        (*connect).weight = weight as ::core::ffi::c_uchar;
        (*connect).PE = ckalloc(
            (GAPARRSIZE as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_int;
        fprintf(
            __stderrp,
            b"creating array for PEs in a connection.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        let mut i_0: ::core::ffi::c_int = 0;
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < weight {
            *(*connect).PE.offset(i_0 as isize) = gap;
            fprintf(
                __stderrp,
                b"inputting a PE with estimated gap size %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                gap,
            );
            i_0 += 1;
        }
        if (*contig_array.offset(e1 as isize)).mask() as ::core::ffi::c_int != 0
            || (*contig_array.offset(e2 as isize)).mask() as ::core::ffi::c_int != 0
        {
            (*connect).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        }
        (*connect).next = (*contig_array.offset(e1 as isize)).downwardConnect as *mut connection;
        let ref mut fresh0 = (*contig_array.offset(e1 as isize)).downwardConnect;
        *fresh0 = connect;
        (*connect).weightNotInherit = weight as ::core::ffi::c_uchar;
    }
    return connect;
}
#[no_mangle]
pub unsafe extern "C" fn attach1PE(
    mut e1: ::core::ffi::c_uint,
    mut pre_pos: ::core::ffi::c_int,
    mut bal_e2: ::core::ffi::c_uint,
    mut pos: ::core::ffi::c_int,
    mut insert_size: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut gap: ::core::ffi::c_int = 0;
    let mut realpeSize: ::core::ffi::c_int = 0;
    let mut bal_e1: ::core::ffi::c_uint = 0;
    let mut e2: ::core::ffi::c_uint = 0;
    if e1 == bal_e2 {
        ignorePE1 += 1;
        return -(1 as ::core::ffi::c_int);
    }
    bal_e1 = getTwinCtg(e1);
    e2 = getTwinCtg(bal_e2);
    if e1 == e2 {
        realpeSize = (*contig_array.offset(e1 as isize))
            .length
            .wrapping_add(overlaplen as ::core::ffi::c_uint)
            .wrapping_sub(pre_pos as ::core::ffi::c_uint)
            .wrapping_sub(pos as ::core::ffi::c_uint) as ::core::ffi::c_int;
        if realpeSize > 0 as ::core::ffi::c_int {
            peSUM = peSUM.wrapping_add(realpeSize as ::core::ffi::c_ulonglong);
            onsameCtgPE += 1;
            if (*contig_array.offset(e1 as isize)).length as ::core::ffi::c_int > insert_size {
                let mut item: *mut ::core::ffi::c_int =
                    stackPush(isStack) as *mut ::core::ffi::c_int;
                *item = realpeSize;
            }
        }
        return 2 as ::core::ffi::c_int;
    }
    gap = ((insert_size - overlaplen + pre_pos + pos) as ::core::ffi::c_uint)
        .wrapping_sub((*contig_array.offset(e1 as isize)).length)
        .wrapping_sub((*contig_array.offset(e2 as isize)).length) as ::core::ffi::c_int;
    if (gap as ::core::ffi::c_double) < -(insert_size as ::core::ffi::c_double * close_threshold) {
        ignorePE2 += 1;
        return 0 as ::core::ffi::c_int;
    }
    if gap > insert_size {
        ignorePE3 += 1;
        return 0 as ::core::ffi::c_int;
    }
    add1AccuConnect(e1, e2, gap, 1 as ::core::ffi::c_int);
    add1AccuConnect(bal_e2, bal_e1, gap, 1 as ::core::ffi::c_int);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn connectByPE_grad(
    mut fp: *mut FILE,
    mut peGrad: ::core::ffi::c_int,
    mut line: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    fprintf(
        __stderrp,
        b"[%s]entering this function.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut pre_readno: ::core::ffi::c_longlong = 0;
    let mut readno: ::core::ffi::c_longlong = 0;
    let mut minno: ::core::ffi::c_longlong = 0;
    let mut maxno: ::core::ffi::c_longlong = 0;
    let mut pre_pos: ::core::ffi::c_int = 0;
    let mut pos: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut PE: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut pre_contigno: ::core::ffi::c_uint = 0;
    let mut contigno: ::core::ffi::c_uint = 0;
    let mut newIndex: ::core::ffi::c_uint = 0;
    if peGrad < 0 as ::core::ffi::c_int || peGrad > gradsCounter {
        printf(
            b"[%s]specified pe grad is out of bound .\n\0" as *const u8
                as *const ::core::ffi::c_char,
            b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    maxno = (*pes.offset(peGrad as isize)).PE_bound;
    if peGrad == 0 as ::core::ffi::c_int {
        minno = 0 as ::core::ffi::c_longlong;
    } else {
        minno = (*pes.offset((peGrad - 1 as ::core::ffi::c_int) as isize)).PE_bound;
    }
    peSUM = 0 as ::core::ffi::c_ulonglong;
    onsameCtgPE = peSUM as ::core::ffi::c_int;
    PE = (*pes.offset(peGrad as isize)).insertS;
    if strlen(line) != 0 {
        sscanf(
            line,
            b"%lld %d %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut pre_readno,
            &raw mut pre_contigno,
            &raw mut pre_pos,
        );
        if pre_readno <= minno {
            pre_readno = -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong;
        }
    } else {
        pre_readno = -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong;
    }
    ignorePE5 = 0 as ::core::ffi::c_int;
    ignorePE4 = ignorePE5;
    ignorePE3 = ignorePE4;
    ignorePE2 = ignorePE3;
    ignorePE1 = ignorePE2;
    static_flag = 1 as ::core::ffi::c_int;
    isStack = createStack(
        CNBLOCKSIZE,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
    );
    while !fgets(line, lineLen, fp).is_null() {
        sscanf(
            line,
            b"%lld %d %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut readno,
            &raw mut contigno,
            &raw mut pos,
        );
        if readno > maxno {
            break;
        }
        if readno <= minno {
            continue;
        }
        newIndex = *index_array.offset(contigno as isize);
        if isSameAsTwin(newIndex) != 0 {
            continue;
        }
        if PE != 0
            && readno % 2 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong
            && pre_readno == readno - 1 as ::core::ffi::c_longlong
        {
            flag = attach1PE(pre_contigno, pre_pos, newIndex, pos, PE);
            if flag == 1 as ::core::ffi::c_int {
                count += 1;
            }
        }
        pre_readno = readno;
        pre_contigno = newIndex;
        pre_pos = pos;
    }
    printf(
        b"[%s]Finish loading all PEs in grad %d .\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        peGrad,
    );
    printf(
        b"[%s]Calculating estimated gap size for all connections .\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut i: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        let mut tmp: *mut CONNECT = (*contig_array.offset(i as isize)).downwardConnect;
        while !tmp.is_null() {
            if (*tmp).weightNotInherit as ::core::ffi::c_int <= 8 as ::core::ffi::c_int
                && (*tmp).weightNotInherit as ::core::ffi::c_int > 2 as ::core::ffi::c_int
            {
                let mut max: ::core::ffi::c_int = BIG_NEG;
                let mut maxid: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                let mut min: ::core::ffi::c_int = BIG_POS;
                let mut minid: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
                let mut weight: ::core::ffi::c_int = (*tmp).weightNotInherit as ::core::ffi::c_int;
                let mut ii: ::core::ffi::c_int = 0;
                ii = 0 as ::core::ffi::c_int;
                while ii < weight {
                    if *(*tmp).PE.offset(ii as isize) > max {
                        max = *(*tmp).PE.offset(ii as isize);
                        maxid = ii;
                    }
                    if *(*tmp).PE.offset(ii as isize) <= min {
                        min = *(*tmp).PE.offset(ii as isize);
                        minid = ii;
                    }
                    ii += 1;
                }
                let mut sum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                ii = 0 as ::core::ffi::c_int;
                while ii < weight {
                    if ii != maxid && ii != minid {
                        sum += *(*tmp).PE.offset(ii as isize);
                    }
                    ii += 1;
                }
                ignorePE4 += 2 as ::core::ffi::c_int;
                (*tmp).gapLen = sum / (weight - 2 as ::core::ffi::c_int);
                fprintf(
                    __stderrp,
                    b"estimating contigs' gap by removing max&min PE ,with max&min %d %d\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    *(*tmp).PE.offset(maxid as isize),
                    *(*tmp).PE.offset(minid as isize),
                );
            } else if (*tmp).weightNotInherit as ::core::ffi::c_int > 8 as ::core::ffi::c_int {
                let mut sum_0: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
                let mut weight_0: ::core::ffi::c_int =
                    (*tmp).weightNotInherit as ::core::ffi::c_int;
                let mut ii_0: ::core::ffi::c_int = 0;
                let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                ii_0 = 0 as ::core::ffi::c_int;
                while ii_0 < weight_0 {
                    sum_0 += *(*tmp).PE.offset(ii_0 as isize) as ::core::ffi::c_longlong;
                    ii_0 += 1;
                }
                let mut avg: ::core::ffi::c_longlong = sum_0 / weight_0 as ::core::ffi::c_longlong;
                sum_0 = 0 as ::core::ffi::c_longlong;
                ii_0 = 0 as ::core::ffi::c_int;
                while ii_0 < weight_0 {
                    sum_0 += (*(*tmp).PE.offset(ii_0 as isize) as ::core::ffi::c_longlong - avg)
                        * (*(*tmp).PE.offset(ii_0 as isize) as ::core::ffi::c_longlong - avg);
                    ii_0 += 1;
                }
                let mut SD: ::core::ffi::c_double = sqrt(
                    sum_0 as ::core::ffi::c_double
                        / (weight_0 - 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                ) * 3 as ::core::ffi::c_int
                    as ::core::ffi::c_double;
                sum_0 = 0 as ::core::ffi::c_longlong;
                let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                ii_0 = 0 as ::core::ffi::c_int;
                while ii_0 < weight_0 {
                    if abs(
                        (*(*tmp).PE.offset(ii_0 as isize) as ::core::ffi::c_longlong - avg)
                            as ::core::ffi::c_int,
                    ) as ::core::ffi::c_double
                        <= SD
                    {
                        sum_0 += *(*tmp).PE.offset(ii_0 as isize) as ::core::ffi::c_longlong;
                        num += 1;
                    } else {
                        ignorePE5 += 1;
                        counter += 1;
                    }
                    ii_0 += 1;
                }
                if num == 0 as ::core::ffi::c_int {
                    fprintf(
                        __stderrp,
                        b"[%s]num=0 in removing exceed 3*SD(%.1f) avg(%d)step\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
                        SD,
                        avg,
                    );
                    ii_0 = 0 as ::core::ffi::c_int;
                    while ii_0 < weight_0 {
                        fprintf(
                            __stderrp,
                            b"%d\t\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*tmp).PE.offset(ii_0 as isize),
                        );
                        ii_0 += 1;
                    }
                }
                (*tmp).gapLen = (sum_0 / num as ::core::ffi::c_longlong) as ::core::ffi::c_int;
                fprintf(
                    __stderrp,
                    b"estimating contigs' gap by removing PE exceeding 3*SD ,removing %d PEs\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    counter,
                );
            } else if (*tmp).weightNotInherit as ::core::ffi::c_int <= 2 as ::core::ffi::c_int {
                let mut weight_1: ::core::ffi::c_int =
                    (*tmp).weightNotInherit as ::core::ffi::c_int;
                let mut sum_1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut ii_1: ::core::ffi::c_int = 0;
                ii_1 = 0 as ::core::ffi::c_int;
                while ii_1 < weight_1 {
                    sum_1 += *(*tmp).PE.offset(ii_1 as isize);
                    ii_1 += 1;
                }
                (*tmp).gapLen = sum_1 / weight_1;
                fprintf(
                    __stderrp,
                    b"weight too small , directly estimate gap size.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            free((*tmp).PE as *mut ::core::ffi::c_void);
            tmp = (*tmp).next as *mut CONNECT;
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"[%s]%d PEs of insert size %d loaded .\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        count,
        PE,
    );
    fprintf(
        __stderrp,
        b"[%s]PEs discarded:%d because of wrong orientation,%d too close,%d too far,\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        ignorePE1,
        ignorePE2,
        ignorePE3,
    );
    fprintf(
        __stderrp,
        b"[%s]%d deleted by removing max&min , %d not fall in 3*SD.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        ignorePE4,
        ignorePE5,
    );
    printf(
        b"[%s]%d PEs of insert size %d loaded .\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        count,
        PE,
    );
    printf(
        b"[%s]PEs discarded :%d because of wrong orientation,%d too close,%d too far ,\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        ignorePE1,
        ignorePE2,
        ignorePE3,
    );
    printf(
        b"[%s]%d deleted by removing max&min , %d not fall in 3*SD .\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
        ignorePE4,
        ignorePE5,
    );
    if onsameCtgPE > 0 as ::core::ffi::c_int {
        let mut SD_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut avg_0: ::core::ffi::c_int = calcuIS(isStack, &raw mut SD_0);
        printf(
            b"[%s]%d PE attached on same contig with estimated insert size %d SD %d .\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"connectByPE_grad\0" as *const u8 as *const ::core::ffi::c_char,
            onsameCtgPE,
            avg_0,
            SD_0,
        );
    }
    freeStack(isStack);
    return count;
}
#[no_mangle]
pub unsafe extern "C" fn calcuIS(
    mut intStack: *mut STACK,
    mut SD: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut sum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut avg: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut item: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut num: ::core::ffi::c_int = (*intStack).item_c;
    if num < 100 as ::core::ffi::c_int {
        return avg;
    }
    stackBackup(intStack);
    loop {
        item = stackPop(intStack) as *mut ::core::ffi::c_int;
        if item.is_null() {
            break;
        }
        sum += *item as ::core::ffi::c_longlong;
    }
    stackRecover(intStack);
    num = (*intStack).item_c;
    avg = (sum / num as ::core::ffi::c_longlong) as ::core::ffi::c_int;
    sum = 0 as ::core::ffi::c_longlong;
    stackBackup(intStack);
    loop {
        item = stackPop(intStack) as *mut ::core::ffi::c_int;
        if item.is_null() {
            break;
        }
        sum += ((*item - avg) * (*item - avg)) as ::core::ffi::c_longlong;
    }
    *SD = sqrt(
        (sum / (num - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong) as ::core::ffi::c_double,
    ) as ::core::ffi::c_int;
    if SD.is_null() {
        return avg;
    }
    stackRecover(intStack);
    num = 0 as ::core::ffi::c_int;
    sum = num as ::core::ffi::c_longlong;
    loop {
        item = stackPop(intStack) as *mut ::core::ffi::c_int;
        if item.is_null() {
            break;
        }
        if abs(*item - avg) < 3 as ::core::ffi::c_int * *SD {
            sum += *item as ::core::ffi::c_longlong;
            num += 1;
        }
    }
    avg = (sum / num as ::core::ffi::c_longlong) as ::core::ffi::c_int;
    return avg;
}
#[no_mangle]
pub unsafe extern "C" fn getTwinCtg(mut ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return ctg
        .wrapping_add((*contig_array.offset(ctg as isize)).bal_edge() as ::core::ffi::c_uint)
        .wrapping_sub(1 as ::core::ffi::c_uint);
}
#[no_mangle]
pub unsafe extern "C" fn isSmallerThanTwin(mut ctg: ::core::ffi::c_uint) -> boolean {
    return ((*contig_array.offset(ctg as isize)).bal_edge() as ::core::ffi::c_int
        > 1 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn isLargerThanTwin(mut ctg: ::core::ffi::c_uint) -> boolean {
    return (((*contig_array.offset(ctg as isize)).bal_edge() as ::core::ffi::c_int)
        < 1 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn isSameAsTwin(mut ctg: ::core::ffi::c_uint) -> boolean {
    return ((*contig_array.offset(ctg as isize)).bal_edge() as ::core::ffi::c_int
        == 1 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
