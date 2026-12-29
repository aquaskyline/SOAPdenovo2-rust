use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn writeChar2tightString(
        nt: ::core::ffi::c_char,
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    );
    fn createFilter(overlaplen_0: ::core::ffi::c_int) -> Kmer;
    fn printKmerSeq(fp: *mut FILE, kmer: Kmer);
    fn KmerEqual(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerAnd(kmer1: Kmer, kmer2: Kmer) -> Kmer;
    fn KmerRightBitMove(word: Kmer, dis: ::core::ffi::c_int) -> Kmer;
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn EdSameAsTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut num_ed: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static step: ::core::ffi::c_int;
    static mut vt_arraynew: *mut VERTEX;
    static mut arcfilter: ::core::ffi::c_int;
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
pub struct kmer {
    pub high1: ::core::ffi::c_ulonglong,
    pub low1: ::core::ffi::c_ulonglong,
    pub high2: ::core::ffi::c_ulonglong,
    pub low2: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vertex {
    pub kmer: Kmer,
}
pub type VERTEX = vertex;
pub type ARC = arc;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn getCharInKmer(
    mut kmer: Kmer,
    mut pos: ::core::ffi::c_int,
) -> ::core::ffi::c_char {
    if 2 as ::core::ffi::c_int * pos < 64 as ::core::ffi::c_int {
        kmer.low2 >>= 2 as ::core::ffi::c_int * pos;
        return (kmer.low2 & 3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
    } else if 2 as ::core::ffi::c_int * pos < 128 as ::core::ffi::c_int {
        kmer.high2 >>= 2 as ::core::ffi::c_int * pos - 64 as ::core::ffi::c_int;
        return (kmer.high2 & 3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
    } else if 2 as ::core::ffi::c_int * pos < 192 as ::core::ffi::c_int {
        kmer.low1 >>= 2 as ::core::ffi::c_int * pos - 128 as ::core::ffi::c_int;
        return (kmer.low1 & 3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
    } else {
        kmer.high1 >>= 2 as ::core::ffi::c_int * pos - 192 as ::core::ffi::c_int;
        return (kmer.high1 & 3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
    };
}
#[no_mangle]
pub unsafe extern "C" fn copyinter(
    mut targetS: *mut ::core::ffi::c_char,
    mut sourceS: Kmer,
    mut pos: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
) {
    let mut ch: ::core::ffi::c_char = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    index = pos;
    i = 0 as ::core::ffi::c_int;
    while i < length {
        ch = getCharInKmer(sourceS, step - i - 1 as ::core::ffi::c_int);
        let fresh12 = index;
        index = index + 1;
        writeChar2tightString(ch, targetS, fresh12);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn copySeq2(
    mut targetS: *mut ::core::ffi::c_char,
    mut sourceS: *mut ::core::ffi::c_char,
    mut pos: ::core::ffi::c_int,
    mut length: ::core::ffi::c_int,
) {
    let mut ch: ::core::ffi::c_char = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    index = pos;
    i = 0 as ::core::ffi::c_int;
    while i < length {
        ch = getCharInTightString(sourceS, i);
        let fresh11 = index;
        index = index + 1;
        writeChar2tightString(ch, targetS, fresh11);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn checkstep(
    mut to_vt: ::core::ffi::c_uint,
    mut from_vt: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut to: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut from: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut filtertemp: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    to = (*vt_arraynew.offset(to_vt as isize)).kmer;
    from = (*vt_arraynew.offset(from_vt as isize)).kmer;
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    filtertemp = createFilter(overlaplen - i);
    if KmerEqual(
        KmerRightBitMove(from, i << 1 as ::core::ffi::c_int),
        KmerAnd(to, filtertemp),
    ) != 0
    {
        return i;
    }
    fprintf(
        __stderrp,
        b"When checking step of two edge, step is not found and step is changed to %d, 'to kmer' is \0"
            as *const u8 as *const ::core::ffi::c_char,
        step,
    );
    printKmerSeq(__stderrp, to);
    fprintf(
        __stderrp,
        b" , 'from kmer' is \0" as *const u8 as *const ::core::ffi::c_char,
    );
    printKmerSeq(__stderrp, from);
    fprintf(__stderrp, b" .\n\0" as *const u8 as *const ::core::ffi::c_char);
    return step;
}
#[no_mangle]
pub unsafe extern "C" fn linearUpdateConnection2(
    mut e1: ::core::ffi::c_uint,
    mut e2: ::core::ffi::c_uint,
    mut indicate: ::core::ffi::c_int,
) {
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if indicate == 0 {
        bal_ed = getTwinEdge(e1);
        parc = (*edge_array.offset(e2 as isize)).arcs as *mut ARC;
        while !parc.is_null() {
            (*(*parc).bal_arc).to_ed = bal_ed;
            parc = (*parc).next as *mut ARC;
        }
        let ref mut fresh13 = (*edge_array.offset(e1 as isize)).arcs;
        *fresh13 = (*edge_array.offset(e2 as isize)).arcs;
        let ref mut fresh14 = (*edge_array.offset(e2 as isize)).arcs;
        *fresh14 = ::core::ptr::null_mut::<arc>();
        if (*edge_array.offset(e1 as isize)).length < 0 as ::core::ffi::c_int
            || (*edge_array.offset(e2 as isize)).length < 0 as ::core::ffi::c_int
        {
            fprintf(
                __stderrp,
                b"Error: length < 0.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if ((*edge_array.offset(e1 as isize)).length != 0
            || (*edge_array.offset(e2 as isize)).length != 0)
            && (*edge_array.offset(e1 as isize)).length
                + (*edge_array.offset(e2 as isize)).length + step
                > 0 as ::core::ffi::c_int
        {
            let ref mut fresh15 = *edge_array.offset(e1 as isize);
            (*fresh15)
                .set_cvg(
                    (((*edge_array.offset(e1 as isize)).cvg() as ::core::ffi::c_int
                        * ((*edge_array.offset(e1 as isize)).length + step)
                        + (*edge_array.offset(e2 as isize)).cvg() as ::core::ffi::c_int
                            * ((*edge_array.offset(e2 as isize)).length + step))
                        / ((*edge_array.offset(e1 as isize)).length
                            + (*edge_array.offset(e2 as isize)).length + step))
                        as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
        }
        let ref mut fresh16 = *edge_array.offset(e2 as isize);
        (*fresh16).set_deleted(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    } else {
        parc = (*edge_array.offset(getTwinEdge(e1) as isize)).arcs as *mut ARC;
        while !parc.is_null() {
            (*(*parc).bal_arc).to_ed = e2;
            parc = (*parc).next as *mut ARC;
        }
        let ref mut fresh17 = (*edge_array.offset(e1 as isize)).arcs;
        *fresh17 = ::core::ptr::null_mut::<arc>();
        if (*edge_array.offset(e1 as isize)).length < 0 as ::core::ffi::c_int
            || (*edge_array.offset(e2 as isize)).length < 0 as ::core::ffi::c_int
        {
            fprintf(
                __stderrp,
                b"Error: length < 0.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        if ((*edge_array.offset(e1 as isize)).length != 0
            || (*edge_array.offset(e2 as isize)).length != 0)
            && (*edge_array.offset(e1 as isize)).length
                + (*edge_array.offset(e2 as isize)).length + step
                > 0 as ::core::ffi::c_int
        {
            let ref mut fresh18 = *edge_array.offset(e2 as isize);
            (*fresh18)
                .set_cvg(
                    (((*edge_array.offset(e1 as isize)).cvg() as ::core::ffi::c_int
                        * ((*edge_array.offset(e1 as isize)).length + step)
                        + (*edge_array.offset(e2 as isize)).cvg() as ::core::ffi::c_int
                            * ((*edge_array.offset(e2 as isize)).length + step))
                        / ((*edge_array.offset(e1 as isize)).length
                            + (*edge_array.offset(e2 as isize)).length + step))
                        as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
        }
        let ref mut fresh19 = *edge_array.offset(e1 as isize);
        (*fresh19).set_deleted(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    };
}
#[no_mangle]
pub unsafe extern "C" fn allpathUpdateEdge2(
    mut e1: ::core::ffi::c_uint,
    mut e2: ::core::ffi::c_uint,
    mut indicate: ::core::ffi::c_int,
    mut last: boolean,
) {
    let mut tightLen: ::core::ffi::c_int = 0;
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut tempstep: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*edge_array.offset(e1 as isize)).cvg() as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        let ref mut fresh1 = *edge_array.offset(e1 as isize);
        (*fresh1)
            .set_cvg((*edge_array.offset(e2 as isize)).cvg() as ::core::ffi::c_ushort);
    }
    if (*edge_array.offset(e2 as isize)).cvg() as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        let ref mut fresh2 = *edge_array.offset(e2 as isize);
        (*fresh2)
            .set_cvg((*edge_array.offset(e1 as isize)).cvg() as ::core::ffi::c_ushort);
    }
    let mut cvgsum: ::core::ffi::c_uint = ((*edge_array.offset(e1 as isize)).cvg()
        as ::core::ffi::c_int * ((*edge_array.offset(e1 as isize)).length + step)
        + (*edge_array.offset(e2 as isize)).cvg() as ::core::ffi::c_int
            * ((*edge_array.offset(e2 as isize)).length + step)) as ::core::ffi::c_uint;
    tightLen = (*edge_array.offset(e1 as isize)).length
        + (*edge_array.offset(e2 as isize)).length + step;
    if tightLen != 0 {
        tightSeq = ckalloc(
            ((tightLen / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
    }
    tightLen = 0 as ::core::ffi::c_int;
    if (*edge_array.offset(e1 as isize)).length != 0 {
        copySeq2(
            tightSeq,
            (*edge_array.offset(e1 as isize)).seq,
            0 as ::core::ffi::c_int,
            (*edge_array.offset(e1 as isize)).length,
        );
        tightLen = (*edge_array.offset(e1 as isize)).length;
        if !(*edge_array.offset(e1 as isize)).seq.is_null() {
            free((*edge_array.offset(e1 as isize)).seq as *mut ::core::ffi::c_void);
            let ref mut fresh3 = (*edge_array.offset(e1 as isize)).seq;
            *fresh3 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        } else {
            fprintf(
                __stderrp,
                b"AllpathUpdateEdge: edge %d with length %d, but without seq.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                e1,
                (*edge_array.offset(e1 as isize)).length,
            );
        }
    }
    if step > 0 as ::core::ffi::c_int {
        tempstep = checkstep(
            (*edge_array.offset(e1 as isize)).to_vt,
            (*edge_array.offset(e2 as isize)).from_vt,
        );
        copyinter(
            tightSeq,
            (*vt_arraynew.offset((*edge_array.offset(e2 as isize)).from_vt as isize))
                .kmer,
            tightLen,
            tempstep,
        );
        tightLen += tempstep;
    }
    if (*edge_array.offset(e2 as isize)).length != 0 {
        copySeq2(
            tightSeq,
            (*edge_array.offset(e2 as isize)).seq,
            tightLen,
            (*edge_array.offset(e2 as isize)).length,
        );
        tightLen += (*edge_array.offset(e2 as isize)).length;
        if !(*edge_array.offset(e2 as isize)).seq.is_null() {
            free((*edge_array.offset(e2 as isize)).seq as *mut ::core::ffi::c_void);
            let ref mut fresh4 = (*edge_array.offset(e2 as isize)).seq;
            *fresh4 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        } else {
            fprintf(
                __stderrp,
                b"AllpathUpdateEdge: edge %d with length %d, but without seq.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                e2,
                (*edge_array.offset(e2 as isize)).length,
            );
        }
    }
    if indicate == 0 {
        (*edge_array.offset(e2 as isize)).length = 0 as ::core::ffi::c_int;
        (*edge_array.offset(e1 as isize)).to_vt = (*edge_array.offset(e2 as isize))
            .to_vt;
        (*edge_array.offset(e1 as isize)).length = tightLen;
        let ref mut fresh5 = (*edge_array.offset(e1 as isize)).seq;
        *fresh5 = tightSeq;
        if tightLen != 0 {
            let ref mut fresh6 = *edge_array.offset(e1 as isize);
            (*fresh6)
                .set_cvg(
                    cvgsum.wrapping_div(tightLen as ::core::ffi::c_uint)
                        as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
        }
        if last != 0 {
            let ref mut fresh7 = *edge_array.offset(e1 as isize);
            (*fresh7)
                .set_cvg(
                    (if (*edge_array.offset(e1 as isize)).cvg() as ::core::ffi::c_int
                        > 0 as ::core::ffi::c_int
                    {
                        (*edge_array.offset(e1 as isize)).cvg() as ::core::ffi::c_int
                    } else {
                        1 as ::core::ffi::c_int
                    }) as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
        }
    } else {
        (*edge_array.offset(e1 as isize)).length = 0 as ::core::ffi::c_int;
        (*edge_array.offset(e2 as isize)).from_vt = (*edge_array.offset(e1 as isize))
            .from_vt;
        (*edge_array.offset(e2 as isize)).length = tightLen;
        let ref mut fresh8 = (*edge_array.offset(e2 as isize)).seq;
        *fresh8 = tightSeq;
        if tightLen != 0 {
            let ref mut fresh9 = *edge_array.offset(e2 as isize);
            (*fresh9)
                .set_cvg(
                    cvgsum.wrapping_div(tightLen as ::core::ffi::c_uint)
                        as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
        }
        if last != 0 {
            let ref mut fresh10 = *edge_array.offset(e2 as isize);
            (*fresh10)
                .set_cvg(
                    (if (*edge_array.offset(e2 as isize)).cvg() as ::core::ffi::c_int
                        > 0 as ::core::ffi::c_int
                    {
                        (*edge_array.offset(e2 as isize)).cvg() as ::core::ffi::c_int
                    } else {
                        1 as ::core::ffi::c_int
                    }) as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn linearConcatenate2(mut last: boolean) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut conc_c: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut counter: ::core::ffi::c_int = 0;
    let mut from_ed: ::core::ffi::c_uint = 0;
    let mut to_ed: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut parc2: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut bal_fe: ::core::ffi::c_uint = 0;
    let mut temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut donot1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut round: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while conc_c != 0 {
        conc_c = 0 as ::core::ffi::c_int;
        counter = 0 as ::core::ffi::c_int;
        donot1 = 0 as ::core::ffi::c_int;
        i = 1 as ::core::ffi::c_uint;
        while i <= num_ed {
            if !((*edge_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0
                || EdSameAsTwin(i) as ::core::ffi::c_int != 0)
            {
                if (*edge_array.offset(i as isize)).length > 0 as ::core::ffi::c_int {
                    counter += 1;
                }
                parc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
                if !(parc.is_null() || !(*parc).next.is_null()) {
                    to_ed = (*parc).to_ed;
                    bal_ed = getTwinEdge(to_ed);
                    parc2 = (*edge_array.offset(bal_ed as isize)).arcs as *mut ARC;
                    if !(bal_ed == to_ed || parc2.is_null() || !(*parc2).next.is_null())
                    {
                        from_ed = i;
                        if !(from_ed == to_ed || from_ed == bal_ed) {
                            if (*parc).multiplicity <= arcfilter as ::core::ffi::c_uint {
                                donot1 += 1;
                            } else {
                                conc_c += 1;
                                bal_fe = getTwinEdge(from_ed);
                                linearUpdateConnection2(
                                    from_ed,
                                    to_ed,
                                    0 as ::core::ffi::c_int,
                                );
                                allpathUpdateEdge2(
                                    from_ed,
                                    to_ed,
                                    0 as ::core::ffi::c_int,
                                    last,
                                );
                                linearUpdateConnection2(
                                    bal_ed,
                                    bal_fe,
                                    1 as ::core::ffi::c_int,
                                );
                                allpathUpdateEdge2(
                                    bal_ed,
                                    bal_fe,
                                    1 as ::core::ffi::c_int,
                                    last,
                                );
                            }
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        let fresh0 = round;
        round = round + 1;
        fprintf(
            __stderrp,
            b"%d edge(s) concatenated in cycle %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            conc_c,
            fresh0,
        );
        if arcfilter != 0 {
            fprintf(
                __stderrp,
                b"%d edge(s) are not linearized because of arc weight is %d.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                donot1,
                arcfilter,
            );
        }
    }
    fprintf(
        __stderrp,
        b"%d edge(s) in the graph.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
    );
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
