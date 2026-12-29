use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    pub type dfibheap;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn abs(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn allocateRV(readid: ::core::ffi::c_int, edgeid: ::core::ffi::c_int) -> *mut READINTERVAL;
    fn createRVmemo();
    fn dismissRV(rv: *mut READINTERVAL);
    fn destroyReadIntervMem();
    fn getArcBetween(from_ed: ::core::ffi::c_uint, to_ed: ::core::ffi::c_uint) -> *mut ARC;
    fn linearConcatenate(isIter: boolean, last: boolean);
    fn allocateArc(edgeid: ::core::ffi::c_uint) -> *mut ARC;
    fn dismissArc(arc: *mut ARC);
    fn writeChar2tightString(
        nt: ::core::ffi::c_char,
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    );
    fn createArcLookupTable();
    fn deleteArcLookupTable();
    fn putArc2LookupTable(from_ed: ::core::ffi::c_uint, arc: *mut ARC);
    fn removeArcInLookupTable(from_ed: ::core::ffi::c_uint, to_ed: ::core::ffi::c_uint);
    fn arcCount(edgeid: ::core::ffi::c_uint, num: *mut ::core::ffi::c_uint) -> *mut ARC;
    fn recordArcsInLookupTable();
    fn createFilter(overlaplen_0: ::core::ffi::c_int) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn EdSameAsTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut WORDFILTER: Kmer;
    static mut arcCounter: ::core::ffi::c_longlong;
    static mut num_ed: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut vt_array: *mut VERTEX;
    static mut num_vt: ::core::ffi::c_uint;
    static mut new_num_vt: ::core::ffi::c_ulonglong;
    static mut clean: ::core::ffi::c_int;
    static mut pinCounter: ::core::ffi::c_longlong;
    static mut num_kmer_limit: ::core::ffi::c_uint;
    fn newDFibHeap() -> *mut DFibHeap;
    fn insertNodeIntoDHeap(
        heap: *mut DFibHeap,
        key: Time,
        node: ::core::ffi::c_uint,
    ) -> *mut DFibHeapNode;
    fn replaceKeyInDHeap(heap: *mut DFibHeap, node: *mut DFibHeapNode, newKey: Time) -> Time;
    fn removeNextNodeFromDHeap(heap: *mut DFibHeap) -> ::core::ffi::c_uint;
    fn destroyDHeap(heap: *mut DFibHeap);
    fn replaceValueInDHeap(node: *mut DFibHeapNode, newValue: ::core::ffi::c_uint);
    fn destroyNodeInDHeap(node: *mut DFibHeapNode, heap: *mut DFibHeap)
        -> *mut ::core::ffi::c_void;
    fn getKey(node: *mut DFibHeapNode) -> Time;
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
pub type Time = ::core::ffi::c_double;
pub type DFibHeap = dfibheap;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dfibheap_el {
    pub dfhe_degree: ::core::ffi::c_int,
    pub dfhe_mark: boolean,
    pub dfhe_p: *mut DFibHeapNode,
    pub dfhe_child: *mut DFibHeapNode,
    pub dfhe_left: *mut DFibHeapNode,
    pub dfhe_right: *mut DFibHeapNode,
    pub dfhe_key: Time,
    pub dfhe_data: ::core::ffi::c_uint,
}
pub type DFibHeapNode = dfibheap_el;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MaxEdgeCov: ::core::ffi::c_int = 16000 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SLOW_TO_FAST: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const FAST_TO_SLOW: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MAXREADLENGTH: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const MAXCONNECTION: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
static mut MAXNODELENGTH: ::core::ffi::c_int = 0;
static mut DIFF: ::core::ffi::c_int = 0;
static mut outNodeArray: [::core::ffi::c_uint; 100] = [0; 100];
static mut outArcArray: [*mut ARC; 100] = [::core::ptr::null::<ARC>() as *mut ARC; 100];
static mut HasChanged: boolean = 0;
static mut INDEL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut SIM: [[::core::ffi::c_int; 4]; 4] = [
    [
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ],
];
static mut fastPath: *mut READINTERVAL = ::core::ptr::null::<READINTERVAL>() as *mut READINTERVAL;
static mut slowPath: *mut READINTERVAL = ::core::ptr::null::<READINTERVAL>() as *mut READINTERVAL;
static mut fastSequence: [::core::ffi::c_char; 100] = [0; 100];
static mut slowSequence: [::core::ffi::c_char; 100] = [0; 100];
static mut fastSeqLength: ::core::ffi::c_int = 0;
static mut slowSeqLength: ::core::ffi::c_int = 0;
static mut times: *mut Time = ::core::ptr::null::<Time>() as *mut Time;
static mut previous: *mut ::core::ffi::c_uint =
    ::core::ptr::null::<::core::ffi::c_uint>() as *mut ::core::ffi::c_uint;
static mut expCounter: ::core::ffi::c_uint = 0;
static mut expanded: *mut ::core::ffi::c_uint =
    ::core::ptr::null::<::core::ffi::c_uint>() as *mut ::core::ffi::c_uint;
static mut cutoff: ::core::ffi::c_double = 0.;
static mut Fmatrix: [[::core::ffi::c_int; 101]; 101] = [[0; 101]; 101];
static mut slowToFastMapping: [::core::ffi::c_int; 101] = [0; 101];
static mut fastToSlowMapping: [::core::ffi::c_int; 101] = [0; 101];
static mut dheapNodes: *mut *mut DFibHeapNode =
    ::core::ptr::null::<*mut DFibHeapNode>() as *mut *mut DFibHeapNode;
static mut dheap: *mut DFibHeap = ::core::ptr::null::<DFibHeap>() as *mut DFibHeap;
static mut activeNode: ::core::ffi::c_uint = 0;
static mut startingNode: ::core::ffi::c_uint = 0;
static mut progress: ::core::ffi::c_int = 0;
static mut eligibleStartingPoints: *mut ::core::ffi::c_uint =
    ::core::ptr::null::<::core::ffi::c_uint>() as *mut ::core::ffi::c_uint;
static mut caseD: ::core::ffi::c_longlong = 0;
static mut caseE: ::core::ffi::c_longlong = 0;
static mut caseC: ::core::ffi::c_longlong = 0;
static mut caseA: ::core::ffi::c_longlong = 0;
static mut caseB: ::core::ffi::c_longlong = 0;
static mut dnodeCounter: ::core::ffi::c_longlong = 0;
static mut rnodeCounter: ::core::ffi::c_longlong = 0;
static mut btCounter: ::core::ffi::c_longlong = 0;
static mut cmpCounter: ::core::ffi::c_longlong = 0;
static mut simiCounter: ::core::ffi::c_longlong = 0;
static mut replaceCounter: ::core::ffi::c_longlong = 0;
static mut getArcCounter: ::core::ffi::c_longlong = 0;
unsafe extern "C" fn resetNodeStatus() {
    let mut index: ::core::ffi::c_uint = 0;
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut bal_ed: ::core::ffi::c_uint = 0;
    index = 1 as ::core::ffi::c_uint;
    while index <= num_ed {
        if EdSameAsTwin(index) != 0 {
            let ref mut fresh1 = *edge_array.offset(index as isize);
            (*fresh1).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        } else {
            arc = (*edge_array.offset(index as isize)).arcs as *mut ARC;
            bal_ed = getTwinEdge(index);
            while !arc.is_null() {
                if (*arc).to_ed == bal_ed {
                    break;
                }
                arc = (*arc).next as *mut ARC;
            }
            if !arc.is_null() {
                let ref mut fresh2 = *edge_array.offset(index as isize);
                (*fresh2).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                let ref mut fresh3 = *edge_array.offset(bal_ed as isize);
                (*fresh3).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                index = index.wrapping_add(1);
            } else {
                arc = (*edge_array.offset(bal_ed as isize)).arcs as *mut ARC;
                while !arc.is_null() {
                    if (*arc).to_ed == index {
                        break;
                    }
                    arc = (*arc).next as *mut ARC;
                }
                if !arc.is_null() {
                    let ref mut fresh4 = *edge_array.offset(index as isize);
                    (*fresh4).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    let ref mut fresh5 = *edge_array.offset(bal_ed as isize);
                    (*fresh5).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                } else {
                    let ref mut fresh6 = *edge_array.offset(index as isize);
                    (*fresh6).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    let ref mut fresh7 = *edge_array.offset(bal_ed as isize);
                    (*fresh7).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                }
                index = index.wrapping_add(1);
            }
        }
        index = index.wrapping_add(1);
    }
}
unsafe extern "C" fn nextStartingPoint() -> ::core::ffi::c_uint {
    let mut index: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
    let mut result: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    index = (progress + 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    while index < num_ed {
        result = index;
        if !((*edge_array.offset(index as isize)).deleted() as ::core::ffi::c_int != 0
            || (*edge_array.offset(index as isize)).length < 1 as ::core::ffi::c_int)
        {
            if result == 0 as ::core::ffi::c_uint {
                return 0 as ::core::ffi::c_uint;
            }
            if !((*edge_array.offset(result as isize)).multi() as ::core::ffi::c_int
                > 0 as ::core::ffi::c_int)
            {
                progress = index as ::core::ffi::c_int;
                return result;
            }
        }
        index = index.wrapping_add(1);
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn updateNodeStatus() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut node: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < expCounter {
        node = *expanded.offset(i as isize);
        let ref mut fresh8 = *edge_array.offset(node as isize);
        (*fresh8).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        let ref mut fresh9 = *edge_array.offset(getTwinEdge(node) as isize);
        (*fresh9).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn getNodePrevious(mut node: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return *previous.offset(node as isize);
}
unsafe extern "C" fn isPreviousToNode(
    mut previous_0: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) -> boolean {
    let mut currentNode: ::core::ffi::c_uint = target;
    let mut previousNode: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut targetTime: Time = *times.offset(target as isize);
    while currentNode != 0 {
        if currentNode == previous_0 {
            return 1 as boolean;
        }
        if currentNode == previousNode {
            return 0 as boolean;
        }
        if *times.offset(currentNode as isize) != targetTime {
            return 0 as boolean;
        }
        previousNode = currentNode;
        currentNode = getNodePrevious(currentNode);
    }
    return 0 as boolean;
}
unsafe extern "C" fn copySeq(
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
        let fresh54 = index;
        index = index + 1;
        *targetS.offset(fresh54 as isize) = ch;
        i += 1;
    }
}
unsafe extern "C" fn extractSequence(
    mut path: *mut READINTERVAL,
    mut sequence: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut seqLength: ::core::ffi::c_int = 0;
    let mut writeIndex: ::core::ffi::c_int = 0;
    writeIndex = 0 as ::core::ffi::c_int;
    seqLength = writeIndex;
    (*path).start = -(10 as ::core::ffi::c_int);
    marker = (*path).nextInRead as *mut READINTERVAL;
    while !(*marker).nextInRead.is_null() {
        (*marker).start = seqLength;
        seqLength += (*edge_array.offset((*marker).edgeid as isize)).length;
        marker = (*marker).nextInRead as *mut READINTERVAL;
    }
    (*marker).start = seqLength;
    if seqLength > MAXREADLENGTH {
        return 0 as ::core::ffi::c_int;
    }
    marker = (*path).nextInRead as *mut READINTERVAL;
    while !(*marker).nextInRead.is_null() {
        if (*edge_array.offset((*marker).edgeid as isize)).length != 0
            && !(*edge_array.offset((*marker).edgeid as isize))
                .seq
                .is_null()
        {
            copySeq(
                sequence,
                (*edge_array.offset((*marker).edgeid as isize)).seq,
                writeIndex,
                (*edge_array.offset((*marker).edgeid as isize)).length,
            );
            writeIndex += (*edge_array.offset((*marker).edgeid as isize)).length;
        }
        marker = (*marker).nextInRead as *mut READINTERVAL;
    }
    return seqLength;
}
unsafe extern "C" fn max(
    mut A: ::core::ffi::c_int,
    mut B: ::core::ffi::c_int,
    mut C: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    A = if A >= B { A } else { B };
    return if A >= C { A } else { C };
}
unsafe extern "C" fn compareSequences(
    mut sequence1: *mut ::core::ffi::c_char,
    mut sequence2: *mut ::core::ffi::c_char,
    mut length1: ::core::ffi::c_int,
    mut length2: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut maxLength: ::core::ffi::c_int = 0;
    let mut Choice1: ::core::ffi::c_int = 0;
    let mut Choice2: ::core::ffi::c_int = 0;
    let mut Choice3: ::core::ffi::c_int = 0;
    let mut maxScore: ::core::ffi::c_int = 0;
    if length1 == 0 as ::core::ffi::c_int || length2 == 0 as ::core::ffi::c_int {
        caseA += 1;
        return 0 as boolean;
    }
    if abs(length1 - length2) > 2 as ::core::ffi::c_int {
        caseB += 1;
        return 0 as boolean;
    }
    if length1 < overlaplen - 1 as ::core::ffi::c_int
        || length2 < overlaplen - 1 as ::core::ffi::c_int
    {
        caseE += 1;
        return 0 as boolean;
    }
    i = 0 as ::core::ffi::c_int;
    while i <= length1 {
        Fmatrix[i as usize][0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        i += 1;
    }
    j = 0 as ::core::ffi::c_int;
    while j <= length2 {
        Fmatrix[0 as ::core::ffi::c_int as usize][j as usize] = 0 as ::core::ffi::c_int;
        j += 1;
    }
    i = 1 as ::core::ffi::c_int;
    while i <= length1 {
        j = 1 as ::core::ffi::c_int;
        while j <= length2 {
            Choice1 = Fmatrix[(i - 1 as ::core::ffi::c_int) as usize]
                [(j - 1 as ::core::ffi::c_int) as usize]
                + SIM[*sequence1.offset((i - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int as usize][*sequence2
                    .offset((j - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int
                    as usize];
            Choice2 = Fmatrix[(i - 1 as ::core::ffi::c_int) as usize][j as usize] + INDEL;
            Choice3 = Fmatrix[i as usize][(j - 1 as ::core::ffi::c_int) as usize] + INDEL;
            Fmatrix[i as usize][j as usize] = max(Choice1, Choice2, Choice3);
            j += 1;
        }
        i += 1;
    }
    maxScore = Fmatrix[length1 as usize][length2 as usize];
    maxLength = if length1 > length2 { length1 } else { length2 };
    if maxScore < maxLength - DIFF {
        caseC += 1;
        return 0 as boolean;
    }
    if 1 as ::core::ffi::c_int as ::core::ffi::c_double
        - maxScore as ::core::ffi::c_double / maxLength as ::core::ffi::c_double
        > cutoff
    {
        caseD += 1;
        return 0 as boolean;
    }
    return 1 as boolean;
}
unsafe extern "C" fn mapSlowOntoFast() {
    let mut slowIndex: ::core::ffi::c_int = slowSeqLength;
    let mut fastIndex: ::core::ffi::c_int = fastSeqLength;
    let mut fastn: ::core::ffi::c_int = 0;
    let mut slown: ::core::ffi::c_int = 0;
    if slowIndex == 0 as ::core::ffi::c_int {
        slowToFastMapping[0 as ::core::ffi::c_int as usize] = fastIndex;
        while fastIndex >= 0 as ::core::ffi::c_int {
            let fresh49 = fastIndex;
            fastIndex = fastIndex - 1;
            fastToSlowMapping[fresh49 as usize] = 0 as ::core::ffi::c_int;
        }
        return;
    }
    if fastIndex == 0 as ::core::ffi::c_int {
        while slowIndex >= 0 as ::core::ffi::c_int {
            let fresh50 = slowIndex;
            slowIndex = slowIndex - 1;
            slowToFastMapping[fresh50 as usize] = 0 as ::core::ffi::c_int;
        }
        fastToSlowMapping[0 as ::core::ffi::c_int as usize] = slowIndex;
        return;
    }
    while slowIndex > 0 as ::core::ffi::c_int && fastIndex > 0 as ::core::ffi::c_int {
        fastn = fastSequence[(fastIndex - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int;
        slown = slowSequence[(slowIndex - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int;
        if Fmatrix[fastIndex as usize][slowIndex as usize]
            == Fmatrix[(fastIndex - 1 as ::core::ffi::c_int) as usize]
                [(slowIndex - 1 as ::core::ffi::c_int) as usize]
                + SIM[fastn as usize][slown as usize]
        {
            slowIndex -= 1;
            fastIndex -= 1;
            fastToSlowMapping[fastIndex as usize] = slowIndex;
            slowToFastMapping[slowIndex as usize] = fastIndex;
        } else if Fmatrix[fastIndex as usize][slowIndex as usize]
            == Fmatrix[(fastIndex - 1 as ::core::ffi::c_int) as usize][slowIndex as usize] + INDEL
        {
            fastIndex -= 1;
            fastToSlowMapping[fastIndex as usize] = slowIndex - 1 as ::core::ffi::c_int;
        } else if Fmatrix[fastIndex as usize][slowIndex as usize]
            == Fmatrix[fastIndex as usize][(slowIndex - 1 as ::core::ffi::c_int) as usize] + INDEL
        {
            slowIndex -= 1;
            slowToFastMapping[slowIndex as usize] = fastIndex - 1 as ::core::ffi::c_int;
        } else {
            fprintf(
                __stderrp,
                b"Error in the step:  map the slow path to the fast path.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            abort();
        }
    }
    while slowIndex > 0 as ::core::ffi::c_int {
        slowIndex -= 1;
        slowToFastMapping[slowIndex as usize] = -(1 as ::core::ffi::c_int);
    }
    while fastIndex > 0 as ::core::ffi::c_int {
        fastIndex -= 1;
        fastToSlowMapping[fastIndex as usize] = -(1 as ::core::ffi::c_int);
    }
    slowToFastMapping[slowSeqLength as usize] = fastSeqLength;
    fastToSlowMapping[fastSeqLength as usize] = slowSeqLength;
}
#[no_mangle]
pub unsafe extern "C" fn deleteArc(mut arc_list: *mut ARC, mut arc: *mut ARC) -> *mut ARC {
    if !(*arc).prev.is_null() {
        (*(*arc).prev).next = (*arc).next;
    } else {
        arc_list = (*arc).next as *mut ARC;
    }
    if !(*arc).next.is_null() {
        (*(*arc).next).prev = (*arc).prev;
    }
    dismissArc(arc);
    return arc_list;
}
unsafe extern "C" fn addRv(
    mut rv_list: *mut READINTERVAL,
    mut rv: *mut READINTERVAL,
) -> *mut READINTERVAL {
    (*rv).prevOnEdge = ::core::ptr::null_mut::<readinterval>();
    (*rv).nextOnEdge = rv_list as *mut readinterval;
    if !rv_list.is_null() {
        (*rv_list).prevOnEdge = rv as *mut readinterval;
    }
    rv_list = rv;
    return rv_list;
}
unsafe extern "C" fn deleteRv(
    mut rv_list: *mut READINTERVAL,
    mut rv: *mut READINTERVAL,
) -> *mut READINTERVAL {
    if !(*rv).prevOnEdge.is_null() {
        (*(*rv).prevOnEdge).nextOnEdge = (*rv).nextOnEdge;
    } else {
        rv_list = (*rv).nextOnEdge as *mut READINTERVAL;
    }
    if !(*rv).nextOnEdge.is_null() {
        (*(*rv).nextOnEdge).prevOnEdge = (*rv).prevOnEdge;
    }
    return rv_list;
}
unsafe extern "C" fn mapDistancesOntoPaths() -> ::core::ffi::c_int {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut totalDistance: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    marker = slowPath;
    while !(*marker).nextInRead.is_null() {
        marker = (*marker).nextInRead as *mut READINTERVAL;
        (*marker).start = totalDistance;
        totalDistance += (*edge_array.offset((*marker).edgeid as isize)).length;
        (*(*marker).bal_rv).start = totalDistance;
    }
    totalDistance = 0 as ::core::ffi::c_int;
    marker = fastPath;
    while !(*marker).nextInRead.is_null() {
        marker = (*marker).nextInRead as *mut READINTERVAL;
        (*marker).start = totalDistance;
        totalDistance += (*edge_array.offset((*marker).edgeid as isize)).length;
        (*(*marker).bal_rv).start = totalDistance;
    }
    return totalDistance;
}
unsafe extern "C" fn attachPath(mut path: *mut READINTERVAL) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut bal_marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut ed: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    marker = path;
    while !marker.is_null() {
        ed = (*marker).edgeid;
        let ref mut fresh51 = (*edge_array.offset(ed as isize)).rv;
        *fresh51 = addRv((*edge_array.offset(ed as isize)).rv, marker);
        bal_ed = getTwinEdge(ed);
        bal_marker = allocateRV(-(*marker).readid, bal_ed as ::core::ffi::c_int);
        let ref mut fresh52 = (*edge_array.offset(bal_ed as isize)).rv;
        *fresh52 = addRv((*edge_array.offset(bal_ed as isize)).rv, bal_marker);
        if !(*marker).prevInRead.is_null() {
            (*(*(*marker).prevInRead).bal_rv).prevInRead = bal_marker as *mut readinterval;
            (*bal_marker).nextInRead = (*(*marker).prevInRead).bal_rv;
        }
        (*bal_marker).bal_rv = marker as *mut readinterval;
        (*marker).bal_rv = bal_marker as *mut readinterval;
        marker = (*marker).nextInRead as *mut READINTERVAL;
    }
}
unsafe extern "C" fn detachPathSingle(mut path: *mut READINTERVAL) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut nextMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut ed: ::core::ffi::c_uint = 0;
    marker = path;
    while !marker.is_null() {
        nextMarker = (*marker).nextInRead as *mut READINTERVAL;
        ed = (*marker).edgeid;
        let ref mut fresh53 = (*edge_array.offset(ed as isize)).rv;
        *fresh53 = deleteRv((*edge_array.offset(ed as isize)).rv, marker);
        dismissRV(marker);
        marker = nextMarker;
    }
}
unsafe extern "C" fn detachPath(mut path: *mut READINTERVAL) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut bal_marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut nextMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut ed: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    marker = path;
    while !marker.is_null() {
        nextMarker = (*marker).nextInRead as *mut READINTERVAL;
        bal_marker = (*marker).bal_rv as *mut READINTERVAL;
        ed = (*marker).edgeid;
        let ref mut fresh14 = (*edge_array.offset(ed as isize)).rv;
        *fresh14 = deleteRv((*edge_array.offset(ed as isize)).rv, marker);
        dismissRV(marker);
        bal_ed = getTwinEdge(ed);
        let ref mut fresh15 = (*edge_array.offset(bal_ed as isize)).rv;
        *fresh15 = deleteRv((*edge_array.offset(bal_ed as isize)).rv, bal_marker);
        dismissRV(bal_marker);
        marker = nextMarker;
    }
}
unsafe extern "C" fn remapNodeMarkersOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut bal_marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut bal_source: ::core::ffi::c_uint = getTwinEdge(source);
    let mut bal_target: ::core::ffi::c_uint = getTwinEdge(target);
    loop {
        marker = (*edge_array.offset(source as isize)).rv;
        if marker.is_null() {
            break;
        }
        let ref mut fresh43 = (*edge_array.offset(source as isize)).rv;
        *fresh43 = deleteRv((*edge_array.offset(source as isize)).rv, marker);
        (*marker).edgeid = target;
        let ref mut fresh44 = (*edge_array.offset(target as isize)).rv;
        *fresh44 = addRv((*edge_array.offset(target as isize)).rv, marker);
        bal_marker = (*marker).bal_rv as *mut READINTERVAL;
        let ref mut fresh45 = (*edge_array.offset(bal_source as isize)).rv;
        *fresh45 = deleteRv((*edge_array.offset(bal_source as isize)).rv, bal_marker);
        (*bal_marker).edgeid = bal_target;
        let ref mut fresh46 = (*edge_array.offset(bal_target as isize)).rv;
        *fresh46 = addRv((*edge_array.offset(bal_target as isize)).rv, bal_marker);
    }
}
unsafe extern "C" fn remapNodeInwardReferencesOntoNode(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut destination: ::core::ffi::c_uint = 0;
    arc = (*edge_array.offset(source as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        destination = (*arc).to_ed;
        if !(destination == target || destination == source) {
            if *previous.offset(destination as isize) == source {
                *previous.offset(destination as isize) = target;
            }
        }
        arc = (*arc).next as *mut ARC;
    }
}
unsafe extern "C" fn remapNodeTimesOntoTargetNode(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut nodeTime: Time = *times.offset(source as isize);
    let mut prevNode: ::core::ffi::c_uint = *previous.offset(source as isize);
    let mut targetTime: Time = *times.offset(target as isize);
    if nodeTime == -(1 as ::core::ffi::c_int) as Time {
        return;
    }
    if prevNode == source {
        *times.offset(target as isize) = nodeTime;
        *previous.offset(target as isize) = target;
    } else if targetTime == -(1 as ::core::ffi::c_int) as Time
        || targetTime > nodeTime
        || targetTime == nodeTime && isPreviousToNode(target, prevNode) == 0
    {
        *times.offset(target as isize) = nodeTime;
        if prevNode != getTwinEdge(source) {
            *previous.offset(target as isize) = prevNode;
        } else {
            *previous.offset(target as isize) = getTwinEdge(target);
        }
    }
    remapNodeInwardReferencesOntoNode(source, target);
    *previous.offset(source as isize) = 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn remapNodeTimesOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    remapNodeTimesOntoTargetNode(source, target);
    remapNodeTimesOntoTargetNode(getTwinEdge(source), getTwinEdge(target));
}
unsafe extern "C" fn destroyArc(mut from_ed: ::core::ffi::c_uint, mut arc: *mut ARC) {
    let mut bal_dest: ::core::ffi::c_uint = 0;
    let mut twinArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if arc.is_null() {
        return;
    }
    bal_dest = getTwinEdge((*arc).to_ed);
    twinArc = (*arc).bal_arc as *mut ARC;
    removeArcInLookupTable(from_ed, (*arc).to_ed);
    let ref mut fresh21 = (*edge_array.offset(from_ed as isize)).arcs;
    *fresh21 = deleteArc((*edge_array.offset(from_ed as isize)).arcs as *mut ARC, arc) as *mut arc;
    if bal_dest != from_ed {
        removeArcInLookupTable(bal_dest, getTwinEdge(from_ed));
        let ref mut fresh22 = (*edge_array.offset(bal_dest as isize)).arcs;
        *fresh22 = deleteArc(
            (*edge_array.offset(bal_dest as isize)).arcs as *mut ARC,
            twinArc,
        ) as *mut arc;
    }
}
unsafe extern "C" fn createAnalogousArc(
    mut originNode: ::core::ffi::c_uint,
    mut destinationNode: ::core::ffi::c_uint,
    mut refArc: *mut ARC,
) {
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut twinArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut destinationTwin: ::core::ffi::c_uint = 0;
    arc = getArcBetween(originNode, destinationNode);
    if !arc.is_null() {
        if (*refArc).bal_arc != refArc {
            (*arc).multiplicity = (*arc).multiplicity.wrapping_add((*refArc).multiplicity);
            (*(*arc).bal_arc).multiplicity = (*(*arc).bal_arc)
                .multiplicity
                .wrapping_add((*refArc).multiplicity);
        } else {
            (*arc).multiplicity = (*arc).multiplicity.wrapping_add(
                (*refArc)
                    .multiplicity
                    .wrapping_div(2 as ::core::ffi::c_uint),
            );
            (*(*arc).bal_arc).multiplicity = (*(*arc).bal_arc).multiplicity.wrapping_add(
                (*refArc)
                    .multiplicity
                    .wrapping_div(2 as ::core::ffi::c_uint),
            );
        }
        return;
    }
    arc = allocateArc(destinationNode);
    (*arc).multiplicity = (*refArc).multiplicity;
    (*arc).prev = ::core::ptr::null_mut::<arc>();
    (*arc).next = (*edge_array.offset(originNode as isize)).arcs;
    if !(*edge_array.offset(originNode as isize)).arcs.is_null() {
        let ref mut fresh17 = (*(*edge_array.offset(originNode as isize)).arcs).prev;
        *fresh17 = arc as *mut arc;
    }
    let ref mut fresh18 = (*edge_array.offset(originNode as isize)).arcs;
    *fresh18 = arc as *mut arc;
    putArc2LookupTable(originNode, arc);
    destinationTwin = getTwinEdge(destinationNode);
    if destinationTwin == originNode {
        (*arc).bal_arc = arc as *mut arc;
        if (*refArc).bal_arc != refArc {
            (*arc).multiplicity = (*arc).multiplicity.wrapping_add((*refArc).multiplicity);
        }
        return;
    }
    twinArc = allocateArc(getTwinEdge(originNode));
    (*arc).bal_arc = twinArc as *mut arc;
    (*twinArc).bal_arc = arc as *mut arc;
    (*twinArc).multiplicity = (*refArc).multiplicity;
    (*twinArc).prev = ::core::ptr::null_mut::<arc>();
    (*twinArc).next = (*edge_array.offset(destinationTwin as isize)).arcs;
    if !(*edge_array.offset(destinationTwin as isize))
        .arcs
        .is_null()
    {
        let ref mut fresh19 = (*(*edge_array.offset(destinationTwin as isize)).arcs).prev;
        *fresh19 = twinArc as *mut arc;
    }
    let ref mut fresh20 = (*edge_array.offset(destinationTwin as isize)).arcs;
    *fresh20 = twinArc as *mut arc;
    putArc2LookupTable(destinationTwin, twinArc);
}
unsafe extern "C" fn remapNodeArcsOntoTarget(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if source == activeNode {
        activeNode = target;
    }
    arc = (*edge_array.offset(source as isize)).arcs as *mut ARC;
    if arc.is_null() {
        return;
    }
    while !arc.is_null() {
        createAnalogousArc(target, (*arc).to_ed, arc);
        destroyArc(source, arc);
        arc = (*edge_array.offset(source as isize)).arcs as *mut ARC;
    }
}
unsafe extern "C" fn remapNodeArcsOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    remapNodeArcsOntoTarget(source, target);
    remapNodeArcsOntoTarget(getTwinEdge(source), getTwinEdge(target));
}
unsafe extern "C" fn getNodeDHeapNode(mut node: ::core::ffi::c_uint) -> *mut DFibHeapNode {
    return *dheapNodes.offset(node as isize);
}
unsafe extern "C" fn setNodeDHeapNode(
    mut node: ::core::ffi::c_uint,
    mut dheapNode: *mut DFibHeapNode,
) {
    let ref mut fresh16 = *dheapNodes.offset(node as isize);
    *fresh16 = dheapNode;
}
unsafe extern "C" fn remapNodeFibHeapReferencesOntoNode(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut sourceDHeapNode: *mut DFibHeapNode = getNodeDHeapNode(source);
    let mut targetDHeapNode: *mut DFibHeapNode = getNodeDHeapNode(target);
    if sourceDHeapNode.is_null() {
        return;
    }
    if targetDHeapNode.is_null() {
        setNodeDHeapNode(target, sourceDHeapNode);
        replaceValueInDHeap(sourceDHeapNode, target);
    } else if getKey(targetDHeapNode) > getKey(sourceDHeapNode) {
        setNodeDHeapNode(target, sourceDHeapNode);
        replaceValueInDHeap(sourceDHeapNode, target);
        destroyNodeInDHeap(targetDHeapNode, dheap);
    } else {
        destroyNodeInDHeap(sourceDHeapNode, dheap);
    }
    setNodeDHeapNode(source, ::core::ptr::null_mut::<DFibHeapNode>());
}
unsafe extern "C" fn combineCOV(
    mut source: ::core::ffi::c_uint,
    mut len_s: ::core::ffi::c_int,
    mut target: ::core::ffi::c_uint,
    mut len_t: ::core::ffi::c_int,
) {
    if len_s < 1 as ::core::ffi::c_int || len_t < 1 as ::core::ffi::c_int {
        return;
    }
    let mut cov: ::core::ffi::c_int = (len_s
        * (*edge_array.offset(source as isize)).cvg() as ::core::ffi::c_int
        + len_t * (*edge_array.offset(target as isize)).cvg() as ::core::ffi::c_int)
        / len_t;
    let ref mut fresh23 = *edge_array.offset(target as isize);
    (*fresh23).set_cvg(
        (if cov > MaxEdgeCov { MaxEdgeCov } else { cov }) as ::core::ffi::c_ushort
            as ::core::ffi::c_ushort,
    );
    let ref mut fresh24 = *edge_array.offset(getTwinEdge(target) as isize);
    (*fresh24).set_cvg(
        (if cov > MaxEdgeCov { MaxEdgeCov } else { cov }) as ::core::ffi::c_ushort
            as ::core::ffi::c_ushort,
    );
}
unsafe extern "C" fn remapNodeOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    combineCOV(
        source,
        (*edge_array.offset(source as isize)).length,
        target,
        (*edge_array.offset(target as isize)).length,
    );
    remapNodeMarkersOntoNeighbour(source, target);
    remapNodeTimesOntoNeighbour(source, target);
    remapNodeArcsOntoNeighbour(source, target);
    remapNodeFibHeapReferencesOntoNode(source, target);
    remapNodeFibHeapReferencesOntoNode(getTwinEdge(source), getTwinEdge(target));
    let ref mut fresh41 = *edge_array.offset(source as isize);
    (*fresh41).set_deleted(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh42 = *edge_array.offset(getTwinEdge(source) as isize);
    (*fresh42).set_deleted(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    if startingNode == source {
        startingNode = target;
    }
    if startingNode == getTwinEdge(source) {
        startingNode = getTwinEdge(target);
    }
    (*edge_array.offset(source as isize)).length = 0 as ::core::ffi::c_int;
    (*edge_array.offset(getTwinEdge(source) as isize)).length = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn connectInRead(mut previous_0: *mut READINTERVAL, mut next: *mut READINTERVAL) {
    if !previous_0.is_null() {
        (*previous_0).nextInRead = next as *mut readinterval;
        if !next.is_null() {
            (*(*previous_0).bal_rv).prevInRead = (*next).bal_rv;
        } else {
            (*(*previous_0).bal_rv).prevInRead = ::core::ptr::null_mut::<readinterval>();
        }
    }
    if !next.is_null() {
        (*next).prevInRead = previous_0 as *mut readinterval;
        if !previous_0.is_null() {
            (*(*next).bal_rv).nextInRead = (*previous_0).bal_rv;
        } else {
            (*(*next).bal_rv).nextInRead = ::core::ptr::null_mut::<readinterval>();
        }
    }
}
unsafe extern "C" fn remapBackOfNodeMarkersOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut sourceMarker: *mut READINTERVAL,
    mut target: ::core::ffi::c_uint,
    mut targetMarker: *mut READINTERVAL,
    mut slowToFast: boolean,
) -> ::core::ffi::c_int {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut newMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut bal_new: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut previousMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut halfwayPoint: ::core::ffi::c_int = 0;
    let mut halfwayPointOffset: ::core::ffi::c_int = 0;
    let mut breakpoint: ::core::ffi::c_int = 0;
    let mut targetToSourceMapping: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut sourceToTargetMapping: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut targetFinish: ::core::ffi::c_int = (*(*targetMarker).bal_rv).start;
    let mut sourceStart: ::core::ffi::c_int = (*sourceMarker).start;
    let mut sourceFinish: ::core::ffi::c_int = (*(*sourceMarker).bal_rv).start;
    let mut alignedSourceLength: ::core::ffi::c_int = sourceFinish - sourceStart;
    let mut realSourceLength: ::core::ffi::c_int = (*edge_array.offset(source as isize)).length;
    if slowToFast != 0 {
        sourceToTargetMapping = &raw mut slowToFastMapping as *mut ::core::ffi::c_int;
        targetToSourceMapping = &raw mut fastToSlowMapping as *mut ::core::ffi::c_int;
    } else {
        sourceToTargetMapping = &raw mut fastToSlowMapping as *mut ::core::ffi::c_int;
        targetToSourceMapping = &raw mut slowToFastMapping as *mut ::core::ffi::c_int;
    }
    if alignedSourceLength > 0 as ::core::ffi::c_int && targetFinish > 0 as ::core::ffi::c_int {
        halfwayPoint = *targetToSourceMapping
            .offset((targetFinish - 1 as ::core::ffi::c_int) as isize)
            - sourceStart
            + 1 as ::core::ffi::c_int;
        halfwayPoint *= realSourceLength;
        halfwayPoint /= alignedSourceLength;
    } else {
        halfwayPoint = 0 as ::core::ffi::c_int;
    }
    if halfwayPoint < 0 as ::core::ffi::c_int {
        halfwayPoint = 0 as ::core::ffi::c_int;
    }
    if halfwayPoint > realSourceLength {
        halfwayPoint = realSourceLength;
    }
    halfwayPointOffset = realSourceLength - halfwayPoint;
    bal_ed = getTwinEdge(target);
    marker = (*edge_array.offset(source as isize)).rv;
    while !marker.is_null() {
        if !(!(*marker).prevInRead.is_null() && (*(*marker).prevInRead).edgeid == target) {
            newMarker = allocateRV((*marker).readid, target as ::core::ffi::c_int);
            let ref mut fresh39 = (*edge_array.offset(target as isize)).rv;
            *fresh39 = addRv((*edge_array.offset(target as isize)).rv, newMarker);
            bal_new = allocateRV(-(*marker).readid, bal_ed as ::core::ffi::c_int);
            let ref mut fresh40 = (*edge_array.offset(bal_ed as isize)).rv;
            *fresh40 = addRv((*edge_array.offset(bal_ed as isize)).rv, bal_new);
            (*newMarker).bal_rv = bal_new as *mut readinterval;
            (*bal_new).bal_rv = newMarker as *mut readinterval;
            (*newMarker).start = (*marker).start;
            if realSourceLength > 0 as ::core::ffi::c_int {
                breakpoint = halfwayPoint + (*marker).start;
            } else {
                breakpoint = (*marker).start;
            }
            (*bal_new).start = breakpoint;
            (*marker).start = breakpoint;
            previousMarker = (*marker).prevInRead as *mut READINTERVAL;
            connectInRead(previousMarker, newMarker);
            connectInRead(newMarker, marker);
        }
        marker = (*marker).nextOnEdge as *mut READINTERVAL;
    }
    return halfwayPointOffset;
}
unsafe extern "C" fn splitNodeDescriptor(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
    mut offset: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut originalLength: ::core::ffi::c_int = (*edge_array.offset(source as isize)).length;
    let mut backLength: ::core::ffi::c_int = originalLength - offset;
    let mut index: ::core::ffi::c_int = 0;
    let mut seqLen: ::core::ffi::c_int = 0;
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut nt: ::core::ffi::c_char = 0;
    let mut newSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut bal_source: ::core::ffi::c_uint = getTwinEdge(source);
    let mut bal_target: ::core::ffi::c_uint = getTwinEdge(target);
    (*edge_array.offset(source as isize)).length = offset;
    (*edge_array.offset(bal_source as isize)).length = offset;
    let ref mut fresh31 = *edge_array.offset(source as isize);
    (*fresh31).set_flag(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh32 = *edge_array.offset(bal_source as isize);
    (*fresh32).set_flag(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    if target != 0 as ::core::ffi::c_uint {
        (*edge_array.offset(target as isize)).length = backLength;
        (*edge_array.offset(bal_target as isize)).length = backLength;
        free((*edge_array.offset(target as isize)).seq as *mut ::core::ffi::c_void);
        let ref mut fresh33 = (*edge_array.offset(target as isize)).seq;
        *fresh33 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        free((*edge_array.offset(bal_target as isize)).seq as *mut ::core::ffi::c_void);
        let ref mut fresh34 = (*edge_array.offset(bal_target as isize)).seq;
        *fresh34 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if backLength == 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    tightSeq = (*edge_array.offset(source as isize)).seq;
    seqLen = backLength / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    if target != 0 as ::core::ffi::c_uint {
        let ref mut fresh35 = *edge_array.offset(target as isize);
        (*fresh35).set_flag(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        let ref mut fresh36 = *edge_array.offset(bal_target as isize);
        (*fresh36).set_flag(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        newSeq = ckalloc(
            (seqLen as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        let ref mut fresh37 = (*edge_array.offset(target as isize)).seq;
        *fresh37 = newSeq;
        index = 0 as ::core::ffi::c_int;
        while index < backLength {
            nt = getCharInTightString(tightSeq, index);
            writeChar2tightString(nt, newSeq, index);
            index += 1;
        }
    }
    index = backLength;
    while index < originalLength {
        nt = getCharInTightString(tightSeq, index);
        writeChar2tightString(nt, tightSeq, index - backLength);
        index += 1;
    }
    if target == 0 as ::core::ffi::c_uint {
        return backLength;
    }
    tightSeq = (*edge_array.offset(bal_source as isize)).seq;
    newSeq = ckalloc(
        (seqLen as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    let ref mut fresh38 = (*edge_array.offset(bal_target as isize)).seq;
    *fresh38 = newSeq;
    index = offset;
    while index < originalLength {
        nt = getCharInTightString(tightSeq, index);
        writeChar2tightString(nt, newSeq, index - offset);
        index += 1;
    }
    return backLength;
}
unsafe extern "C" fn remapBackOfNodeDescriptorOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
    mut slowToFast: boolean,
    mut offset: ::core::ffi::c_int,
) {
    let mut bal_source: ::core::ffi::c_uint = getTwinEdge(source);
    let mut bal_target: ::core::ffi::c_uint = getTwinEdge(target);
    let mut source_from_vt_kmer: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut bal_source_from_vt_kmer: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut index: ::core::ffi::c_int = 0;
    let mut nt: ::core::ffi::c_char = 0;
    let mut backlength: ::core::ffi::c_int = 0;
    if slowToFast != 0 {
        backlength = splitNodeDescriptor(source, 0 as ::core::ffi::c_uint, offset);
        (*edge_array.offset(source as isize)).from_vt = (*edge_array.offset(target as isize)).to_vt;
        (*edge_array.offset(bal_source as isize)).to_vt =
            (*edge_array.offset(bal_target as isize)).from_vt;
    } else {
        backlength = splitNodeDescriptor(source, target, offset);
        source_from_vt_kmer =
            (*vt_array.offset((*edge_array.offset(source as isize)).from_vt as isize)).kmer;
        bal_source_from_vt_kmer =
            (*vt_array.offset((*edge_array.offset(bal_source as isize)).to_vt as isize)).kmer;
        (*edge_array.offset(target as isize)).from_vt = new_num_vt as ::core::ffi::c_uint;
        if new_num_vt.wrapping_add(1 as ::core::ffi::c_ulonglong)
            > num_kmer_limit as ::core::ffi::c_ulonglong
        {
            fprintf(
                __stderrp,
                b"Error : Number of vertex is out of range.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        let fresh25 = new_num_vt;
        new_num_vt = new_num_vt.wrapping_add(1);
        (*vt_array.offset(fresh25 as isize)).kmer = source_from_vt_kmer;
        (*edge_array.offset(bal_target as isize)).to_vt = new_num_vt as ::core::ffi::c_uint;
        if new_num_vt.wrapping_add(1 as ::core::ffi::c_ulonglong)
            > num_kmer_limit as ::core::ffi::c_ulonglong
        {
            fprintf(
                __stderrp,
                b"Error : Number of vertex is out of range.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        let fresh26 = new_num_vt;
        new_num_vt = new_num_vt.wrapping_add(1);
        (*vt_array.offset(fresh26 as isize)).kmer = bal_source_from_vt_kmer;
        word = (*vt_array.offset((*edge_array.offset(target as isize)).from_vt as isize)).kmer;
        index = 0 as ::core::ffi::c_int;
        while index < backlength {
            nt = getCharInTightString((*edge_array.offset(target as isize)).seq, index);
            word = nextKmer(word, nt);
            index += 1;
        }
        (*edge_array.offset(target as isize)).to_vt = new_num_vt as ::core::ffi::c_uint;
        if new_num_vt.wrapping_add(1 as ::core::ffi::c_ulonglong)
            > num_kmer_limit as ::core::ffi::c_ulonglong
        {
            fprintf(
                __stderrp,
                b"Error : Number of vertex is out of range.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        let fresh27 = new_num_vt;
        new_num_vt = new_num_vt.wrapping_add(1);
        (*vt_array.offset(fresh27 as isize)).kmer = word;
        (*edge_array.offset(source as isize)).from_vt = new_num_vt as ::core::ffi::c_uint;
        if new_num_vt.wrapping_add(1 as ::core::ffi::c_ulonglong)
            > num_kmer_limit as ::core::ffi::c_ulonglong
        {
            fprintf(
                __stderrp,
                b"Error : Number of vertex is out of range.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        let fresh28 = new_num_vt;
        new_num_vt = new_num_vt.wrapping_add(1);
        (*vt_array.offset(fresh28 as isize)).kmer = word;
        word = (*vt_array.offset((*edge_array.offset(bal_source as isize)).from_vt as isize)).kmer;
        index = 0 as ::core::ffi::c_int;
        while index < offset {
            nt = getCharInTightString((*edge_array.offset(bal_source as isize)).seq, index);
            word = nextKmer(word, nt);
            index += 1;
        }
        (*edge_array.offset(bal_target as isize)).from_vt = new_num_vt as ::core::ffi::c_uint;
        if new_num_vt.wrapping_add(1 as ::core::ffi::c_ulonglong)
            > num_kmer_limit as ::core::ffi::c_ulonglong
        {
            fprintf(
                __stderrp,
                b"Error : Number of vertex is out of range.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        let fresh29 = new_num_vt;
        new_num_vt = new_num_vt.wrapping_add(1);
        (*vt_array.offset(fresh29 as isize)).kmer = word;
        (*edge_array.offset(bal_source as isize)).to_vt = new_num_vt as ::core::ffi::c_uint;
        if new_num_vt.wrapping_add(1 as ::core::ffi::c_ulonglong)
            > num_kmer_limit as ::core::ffi::c_ulonglong
        {
            fprintf(
                __stderrp,
                b"Error : Number of vertex is out of range.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        let fresh30 = new_num_vt;
        new_num_vt = new_num_vt.wrapping_add(1);
        (*vt_array.offset(fresh30 as isize)).kmer = word;
    };
}
unsafe extern "C" fn remapBackOfNodeTimesOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut targetTime: Time = *times.offset(target as isize);
    let mut nodeTime: Time = *times.offset(source as isize);
    let mut twinTarget: ::core::ffi::c_uint = getTwinEdge(target);
    let mut twinSource: ::core::ffi::c_uint = getTwinEdge(source);
    let mut previousNode: ::core::ffi::c_uint = 0;
    if nodeTime != -(1 as ::core::ffi::c_int) as Time {
        previousNode = *previous.offset(source as isize);
        if previousNode == source {
            *times.offset(target as isize) = nodeTime;
            *previous.offset(target as isize) = target;
        } else if targetTime == -(1 as ::core::ffi::c_int) as Time
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(target, previousNode) == 0
        {
            *times.offset(target as isize) = nodeTime;
            if previousNode != twinSource {
                *previous.offset(target as isize) = previousNode;
            } else {
                *previous.offset(target as isize) = twinTarget;
            }
        }
        *previous.offset(source as isize) = target;
    }
    targetTime = *times.offset(twinTarget as isize);
    nodeTime = *times.offset(twinSource as isize);
    if nodeTime != -(1 as ::core::ffi::c_int) as Time {
        if targetTime == -(1 as ::core::ffi::c_int) as Time
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(twinTarget, twinSource) == 0
        {
            *times.offset(twinTarget as isize) = nodeTime;
            *previous.offset(twinTarget as isize) = twinSource;
        }
    }
    remapNodeInwardReferencesOntoNode(twinSource, twinTarget);
}
unsafe extern "C" fn remapBackOfNodeArcsOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    remapNodeArcsOntoTarget(getTwinEdge(source), getTwinEdge(target));
    arc = (*edge_array.offset(source as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        createAnalogousArc(target, source, arc);
        arc = (*arc).next as *mut ARC;
    }
}
unsafe extern "C" fn remapBackOfNodeOntoNeighbour(
    mut source: ::core::ffi::c_uint,
    mut sourceMarker: *mut READINTERVAL,
    mut target: ::core::ffi::c_uint,
    mut targetMarker: *mut READINTERVAL,
    mut slowToFast: boolean,
) {
    let mut offset: ::core::ffi::c_int = 0;
    offset =
        remapBackOfNodeMarkersOntoNeighbour(source, sourceMarker, target, targetMarker, slowToFast);
    remapBackOfNodeDescriptorOntoNeighbour(source, target, slowToFast, offset);
    combineCOV(
        source,
        (*edge_array.offset(source as isize)).length,
        target,
        (*edge_array.offset(target as isize)).length,
    );
    remapBackOfNodeTimesOntoNeighbour(source, target);
    remapBackOfNodeArcsOntoNeighbour(source, target);
    remapNodeFibHeapReferencesOntoNode(getTwinEdge(source), getTwinEdge(target));
    if getTwinEdge(source) == startingNode {
        startingNode = getTwinEdge(target);
    }
}
unsafe extern "C" fn markerLeadsToNode(
    mut marker: *mut READINTERVAL,
    mut node: ::core::ffi::c_uint,
) -> boolean {
    let mut currentMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    currentMarker = marker;
    while !currentMarker.is_null() {
        if (*currentMarker).edgeid == node {
            return true_0 as boolean;
        }
        currentMarker = (*currentMarker).nextInRead as *mut READINTERVAL;
    }
    return false_0 as boolean;
}
unsafe extern "C" fn reduceNode(mut node: ::core::ffi::c_uint) {
    let mut bal_ed: ::core::ffi::c_uint = getTwinEdge(node);
    (*edge_array.offset(node as isize)).length = 0 as ::core::ffi::c_int;
    (*edge_array.offset(bal_ed as isize)).length = 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn reduceSlowNodes(
    mut slowMarker: *mut READINTERVAL,
    mut finish: ::core::ffi::c_uint,
) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    marker = slowMarker;
    while (*marker).edgeid != finish {
        reduceNode((*marker).edgeid);
        marker = (*marker).nextInRead as *mut READINTERVAL;
    }
}
unsafe extern "C" fn markerLeadsToArc(
    mut marker: *mut READINTERVAL,
    mut nodeA: ::core::ffi::c_uint,
    mut nodeB: ::core::ffi::c_uint,
) -> boolean {
    let mut current: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut next: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut twinA: ::core::ffi::c_uint = getTwinEdge(nodeA);
    let mut twinB: ::core::ffi::c_uint = getTwinEdge(nodeB);
    current = marker;
    while !current.is_null() {
        next = (*current).nextInRead as *mut READINTERVAL;
        if (*current).edgeid == nodeA && (*next).edgeid == nodeB {
            return true_0 as boolean;
        }
        if (*current).edgeid == twinB && (*next).edgeid == twinA {
            return true_0 as boolean;
        }
        current = next;
    }
    return false_0 as boolean;
}
unsafe extern "C" fn remapEmptyPathArcsOntoMiddlePathSimple(
    mut emptyPath: *mut READINTERVAL,
    mut targetPath: *mut READINTERVAL,
) {
    let mut pathMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut start: ::core::ffi::c_uint = (*(*emptyPath).prevInRead).edgeid;
    let mut finish: ::core::ffi::c_uint = (*emptyPath).edgeid;
    let mut previousNode: ::core::ffi::c_uint = start;
    let mut currentNode: ::core::ffi::c_uint = 0;
    let mut originalArc: *mut ARC = getArcBetween(start, finish);
    if originalArc.is_null() {
        fprintf(
            __stderrp,
            b"RemapEmptyPathArcsOntoMiddlePathSimple: no arc between %d and %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            start,
            finish,
        );
        marker = fastPath;
        fprintf(
            __stderrp,
            b"Fast path: \0" as *const u8 as *const ::core::ffi::c_char,
        );
        while !marker.is_null() {
            fprintf(
                __stderrp,
                b"%d,\0" as *const u8 as *const ::core::ffi::c_char,
                (*marker).edgeid,
            );
            marker = (*marker).nextInRead as *mut READINTERVAL;
        }
        fprintf(
            __stderrp,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        marker = slowPath;
        fprintf(
            __stderrp,
            b"Slow path: \0" as *const u8 as *const ::core::ffi::c_char,
        );
        while !marker.is_null() {
            fprintf(
                __stderrp,
                b"%d,\0" as *const u8 as *const ::core::ffi::c_char,
                (*marker).edgeid,
            );
            marker = (*marker).nextInRead as *mut READINTERVAL;
        }
        fprintf(
            __stderrp,
            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    pathMarker = targetPath;
    while (*pathMarker).edgeid != finish {
        currentNode = (*pathMarker).edgeid;
        createAnalogousArc(previousNode, currentNode, originalArc);
        previousNode = currentNode;
        pathMarker = (*pathMarker).nextInRead as *mut READINTERVAL;
    }
    createAnalogousArc(previousNode, finish, originalArc);
    destroyArc(start, originalArc);
}
unsafe extern "C" fn remapEmptyPathMarkersOntoMiddlePathSimple(
    mut emptyPath: *mut READINTERVAL,
    mut targetPath: *mut READINTERVAL,
    mut slowToFast: boolean,
) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut newMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut previousMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut pathMarker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut bal_marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut start: ::core::ffi::c_uint = (*(*emptyPath).prevInRead).edgeid;
    let mut finish: ::core::ffi::c_uint = (*emptyPath).edgeid;
    let mut markerStart: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut oldMarker: *mut READINTERVAL = (*edge_array.offset(finish as isize)).rv;
    while !oldMarker.is_null() {
        marker = oldMarker;
        oldMarker = (*marker).nextOnEdge as *mut READINTERVAL;
        newMarker = (*marker).prevInRead as *mut READINTERVAL;
        if (*newMarker).edgeid != start {
            continue;
        }
        if slowToFast as ::core::ffi::c_int != 0 && (*marker).readid != 2 as ::core::ffi::c_int
            || slowToFast == 0 && (*marker).readid != 1 as ::core::ffi::c_int
        {
            continue;
        }
        markerStart = (*marker).start as ::core::ffi::c_uint;
        pathMarker = targetPath;
        while (*pathMarker).edgeid != finish {
            previousMarker = newMarker;
            newMarker = allocateRV((*marker).readid, (*pathMarker).edgeid as ::core::ffi::c_int);
            (*newMarker).start = markerStart as ::core::ffi::c_int;
            let ref mut fresh47 = (*edge_array.offset((*pathMarker).edgeid as isize)).rv;
            *fresh47 = addRv(
                (*edge_array.offset((*pathMarker).edgeid as isize)).rv,
                newMarker,
            );
            bal_ed = getTwinEdge((*pathMarker).edgeid);
            bal_marker = allocateRV(-(*marker).readid, bal_ed as ::core::ffi::c_int);
            (*bal_marker).start = markerStart as ::core::ffi::c_int;
            let ref mut fresh48 = (*edge_array.offset(bal_ed as isize)).rv;
            *fresh48 = addRv((*edge_array.offset(bal_ed as isize)).rv, bal_marker);
            (*newMarker).bal_rv = bal_marker as *mut readinterval;
            (*bal_marker).bal_rv = newMarker as *mut readinterval;
            connectInRead(previousMarker, newMarker);
            pathMarker = (*pathMarker).nextInRead as *mut READINTERVAL;
        }
        connectInRead(newMarker, marker);
    }
}
unsafe extern "C" fn remapNodeTimesOntoForwardMiddlePath(
    mut source: ::core::ffi::c_uint,
    mut path: *mut READINTERVAL,
) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut target: ::core::ffi::c_uint = 0;
    let mut nodeTime: Time = *times.offset(source as isize);
    let mut previousNode: ::core::ffi::c_uint = *previous.offset(source as isize);
    let mut targetTime: Time = 0.;
    marker = path;
    while (*marker).edgeid != source {
        target = (*marker).edgeid;
        targetTime = *times.offset(target as isize);
        if targetTime == -(1 as ::core::ffi::c_int) as Time
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(target, previousNode) == 0
        {
            *times.offset(target as isize) = nodeTime;
            *previous.offset(target as isize) = previousNode;
        }
        previousNode = target;
        marker = (*marker).nextInRead as *mut READINTERVAL;
    }
    *previous.offset(source as isize) = previousNode;
}
unsafe extern "C" fn remapNodeTimesOntoTwinMiddlePath(
    mut source: ::core::ffi::c_uint,
    mut path: *mut READINTERVAL,
) {
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    let mut target: ::core::ffi::c_uint = 0;
    let mut previousNode: ::core::ffi::c_uint = getTwinEdge(source);
    let mut targetTime: Time = 0.;
    let mut limit: *mut READINTERVAL = (*(*path).prevInRead).bal_rv as *mut READINTERVAL;
    let mut nodeTime: Time = *times.offset((*limit).edgeid as isize);
    marker = path;
    while (*marker).edgeid != source {
        marker = (*marker).nextInRead as *mut READINTERVAL;
    }
    marker = (*marker).bal_rv as *mut READINTERVAL;
    while marker != limit {
        marker = (*marker).nextInRead as *mut READINTERVAL;
        target = (*marker).edgeid;
        targetTime = *times.offset(target as isize);
        if targetTime == -(1 as ::core::ffi::c_int) as Time
            || targetTime > nodeTime
            || targetTime == nodeTime && isPreviousToNode(target, previousNode) == 0
        {
            *times.offset(target as isize) = nodeTime;
            *previous.offset(target as isize) = previousNode;
        }
        previousNode = target;
    }
}
unsafe extern "C" fn remapEmptyPathOntoMiddlePath(
    mut emptyPath: *mut READINTERVAL,
    mut targetPath: *mut READINTERVAL,
    mut slowToFast: boolean,
) {
    let mut start: ::core::ffi::c_uint = (*(*emptyPath).prevInRead).edgeid;
    let mut finish: ::core::ffi::c_uint = (*emptyPath).edgeid;
    if markerLeadsToArc(targetPath, start, finish) == 0 {
        remapEmptyPathArcsOntoMiddlePathSimple(emptyPath, targetPath);
    }
    remapEmptyPathMarkersOntoMiddlePathSimple(emptyPath, targetPath, slowToFast);
    if getNodePrevious(finish) == start {
        remapNodeTimesOntoForwardMiddlePath(finish, targetPath);
    }
    if getNodePrevious(getTwinEdge(start)) == getTwinEdge(finish) {
        remapNodeTimesOntoTwinMiddlePath(finish, targetPath);
    }
}
unsafe extern "C" fn cleanUpRedundancy() -> boolean {
    let mut slowMarker: *mut READINTERVAL = (*slowPath).nextInRead as *mut READINTERVAL;
    let mut fastMarker: *mut READINTERVAL = (*fastPath).nextInRead as *mut READINTERVAL;
    let mut slowNode: ::core::ffi::c_uint = 0;
    let mut fastNode: ::core::ffi::c_uint = 0;
    let mut slowLength: ::core::ffi::c_int = 0;
    let mut fastLength: ::core::ffi::c_int = 0;
    let mut fastConstraint: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut slowConstraint: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut finalLength: ::core::ffi::c_int = 0;
    attachPath(slowPath);
    attachPath(fastPath);
    mapSlowOntoFast();
    finalLength = mapDistancesOntoPaths();
    fastLength = 0 as ::core::ffi::c_int;
    slowLength = fastLength;
    while !slowMarker.is_null() && !fastMarker.is_null() {
        if (*slowMarker).nextInRead.is_null() {
            slowLength = finalLength;
        } else {
            slowLength = slowToFastMapping
                [((*(*slowMarker).bal_rv).start - 1 as ::core::ffi::c_int) as usize];
            if slowLength < slowConstraint {
                slowLength = slowConstraint;
            }
        }
        fastLength = (*(*fastMarker).bal_rv).start - 1 as ::core::ffi::c_int;
        if fastLength < fastConstraint {
            fastLength = fastConstraint;
        }
        slowNode = (*slowMarker).edgeid;
        fastNode = (*fastMarker).edgeid;
        if slowNode == fastNode {
            if fastLength > slowLength {
                slowConstraint = fastLength;
            }
            fastConstraint = slowLength;
            slowMarker = (*slowMarker).nextInRead as *mut READINTERVAL;
            fastMarker = (*fastMarker).nextInRead as *mut READINTERVAL;
        } else if slowNode == getTwinEdge(fastNode) {
            if fastLength > slowLength {
                slowConstraint = fastLength;
            }
            fastConstraint = slowLength;
            slowMarker = (*slowMarker).nextInRead as *mut READINTERVAL;
            fastMarker = (*fastMarker).nextInRead as *mut READINTERVAL;
        } else if markerLeadsToNode(slowMarker, fastNode) != 0 {
            reduceSlowNodes(slowMarker, fastNode);
            remapEmptyPathOntoMiddlePath(fastMarker, slowMarker, FAST_TO_SLOW as boolean);
            while (*slowMarker).edgeid != fastNode {
                slowMarker = (*slowMarker).nextInRead as *mut READINTERVAL;
            }
        } else if markerLeadsToNode(fastMarker, slowNode) != 0 {
            remapEmptyPathOntoMiddlePath(slowMarker, fastMarker, SLOW_TO_FAST as boolean);
            while (*fastMarker).edgeid != slowNode {
                fastMarker = (*fastMarker).nextInRead as *mut READINTERVAL;
            }
        } else if slowLength == fastLength {
            remapNodeOntoNeighbour(slowNode, fastNode);
            slowMarker = (*slowMarker).nextInRead as *mut READINTERVAL;
            fastMarker = (*fastMarker).nextInRead as *mut READINTERVAL;
        } else if slowLength < fastLength {
            remapBackOfNodeOntoNeighbour(
                fastNode,
                fastMarker,
                slowNode,
                slowMarker,
                FAST_TO_SLOW as boolean,
            );
            slowMarker = (*slowMarker).nextInRead as *mut READINTERVAL;
        } else {
            remapBackOfNodeOntoNeighbour(
                slowNode,
                slowMarker,
                fastNode,
                fastMarker,
                SLOW_TO_FAST as boolean,
            );
            fastMarker = (*fastMarker).nextInRead as *mut READINTERVAL;
        }
    }
    detachPath(fastPath);
    detachPath(slowPath);
    return 1 as boolean;
}
unsafe extern "C" fn comparePaths(
    mut destination: ::core::ffi::c_uint,
    mut origin: ::core::ffi::c_uint,
) {
    let mut slowLength: ::core::ffi::c_int = 0;
    let mut fastLength: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut fastNode: ::core::ffi::c_uint = 0;
    let mut slowNode: ::core::ffi::c_uint = 0;
    let mut marker: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    fastLength = 0 as ::core::ffi::c_int;
    slowLength = fastLength;
    fastNode = destination;
    slowNode = origin;
    btCounter += 1;
    while fastNode != slowNode {
        if *times.offset(fastNode as isize) > *times.offset(slowNode as isize) {
            fastLength += 1;
            fastNode = *previous.offset(fastNode as isize);
        } else if *times.offset(fastNode as isize) < *times.offset(slowNode as isize) {
            slowLength += 1;
            slowNode = *previous.offset(slowNode as isize);
        } else if isPreviousToNode(slowNode, fastNode) != 0 {
            while fastNode != slowNode {
                fastLength += 1;
                fastNode = *previous.offset(fastNode as isize);
            }
        } else if isPreviousToNode(fastNode, slowNode) != 0 {
            while slowNode != fastNode {
                slowLength += 1;
                slowNode = *previous.offset(slowNode as isize);
            }
        } else {
            fastLength += 1;
            fastNode = *previous.offset(fastNode as isize);
            slowLength += 1;
            slowNode = *previous.offset(slowNode as isize);
        }
        if slowLength > MAXNODELENGTH || fastLength > MAXNODELENGTH {
            return;
        }
    }
    if fastLength == 0 as ::core::ffi::c_int {
        return;
    }
    marker = allocateRV(1 as ::core::ffi::c_int, destination as ::core::ffi::c_int);
    fastPath = marker;
    i = 0 as ::core::ffi::c_int;
    while i < fastLength {
        marker = allocateRV(
            1 as ::core::ffi::c_int,
            *previous.offset((*fastPath).edgeid as isize) as ::core::ffi::c_int,
        );
        (*marker).nextInRead = fastPath as *mut readinterval;
        (*fastPath).prevInRead = marker as *mut readinterval;
        fastPath = marker;
        i += 1;
    }
    marker = allocateRV(2 as ::core::ffi::c_int, destination as ::core::ffi::c_int);
    slowPath = marker;
    marker = allocateRV(2 as ::core::ffi::c_int, origin as ::core::ffi::c_int);
    (*marker).nextInRead = slowPath as *mut readinterval;
    (*slowPath).prevInRead = marker as *mut readinterval;
    slowPath = marker;
    i = 0 as ::core::ffi::c_int;
    while i < slowLength {
        marker = allocateRV(
            2 as ::core::ffi::c_int,
            *previous.offset((*slowPath).edgeid as isize) as ::core::ffi::c_int,
        );
        (*marker).nextInRead = slowPath as *mut readinterval;
        (*slowPath).prevInRead = marker as *mut readinterval;
        slowPath = marker;
        i += 1;
    }
    fastSeqLength = extractSequence(fastPath, &raw mut fastSequence as *mut ::core::ffi::c_char);
    slowSeqLength = extractSequence(slowPath, &raw mut slowSequence as *mut ::core::ffi::c_char);
    if fastSeqLength == 0 || slowSeqLength == 0 {
        detachPathSingle(slowPath);
        detachPathSingle(fastPath);
        return;
    }
    cmpCounter += 1;
    if compareSequences(
        &raw mut fastSequence as *mut ::core::ffi::c_char,
        &raw mut slowSequence as *mut ::core::ffi::c_char,
        fastSeqLength,
        slowSeqLength,
    ) == 0
    {
        detachPathSingle(slowPath);
        detachPathSingle(fastPath);
        return;
    }
    if clean != 0 {
        let mut bal_ed: ::core::ffi::c_uint = 0;
        let mut arcRight_n: ::core::ffi::c_uint = 0;
        let mut arcLeft_n: ::core::ffi::c_uint = 0;
        let mut tmp: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
        tmp = (*fastPath).nextInRead as *mut READINTERVAL;
        while !(*tmp).nextInRead.is_null() {
            bal_ed = getTwinEdge((*tmp).edgeid);
            arcCount((*tmp).edgeid, &raw mut arcRight_n);
            arcCount(bal_ed, &raw mut arcLeft_n);
            if arcRight_n != 1 as ::core::ffi::c_uint || arcLeft_n != 1 as ::core::ffi::c_uint {
                return;
            }
            tmp = (*tmp).nextInRead as *mut READINTERVAL;
        }
        tmp = (*slowPath).nextInRead as *mut READINTERVAL;
        while !(*tmp).nextInRead.is_null() {
            bal_ed = getTwinEdge((*tmp).edgeid);
            arcCount((*tmp).edgeid, &raw mut arcRight_n);
            arcCount(bal_ed, &raw mut arcLeft_n);
            if arcRight_n != 1 as ::core::ffi::c_uint || arcLeft_n != 1 as ::core::ffi::c_uint {
                return;
            }
            tmp = (*tmp).nextInRead as *mut READINTERVAL;
        }
    }
    simiCounter += 1;
    pinCounter += cleanUpRedundancy() as ::core::ffi::c_longlong;
    if pinCounter % 100000 as ::core::ffi::c_longlong == 0 as ::core::ffi::c_longlong {
        fprintf(
            __stderrp,
            b".............%lld bubbles merged.\n\0" as *const u8 as *const ::core::ffi::c_char,
            pinCounter,
        );
    }
    HasChanged = 1 as boolean;
}
unsafe extern "C" fn tourBusArc(
    mut origin: ::core::ffi::c_uint,
    mut destination: ::core::ffi::c_uint,
    mut arcMulti: ::core::ffi::c_uint,
    mut originTime: Time,
) {
    let mut arcTime: Time = 0.;
    let mut totalTime: Time = 0.;
    let mut destinationTime: Time = 0.;
    let mut oldPrevious: ::core::ffi::c_uint = *previous.offset(destination as isize);
    if oldPrevious == origin
        || (*edge_array.offset(destination as isize)).multi() as ::core::ffi::c_int
            == 1 as ::core::ffi::c_int
    {
        return;
    }
    arcCounter += 1;
    if arcMulti > 0 as ::core::ffi::c_uint {
        arcTime = (*edge_array.offset(origin as isize)).length as Time / arcMulti as Time;
    } else {
        arcTime = 0.0f64 as Time;
        fprintf(
            __stderrp,
            b"Arc from %d to %d with flags %d originTime %f, arc %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            origin,
            destination,
            (*edge_array.offset(destination as isize)).multi() as ::core::ffi::c_int,
            originTime,
            arcMulti,
        );
    }
    totalTime = originTime + arcTime;
    destinationTime = *times.offset(destination as isize);
    if destinationTime == -(1 as ::core::ffi::c_int) as Time {
        *times.offset(destination as isize) = totalTime;
        let ref mut fresh13 = *dheapNodes.offset(destination as isize);
        *fresh13 = insertNodeIntoDHeap(dheap, totalTime, destination);
        dnodeCounter += 1;
        *previous.offset(destination as isize) = origin;
        return;
    } else if destinationTime > totalTime {
        if (*dheapNodes.offset(destination as isize)).is_null() {
            return;
        }
        replaceCounter += 1;
        *times.offset(destination as isize) = totalTime;
        replaceKeyInDHeap(dheap, *dheapNodes.offset(destination as isize), totalTime);
        *previous.offset(destination as isize) = origin;
        comparePaths(destination, oldPrevious);
        return;
    } else {
        if destinationTime == *times.offset(origin as isize)
            && isPreviousToNode(destination, origin) as ::core::ffi::c_int != 0
        {
            return;
        }
        comparePaths(destination, origin);
    };
}
unsafe extern "C" fn tourBusNode(mut node: ::core::ffi::c_uint) {
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outNodeNum: ::core::ffi::c_int = 0;
    let fresh11 = expCounter;
    expCounter = expCounter.wrapping_add(1);
    *expanded.offset(fresh11 as isize) = node;
    activeNode = node;
    parc = (*edge_array.offset(activeNode as isize)).arcs as *mut ARC;
    while !parc.is_null() {
        outArcArray[index as usize] = parc;
        let fresh12 = index;
        index = index + 1;
        outNodeArray[fresh12 as usize] = (*parc).to_ed;
        if index >= MAXCONNECTION {
            break;
        }
        parc = (*parc).next as *mut ARC;
    }
    outNodeNum = index;
    HasChanged = 0 as boolean;
    index = 0 as ::core::ffi::c_int;
    while index < outNodeNum {
        if HasChanged != 0 {
            parc = getArcBetween(activeNode, outNodeArray[index as usize]);
            getArcCounter += 1;
        } else {
            parc = outArcArray[index as usize];
        }
        if !parc.is_null() {
            tourBusArc(
                activeNode,
                outNodeArray[index as usize],
                (*parc).multiplicity,
                *times.offset(activeNode as isize),
            );
        }
        index += 1;
    }
}
unsafe extern "C" fn tourBus(mut startingPoint: ::core::ffi::c_uint) {
    let mut currentNode: ::core::ffi::c_uint = startingPoint;
    *times.offset(startingPoint as isize) = 0 as ::core::ffi::c_int as Time;
    *previous.offset(startingPoint as isize) = currentNode;
    while currentNode > 0 as ::core::ffi::c_uint {
        let ref mut fresh10 = *dheapNodes.offset(currentNode as isize);
        *fresh10 = ::core::ptr::null_mut::<DFibHeapNode>();
        tourBusNode(currentNode);
        currentNode = removeNextNodeFromDHeap(dheap);
        if currentNode > 0 as ::core::ffi::c_uint {
            rnodeCounter += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn bubblePinch(
    mut simiCutoff: ::core::ffi::c_double,
    mut outfile: *mut ::core::ffi::c_char,
    mut M: ::core::ffi::c_int,
    mut isIter: boolean,
    mut last: boolean,
) {
    new_num_vt = (2 as ::core::ffi::c_uint).wrapping_mul(num_vt) as ::core::ffi::c_ulonglong;
    let mut index: ::core::ffi::c_uint = 0;
    let mut counter: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut startingNode_0: ::core::ffi::c_uint = 0;
    let mut temp: [::core::ffi::c_char; 256] = [0; 256];
    sprintf(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"%s.pathpair\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    caseE = 0 as ::core::ffi::c_longlong;
    caseD = caseE;
    caseC = caseD;
    caseB = caseC;
    caseA = caseB;
    progress = 0 as ::core::ffi::c_int;
    arcCounter = 0 as ::core::ffi::c_longlong;
    dnodeCounter = 0 as ::core::ffi::c_longlong;
    rnodeCounter = 0 as ::core::ffi::c_longlong;
    btCounter = 0 as ::core::ffi::c_longlong;
    cmpCounter = 0 as ::core::ffi::c_longlong;
    simiCounter = 0 as ::core::ffi::c_longlong;
    pinCounter = 0 as ::core::ffi::c_longlong;
    replaceCounter = 0 as ::core::ffi::c_longlong;
    getArcCounter = 0 as ::core::ffi::c_longlong;
    cutoff = 1.0f64 - simiCutoff;
    if M <= 1 as ::core::ffi::c_int {
        MAXNODELENGTH = 3 as ::core::ffi::c_int;
        DIFF = 2 as ::core::ffi::c_int;
    } else if M == 2 as ::core::ffi::c_int {
        MAXNODELENGTH = 9 as ::core::ffi::c_int;
        DIFF = 3 as ::core::ffi::c_int;
    } else {
        MAXNODELENGTH = 30 as ::core::ffi::c_int;
        DIFF = 10 as ::core::ffi::c_int;
    }
    fprintf(
        __stderrp,
        b"Start to pinch bubbles, cutoff %f, MAX NODE NUM %d, MAX DIFF NUM %d.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        cutoff,
        MAXNODELENGTH,
        DIFF,
    );
    createRVmemo();
    times = ckalloc(
        (num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<Time>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Time;
    previous = ckalloc(
        (num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    expanded = ckalloc(
        (num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    dheapNodes = ckalloc(
        (num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut DFibHeapNode>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut DFibHeapNode;
    WORDFILTER = createFilter(overlaplen);
    index = 1 as ::core::ffi::c_uint;
    while index <= num_ed {
        *times.offset(index as isize) = -(1 as ::core::ffi::c_int) as Time;
        *previous.offset(index as isize) = 0 as ::core::ffi::c_uint;
        let ref mut fresh0 = *dheapNodes.offset(index as isize);
        *fresh0 = ::core::ptr::null_mut::<DFibHeapNode>();
        index = index.wrapping_add(1);
    }
    dheap = newDFibHeap();
    eligibleStartingPoints = ckalloc(
        (num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    resetNodeStatus();
    createArcLookupTable();
    recordArcsInLookupTable();
    loop {
        startingNode_0 = nextStartingPoint();
        if !(startingNode_0 > 0 as ::core::ffi::c_uint) {
            break;
        }
        counter = counter.wrapping_add(1);
        expCounter = 0 as ::core::ffi::c_uint;
        tourBus(startingNode_0);
        updateNodeStatus();
    }
    resetNodeStatus();
    deleteArcLookupTable();
    destroyReadIntervMem();
    fprintf(
        __stderrp,
        b"%d start points, %lld dheap nodes.\n\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
        dnodeCounter,
    );
    fprintf(
        __stderrp,
        b"%lld pair(s) found, %lld pair of path(s) compared, %lld pair(s) merged.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        btCounter,
        cmpCounter,
        pinCounter,
    );
    fprintf(
        __stderrp,
        b"Sequence comparison failed:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b" Path crossing deleted edge                         %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        caseA,
    );
    fprintf(
        __stderrp,
        b" Length difference of two paths greater than two    %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        caseB,
    );
    fprintf(
        __stderrp,
        b" Mismatch score greater than cutoff (%d)             %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        DIFF,
        caseC,
    );
    fprintf(
        __stderrp,
        b" Mismatch score ratio greater than cutoff (%.1f)     %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        cutoff,
        caseD,
    );
    fprintf(
        __stderrp,
        b" Path length shorter than (Kmer-1)                  %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        caseE,
    );
    free(eligibleStartingPoints as *mut ::core::ffi::c_void);
    destroyDHeap(dheap);
    free(dheapNodes as *mut ::core::ffi::c_void);
    free(times as *mut ::core::ffi::c_void);
    free(previous as *mut ::core::ffi::c_void);
    free(expanded as *mut ::core::ffi::c_void);
    linearConcatenate(isIter, last);
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
