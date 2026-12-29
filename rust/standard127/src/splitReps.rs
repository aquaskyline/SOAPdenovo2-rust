use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn exit(_: ::core::ffi::c_int) -> !;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn getArcBetween(
        from_ed: ::core::ffi::c_uint,
        to_ed: ::core::ffi::c_uint,
    ) -> *mut ARC;
    fn allocateArc(edgeid: ::core::ffi::c_uint) -> *mut ARC;
    fn removeDeadArcs();
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn EdSmallerThanTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    fn EdSameAsTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    static mut num_ed: ::core::ffi::c_uint;
    static mut extraEdgeNum: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut markersArray: *mut ::core::ffi::c_longlong;
}
pub type __int64_t = i64;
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
pub struct readinterval {
    pub readid: ::core::ffi::c_int,
    pub edgeid: ::core::ffi::c_uint,
    pub start: ::core::ffi::c_int,
    pub bal_rv: *mut readinterval,
    pub nextOnEdge: *mut readinterval,
    pub prevOnEdge: *mut readinterval,
    pub nextInRead: *mut readinterval,
    pub prevInRead: *mut readinterval,
}
pub type READINTERVAL = readinterval;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct arc {
    pub to_ed: ::core::ffi::c_uint,
    pub multiplicity: ::core::ffi::c_uint,
    pub prev: *mut arc,
    pub next: *mut arc,
    pub bal_arc: *mut arc,
    pub nextInLookupTable: *mut arc,
}
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct edge {
    pub from_vt: ::core::ffi::c_uint,
    pub to_vt: ::core::ffi::c_uint,
    pub length: ::core::ffi::c_int,
    #[bitfield(name = "cvg", ty = "::core::ffi::c_ushort", bits = "0..=13")]
    #[bitfield(name = "bal_edge", ty = "::core::ffi::c_ushort", bits = "14..=15")]
    #[bitfield(name = "multi", ty = "::core::ffi::c_ushort", bits = "16..=29")]
    #[bitfield(name = "deleted", ty = "::core::ffi::c_ushort", bits = "30..=30")]
    #[bitfield(name = "flag", ty = "::core::ffi::c_ushort", bits = "31..=31")]
    pub cvg_bal_edge_multi_deleted_flag: [u8; 4],
    pub seq: *mut ::core::ffi::c_char,
    pub rv: *mut READINTERVAL,
    pub arcs: *mut arc,
    pub markers: *mut ::core::ffi::c_longlong,
}
pub type EDGE = edge;
pub type ARC = arc;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
static mut MAX_BRANCH_NUM: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
static mut involved: [::core::ffi::c_uint; 2049] = [0; 2049];
static mut lefts: [::core::ffi::c_uint; 1024] = [0; 1024];
static mut rights: [::core::ffi::c_uint; 1024] = [0; 1024];
static mut gothrough: [[::core::ffi::c_uchar; 1024]; 1024] = [[0; 1024]; 1024];
unsafe extern "C" fn interferingCheck(
    mut edgeno: ::core::ffi::c_uint,
    mut repTimes: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    involved[0 as ::core::ffi::c_int as usize] = edgeno;
    i = 1 as ::core::ffi::c_int;
    j = 0 as ::core::ffi::c_int;
    while j < repTimes {
        let fresh22 = i;
        i = i + 1;
        involved[fresh22 as usize] = lefts[j as usize];
        j += 1;
    }
    j = 0 as ::core::ffi::c_int;
    while j < repTimes {
        let fresh23 = i;
        i = i + 1;
        involved[fresh23 as usize] = rights[j as usize];
        j += 1;
    }
    j = 0 as ::core::ffi::c_int;
    while j < i - 1 as ::core::ffi::c_int {
        t = j + 1 as ::core::ffi::c_int;
        while t < i {
            if involved[j as usize] == involved[t as usize] {
                return 1 as boolean;
            }
            t += 1;
        }
        j += 1;
    }
    j = 0 as ::core::ffi::c_int;
    while j < i {
        bal_ed = getTwinEdge(involved[j as usize]);
        t = 0 as ::core::ffi::c_int;
        while t < i {
            if bal_ed == involved[t as usize] {
                return 1 as boolean;
            }
            t += 1;
        }
        j += 1;
    }
    return 0 as boolean;
}
unsafe extern "C" fn arcCounts(
    mut edgeid: ::core::ffi::c_uint,
    mut num: *mut ::core::ffi::c_uint,
) -> *mut ARC {
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut firstValidArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    arc = (*edge_array.offset(edgeid as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        if (*arc).to_ed > 0 as ::core::ffi::c_uint {
            count = count.wrapping_add(1);
        }
        if count == 1 as ::core::ffi::c_uint {
            firstValidArc = arc;
        }
        arc = (*arc).next as *mut ARC;
    }
    *num = count;
    return firstValidArc;
}
unsafe extern "C" fn readOnEdge(
    mut readid: ::core::ffi::c_longlong,
    mut edge: ::core::ffi::c_uint,
) -> boolean {
    let mut index: ::core::ffi::c_int = 0;
    let mut markNum: ::core::ffi::c_int = 0;
    let mut marklist: *mut ::core::ffi::c_longlong = ::core::ptr::null_mut::<
        ::core::ffi::c_longlong,
    >();
    if !(*edge_array.offset(edge as isize)).markers.is_null() {
        markNum = (*edge_array.offset(edge as isize)).multi() as ::core::ffi::c_int;
        marklist = (*edge_array.offset(edge as isize)).markers;
    } else {
        return 0 as boolean
    }
    index = 0 as ::core::ffi::c_int;
    while index < markNum {
        if readid == *marklist.offset(index as isize) {
            return 1 as boolean;
        }
        index += 1;
    }
    return 0 as boolean;
}
unsafe extern "C" fn cntByReads(
    mut left: ::core::ffi::c_uint,
    mut middle: ::core::ffi::c_uint,
    mut right: ::core::ffi::c_uint,
) -> ::core::ffi::c_longlong {
    let mut markNum: ::core::ffi::c_int = 0;
    let mut marklist: *mut ::core::ffi::c_longlong = ::core::ptr::null_mut::<
        ::core::ffi::c_longlong,
    >();
    if !(*edge_array.offset(left as isize)).markers.is_null() {
        markNum = (*edge_array.offset(left as isize)).multi() as ::core::ffi::c_int;
        marklist = (*edge_array.offset(left as isize)).markers;
    } else {
        return 0 as ::core::ffi::c_longlong
    }
    let mut index: ::core::ffi::c_int = 0;
    let mut readid: ::core::ffi::c_longlong = 0;
    index = 0 as ::core::ffi::c_int;
    while index < markNum {
        readid = *marklist.offset(index as isize);
        if readOnEdge(readid, middle) as ::core::ffi::c_int != 0
            && readOnEdge(readid, right) as ::core::ffi::c_int != 0
        {
            return readid;
        }
        index += 1;
    }
    return 0 as ::core::ffi::c_longlong;
}
#[no_mangle]
pub unsafe extern "C" fn solvable(
    mut edgeno: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    if EdSameAsTwin(edgeno) as ::core::ffi::c_int != 0
        || (*edge_array.offset(edgeno as isize)).multi() as ::core::ffi::c_int
            == 255 as ::core::ffi::c_int
    {
        return 0 as ::core::ffi::c_uint;
    }
    let mut bal_ed: ::core::ffi::c_uint = getTwinEdge(edgeno);
    let mut arcRight_n: ::core::ffi::c_uint = 0;
    let mut arcLeft_n: ::core::ffi::c_uint = 0;
    let mut counter: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut branch: ::core::ffi::c_uint = 0;
    let mut bal_branch: ::core::ffi::c_uint = 0;
    let mut parcL: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut parcR: *mut ARC = ::core::ptr::null_mut::<ARC>();
    parcL = arcCounts(bal_ed, &raw mut arcLeft_n);
    if arcLeft_n < 2 as ::core::ffi::c_uint {
        return 0 as ::core::ffi::c_uint;
    }
    parcR = arcCounts(edgeno, &raw mut arcRight_n);
    if arcLeft_n != arcRight_n {
        return 0 as ::core::ffi::c_uint;
    }
    arcRight_n = 0 as ::core::ffi::c_uint;
    while !parcR.is_null() {
        if (*parcR).to_ed == 0 as ::core::ffi::c_uint {
            parcR = (*parcR).next as *mut ARC;
        } else {
            branch = (*parcR).to_ed;
            if EdSameAsTwin(branch) as ::core::ffi::c_int != 0
                || (*edge_array.offset(branch as isize)).multi() as ::core::ffi::c_int
                    == 255 as ::core::ffi::c_int
            {
                return 0 as ::core::ffi::c_uint;
            }
            let fresh24 = arcRight_n;
            arcRight_n = arcRight_n.wrapping_add(1);
            rights[fresh24 as usize] = branch;
            if arcRight_n >= MAX_BRANCH_NUM as ::core::ffi::c_uint {
                fprintf(
                    __stderrp,
                    b"ERROR: right arc number is bigger than the max %d.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    MAX_BRANCH_NUM,
                );
                exit(-(1 as ::core::ffi::c_int));
            }
            bal_branch = getTwinEdge(branch);
            arcCounts(bal_branch, &raw mut counter);
            if counter != 1 as ::core::ffi::c_uint {
                return 0 as ::core::ffi::c_uint;
            }
            parcR = (*parcR).next as *mut ARC;
        }
    }
    arcLeft_n = 0 as ::core::ffi::c_uint;
    while !parcL.is_null() {
        if (*parcL).to_ed == 0 as ::core::ffi::c_uint {
            parcL = (*parcL).next as *mut ARC;
        } else {
            branch = (*parcL).to_ed;
            if EdSameAsTwin(branch) as ::core::ffi::c_int != 0
                || (*edge_array.offset(branch as isize)).multi() as ::core::ffi::c_int
                    == 255 as ::core::ffi::c_int
            {
                return 0 as ::core::ffi::c_uint;
            }
            bal_branch = getTwinEdge(branch);
            let fresh25 = arcLeft_n;
            arcLeft_n = arcLeft_n.wrapping_add(1);
            lefts[fresh25 as usize] = bal_branch;
            if arcLeft_n >= MAX_BRANCH_NUM as ::core::ffi::c_uint {
                fprintf(
                    __stderrp,
                    b"ERROR: left arc number is bigger than the max %d.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    MAX_BRANCH_NUM,
                );
                exit(-(1 as ::core::ffi::c_int));
            }
            arcCounts(bal_branch, &raw mut counter);
            if counter != 1 as ::core::ffi::c_uint {
                return 0 as ::core::ffi::c_uint;
            }
            parcL = (*parcL).next as *mut ARC;
        }
    }
    i = 0 as ::core::ffi::c_uint;
    while i < arcLeft_n {
        counter = 0 as ::core::ffi::c_uint;
        j = 0 as ::core::ffi::c_uint;
        while j < arcRight_n {
            gothrough[i as usize][j as usize] = (if cntByReads(
                lefts[i as usize],
                edgeno,
                rights[j as usize],
            ) == 0 as ::core::ffi::c_longlong
            {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uchar;
            counter = counter
                .wrapping_add(gothrough[i as usize][j as usize] as ::core::ffi::c_uint);
            if counter > 1 as ::core::ffi::c_uint {
                return 0 as ::core::ffi::c_uint;
            }
            j = j.wrapping_add(1);
        }
        if counter != 1 as ::core::ffi::c_uint {
            return 0 as ::core::ffi::c_uint;
        }
        i = i.wrapping_add(1);
    }
    j = 0 as ::core::ffi::c_uint;
    while j < arcRight_n {
        counter = 0 as ::core::ffi::c_uint;
        i = 0 as ::core::ffi::c_uint;
        while i < arcLeft_n {
            counter = counter
                .wrapping_add(gothrough[i as usize][j as usize] as ::core::ffi::c_uint);
            i = i.wrapping_add(1);
        }
        if counter != 1 as ::core::ffi::c_uint {
            return 0 as ::core::ffi::c_uint;
        }
        j = j.wrapping_add(1);
    }
    return arcLeft_n;
}
unsafe extern "C" fn cp1edge(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut length: ::core::ffi::c_int = (*edge_array.offset(source as isize)).length;
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut index: ::core::ffi::c_int = 0;
    let mut bal_source: ::core::ffi::c_uint = getTwinEdge(source);
    let mut bal_target: ::core::ffi::c_uint = 0;
    if bal_source > source {
        bal_target = target.wrapping_add(1 as ::core::ffi::c_uint);
    } else {
        bal_target = target;
        target = target.wrapping_add(1 as ::core::ffi::c_uint);
    }
    tightSeq = ckalloc(
        ((length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int;
    while index < length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
        *tightSeq.offset(index as isize) = *(*edge_array.offset(source as isize))
            .seq
            .offset(index as isize);
        index += 1;
    }
    (*edge_array.offset(target as isize)).length = length;
    let ref mut fresh6 = *edge_array.offset(target as isize);
    (*fresh6)
        .set_cvg((*edge_array.offset(source as isize)).cvg() as ::core::ffi::c_ushort);
    (*edge_array.offset(target as isize)).to_vt = (*edge_array.offset(source as isize))
        .to_vt;
    (*edge_array.offset(target as isize)).from_vt = (*edge_array.offset(source as isize))
        .from_vt;
    let ref mut fresh7 = (*edge_array.offset(target as isize)).seq;
    *fresh7 = tightSeq;
    let ref mut fresh8 = *edge_array.offset(target as isize);
    (*fresh8)
        .set_bal_edge(
            (*edge_array.offset(source as isize)).bal_edge() as ::core::ffi::c_ushort,
        );
    let ref mut fresh9 = (*edge_array.offset(target as isize)).rv;
    *fresh9 = ::core::ptr::null_mut::<READINTERVAL>();
    let ref mut fresh10 = (*edge_array.offset(target as isize)).arcs;
    *fresh10 = ::core::ptr::null_mut::<arc>();
    let ref mut fresh11 = (*edge_array.offset(target as isize)).markers;
    *fresh11 = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
    let ref mut fresh12 = *edge_array.offset(target as isize);
    (*fresh12).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh13 = *edge_array.offset(target as isize);
    (*fresh13).set_deleted(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    tightSeq = ckalloc(
        ((length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    index = 0 as ::core::ffi::c_int;
    while index < length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
        *tightSeq.offset(index as isize) = *(*edge_array.offset(bal_source as isize))
            .seq
            .offset(index as isize);
        index += 1;
    }
    (*edge_array.offset(bal_target as isize)).length = length;
    let ref mut fresh14 = *edge_array.offset(bal_target as isize);
    (*fresh14)
        .set_cvg(
            (*edge_array.offset(bal_source as isize)).cvg() as ::core::ffi::c_ushort,
        );
    (*edge_array.offset(bal_target as isize)).to_vt = (*edge_array
        .offset(bal_source as isize))
        .to_vt;
    (*edge_array.offset(bal_target as isize)).from_vt = (*edge_array
        .offset(bal_source as isize))
        .from_vt;
    let ref mut fresh15 = (*edge_array.offset(bal_target as isize)).seq;
    *fresh15 = tightSeq;
    let ref mut fresh16 = *edge_array.offset(bal_target as isize);
    (*fresh16)
        .set_bal_edge(
            (*edge_array.offset(bal_source as isize)).bal_edge() as ::core::ffi::c_ushort,
        );
    let ref mut fresh17 = (*edge_array.offset(bal_target as isize)).rv;
    *fresh17 = ::core::ptr::null_mut::<READINTERVAL>();
    let ref mut fresh18 = (*edge_array.offset(bal_target as isize)).arcs;
    *fresh18 = ::core::ptr::null_mut::<arc>();
    let ref mut fresh19 = (*edge_array.offset(bal_target as isize)).markers;
    *fresh19 = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
    let ref mut fresh20 = *edge_array.offset(bal_target as isize);
    (*fresh20).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh21 = *edge_array.offset(bal_target as isize);
    (*fresh21).set_deleted(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    return target;
}
unsafe extern "C" fn moveArc2cp(
    mut leftEd: ::core::ffi::c_uint,
    mut rightEd: ::core::ffi::c_uint,
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut bal_left: ::core::ffi::c_uint = getTwinEdge(leftEd);
    let mut bal_right: ::core::ffi::c_uint = getTwinEdge(rightEd);
    let mut bal_source: ::core::ffi::c_uint = getTwinEdge(source);
    let mut bal_target: ::core::ffi::c_uint = getTwinEdge(target);
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut newArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut twinArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    arc = getArcBetween(leftEd, source);
    (*arc).to_ed = 0 as ::core::ffi::c_uint;
    newArc = allocateArc(target);
    (*newArc).multiplicity = (*arc).multiplicity;
    (*newArc).prev = ::core::ptr::null_mut::<arc>();
    (*newArc).next = (*edge_array.offset(leftEd as isize)).arcs;
    if !(*edge_array.offset(leftEd as isize)).arcs.is_null() {
        let ref mut fresh0 = (*(*edge_array.offset(leftEd as isize)).arcs).prev;
        *fresh0 = newArc as *mut arc;
    }
    let ref mut fresh1 = (*edge_array.offset(leftEd as isize)).arcs;
    *fresh1 = newArc as *mut arc;
    arc = getArcBetween(bal_source, bal_left);
    (*arc).to_ed = 0 as ::core::ffi::c_uint;
    twinArc = allocateArc(bal_left);
    (*twinArc).multiplicity = (*arc).multiplicity;
    (*twinArc).prev = ::core::ptr::null_mut::<arc>();
    (*twinArc).next = ::core::ptr::null_mut::<arc>();
    let ref mut fresh2 = (*edge_array.offset(bal_target as isize)).arcs;
    *fresh2 = twinArc as *mut arc;
    (*newArc).bal_arc = twinArc as *mut arc;
    (*twinArc).bal_arc = newArc as *mut arc;
    arc = getArcBetween(source, rightEd);
    (*arc).to_ed = 0 as ::core::ffi::c_uint;
    newArc = allocateArc(rightEd);
    (*newArc).multiplicity = (*arc).multiplicity;
    (*newArc).prev = ::core::ptr::null_mut::<arc>();
    (*newArc).next = ::core::ptr::null_mut::<arc>();
    let ref mut fresh3 = (*edge_array.offset(target as isize)).arcs;
    *fresh3 = newArc as *mut arc;
    arc = getArcBetween(bal_right, bal_source);
    (*arc).to_ed = 0 as ::core::ffi::c_uint;
    twinArc = allocateArc(bal_target);
    (*twinArc).multiplicity = (*arc).multiplicity;
    (*twinArc).prev = ::core::ptr::null_mut::<arc>();
    (*twinArc).next = (*edge_array.offset(bal_right as isize)).arcs;
    if !(*edge_array.offset(bal_right as isize)).arcs.is_null() {
        let ref mut fresh4 = (*(*edge_array.offset(bal_right as isize)).arcs).prev;
        *fresh4 = twinArc as *mut arc;
    }
    let ref mut fresh5 = (*edge_array.offset(bal_right as isize)).arcs;
    *fresh5 = twinArc as *mut arc;
    (*newArc).bal_arc = twinArc as *mut arc;
    (*twinArc).bal_arc = newArc as *mut arc;
}
unsafe extern "C" fn split1edge(
    mut edgeno: ::core::ffi::c_uint,
    mut repTimes: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut target: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_int;
    while i < repTimes {
        j = 0 as ::core::ffi::c_int;
        while j < repTimes {
            if gothrough[i as usize][j as usize] as ::core::ffi::c_int
                > 0 as ::core::ffi::c_int
            {
                break;
            }
            j += 1;
        }
        target = cp1edge(edgeno, extraEdgeNum);
        moveArc2cp(lefts[i as usize], rights[j as usize], edgeno, target);
        extraEdgeNum = extraEdgeNum.wrapping_add(2 as ::core::ffi::c_uint);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn solveReps() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut repTime: ::core::ffi::c_uint = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut flag: boolean = 0;
    extraEdgeNum = num_ed.wrapping_add(1 as ::core::ffi::c_uint);
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        repTime = solvable(i);
        if !(repTime == 0 as ::core::ffi::c_uint) {
            flag = interferingCheck(i, repTime as ::core::ffi::c_int);
            if !(flag != 0) {
                split1edge(i, repTime as ::core::ffi::c_int);
                counter += 1;
                if EdSmallerThanTwin(i) != 0 {
                    i = i.wrapping_add(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%d repeat(s) are solvable, %d more edge(s).\n\0" as *const u8
            as *const ::core::ffi::c_char,
        counter,
        extraEdgeNum.wrapping_sub(1 as ::core::ffi::c_uint).wrapping_sub(num_ed),
    );
    num_ed = extraEdgeNum.wrapping_sub(1 as ::core::ffi::c_uint);
    removeDeadArcs();
    if !markersArray.is_null() {
        free(markersArray as *mut ::core::ffi::c_void);
        markersArray = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
    }
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
