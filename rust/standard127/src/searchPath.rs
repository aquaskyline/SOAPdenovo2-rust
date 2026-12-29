use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    static mut contig_array: *mut CONTIG;
    static mut num_trace: ::core::ffi::c_int;
    static mut found_routes: *mut *mut ::core::ffi::c_uint;
    static mut so_far: *mut ::core::ffi::c_uint;
    static mut max_n_routes: ::core::ffi::c_int;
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
static mut trace_limit: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn traceAlongMaskedCnt(
    mut destE: ::core::ffi::c_uint,
    mut currE: ::core::ffi::c_uint,
    mut max_steps: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut max: ::core::ffi::c_int,
    mut index: ::core::ffi::c_int,
    mut len: ::core::ffi::c_int,
    mut num_route: *mut ::core::ffi::c_int,
) {
    num_trace += 1;
    if num_trace > trace_limit || *num_route >= max_n_routes {
        return;
    }
    let mut array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut num: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    if index > 0 as ::core::ffi::c_int {
        length = (len as ::core::ffi::c_uint)
            .wrapping_add((*contig_array.offset(currE as isize)).length)
            as ::core::ffi::c_int;
    } else {
        length = 0 as ::core::ffi::c_int;
    }
    if index > max_steps || length > max {
        return;
    }
    if index > 0 as ::core::ffi::c_int {
        *so_far.offset((index - 1 as ::core::ffi::c_int) as isize) = currE;
    }
    if currE == destE && index == 0 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"The traceAlongMaskedCnt: start and destination are the same.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if currE == destE && length >= min && length <= max {
        num = *num_route;
        array = *found_routes.offset(num as isize);
        i = 0 as ::core::ffi::c_int;
        while i < index {
            *array.offset(i as isize) = *so_far.offset(i as isize);
            i += 1;
        }
        if index < max_steps {
            *array.offset(index as isize) = 0 as ::core::ffi::c_uint;
        }
        num += 1;
        *num_route = num;
    }
    ite_cnt = (*contig_array.offset(currE as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).mask() == 0 || (*ite_cnt).deleted() as ::core::ffi::c_int != 0 {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            traceAlongMaskedCnt(
                destE,
                (*ite_cnt).contigID,
                max_steps,
                min,
                max,
                index + 1 as ::core::ffi::c_int,
                length + (*ite_cnt).gapLen,
                num_route,
            );
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn traceAlongConnect(
    mut destE: ::core::ffi::c_uint,
    mut currCNT: *mut CONNECT,
    mut max_steps: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut max: ::core::ffi::c_int,
    mut index: ::core::ffi::c_int,
    mut len: ::core::ffi::c_int,
    mut num_route: *mut ::core::ffi::c_int,
) {
    num_trace += 1;
    if num_trace > trace_limit || *num_route >= max_n_routes {
        return;
    }
    let mut array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut currE: ::core::ffi::c_uint = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut ite_cnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    currE = (*currCNT).contigID;
    length = len + (*currCNT).gapLen;
    length = (length as ::core::ffi::c_uint)
        .wrapping_add((*contig_array.offset(currE as isize)).length)
        as ::core::ffi::c_int as ::core::ffi::c_int;
    if index > max_steps || length > max {
        return;
    }
    if currE == destE && index == 1 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"The traceAlongConnect: start and destination are the same.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    *so_far.offset((index - 1 as ::core::ffi::c_int) as isize) = currE;
    if currE == destE && length >= min && length <= max {
        num = *num_route;
        array = *found_routes.offset(num as isize);
        i = 0 as ::core::ffi::c_int;
        while i < index {
            *array.offset(i as isize) = *so_far.offset(i as isize);
            i += 1;
        }
        if index < max_steps {
            *array.offset(index as isize) = 0 as ::core::ffi::c_uint;
        }
        num += 1;
        *num_route = num;
    }
    if !(*currCNT).nextInScaf.is_null() {
        traceAlongConnect(
            destE,
            (*currCNT).nextInScaf as *mut CONNECT,
            max_steps,
            min,
            max,
            index + 1 as ::core::ffi::c_int,
            length,
            num_route,
        );
        return;
    }
    ite_cnt = (*contig_array.offset(currE as isize)).downwardConnect;
    while !ite_cnt.is_null() {
        if (*ite_cnt).mask() as ::core::ffi::c_int != 0
            || (*ite_cnt).deleted() as ::core::ffi::c_int != 0
        {
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        } else {
            traceAlongConnect(
                destE,
                ite_cnt,
                max_steps,
                min,
                max,
                index + 1 as ::core::ffi::c_int,
                length,
                num_route,
            );
            ite_cnt = (*ite_cnt).next as *mut CONNECT;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn traceAlongArc(
    mut destE: ::core::ffi::c_uint,
    mut currE: ::core::ffi::c_uint,
    mut max_steps: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut max: ::core::ffi::c_int,
    mut index: ::core::ffi::c_int,
    mut len: ::core::ffi::c_int,
    mut num_route: *mut ::core::ffi::c_int,
) {
    num_trace += 1;
    if num_trace > trace_limit || *num_route >= max_n_routes {
        return;
    }
    let mut array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut out_ed: ::core::ffi::c_uint = 0;
    let mut vt: ::core::ffi::c_uint = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut pos: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut parc: *mut preARC = ::core::ptr::null_mut::<preARC>();
    pos = index;
    if pos > max_steps || len > max {
        return;
    }
    if currE == destE && pos == 0 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"The traceAlongArc: start and destination are the same.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if pos > 0 as ::core::ffi::c_int {
        *so_far.offset((pos - 1 as ::core::ffi::c_int) as isize) = currE;
    }
    if currE == destE && len >= min {
        num = *num_route;
        array = *found_routes.offset(num as isize);
        i = 0 as ::core::ffi::c_int;
        while i < pos {
            *array.offset(i as isize) = *so_far.offset(i as isize);
            i += 1;
        }
        if pos < max_steps {
            *array.offset(pos as isize) = 0 as ::core::ffi::c_uint;
        }
        num += 1;
        *num_route = num;
    }
    if pos == max_steps || len == max {
        return;
    }
    let fresh0 = pos;
    pos = pos + 1;
    if fresh0 > 0 as ::core::ffi::c_int {
        length = (len as ::core::ffi::c_uint)
            .wrapping_add((*contig_array.offset(currE as isize)).length)
            as ::core::ffi::c_int;
    } else {
        length = len;
    }
    vt = (*contig_array.offset(currE as isize)).to_vt;
    parc = (*contig_array.offset(currE as isize)).arcs;
    while !parc.is_null() {
        out_ed = (*parc).to_ed;
        traceAlongArc(destE, out_ed, max_steps, min, max, pos, length, num_route);
        parc = (*parc).next as *mut preARC;
    }
}
