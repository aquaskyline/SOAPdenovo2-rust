extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn createMem_manager(
        num_items: ::core::ffi::c_int,
        unit_size: size_t,
    ) -> *mut MEM_MANAGER;
    fn getItem(mem_Manager: *mut MEM_MANAGER) -> *mut ::core::ffi::c_void;
    fn returnItem(mem_Manager: *mut MEM_MANAGER, _: *mut ::core::ffi::c_void);
    fn freeMem_manager(mem_Manager: *mut MEM_MANAGER);
    static mut rv_mem_manager: *mut MEM_MANAGER;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const RVBLOCKSIZE: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn destroyReadIntervMem() {
    freeMem_manager(rv_mem_manager);
    rv_mem_manager = ::core::ptr::null_mut::<MEM_MANAGER>();
}
#[no_mangle]
pub unsafe extern "C" fn allocateRV(
    mut readid: ::core::ffi::c_int,
    mut edgeid: ::core::ffi::c_int,
) -> *mut READINTERVAL {
    let mut newRV: *mut READINTERVAL = ::core::ptr::null_mut::<READINTERVAL>();
    newRV = getItem(rv_mem_manager) as *mut READINTERVAL;
    (*newRV).readid = readid;
    (*newRV).edgeid = edgeid as ::core::ffi::c_uint;
    (*newRV).nextInRead = ::core::ptr::null_mut::<readinterval>();
    (*newRV).prevInRead = ::core::ptr::null_mut::<readinterval>();
    (*newRV).nextOnEdge = ::core::ptr::null_mut::<readinterval>();
    (*newRV).prevOnEdge = ::core::ptr::null_mut::<readinterval>();
    return newRV;
}
#[no_mangle]
pub unsafe extern "C" fn dismissRV(mut rv: *mut READINTERVAL) {
    returnItem(rv_mem_manager, rv as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn createRVmemo() {
    if rv_mem_manager.is_null() {
        rv_mem_manager = createMem_manager(
            RVBLOCKSIZE,
            ::core::mem::size_of::<READINTERVAL>() as size_t,
        );
    } else {
        fprintf(
            __stderrp,
            b"Warning from createRVmemo: rv_mem_manager is an active pointer.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    };
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
