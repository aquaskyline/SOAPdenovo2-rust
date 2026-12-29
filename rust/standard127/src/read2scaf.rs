use ::c2rust_bitfields;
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
    fn free(_: *mut ::core::ffi::c_void);
    fn stackBackup(astack: *mut STACK);
    fn stackPush(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn stackPop(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn freeStack(astack: *mut STACK);
    fn emptyStack(astack: *mut STACK);
    fn createStack(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut STACK;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    static mut overlaplen: ::core::ffi::c_int;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut orig2new: boolean;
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
static mut Ncounter: ::core::ffi::c_int = 0;
static mut allGaps: ::core::ffi::c_int = 0;
static mut scafBufSize: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
static mut ctgStackBuffer: *mut *mut STACK = ::core::ptr::null::<*mut STACK>()
    as *mut *mut STACK;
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
    }
    stackBackup(dStack);
}
unsafe extern "C" fn initStackBuf(
    mut ctgStackBuffer_0: *mut *mut STACK,
    mut scafBufSize_0: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < scafBufSize_0 {
        let ref mut fresh7 = *ctgStackBuffer_0.offset(i as isize);
        *fresh7 = createStack(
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
unsafe extern "C" fn mapCtg2Scaf(mut scafInBuf_0: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut scafID: ::core::ffi::c_int = 0;
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut ctgsStack: *mut STACK = ::core::ptr::null_mut::<STACK>();
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_int;
    while i < scafInBuf_0 {
        scafID = scafCounter + i + 1 as ::core::ffi::c_int;
        ctgsStack = *ctgStackBuffer.offset(i as isize);
        loop {
            actg = stackPop(ctgsStack) as *mut CTGinSCAF;
            if actg.is_null() {
                break;
            }
            ctg = (*actg).ctgID;
            bal_ctg = getTwinCtg(ctg);
            if (*contig_array.offset(ctg as isize)).from_vt != 0 as ::core::ffi::c_uint {
                let ref mut fresh3 = *contig_array.offset(ctg as isize);
                (*fresh3).set_multi(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh4 = *contig_array.offset(bal_ctg as isize);
                (*fresh4).set_multi(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            } else {
                (*contig_array.offset(ctg as isize)).from_vt = scafID
                    as ::core::ffi::c_uint;
                (*contig_array.offset(ctg as isize)).to_vt = (*actg).start
                    as ::core::ffi::c_uint;
                let ref mut fresh5 = *contig_array.offset(ctg as isize);
                (*fresh5).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                (*contig_array.offset(bal_ctg as isize)).from_vt = scafID
                    as ::core::ffi::c_uint;
                (*contig_array.offset(bal_ctg as isize)).to_vt = (*actg).start
                    as ::core::ffi::c_uint;
                let ref mut fresh6 = *contig_array.offset(bal_ctg as isize);
                (*fresh6).set_flag(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn locateContigOnscaff(mut graphfile: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut actg: *mut CTGinSCAF = ::core::ptr::null_mut::<CTGinSCAF>();
    let mut ctgStack: *mut STACK = ::core::ptr::null_mut::<STACK>();
    let mut aStack: *mut STACK = ::core::ptr::null_mut::<STACK>();
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut counter: ::core::ffi::c_int = 0;
    let mut overallLen: ::core::ffi::c_int = 0;
    let mut starter: ::core::ffi::c_int = 0;
    let mut prev_start: ::core::ffi::c_int = 0;
    let mut gapN: ::core::ffi::c_int = 0;
    let mut scafLen: ::core::ffi::c_int = 0;
    let mut ctg: ::core::ffi::c_uint = 0;
    let mut prev_ctg: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    ctg = 1 as ::core::ffi::c_uint;
    while ctg <= num_ctg {
        (*contig_array.offset(ctg as isize)).from_vt = 0 as ::core::ffi::c_uint;
        let ref mut fresh0 = *contig_array.offset(ctg as isize);
        (*fresh0).set_multi(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
        ctg = ctg.wrapping_add(1);
    }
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
    ctgStackBuffer = ckalloc(
        (scafBufSize as usize)
            .wrapping_mul(::core::mem::size_of::<*mut STACK>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut STACK;
    initStackBuf(ctgStackBuffer, scafBufSize);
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
                let fresh1 = scafInBuf;
                scafInBuf = scafInBuf + 1;
                aStack = *ctgStackBuffer.offset(fresh1 as isize);
                reverseStack(aStack, ctgStack);
                if scafInBuf == scafBufSize {
                    mapCtg2Scaf(scafInBuf);
                    scafCounter += scafInBuf;
                    scafInBuf = 0 as ::core::ffi::c_int;
                }
                if index % 1000 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    fprintf(
                        __stderrp,
                        b"Processed %d scaffolds.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        index,
                    );
                }
            }
            prev_ctg = 0 as ::core::ffi::c_uint;
            scafLen = prev_ctg as ::core::ffi::c_int;
            emptyStack(ctgStack);
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(9 as ::core::ffi::c_int as isize),
                b"%d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut index,
                &raw mut counter,
                &raw mut overallLen,
            );
        } else {
            if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'G' as i32
            {
                continue;
            }
            if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int >= '0' as i32
                && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    <= '9' as i32
            {
                sscanf(
                    &raw mut line as *mut ::core::ffi::c_char,
                    b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut ctg,
                    &raw mut starter,
                );
                actg = stackPush(ctgStack) as *mut CTGinSCAF;
                (*actg).ctgID = ctg;
                if prev_ctg == 0 {
                    (*actg).start = scafLen;
                    (*actg).end = (((*actg).start + overlaplen) as ::core::ffi::c_uint)
                        .wrapping_add((*contig_array.offset(ctg as isize)).length)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
                } else {
                    gapN = starter - prev_start
                        - (*contig_array.offset(prev_ctg as isize)).length
                            as ::core::ffi::c_int;
                    gapN = if gapN < 1 as ::core::ffi::c_int {
                        1 as ::core::ffi::c_int
                    } else {
                        gapN
                    };
                    (*actg).start = scafLen + gapN;
                    (*actg).end = ((*actg).start as ::core::ffi::c_uint)
                        .wrapping_add((*contig_array.offset(ctg as isize)).length)
                        .wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
                }
                scafLen = (*actg).end + 1 as ::core::ffi::c_int;
                prev_ctg = ctg;
                prev_start = starter;
            }
        }
    }
    if index != 0 {
        let fresh2 = scafInBuf;
        scafInBuf = scafInBuf + 1;
        aStack = *ctgStackBuffer.offset(fresh2 as isize);
        reverseStack(aStack, ctgStack);
        mapCtg2Scaf(scafInBuf);
    }
    gapN = 0 as ::core::ffi::c_int;
    ctg = 1 as ::core::ffi::c_uint;
    while ctg <= num_ctg {
        if !((*contig_array.offset(ctg as isize)).from_vt == 0 as ::core::ffi::c_uint
            || (*contig_array.offset(ctg as isize)).multi() as ::core::ffi::c_int
                == 1 as ::core::ffi::c_int)
        {
            gapN += 1;
        }
        ctg = ctg.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"\nDone with %d scaffolds, %d contigs in Scaffolld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        index,
        gapN,
    );
    fclose(fp);
    freeStack(ctgStack);
    freeStackBuf(ctgStackBuffer, scafBufSize);
    free(ctgStackBuffer as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn contigElligible(mut contigno: ::core::ffi::c_uint) -> boolean {
    let mut ctg: ::core::ffi::c_uint = *index_array.offset(contigno as isize);
    if (*contig_array.offset(ctg as isize)).from_vt == 0 as ::core::ffi::c_uint
        || (*contig_array.offset(ctg as isize)).multi() as ::core::ffi::c_int
            == 1 as ::core::ffi::c_int
    {
        return 0 as boolean
    } else {
        return 1 as boolean
    };
}
unsafe extern "C" fn output1read(
    mut fo: *mut FILE,
    mut readno: ::core::ffi::c_longlong,
    mut contigno: ::core::ffi::c_uint,
    mut pos: ::core::ffi::c_int,
) {
    let mut ctg: ::core::ffi::c_uint = *index_array.offset(contigno as isize);
    let mut posOnScaf: ::core::ffi::c_int = 0;
    let mut orien: ::core::ffi::c_char = 0;
    pos = if pos < 0 as ::core::ffi::c_int { 0 as ::core::ffi::c_int } else { pos };
    if (*contig_array.offset(ctg as isize)).flag() as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        posOnScaf = (*contig_array.offset(ctg as isize))
            .to_vt
            .wrapping_add(pos as ::core::ffi::c_uint)
            .wrapping_sub(overlaplen as ::core::ffi::c_uint) as ::core::ffi::c_int;
        orien = '+' as i32 as ::core::ffi::c_char;
    } else {
        posOnScaf = (*contig_array.offset(ctg as isize))
            .to_vt
            .wrapping_add((*contig_array.offset(ctg as isize)).length)
            .wrapping_sub(pos as ::core::ffi::c_uint) as ::core::ffi::c_int;
        orien = '-' as i32 as ::core::ffi::c_char;
    }
    fprintf(
        fo,
        b"%lld\t%d\t%d\t%c\n\0" as *const u8 as *const ::core::ffi::c_char,
        readno,
        (*contig_array.offset(ctg as isize)).from_vt,
        posOnScaf,
        orien as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn locateReadOnScaf(mut graphfile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fo: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut readno: ::core::ffi::c_longlong = 0;
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut pre_readno: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut contigno: ::core::ffi::c_uint = 0;
    let mut pre_contigno: ::core::ffi::c_uint = 0;
    let mut pre_pos: ::core::ffi::c_int = 0;
    let mut pos: ::core::ffi::c_int = 0;
    locateContigOnscaff(graphfile);
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.readOnContig\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.readOnScaf\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fo = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if orig2new == 0 {
        convertIndex();
        orig2new = 1 as boolean;
    }
    fgets(&raw mut line as *mut ::core::ffi::c_char, 1024 as ::core::ffi::c_int, fp);
    while !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            1024 as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%lld %d %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut readno,
            &raw mut contigno,
            &raw mut pos,
        );
        if readno % 2 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong
            && pre_readno == readno - 1 as ::core::ffi::c_longlong
            && contigElligible(pre_contigno) as ::core::ffi::c_int != 0
            && contigElligible(contigno) as ::core::ffi::c_int != 0
        {
            output1read(fo, pre_readno, pre_contigno, pre_pos);
            output1read(fo, readno, contigno, pos);
            counter += 1;
        }
        pre_readno = readno;
        pre_contigno = contigno;
        pre_pos = pos;
    }
    fprintf(
        __stderrp,
        b"%lld pair(s) on contig\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
    );
    fclose(fp);
    fclose(fo);
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
