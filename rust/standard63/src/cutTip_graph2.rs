use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn deleteArc(arc_list: *mut ARC, arc: *mut ARC) -> *mut ARC;
    fn compactEdgeArray();
    fn linearConcatenate2(last: boolean);
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn EdSameAsTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut num_ed: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
static mut caseC: ::core::ffi::c_int = 0;
static mut caseD: ::core::ffi::c_int = 0;
static mut caseA: ::core::ffi::c_int = 0;
static mut caseB: ::core::ffi::c_int = 0;
static mut caseE: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn destroyEdge2(mut edgeid: ::core::ffi::c_uint) {
    let mut bal_ed: ::core::ffi::c_uint = getTwinEdge(edgeid);
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if bal_ed == edgeid {
        (*edge_array.offset(edgeid as isize)).length = 0 as ::core::ffi::c_int;
        return;
    }
    arc = (*edge_array.offset(edgeid as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        (*(*arc).bal_arc).to_ed = 0 as ::core::ffi::c_uint;
        arc = (*arc).next as *mut ARC;
    }
    arc = (*edge_array.offset(bal_ed as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        (*(*arc).bal_arc).to_ed = 0 as ::core::ffi::c_uint;
        arc = (*arc).next as *mut ARC;
    }
    let ref mut fresh0 = (*edge_array.offset(edgeid as isize)).arcs;
    *fresh0 = ::core::ptr::null_mut::<arc>();
    let ref mut fresh1 = (*edge_array.offset(bal_ed as isize)).arcs;
    *fresh1 = ::core::ptr::null_mut::<arc>();
    (*edge_array.offset(edgeid as isize)).length = 0 as ::core::ffi::c_int;
    (*edge_array.offset(bal_ed as isize)).length = 0 as ::core::ffi::c_int;
    let ref mut fresh2 = *edge_array.offset(edgeid as isize);
    (*fresh2).set_deleted(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh3 = *edge_array.offset(bal_ed as isize);
    (*fresh3).set_deleted(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
}
#[no_mangle]
pub unsafe extern "C" fn arcCount2(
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
            if count == 1 as ::core::ffi::c_uint {
                firstValidArc = arc;
            } else if count > 1 as ::core::ffi::c_uint {
                *num = count;
                return firstValidArc;
            }
        }
        arc = (*arc).next as *mut ARC;
    }
    *num = count;
    return firstValidArc;
}
#[no_mangle]
pub unsafe extern "C" fn removeWeakEdges2(
    mut lenCutoff: ::core::ffi::c_int,
    mut multiCutoff: ::core::ffi::c_uint,
    mut mink: ::core::ffi::c_int,
) {
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut arcRight_n: ::core::ffi::c_uint = 0;
    let mut arcLeft_n: ::core::ffi::c_uint = 0;
    let mut arcLeft: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut arcRight: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut round: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    fprintf(
        __stderrp,
        b"Start to destroy weak inner edges.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    counter = 1 as ::core::ffi::c_int;
    while counter != 0 {
        counter = 0 as ::core::ffi::c_int;
        i = 1 as ::core::ffi::c_uint;
        while i <= num_ed {
            if !((*edge_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0
                || (*edge_array.offset(i as isize)).length == 0 as ::core::ffi::c_int
                || (*edge_array.offset(i as isize)).length > lenCutoff
                || EdSameAsTwin(i) as ::core::ffi::c_int != 0
                || (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int != 0
                || (*edge_array.offset(i as isize)).cvg() as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int)
            {
                bal_ed = getTwinEdge(i);
                arcRight = arcCount2(i, &raw mut arcRight_n);
                if !(arcRight_n > 1 as ::core::ffi::c_uint
                    || arcRight.is_null()
                    || (*arcRight).multiplicity > multiCutoff)
                {
                    arcLeft = arcCount2(bal_ed, &raw mut arcLeft_n);
                    if !(arcLeft_n > 1 as ::core::ffi::c_uint
                        || arcLeft.is_null()
                        || (*arcLeft).multiplicity > multiCutoff)
                    {
                        destroyEdge2(i);
                        counter += 1;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        let fresh5 = round;
        round = round + 1;
        fprintf(
            __stderrp,
            b"%d weak inner edge(s) destroyed in cycle %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            counter,
            fresh5,
        );
    }
    removeDeadArcs2();
}
#[no_mangle]
pub unsafe extern "C" fn removeLowCovEdges2(
    mut lenCutoff: ::core::ffi::c_int,
    mut covCutoff: ::core::ffi::c_ushort,
    mut mink: ::core::ffi::c_int,
    mut last: boolean,
) {
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut arcRight_n: ::core::ffi::c_uint = 0;
    let mut arcLeft_n: ::core::ffi::c_uint = 0;
    let mut arcLeft: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut arcRight: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0
            || (*edge_array.offset(i as isize)).cvg() as ::core::ffi::c_int
                == 0 as ::core::ffi::c_int
            || (*edge_array.offset(i as isize)).cvg() as ::core::ffi::c_int
                > covCutoff as ::core::ffi::c_int * 10 as ::core::ffi::c_int
            || (*edge_array.offset(i as isize)).length >= lenCutoff
            || EdSameAsTwin(i) as ::core::ffi::c_int != 0
            || (*edge_array.offset(i as isize)).length == 0 as ::core::ffi::c_int
            || (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int != 0)
        {
            bal_ed = getTwinEdge(i);
            arcRight = arcCount2(i, &raw mut arcRight_n);
            arcLeft = arcCount2(bal_ed, &raw mut arcLeft_n);
            if !(arcLeft_n < 1 as ::core::ffi::c_uint || arcRight_n < 1 as ::core::ffi::c_uint) {
                destroyEdge2(i);
                counter += 1;
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%d inner edge(s) with coverage lower than or equal to %d destroyed.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        counter,
        covCutoff as ::core::ffi::c_int,
    );
    removeDeadArcs2();
    linearConcatenate2(last);
    compactEdgeArray();
}
#[no_mangle]
pub unsafe extern "C" fn isUnreliableTip2(
    mut edgeid: ::core::ffi::c_uint,
    mut cutLen: ::core::ffi::c_int,
    mut strict: boolean,
) -> boolean {
    let mut arcRight_n: ::core::ffi::c_uint = 0;
    let mut arcLeft_n: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut currentEd: ::core::ffi::c_uint = edgeid;
    let mut length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mult: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut activeArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut tempArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut prevEd: ::core::ffi::c_uint = currentEd;
    if edgeid == 0 as ::core::ffi::c_uint {
        return 0 as boolean;
    }
    bal_ed = getTwinEdge(edgeid);
    if bal_ed == edgeid {
        return 0 as boolean;
    }
    arcCount2(bal_ed, &raw mut arcLeft_n);
    if arcLeft_n > 0 as ::core::ffi::c_uint {
        return 0 as boolean;
    }
    while currentEd != 0 {
        prevEd = currentEd;
        arcCount2(bal_ed, &raw mut arcLeft_n);
        tempArc = arcCount2(currentEd, &raw mut arcRight_n);
        if arcLeft_n > 1 as ::core::ffi::c_uint || arcRight_n > 1 as ::core::ffi::c_uint {
            break;
        }
        length += (*edge_array.offset(currentEd as isize)).length;
        if !tempArc.is_null() {
            activeArc = tempArc;
            currentEd = (*activeArc).to_ed;
            bal_ed = getTwinEdge(currentEd);
        } else {
            currentEd = 0 as ::core::ffi::c_uint;
        }
    }
    if length >= cutLen {
        return 0 as boolean;
    }
    if currentEd == 0 as ::core::ffi::c_uint {
        caseB += 1;
        return 0 as boolean;
    }
    if strict == 0 {
        if arcLeft_n < 2 as ::core::ffi::c_uint {
            length += (*edge_array.offset(currentEd as isize)).length;
        }
        if length >= cutLen {
            return 0 as boolean;
        } else {
            caseC += 1;
            return 1 as boolean;
        }
    }
    if arcLeft_n < 2 as ::core::ffi::c_uint {
        return 0 as boolean;
    }
    if activeArc.is_null() {
        fprintf(
            __stderrp,
            b"No activeArc while checking edge %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            edgeid,
        );
    }
    if (*activeArc).multiplicity == 1 as ::core::ffi::c_uint {
        caseD += 1;
        return 1 as boolean;
    }
    arc = (*edge_array.offset(bal_ed as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        if (*arc).multiplicity > mult {
            mult = (*arc).multiplicity;
        }
        arc = (*arc).next as *mut ARC;
    }
    if mult > (*activeArc).multiplicity {
        caseE += 1;
    }
    return (mult > (*activeArc).multiplicity) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn isUnreliableTip_strict2(
    mut edgeid: ::core::ffi::c_uint,
    mut cutLen: ::core::ffi::c_int,
) -> boolean {
    let mut arcRight_n: ::core::ffi::c_uint = 0;
    let mut arcLeft_n: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut currentEd: ::core::ffi::c_uint = edgeid;
    let mut length: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut mult: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut activeArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut tempArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if edgeid == 0 as ::core::ffi::c_uint {
        return 0 as boolean;
    }
    bal_ed = getTwinEdge(edgeid);
    if bal_ed == edgeid {
        return 0 as boolean;
    }
    arcCount2(bal_ed, &raw mut arcLeft_n);
    if arcLeft_n > 0 as ::core::ffi::c_uint {
        return 0 as boolean;
    }
    while currentEd != 0 {
        arcCount2(bal_ed, &raw mut arcLeft_n);
        tempArc = arcCount2(currentEd, &raw mut arcRight_n);
        if arcLeft_n > 1 as ::core::ffi::c_uint || arcRight_n > 1 as ::core::ffi::c_uint {
            if !(arcLeft_n == 0 as ::core::ffi::c_uint || length == 0 as ::core::ffi::c_int) {
                break;
            }
            return 0 as boolean;
        } else {
            length += (*edge_array.offset(currentEd as isize)).length;
            if length >= cutLen {
                return 0 as boolean;
            }
            if !tempArc.is_null() {
                activeArc = tempArc;
                currentEd = (*activeArc).to_ed;
                bal_ed = getTwinEdge(currentEd);
            } else {
                currentEd = 0 as ::core::ffi::c_uint;
            }
        }
    }
    if currentEd == 0 as ::core::ffi::c_uint {
        caseA += 1;
        return 1 as boolean;
    }
    if activeArc.is_null() {
        fprintf(
            __stderrp,
            b"No activeArc while checking edge %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            edgeid,
        );
    }
    if (*activeArc).multiplicity == 1 as ::core::ffi::c_uint {
        caseB += 1;
        return 1 as boolean;
    }
    arc = (*edge_array.offset(bal_ed as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        if (*arc).multiplicity > mult {
            mult = (*arc).multiplicity;
        }
        arc = (*arc).next as *mut ARC;
    }
    if mult > (*activeArc).multiplicity {
        caseC += 1;
    }
    return (mult > (*activeArc).multiplicity) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn removeDeadArcs2() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut arc_temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        arc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
        while !arc.is_null() {
            arc_temp = arc;
            arc = (*arc).next as *mut ARC;
            if (*arc_temp).to_ed == 0 as ::core::ffi::c_uint {
                count = count.wrapping_add(1);
                let ref mut fresh4 = (*edge_array.offset(i as isize)).arcs;
                *fresh4 = deleteArc((*edge_array.offset(i as isize)).arcs as *mut ARC, arc_temp)
                    as *mut arc;
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%d dead arc(s) removed.\n\0" as *const u8 as *const ::core::ffi::c_char,
        count,
    );
}
#[no_mangle]
pub unsafe extern "C" fn cutTipsInGraph2(
    mut cutLen: ::core::ffi::c_int,
    mut strict: boolean,
    mut last: boolean,
) {
    let mut flag: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_uint = 0;
    if cutLen == 0 {
        cutLen = 2 as ::core::ffi::c_int * overlaplen;
    }
    fprintf(
        __stderrp,
        b"\nStrict: %d, cutoff length: %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
        strict as ::core::ffi::c_int,
        cutLen,
    );
    if strict != 0 {
        linearConcatenate2(last);
    }
    caseE = 0 as ::core::ffi::c_int;
    caseD = caseE;
    caseC = caseD;
    caseB = caseC;
    caseA = caseB;
    let mut round: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while flag != 0 {
        flag = 0 as ::core::ffi::c_int;
        i = 1 as ::core::ffi::c_uint;
        while i <= num_ed {
            if !((*edge_array.offset(i as isize)).deleted() != 0) {
                if (*edge_array.offset(i as isize)).multi() == 0
                    && isUnreliableTip2(i, cutLen, strict) as ::core::ffi::c_int != 0
                {
                    destroyEdge2(i);
                    flag += 1;
                }
            }
            i = i.wrapping_add(1);
        }
        let fresh6 = round;
        round = round + 1;
        fprintf(
            __stderrp,
            b"%d tips cut in cycle %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            flag,
            fresh6,
        );
    }
    removeDeadArcs2();
    if strict != 0 {
        fprintf(
            __stderrp,
            b"Case A %d, B %d C %d D %d E %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            caseA,
            caseB,
            caseC,
            caseD,
            caseE,
        );
    }
    linearConcatenate2(last);
    compactEdgeArray();
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
