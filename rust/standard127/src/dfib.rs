extern "C" {
    pub type __sFILEX;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn abort() -> !;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn createMem_manager(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut MEM_MANAGER;
    fn getItem(mem_Manager: *mut MEM_MANAGER) -> *mut ::core::ffi::c_void;
    fn returnItem(mem_Manager: *mut MEM_MANAGER, _: *mut ::core::ffi::c_void);
    fn freeMem_manager(mem_Manager: *mut MEM_MANAGER);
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
pub type IDnum = ::core::ffi::c_longlong;
pub type Time = ::core::ffi::c_double;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dfibheap {
    pub nodeMemory: *mut MEM_MANAGER,
    pub dfh_n: IDnum,
    pub dfh_Dl: IDnum,
    pub dfh_cons: *mut *mut DFibHeapNode,
    pub dfh_min: *mut DFibHeapNode,
    pub dfh_root: *mut DFibHeapNode,
}
pub type DFibHeapNode = dfibheap_el;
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
pub type MEM_MANAGER = mem_manager;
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
pub type RECYCLE_MARK = recycle_mark;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct recycle_mark {
    pub next: *mut recycle_mark,
}
pub type BLOCK_START = block_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct block_start {
    pub next: *mut block_start,
}
pub type DFibHeap = dfibheap;
pub const INT_MIN: ::core::ffi::c_int =
    -(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
pub const HEAPBLOCKSIZE: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
unsafe extern "C" fn allocateDFibHeapNode(mut heap: *mut DFibHeap) -> *mut DFibHeapNode {
    return getItem((*heap).nodeMemory) as *mut DFibHeapNode;
}
unsafe extern "C" fn deallocateDFibHeapNode(mut a: *mut DFibHeapNode, mut heap: *mut DFibHeap) {
    returnItem((*heap).nodeMemory, a as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn dfibheap_getSize(mut heap: *mut DFibHeap) -> IDnum {
    return (*heap).dfh_n;
}
pub const INT_BITS: usize = (::core::mem::size_of::<IDnum>() as usize).wrapping_mul(8 as usize);
#[inline]
unsafe extern "C" fn ceillog2(mut a: IDnum) -> IDnum {
    let mut oa: IDnum = 0;
    let mut i: IDnum = 0;
    let mut b: IDnum = 0;
    let mut cons: IDnum = 0;
    oa = a;
    b = INT_BITS.wrapping_div(2 as usize) as IDnum;
    i = 0 as IDnum;
    while b != 0 {
        i = i << 1 as ::core::ffi::c_int;
        cons = (1 as ::core::ffi::c_int as IDnum) << b;
        if a >= cons {
            a /= cons;
            i = i | 1 as IDnum;
        } else {
            a &= cons - 1 as IDnum;
        }
        b /= 2 as IDnum;
    }
    if (1 as ::core::ffi::c_int as IDnum) << i == oa {
        return i;
    } else {
        return i + 1 as IDnum;
    };
}
#[no_mangle]
pub unsafe extern "C" fn dfh_makekeyheap() -> *mut DFibHeap {
    let mut n: *mut DFibHeap = ::core::ptr::null_mut::<DFibHeap>();
    n = malloc(::core::mem::size_of::<DFibHeap>() as size_t) as *mut DFibHeap;
    if n.is_null() {
        return ::core::ptr::null_mut::<DFibHeap>();
    }
    (*n).nodeMemory = createMem_manager(
        HEAPBLOCKSIZE,
        ::core::mem::size_of::<DFibHeapNode>() as size_t,
    );
    (*n).dfh_n = 0 as IDnum;
    (*n).dfh_Dl = -(1 as ::core::ffi::c_int) as IDnum;
    (*n).dfh_cons = ::core::ptr::null_mut::<*mut DFibHeapNode>();
    (*n).dfh_min = ::core::ptr::null_mut::<DFibHeapNode>();
    (*n).dfh_root = ::core::ptr::null_mut::<DFibHeapNode>();
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn dfh_deleteheap(mut h: *mut DFibHeap) {
    fprintf(
        __stderrp,
        b"DFibHeap: %lld node(s) allocated.\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*(*h).nodeMemory).counter,
    );
    freeMem_manager((*h).nodeMemory);
    (*h).nodeMemory = ::core::ptr::null_mut::<MEM_MANAGER>();
    if !(*h).dfh_cons.is_null() {
        free((*h).dfh_cons as *mut ::core::ffi::c_void);
    }
    free(h as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn dfh_insertkey(
    mut h: *mut DFibHeap,
    mut key: Time,
    mut data: ::core::ffi::c_uint,
) -> *mut DFibHeapNode {
    let mut x: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    x = dfhe_newelem(h);
    if x.is_null() {
        return ::core::ptr::null_mut::<DFibHeapNode>();
    }
    (*x).dfhe_data = data;
    (*x).dfhe_key = key;
    dfh_insertel(h, x);
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn dfh_replacekey(
    mut h: *mut DFibHeap,
    mut x: *mut DFibHeapNode,
    mut key: Time,
) -> Time {
    let mut ret: Time = 0.;
    ret = (*x).dfhe_key;
    dfh_replacekeydata(h, x, key, (*x).dfhe_data);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn minInDHeap(mut h: *mut DFibHeap) -> ::core::ffi::c_uint {
    if !(*h).dfh_min.is_null() {
        return (*(*h).dfh_min).dfhe_data;
    } else {
        return 0 as ::core::ffi::c_uint;
    };
}
#[no_mangle]
pub unsafe extern "C" fn HasMin(mut h: *mut DFibHeap) -> boolean {
    if !(*h).dfh_min.is_null() {
        return 1 as boolean;
    } else {
        return 0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn dfh_replacekeydata(
    mut h: *mut DFibHeap,
    mut x: *mut DFibHeapNode,
    mut key: Time,
    mut data: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut odata: ::core::ffi::c_uint = 0;
    let mut okey: Time = 0.;
    let mut y: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut r: ::core::ffi::c_int = 0;
    odata = (*x).dfhe_data;
    okey = (*x).dfhe_key;
    r = dfh_comparedata(h, key, data, x);
    if r > 0 as ::core::ffi::c_int {
        abort();
    }
    (*x).dfhe_data = data;
    (*x).dfhe_key = key;
    if r == 0 as ::core::ffi::c_int {
        return odata;
    }
    y = (*x).dfhe_p;
    if okey == key {
        return odata;
    }
    if !y.is_null() && dfh_compare(h, x, y) <= 0 as ::core::ffi::c_int {
        dfh_cut(h, x, y);
        dfh_cascading_cut(h, y);
    }
    if dfh_compare(h, x, (*h).dfh_min) <= 0 as ::core::ffi::c_int {
        (*h).dfh_min = x;
    }
    return odata;
}
#[no_mangle]
pub unsafe extern "C" fn dfh_extractmin(mut h: *mut DFibHeap) -> ::core::ffi::c_uint {
    let mut z: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut ret: ::core::ffi::c_uint = 0;
    ret = 0 as ::core::ffi::c_uint;
    if !(*h).dfh_min.is_null() {
        z = dfh_extractminel(h);
        ret = (*z).dfhe_data;
        deallocateDFibHeapNode(z, h);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn dfh_replacedata(
    mut x: *mut DFibHeapNode,
    mut data: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut odata: ::core::ffi::c_uint = (*x).dfhe_data;
    (*x).dfhe_data = data;
    return odata;
}
#[no_mangle]
pub unsafe extern "C" fn dfh_delete(
    mut h: *mut DFibHeap,
    mut x: *mut DFibHeapNode,
) -> ::core::ffi::c_uint {
    let mut k: ::core::ffi::c_uint = 0;
    k = (*x).dfhe_data;
    dfh_replacekey(h, x, INT_MIN as Time);
    dfh_extractmin(h);
    return k;
}
unsafe extern "C" fn dfh_extractminel(mut h: *mut DFibHeap) -> *mut DFibHeapNode {
    let mut ret: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut x: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut y: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut orig: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    ret = (*h).dfh_min;
    orig = ::core::ptr::null_mut::<DFibHeapNode>();
    x = (*ret).dfhe_child;
    while x != orig && !x.is_null() {
        if orig.is_null() {
            orig = x;
        }
        y = (*x).dfhe_right;
        (*x).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
        dfh_insertrootlist(h, x);
        x = y;
    }
    dfh_removerootlist(h, ret);
    (*h).dfh_n -= 1;
    if (*h).dfh_n == 0 as IDnum {
        (*h).dfh_min = ::core::ptr::null_mut::<DFibHeapNode>();
    } else {
        (*h).dfh_min = (*ret).dfhe_right;
        dfh_consolidate(h);
    }
    return ret;
}
unsafe extern "C" fn dfh_insertrootlist(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode) {
    if (*h).dfh_root.is_null() {
        (*h).dfh_root = x;
        (*x).dfhe_left = x;
        (*x).dfhe_right = x;
        return;
    }
    dfhe_insertafter((*h).dfh_root, x);
}
unsafe extern "C" fn dfh_removerootlist(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode) {
    if (*x).dfhe_left == x {
        (*h).dfh_root = ::core::ptr::null_mut::<DFibHeapNode>();
    } else {
        (*h).dfh_root = dfhe_remove(x);
    };
}
unsafe extern "C" fn dfh_consolidate(mut h: *mut DFibHeap) {
    let mut a: *mut *mut DFibHeapNode = ::core::ptr::null_mut::<*mut DFibHeapNode>();
    let mut w: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut y: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut x: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    let mut i: IDnum = 0;
    let mut d: IDnum = 0;
    let mut D: IDnum = 0;
    dfh_checkcons(h);
    D = (*h).dfh_Dl + 1 as IDnum;
    a = (*h).dfh_cons;
    i = 0 as IDnum;
    while i < D {
        let ref mut fresh0 = *a.offset(i as isize);
        *fresh0 = ::core::ptr::null_mut::<DFibHeapNode>();
        i += 1;
    }
    loop {
        w = (*h).dfh_root;
        if w.is_null() {
            break;
        }
        x = w;
        dfh_removerootlist(h, w);
        d = (*x).dfhe_degree as IDnum;
        while !(*a.offset(d as isize)).is_null() {
            y = *a.offset(d as isize);
            if dfh_compare(h, x, y) > 0 as ::core::ffi::c_int {
                let mut c: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
                c = x;
                x = y;
                y = c;
            }
            dfh_heaplink(h, y, x);
            let ref mut fresh1 = *a.offset(d as isize);
            *fresh1 = ::core::ptr::null_mut::<DFibHeapNode>();
            d += 1;
        }
        let ref mut fresh2 = *a.offset(d as isize);
        *fresh2 = x;
    }
    (*h).dfh_min = ::core::ptr::null_mut::<DFibHeapNode>();
    i = 0 as IDnum;
    while i < D {
        if !(*a.offset(i as isize)).is_null() {
            dfh_insertrootlist(h, *a.offset(i as isize));
            if (*h).dfh_min.is_null()
                || dfh_compare(h, *a.offset(i as isize), (*h).dfh_min) < 0 as ::core::ffi::c_int
            {
                (*h).dfh_min = *a.offset(i as isize);
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn dfh_heaplink(
    mut h: *mut DFibHeap,
    mut y: *mut DFibHeapNode,
    mut x: *mut DFibHeapNode,
) {
    if (*x).dfhe_child.is_null() {
        (*x).dfhe_child = y;
    } else {
        dfhe_insertbefore((*x).dfhe_child, y);
    }
    (*y).dfhe_p = x;
    (*x).dfhe_degree += 1;
    (*y).dfhe_mark = 0 as boolean;
}
unsafe extern "C" fn dfh_cut(
    mut h: *mut DFibHeap,
    mut x: *mut DFibHeapNode,
    mut y: *mut DFibHeapNode,
) {
    dfhe_remove(x);
    (*y).dfhe_degree -= 1;
    dfh_insertrootlist(h, x);
    (*x).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
    (*x).dfhe_mark = 0 as boolean;
}
unsafe extern "C" fn dfh_cascading_cut(mut h: *mut DFibHeap, mut y: *mut DFibHeapNode) {
    let mut z: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    loop {
        z = (*y).dfhe_p;
        if z.is_null() {
            break;
        }
        if (*y).dfhe_mark as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            (*y).dfhe_mark = 1 as boolean;
            return;
        } else {
            dfh_cut(h, y, z);
            y = z;
        }
    }
}
unsafe extern "C" fn dfhe_newelem(mut h: *mut DFibHeap) -> *mut DFibHeapNode {
    let mut e: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    e = allocateDFibHeapNode(h);
    if e.is_null() {
        return ::core::ptr::null_mut::<DFibHeapNode>();
    }
    (*e).dfhe_degree = 0 as ::core::ffi::c_int;
    (*e).dfhe_mark = 0 as boolean;
    (*e).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
    (*e).dfhe_child = ::core::ptr::null_mut::<DFibHeapNode>();
    (*e).dfhe_left = e;
    (*e).dfhe_right = e;
    (*e).dfhe_data = 0 as ::core::ffi::c_uint;
    return e;
}
unsafe extern "C" fn dfhe_insertafter(mut a: *mut DFibHeapNode, mut b: *mut DFibHeapNode) {
    if a == (*a).dfhe_right {
        (*a).dfhe_right = b;
        (*a).dfhe_left = b;
        (*b).dfhe_right = a;
        (*b).dfhe_left = a;
    } else {
        (*b).dfhe_right = (*a).dfhe_right;
        (*(*a).dfhe_right).dfhe_left = b;
        (*a).dfhe_right = b;
        (*b).dfhe_left = a;
    };
}
#[inline]
unsafe extern "C" fn dfhe_insertbefore(mut a: *mut DFibHeapNode, mut b: *mut DFibHeapNode) {
    dfhe_insertafter((*a).dfhe_left, b);
}
unsafe extern "C" fn dfhe_remove(mut x: *mut DFibHeapNode) -> *mut DFibHeapNode {
    let mut ret: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    if x == (*x).dfhe_left {
        ret = ::core::ptr::null_mut::<DFibHeapNode>();
    } else {
        ret = (*x).dfhe_left;
    }
    if !(*x).dfhe_p.is_null() && (*(*x).dfhe_p).dfhe_child == x {
        (*(*x).dfhe_p).dfhe_child = ret;
    }
    (*(*x).dfhe_right).dfhe_left = (*x).dfhe_left;
    (*(*x).dfhe_left).dfhe_right = (*x).dfhe_right;
    (*x).dfhe_p = ::core::ptr::null_mut::<DFibHeapNode>();
    (*x).dfhe_left = x;
    (*x).dfhe_right = x;
    return ret;
}
unsafe extern "C" fn dfh_checkcons(mut h: *mut DFibHeap) {
    let mut oDl: IDnum = 0;
    if (*h).dfh_Dl == -(1 as ::core::ffi::c_int) as IDnum
        || (*h).dfh_n > ((1 as ::core::ffi::c_int) << (*h).dfh_Dl) as IDnum
    {
        oDl = (*h).dfh_Dl;
        (*h).dfh_Dl = ceillog2((*h).dfh_n) + 1 as IDnum;
        if (*h).dfh_Dl < 8 as IDnum {
            (*h).dfh_Dl = 8 as IDnum;
        }
        if oDl != (*h).dfh_Dl {
            (*h).dfh_cons = realloc(
                (*h).dfh_cons as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut DFibHeapNode>() as ::core::ffi::c_ulonglong)
                    .wrapping_mul(((*h).dfh_Dl + 1 as IDnum) as ::core::ffi::c_ulonglong)
                    as size_t,
            ) as *mut *mut DFibHeapNode;
        }
        if (*h).dfh_cons.is_null() {
            abort();
        }
    }
}
unsafe extern "C" fn dfh_compare(
    mut h: *mut DFibHeap,
    mut a: *mut DFibHeapNode,
    mut b: *mut DFibHeapNode,
) -> ::core::ffi::c_int {
    if (*a).dfhe_key < (*b).dfhe_key {
        return -(1 as ::core::ffi::c_int);
    }
    if (*a).dfhe_key == (*b).dfhe_key {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn dfh_comparedata(
    mut h: *mut DFibHeap,
    mut key: Time,
    mut data: ::core::ffi::c_uint,
    mut b: *mut DFibHeapNode,
) -> ::core::ffi::c_int {
    let mut a: DFibHeapNode = dfibheap_el {
        dfhe_degree: 0,
        dfhe_mark: 0,
        dfhe_p: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_child: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_left: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_right: ::core::ptr::null_mut::<DFibHeapNode>(),
        dfhe_key: 0.,
        dfhe_data: 0,
    };
    a.dfhe_key = key;
    a.dfhe_data = data;
    return dfh_compare(h, &raw mut a, b);
}
unsafe extern "C" fn dfh_insertel(mut h: *mut DFibHeap, mut x: *mut DFibHeapNode) {
    dfh_insertrootlist(h, x);
    if (*h).dfh_min.is_null() || (*x).dfhe_key < (*(*h).dfh_min).dfhe_key {
        (*h).dfh_min = x;
    }
    (*h).dfh_n += 1;
}
#[no_mangle]
pub unsafe extern "C" fn dfibheap_el_getKey(mut node: *mut DFibHeapNode) -> Time {
    return (*node).dfhe_key;
}
