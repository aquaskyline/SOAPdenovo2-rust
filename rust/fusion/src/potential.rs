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
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn loadUpdatedEdges(graphfile_0: *mut ::core::ffi::c_char);
    fn loadPEgrads(infile: *mut ::core::ffi::c_char);
    fn createCntMemManager();
    fn createCntLookupTable();
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    static mut pes: *mut PE_INFO;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut lineLen: ::core::ffi::c_int;
    static mut graphfile: *mut ::core::ffi::c_char;
    fn inputLinks(
        fp: *mut FILE,
        insertS: ::core::ffi::c_int,
        line: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
#[no_mangle]
pub unsafe extern "C" fn rev_comp(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return *(b as *mut ::core::ffi::c_int) - *(a as *mut ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn potential() {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut flag2: ::core::ffi::c_int = 0;
    loadUpdatedEdges(graphfile);
    if pes.is_null() {
        loadPEgrads(graphfile);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.links\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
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
    fprintf(
        __stderrp,
        b"[%s]before inputLinks loop.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"potential\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_int;
    while i < gradsCounter {
        flag2 = inputLinks(fp, (*pes.offset(i as isize)).insertS, line);
        i += 1;
    }
    fprintf(
        __stderrp,
        b"[%s]links file loaded.\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"potential\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut curr_path: *mut ::core::ffi::c_uint = ckalloc(
        (1000000 as ::core::ffi::c_int as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let mut curr_boarder: ::core::ffi::c_int = 0;
    let mut dist: *mut ::core::ffi::c_uint = ckalloc(
        (10000000 as ::core::ffi::c_int as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let mut predict: *mut ::core::ffi::c_int = ckalloc(
        (1000000 as ::core::ffi::c_int as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    let mut pred_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut used: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_int;
    while i as ::core::ffi::c_uint <= num_ctg {
        if !((*contig_array.offset(i as isize)).inSubGraph() != 0) {
            if (*contig_array.offset(i as isize)).downwardConnect.is_null() {
                let fresh0 = pred_count;
                pred_count = pred_count + 1;
                *predict.offset(fresh0 as isize) =
                    (*contig_array.offset(i as isize)).length as ::core::ffi::c_int;
                let ref mut fresh1 = *contig_array.offset(i as isize);
                (*fresh1).set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh2 =
                    *contig_array.offset(getTwinCtg(i as ::core::ffi::c_uint) as isize);
                (*fresh2).set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                fprintf(
                    __stderrp,
                    b"[%d] traversed %d %d .\n\0" as *const u8 as *const ::core::ffi::c_char,
                    76 as ::core::ffi::c_int,
                    i,
                    getTwinCtg(i as ::core::ffi::c_uint),
                );
                used += 1;
            } else {
                curr_boarder = 0 as ::core::ffi::c_int;
                let mut max_dist: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let ref mut fresh3 = *contig_array.offset(i as isize);
                (*fresh3).set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh4 =
                    *contig_array.offset(getTwinCtg(i as ::core::ffi::c_uint) as isize);
                (*fresh4).set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                fprintf(
                    __stderrp,
                    b"[%d] traversed %d %d .\n\0" as *const u8 as *const ::core::ffi::c_char,
                    97 as ::core::ffi::c_int,
                    i,
                    getTwinCtg(i as ::core::ffi::c_uint),
                );
                used += 1;
                *curr_path.offset(curr_boarder as isize) = i as ::core::ffi::c_uint;
                *dist.offset(curr_boarder as isize) = 0 as ::core::ffi::c_uint;
                while curr_boarder >= 0 as ::core::ffi::c_int {
                    let mut curr_bound: ::core::ffi::c_int = curr_boarder;
                    let fresh5 = curr_boarder;
                    curr_boarder = curr_boarder - 1;
                    let mut curr_node: ::core::ffi::c_int =
                        *curr_path.offset(fresh5 as isize) as ::core::ffi::c_int;
                    let mut base_dist: ::core::ffi::c_int =
                        *dist.offset(curr_bound as isize) as ::core::ffi::c_int;
                    let mut curr_cnt: *mut CONNECT =
                        (*contig_array.offset(curr_node as isize)).downwardConnect;
                    while !curr_cnt.is_null() {
                        if ((*curr_cnt).weight as ::core::ffi::c_int) < 3 as ::core::ffi::c_int
                            || (*contig_array.offset((*curr_cnt).contigID as isize)).inSubGraph()
                                as ::core::ffi::c_int
                                != 0
                            || (*contig_array.offset(getTwinCtg((*curr_cnt).contigID) as isize))
                                .inSubGraph() as ::core::ffi::c_int
                                != 0
                        {
                            curr_cnt = (*curr_cnt).next as *mut CONNECT;
                        } else {
                            curr_boarder += 1;
                            *curr_path.offset(curr_boarder as isize) = (*curr_cnt).contigID;
                            let ref mut fresh6 =
                                *contig_array.offset((*curr_cnt).contigID as isize);
                            (*fresh6)
                                .set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                            let ref mut fresh7 =
                                *contig_array.offset(getTwinCtg((*curr_cnt).contigID) as isize);
                            (*fresh7)
                                .set_inSubGraph(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                            fprintf(
                                __stderrp,
                                b"[%d] traversed %d %d .\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                121 as ::core::ffi::c_int,
                                (*curr_cnt).contigID,
                                getTwinCtg((*curr_cnt).contigID),
                            );
                            used += 1;
                            *dist.offset(curr_boarder as isize) = ((base_dist + (*curr_cnt).gapLen)
                                as ::core::ffi::c_uint)
                                .wrapping_add(
                                    (*contig_array.offset((*curr_cnt).contigID as isize)).length,
                                );
                            if *dist.offset(curr_boarder as isize) > max_dist as ::core::ffi::c_uint
                            {
                                max_dist =
                                    *dist.offset(curr_boarder as isize) as ::core::ffi::c_int;
                            }
                            curr_cnt = (*curr_cnt).next as *mut CONNECT;
                        }
                    }
                }
                len += max_dist;
                if !(*contig_array.offset(getTwinCtg(i as ::core::ffi::c_uint) as isize))
                    .downwardConnect
                    .is_null()
                {
                    curr_boarder = 0 as ::core::ffi::c_int;
                    *curr_path.offset(curr_boarder as isize) = i as ::core::ffi::c_uint;
                    *dist.offset(curr_boarder as isize) = 0 as ::core::ffi::c_uint;
                    while curr_boarder >= 0 as ::core::ffi::c_int {
                        let mut curr_bound_0: ::core::ffi::c_int = curr_boarder;
                        let fresh8 = curr_boarder;
                        curr_boarder = curr_boarder - 1;
                        let mut curr_node_0: ::core::ffi::c_int =
                            *curr_path.offset(fresh8 as isize) as ::core::ffi::c_int;
                        let mut base_dist_0: ::core::ffi::c_int =
                            *dist.offset(curr_bound_0 as isize) as ::core::ffi::c_int;
                        let mut curr_cnt_0: *mut CONNECT =
                            (*contig_array.offset(curr_node_0 as isize)).downwardConnect;
                        while !curr_cnt_0.is_null() {
                            if ((*curr_cnt_0).weight as ::core::ffi::c_int)
                                < 3 as ::core::ffi::c_int
                                || (*contig_array.offset((*curr_cnt_0).contigID as isize))
                                    .inSubGraph()
                                    as ::core::ffi::c_int
                                    != 0
                                || (*contig_array
                                    .offset(getTwinCtg((*curr_cnt_0).contigID) as isize))
                                .inSubGraph()
                                    as ::core::ffi::c_int
                                    != 0
                            {
                                curr_cnt_0 = (*curr_cnt_0).next as *mut CONNECT;
                            } else {
                                curr_boarder += 1;
                                *curr_path.offset(curr_boarder as isize) = (*curr_cnt_0).contigID;
                                let ref mut fresh9 =
                                    *contig_array.offset((*curr_cnt_0).contigID as isize);
                                (*fresh9).set_inSubGraph(
                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                );
                                let ref mut fresh10 = *contig_array
                                    .offset(getTwinCtg((*curr_cnt_0).contigID) as isize);
                                (*fresh10).set_inSubGraph(
                                    1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
                                );
                                fprintf(
                                    __stderrp,
                                    b"[%d] traversed %d %d .\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    164 as ::core::ffi::c_int,
                                    (*curr_cnt_0).contigID,
                                    getTwinCtg((*curr_cnt_0).contigID),
                                );
                                used += 1;
                                *dist.offset(curr_boarder as isize) =
                                    ((base_dist_0 + (*curr_cnt_0).gapLen) as ::core::ffi::c_uint)
                                        .wrapping_add(
                                            (*contig_array.offset((*curr_cnt_0).contigID as isize))
                                                .length,
                                        );
                                if *dist.offset(curr_boarder as isize)
                                    > max_dist as ::core::ffi::c_uint
                                {
                                    max_dist =
                                        *dist.offset(curr_boarder as isize) as ::core::ffi::c_int;
                                }
                                curr_cnt_0 = (*curr_cnt_0).next as *mut CONNECT;
                            }
                        }
                    }
                    len += max_dist;
                }
                if len != 0 as ::core::ffi::c_int {
                    let fresh11 = pred_count;
                    pred_count = pred_count + 1;
                    *predict.offset(fresh11 as isize) = len;
                    fprintf(
                        __stderrp,
                        b"[%s]contig %d effective with length %d.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"potential\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        len,
                    );
                }
                fprintf(
                    __stderrp,
                    b"[%s]contig %d over.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    b"potential\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                );
            }
        }
        i += 1;
    }
    free(line as *mut ::core::ffi::c_void);
    fclose(fp);
    let mut sum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_int;
    while i < pred_count {
        sum += *predict.offset(i as isize) as ::core::ffi::c_longlong;
        i += 1;
    }
    let mut half: ::core::ffi::c_longlong = sum / 2 as ::core::ffi::c_longlong;
    printf(
        b"sum %lld , half  %lld.\n\0" as *const u8 as *const ::core::ffi::c_char,
        sum,
        half,
    );
    qsort(
        predict as *mut ::core::ffi::c_void,
        pred_count as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        Some(
            rev_comp
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    sum = 0 as ::core::ffi::c_longlong;
    i = 0 as ::core::ffi::c_int;
    while i < pred_count {
        printf(
            b"len:\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *predict.offset(i as isize),
        );
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < pred_count {
        sum += *predict.offset(i as isize) as ::core::ffi::c_longlong;
        printf(
            b"len:\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            *predict.offset(i as isize),
        );
        if sum >= half {
            break;
        }
        i += 1;
    }
    printf(
        b"N50 %d , half %lld.\n\0" as *const u8 as *const ::core::ffi::c_char,
        *predict.offset(i as isize),
        half,
    );
    printf(
        b"used contig %d\0" as *const u8 as *const ::core::ffi::c_char,
        used,
    );
}
