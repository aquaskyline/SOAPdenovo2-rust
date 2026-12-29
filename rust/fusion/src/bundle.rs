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
    fn stackPush(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn createStack(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut STACK;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn destroyConnectMem();
    fn loadUpdatedEdges(graphfile_0: *mut ::core::ffi::c_char);
    fn allocateCN(contigId: ::core::ffi::c_uint, gap: ::core::ffi::c_int) -> *mut CONNECT;
    fn loadPEgrads(infile: *mut ::core::ffi::c_char);
    fn getCntBetween(from_ed: ::core::ffi::c_uint, to_ed: ::core::ffi::c_uint) -> *mut CONNECT;
    fn createCntMemManager();
    fn createCntLookupTable();
    fn deleteCntLookupTable();
    fn putCnt2LookupTable(from_c: ::core::ffi::c_uint, cnt: *mut CONNECT);
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn isSameAsTwin(ctg: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut pes: *mut PE_INFO;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut lineLen: ::core::ffi::c_int;
    static mut newCntCounter: ::core::ffi::c_longlong;
    static mut cntLookupTable: *mut *mut CONNECT;
    static mut graphfile: *mut ::core::ffi::c_char;
    static mut bund_threshold: ::core::ffi::c_int;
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
static mut isStack: *mut STACK = ::core::ptr::null::<STACK>() as *mut STACK;
static mut onsameCtgPE: ::core::ffi::c_int = 0;
unsafe extern "C" fn bun1AccuConnect(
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
        let mut i: ::core::ffi::c_int = (*connect).weightNotInherit as ::core::ffi::c_int;
        if (*connect).weightNotInherit as ::core::ffi::c_int + weight <= 255 as ::core::ffi::c_int {
            (*connect).weightNotInherit = ((*connect).weightNotInherit as ::core::ffi::c_int
                + weight) as ::core::ffi::c_uchar;
        } else if ((*connect).weightNotInherit as ::core::ffi::c_int) < 255 as ::core::ffi::c_int {
            (*connect).weightNotInherit = 255 as ::core::ffi::c_uchar;
        }
        while i < (*connect).weightNotInherit as ::core::ffi::c_int {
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
        let mut i_0: ::core::ffi::c_int = 0;
        i_0 = 0 as ::core::ffi::c_int;
        while i_0 < weight {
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
unsafe extern "C" fn in1PE(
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
    bun1AccuConnect(e1, e2, gap, 1 as ::core::ffi::c_int);
    bun1AccuConnect(bal_e2, bal_e1, gap, 1 as ::core::ffi::c_int);
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn inputPE(
    mut fp: *mut FILE,
    mut peGrad: ::core::ffi::c_int,
    mut line: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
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
            b"inputPE\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as ::core::ffi::c_int;
    }
    maxno = (*pes.offset(peGrad as isize)).PE_bound;
    if peGrad == 0 as ::core::ffi::c_int {
        minno = 0 as ::core::ffi::c_longlong;
    } else {
        minno = (*pes.offset((peGrad - 1 as ::core::ffi::c_int) as isize)).PE_bound;
    }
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
            flag = in1PE(pre_contigno, pre_pos, newIndex, pos, PE);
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
        b"inputPE\0" as *const u8 as *const ::core::ffi::c_char,
        peGrad,
    );
    printf(
        b"[%s]Calculating estimated gap size for all connections .\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"inputPE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"[%s]%d PEs of insert size %d loaded .\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"inputPE\0" as *const u8 as *const ::core::ffi::c_char,
        count,
        PE,
    );
    return count;
}
#[no_mangle]
pub unsafe extern "C" fn call_bundle() -> ::core::ffi::c_int {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut linkF: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut j: ::core::ffi::c_uint = 0;
    loadUpdatedEdges(graphfile);
    linkF = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if pes.is_null() {
        loadPEgrads(graphfile);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.readOnContig\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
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
    newCntCounter = 0 as ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        createCntMemManager();
        createCntLookupTable();
        flag += inputPE(fp, i, line);
        flag = 0 as ::core::ffi::c_int;
        j = 1 as ::core::ffi::c_uint;
        while j <= num_ctg {
            let mut tmp: *mut CONNECT = (*contig_array.offset(j as isize)).downwardConnect;
            while !tmp.is_null() {
                free((*tmp).PE as *mut ::core::ffi::c_void);
                tmp = (*tmp).next as *mut CONNECT;
            }
            let ref mut fresh1 = (*contig_array.offset(j as isize)).downwardConnect;
            *fresh1 = ::core::ptr::null_mut::<CONNECT>();
            j = j.wrapping_add(1);
        }
        fclose(linkF);
        i += 1;
    }
    outputBundle(linkF, 1 as ::core::ffi::c_int);
    destroyConnectMem();
    deleteCntLookupTable();
    free(line as *mut ::core::ffi::c_void);
    fclose(fp);
    printf(
        b"[%s]all PEs attached\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"call_bundle\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn outputBundle(mut fp: *mut FILE, mut insertS: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_ctg: ::core::ffi::c_uint = 0;
    let mut bal_toCtg: ::core::ffi::c_uint = 0;
    let mut cnts: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut temp_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        cnts = (*contig_array.offset(i as isize)).downwardConnect;
        bal_ctg = getTwinCtg(i);
        while !cnts.is_null() {
            if (*cnts).weightNotInherit as ::core::ffi::c_int <= bund_threshold {
                cnts = (*cnts).next as *mut CONNECT;
            } else {
                if (*cnts).gapLen < 0 as ::core::ffi::c_int {
                    fprintf(
                        fp,
                        b"%d\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        (*cnts).contigID,
                        (*cnts).gapLen,
                    );
                }
                (*cnts).weightNotInherit = 0 as ::core::ffi::c_uchar;
                bal_toCtg = getTwinCtg((*cnts).contigID);
                temp_cnt = getCntBetween(bal_toCtg, bal_ctg);
                if !temp_cnt.is_null() {
                    (*temp_cnt).weightNotInherit = 0 as ::core::ffi::c_uchar;
                }
                cnts = (*cnts).next as *mut CONNECT;
            }
        }
        i = i.wrapping_add(1);
    }
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
