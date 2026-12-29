use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn createMem_manager(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut MEM_MANAGER;
    fn getItem(mem_Manager: *mut MEM_MANAGER) -> *mut ::core::ffi::c_void;
    fn returnItem(mem_Manager: *mut MEM_MANAGER, _: *mut ::core::ffi::c_void);
    fn freeMem_manager(mem_Manager: *mut MEM_MANAGER);
    static mut thrd_num: ::core::ffi::c_int;
    static mut prearc_mem_manager: *mut MEM_MANAGER;
    static mut preArc_mem_managers: *mut *mut MEM_MANAGER;
    static mut arcCounter: ::core::ffi::c_longlong;
    static mut num_ed: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut arc_mem_manager: *mut MEM_MANAGER;
    static mut arcLookupTable: *mut *mut ARC;
    static mut contig_array: *mut CONTIG;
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
pub struct block_start {
    pub next: *mut block_start,
}
pub type BLOCK_START = block_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct recycle_mark {
    pub next: *mut recycle_mark,
}
pub type RECYCLE_MARK = recycle_mark;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mem_manager {
    pub block_list: *mut BLOCK_START,
    pub index_in_block: ::core::ffi::c_int,
    pub items_per_block: ::core::ffi::c_int,
    pub item_size: size_t,
    pub recycle_list: *mut RECYCLE_MARK,
    pub counter: ::core::ffi::c_ulonglong,
}
pub type MEM_MANAGER = mem_manager;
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
pub type ARC = arc;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const preARCBLOCKSIZE: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn createPreArcMemManager() {
    prearc_mem_manager =
        createMem_manager(preARCBLOCKSIZE, ::core::mem::size_of::<preARC>() as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn prlDestroyPreArcMem() {
    if preArc_mem_managers.is_null() {
        return;
    }
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        freeMem_manager(*preArc_mem_managers.offset(i as isize));
        i += 1;
    }
    free(preArc_mem_managers as *mut ::core::ffi::c_void);
    preArc_mem_managers = ::core::ptr::null_mut::<*mut MEM_MANAGER>();
}
#[no_mangle]
pub unsafe extern "C" fn destroyPreArcMem() {
    freeMem_manager(prearc_mem_manager);
    prearc_mem_manager = ::core::ptr::null_mut::<MEM_MANAGER>();
}
#[no_mangle]
pub unsafe extern "C" fn prlAllocatePreArc(
    mut edgeid: ::core::ffi::c_uint,
    mut manager: *mut MEM_MANAGER,
) -> *mut preARC {
    let mut newArc: *mut preARC = ::core::ptr::null_mut::<preARC>();
    newArc = getItem(manager) as *mut preARC;
    (*newArc).to_ed = edgeid;
    (*newArc).multiplicity = 1 as ::core::ffi::c_uint;
    (*newArc).next = ::core::ptr::null_mut::<prearc>();
    return newArc;
}
#[no_mangle]
pub unsafe extern "C" fn allocatePreArc(mut edgeid: ::core::ffi::c_uint) -> *mut preARC {
    arcCounter += 1;
    let mut newArc: *mut preARC = ::core::ptr::null_mut::<preARC>();
    newArc = getItem(prearc_mem_manager) as *mut preARC;
    (*newArc).to_ed = edgeid;
    (*newArc).multiplicity = 1 as ::core::ffi::c_uint;
    (*newArc).next = ::core::ptr::null_mut::<prearc>();
    return newArc;
}
#[no_mangle]
pub unsafe extern "C" fn output_arcGVZ(
    mut outfile: *mut ::core::ffi::c_char,
    mut IsContig: boolean,
) {
    let mut pArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut pPreArc: *mut preARC = ::core::ptr::null_mut::<preARC>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_uint = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.arc.gvz\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"digraph G{\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"\tsize=\"512,512\";\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if IsContig != 0 {
            pPreArc = (*contig_array.offset(i as isize)).arcs;
            while !pPreArc.is_null() {
                fprintf(
                    fp,
                    b"\tC%d -> C%d[label =\"%d\"];\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    (*pPreArc).to_ed,
                    (*pPreArc).multiplicity,
                );
                pPreArc = (*pPreArc).next as *mut preARC;
            }
        } else {
            pArc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
            while !pArc.is_null() {
                fprintf(
                    fp,
                    b"\tC%d -> C%d[label =\"%d\"];\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    (*pArc).to_ed,
                    (*pArc).multiplicity,
                );
                pArc = (*pArc).next as *mut ARC;
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(fp, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(fp);
}
pub const ARCBLOCKSIZE: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn createArcMemo() {
    if arc_mem_manager.is_null() {
        arc_mem_manager = createMem_manager(ARCBLOCKSIZE, ::core::mem::size_of::<ARC>() as size_t);
    } else {
        fprintf(
            __stderrp,
            b"Warning from createArcMemo: arc_mem_manager is a active pointer.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn destroyArcMem() {
    freeMem_manager(arc_mem_manager);
    arc_mem_manager = ::core::ptr::null_mut::<MEM_MANAGER>();
}
#[no_mangle]
pub unsafe extern "C" fn allocateArc(mut edgeid: ::core::ffi::c_uint) -> *mut ARC {
    arcCounter += 1;
    let mut newArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    newArc = getItem(arc_mem_manager) as *mut ARC;
    (*newArc).to_ed = edgeid;
    (*newArc).multiplicity = 1 as ::core::ffi::c_uint;
    (*newArc).prev = ::core::ptr::null_mut::<arc>();
    (*newArc).next = ::core::ptr::null_mut::<arc>();
    return newArc;
}
#[no_mangle]
pub unsafe extern "C" fn dismissArc(mut arc: *mut ARC) {
    returnItem(arc_mem_manager, arc as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn createArcLookupTable() {
    if arcLookupTable.is_null() {
        arcLookupTable = ckalloc(
            ((3 as ::core::ffi::c_uint)
                .wrapping_mul(num_ed)
                .wrapping_add(1 as ::core::ffi::c_uint) as usize)
                .wrapping_mul(::core::mem::size_of::<*mut ARC>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut *mut ARC;
    }
}
#[no_mangle]
pub unsafe extern "C" fn deleteArcLookupTable() {
    if !arcLookupTable.is_null() {
        free(arcLookupTable as *mut ::core::ffi::c_void);
        arcLookupTable = ::core::ptr::null_mut::<*mut ARC>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn putArc2LookupTable(mut from_ed: ::core::ffi::c_uint, mut arc: *mut ARC) {
    if arc.is_null() || arcLookupTable.is_null() {
        return;
    }
    let mut index: ::core::ffi::c_uint = (2 as ::core::ffi::c_uint)
        .wrapping_mul(from_ed)
        .wrapping_add((*arc).to_ed);
    (*arc).nextInLookupTable = *arcLookupTable.offset(index as isize) as *mut arc;
    let ref mut fresh0 = *arcLookupTable.offset(index as isize);
    *fresh0 = arc;
}
unsafe extern "C" fn getArcInLookupTable(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
) -> *mut ARC {
    let mut index: ::core::ffi::c_uint = (2 as ::core::ffi::c_uint)
        .wrapping_mul(from_ed)
        .wrapping_add(to_ed);
    let mut ite_arc: *mut ARC = *arcLookupTable.offset(index as isize);
    while !ite_arc.is_null() {
        if (*ite_arc).to_ed == to_ed {
            return ite_arc;
        }
        ite_arc = (*ite_arc).nextInLookupTable as *mut ARC;
    }
    return ::core::ptr::null_mut::<ARC>();
}
#[no_mangle]
pub unsafe extern "C" fn removeArcInLookupTable(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
) {
    let mut index: ::core::ffi::c_uint = (2 as ::core::ffi::c_uint)
        .wrapping_mul(from_ed)
        .wrapping_add(to_ed);
    let mut ite_arc: *mut ARC = *arcLookupTable.offset(index as isize);
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if ite_arc.is_null() {
        fprintf(
            __stderrp,
            b"RemoveArcInLookupTable: not found A.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return;
    }
    if (*ite_arc).to_ed == to_ed {
        let ref mut fresh1 = *arcLookupTable.offset(index as isize);
        *fresh1 = (*ite_arc).nextInLookupTable as *mut ARC;
        return;
    }
    while !(*ite_arc).nextInLookupTable.is_null() && (*(*ite_arc).nextInLookupTable).to_ed != to_ed
    {
        ite_arc = (*ite_arc).nextInLookupTable as *mut ARC;
    }
    if !(*ite_arc).nextInLookupTable.is_null() {
        arc = (*ite_arc).nextInLookupTable as *mut ARC;
        (*ite_arc).nextInLookupTable = (*arc).nextInLookupTable;
        return;
    }
    fprintf(
        __stderrp,
        b"RemoveArcInLookupTable: not found B.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn recordArcsInLookupTable() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut ite_arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        ite_arc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
        while !ite_arc.is_null() {
            putArc2LookupTable(i, ite_arc);
            ite_arc = (*ite_arc).next as *mut ARC;
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn getArcBetween(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
) -> *mut ARC {
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if !arcLookupTable.is_null() {
        parc = getArcInLookupTable(from_ed, to_ed);
        return parc;
    }
    parc = (*edge_array.offset(from_ed as isize)).arcs as *mut ARC;
    while !parc.is_null() {
        if (*parc).to_ed == to_ed {
            return parc;
        }
        parc = (*parc).next as *mut ARC;
    }
    return parc;
}
#[no_mangle]
pub unsafe extern "C" fn validArcCount(
    mut arc: *mut preARC,
    mut cutoff: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut arc_num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while !arc.is_null() {
        if (*arc).multiplicity >= cutoff as ::core::ffi::c_uint {
            arc_num += 1;
        }
        arc = (*arc).next as *mut preARC;
    }
    return arc_num;
}
#[no_mangle]
pub unsafe extern "C" fn maxArcWeight(mut arc: *mut preARC) -> ::core::ffi::c_uint {
    let mut max: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while !arc.is_null() {
        if (*arc).multiplicity > max {
            max = (*arc).multiplicity;
        }
        arc = (*arc).next as *mut preARC;
    }
    return max;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
