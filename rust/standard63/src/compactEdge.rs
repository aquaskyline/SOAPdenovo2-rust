use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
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
#[no_mangle]
pub unsafe extern "C" fn copyEdge(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    (*edge_array.offset(target as isize)).from_vt = (*edge_array.offset(source as isize)).from_vt;
    (*edge_array.offset(target as isize)).to_vt = (*edge_array.offset(source as isize)).to_vt;
    (*edge_array.offset(target as isize)).length = (*edge_array.offset(source as isize)).length;
    let ref mut fresh3 = *edge_array.offset(target as isize);
    (*fresh3).set_cvg((*edge_array.offset(source as isize)).cvg() as ::core::ffi::c_ushort);
    let ref mut fresh4 = *edge_array.offset(target as isize);
    (*fresh4).set_multi((*edge_array.offset(source as isize)).multi() as ::core::ffi::c_ushort);
    let ref mut fresh5 = *edge_array.offset(target as isize);
    (*fresh5).set_flag((*edge_array.offset(source as isize)).flag() as ::core::ffi::c_ushort);
    if !(*edge_array.offset(target as isize)).seq.is_null() {
        free((*edge_array.offset(target as isize)).seq as *mut ::core::ffi::c_void);
    }
    let ref mut fresh6 = (*edge_array.offset(target as isize)).seq;
    *fresh6 = (*edge_array.offset(source as isize)).seq;
    let ref mut fresh7 = (*edge_array.offset(source as isize)).seq;
    *fresh7 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let ref mut fresh8 = (*edge_array.offset(target as isize)).arcs;
    *fresh8 = (*edge_array.offset(source as isize)).arcs;
    let ref mut fresh9 = (*edge_array.offset(source as isize)).arcs;
    *fresh9 = ::core::ptr::null_mut::<arc>();
    let ref mut fresh10 = (*edge_array.offset(target as isize)).markers;
    *fresh10 = (*edge_array.offset(source as isize)).markers;
    let ref mut fresh11 = (*edge_array.offset(source as isize)).markers;
    *fresh11 = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
    let ref mut fresh12 = *edge_array.offset(target as isize);
    (*fresh12)
        .set_deleted((*edge_array.offset(source as isize)).deleted() as ::core::ffi::c_ushort);
}
#[no_mangle]
pub unsafe extern "C" fn edgeMove(
    mut source: ::core::ffi::c_uint,
    mut target: ::core::ffi::c_uint,
) {
    let mut bal_source: ::core::ffi::c_uint = 0;
    let mut bal_target: ::core::ffi::c_uint = 0;
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    copyEdge(source, target);
    bal_source = getTwinEdge(source);
    if bal_source != source {
        bal_target = target.wrapping_add(1 as ::core::ffi::c_uint);
        copyEdge(bal_source, bal_target);
        let ref mut fresh0 = *edge_array.offset(target as isize);
        (*fresh0).set_bal_edge(2 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        let ref mut fresh1 = *edge_array.offset(bal_target as isize);
        (*fresh1).set_bal_edge(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    } else {
        let ref mut fresh2 = *edge_array.offset(target as isize);
        (*fresh2).set_bal_edge(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        bal_target = target;
    }
    arc = (*edge_array.offset(target as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        (*(*arc).bal_arc).to_ed = bal_target;
        arc = (*arc).next as *mut ARC;
    }
    if bal_target == target {
        return;
    }
    arc = (*edge_array.offset(bal_target as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        (*(*arc).bal_arc).to_ed = target;
        arc = (*arc).next as *mut ARC;
    }
}
#[no_mangle]
pub unsafe extern "C" fn compactEdgeArray() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut validCounter: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    fprintf(
        __stderrp,
        b"Before compacting, %d edge(s) existed.\n\0" as *const u8 as *const ::core::ffi::c_char,
        num_ed,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() != 0) {
            validCounter = validCounter.wrapping_add(1);
            if !(i == validCounter) {
                bal_ed = getTwinEdge(i);
                edgeMove(i, validCounter);
                if bal_ed != i {
                    i = i.wrapping_add(1);
                    validCounter = validCounter.wrapping_add(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    num_ed = validCounter;
    fprintf(
        __stderrp,
        b"After compacting, %d edge(s) left.\n\0" as *const u8 as *const ::core::ffi::c_char,
        num_ed,
    );
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
