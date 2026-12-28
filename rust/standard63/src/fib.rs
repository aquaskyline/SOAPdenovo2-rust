use ::c2rust_bitfields;
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn abort() -> !;
    fn createMem_manager(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut MEM_MANAGER;
    fn getItem(mem_Manager: *mut MEM_MANAGER) -> *mut ::core::ffi::c_void;
    fn returnItem(mem_Manager: *mut MEM_MANAGER, _: *mut ::core::ffi::c_void);
    fn freeMem_manager(mem_Manager: *mut MEM_MANAGER);
}
pub type __darwin_size_t = usize;
pub type size_t = __darwin_size_t;
pub type boolean = ::core::ffi::c_char;
pub type IDnum = ::core::ffi::c_longlong;
pub type Coordinate = ::core::ffi::c_longlong;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct fibheap {
    pub fh_cmp_fnct:
        Option<unsafe extern "C" fn(::core::ffi::c_uint, ::core::ffi::c_uint) -> Coordinate>,
    pub nodeMemory: *mut MEM_MANAGER,
    pub fh_n: IDnum,
    pub fh_Dl: IDnum,
    pub fh_cons: *mut *mut FibHeapNode,
    pub fh_min: *mut FibHeapNode,
    pub fh_root: *mut FibHeapNode,
    pub fh_neginf: ::core::ffi::c_uint,
    #[bitfield(name = "fh_keys", ty = "boolean", bits = "0..=0")]
    pub fh_keys: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 3],
}
pub type FibHeapNode = fibheap_el;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fibheap_el {
    pub fhe_degree: ::core::ffi::c_int,
    pub fhe_mark: boolean,
    pub fhe_p: *mut FibHeapNode,
    pub fhe_child: *mut FibHeapNode,
    pub fhe_left: *mut FibHeapNode,
    pub fhe_right: *mut FibHeapNode,
    pub fhe_key: Coordinate,
    pub fhe_data: ::core::ffi::c_uint,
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
pub type FibHeap = fibheap;
pub type voidcmp =
    Option<unsafe extern "C" fn(::core::ffi::c_uint, ::core::ffi::c_uint) -> Coordinate>;
pub const INT_MIN: ::core::ffi::c_int =
    -(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
pub const HEAPBLOCKSIZE: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
unsafe extern "C" fn allocateFibHeapEl(mut heap: *mut FibHeap) -> *mut FibHeapNode {
    return getItem((*heap).nodeMemory) as *mut FibHeapNode;
}
unsafe extern "C" fn deallocateFibHeapEl(mut a: *mut FibHeapNode, mut heap: *mut FibHeap) {
    returnItem((*heap).nodeMemory, a as *mut ::core::ffi::c_void);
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
unsafe extern "C" fn fh_initheap(mut new: *mut FibHeap) {
    (*new).fh_cmp_fnct = None;
    (*new).nodeMemory = createMem_manager(
        ::core::mem::size_of::<FibHeapNode>() as ::core::ffi::c_int,
        HEAPBLOCKSIZE as size_t,
    );
    (*new).fh_neginf = 0 as ::core::ffi::c_uint;
    (*new).fh_n = 0 as IDnum;
    (*new).fh_Dl = -(1 as ::core::ffi::c_int) as IDnum;
    (*new).fh_cons = ::core::ptr::null_mut::<*mut FibHeapNode>();
    (*new).fh_min = ::core::ptr::null_mut::<FibHeapNode>();
    (*new).fh_root = ::core::ptr::null_mut::<FibHeapNode>();
    (*new).set_fh_keys(0 as boolean as boolean);
}
unsafe extern "C" fn fh_destroyheap(mut h: *mut FibHeap) {
    (*h).fh_cmp_fnct = None;
    (*h).fh_neginf = 0 as ::core::ffi::c_uint;
    if !(*h).fh_cons.is_null() {
        free((*h).fh_cons as *mut ::core::ffi::c_void);
    }
    (*h).fh_cons = ::core::ptr::null_mut::<*mut FibHeapNode>();
    free(h as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn fh_makekeyheap() -> *mut FibHeap {
    let mut n: *mut FibHeap = ::core::ptr::null_mut::<FibHeap>();
    n = malloc(::core::mem::size_of::<FibHeap>() as size_t) as *mut FibHeap;
    if n.is_null() {
        return ::core::ptr::null_mut::<FibHeap>();
    }
    fh_initheap(n);
    (*n).set_fh_keys(1 as boolean as boolean);
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn fh_makeheap() -> *mut FibHeap {
    let mut n: *mut FibHeap = ::core::ptr::null_mut::<FibHeap>();
    n = malloc(::core::mem::size_of::<FibHeap>() as size_t) as *mut FibHeap;
    if n.is_null() {
        return ::core::ptr::null_mut::<FibHeap>();
    }
    fh_initheap(n);
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn fh_setcmp(mut h: *mut FibHeap, mut fnct: voidcmp) -> voidcmp {
    let mut oldfnct: voidcmp = None;
    oldfnct = (*h).fh_cmp_fnct as voidcmp;
    (*h).fh_cmp_fnct = fnct as Option<
        unsafe extern "C" fn(::core::ffi::c_uint, ::core::ffi::c_uint) -> Coordinate,
    >;
    return oldfnct;
}
#[no_mangle]
pub unsafe extern "C" fn fh_setneginf(
    mut h: *mut FibHeap,
    mut data: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut old: ::core::ffi::c_uint = 0;
    old = (*h).fh_neginf;
    (*h).fh_neginf = data;
    return old;
}
#[no_mangle]
pub unsafe extern "C" fn fh_union(mut ha: *mut FibHeap, mut hb: *mut FibHeap) -> *mut FibHeap {
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    if (*ha).fh_root.is_null() || (*hb).fh_root.is_null() {
        if (*ha).fh_root.is_null() {
            fh_destroyheap(ha);
            return hb;
        } else {
            fh_destroyheap(hb);
            return ha;
        }
    }
    (*(*(*ha).fh_root).fhe_left).fhe_right = (*hb).fh_root;
    (*(*(*hb).fh_root).fhe_left).fhe_right = (*ha).fh_root;
    x = (*(*ha).fh_root).fhe_left;
    (*(*ha).fh_root).fhe_left = (*(*hb).fh_root).fhe_left;
    (*(*hb).fh_root).fhe_left = x;
    (*ha).fh_n += (*hb).fh_n;
    if fh_compare(ha, (*hb).fh_min, (*ha).fh_min) < 0 as ::core::ffi::c_int {
        (*ha).fh_min = (*hb).fh_min;
    }
    fh_destroyheap(hb);
    return ha;
}
#[no_mangle]
pub unsafe extern "C" fn fh_deleteheap(mut h: *mut FibHeap) {
    freeMem_manager((*h).nodeMemory);
    (*h).nodeMemory = ::core::ptr::null_mut::<MEM_MANAGER>();
    fh_destroyheap(h);
}
#[no_mangle]
pub unsafe extern "C" fn fh_insertkey(
    mut h: *mut FibHeap,
    mut key: Coordinate,
    mut data: ::core::ffi::c_uint,
) -> *mut FibHeapNode {
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    x = fhe_newelem(h);
    if x.is_null() {
        return ::core::ptr::null_mut::<FibHeapNode>();
    }
    (*x).fhe_data = data;
    (*x).fhe_key = key;
    fh_insertel(h, x);
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn fh_isempty(mut h: *mut FibHeap) -> boolean {
    if (*h).fh_min.is_null() {
        return 1 as boolean;
    } else {
        return 0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn fh_minkey(mut h: *mut FibHeap) -> Coordinate {
    if (*h).fh_min.is_null() {
        return INT_MIN as Coordinate;
    }
    return (*(*h).fh_min).fhe_key;
}
#[no_mangle]
pub unsafe extern "C" fn fh_replacekeydata(
    mut h: *mut FibHeap,
    mut x: *mut FibHeapNode,
    mut key: Coordinate,
    mut data: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut odata: ::core::ffi::c_uint = 0;
    let mut okey: Coordinate = 0;
    let mut y: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut r: ::core::ffi::c_int = 0;
    odata = (*x).fhe_data;
    okey = (*x).fhe_key;
    r = fh_comparedata(h, key, data, x);
    if r > 0 as ::core::ffi::c_int {
        abort();
    }
    (*x).fhe_data = data;
    (*x).fhe_key = key;
    if r == 0 as ::core::ffi::c_int {
        return odata;
    }
    y = (*x).fhe_p;
    if (*h).fh_keys() as ::core::ffi::c_int != 0 && okey == key {
        return odata;
    }
    if !y.is_null() && fh_compare(h, x, y) <= 0 as ::core::ffi::c_int {
        fh_cut(h, x, y);
        fh_cascading_cut(h, y);
    }
    if fh_compare(h, x, (*h).fh_min) <= 0 as ::core::ffi::c_int {
        (*h).fh_min = x;
    }
    return odata;
}
#[no_mangle]
pub unsafe extern "C" fn fh_replacekey(
    mut h: *mut FibHeap,
    mut x: *mut FibHeapNode,
    mut key: Coordinate,
) -> Coordinate {
    let mut ret: Coordinate = 0;
    ret = (*x).fhe_key;
    fh_replacekeydata(h, x, key, (*x).fhe_data);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn fh_insert(
    mut h: *mut FibHeap,
    mut data: ::core::ffi::c_uint,
) -> *mut FibHeapNode {
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    x = fhe_newelem(h);
    if x.is_null() {
        return ::core::ptr::null_mut::<FibHeapNode>();
    }
    (*x).fhe_data = data;
    fh_insertel(h, x);
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn fh_min(mut h: *mut FibHeap) -> ::core::ffi::c_uint {
    if (*h).fh_min.is_null() {
        return 0 as ::core::ffi::c_uint;
    }
    return (*(*h).fh_min).fhe_data;
}
#[no_mangle]
pub unsafe extern "C" fn fh_extractmin(mut h: *mut FibHeap) -> ::core::ffi::c_uint {
    let mut z: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut ret: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if !(*h).fh_min.is_null() {
        z = fh_extractminel(h);
        ret = (*z).fhe_data;
        deallocateFibHeapEl(z, h);
    }
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn fh_replacedata(
    mut x: *mut FibHeapNode,
    mut data: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut odata: ::core::ffi::c_uint = (*x).fhe_data;
    (*x).fhe_data = data;
    return odata;
}
#[no_mangle]
pub unsafe extern "C" fn fh_delete(
    mut h: *mut FibHeap,
    mut x: *mut FibHeapNode,
) -> ::core::ffi::c_uint {
    let mut k: ::core::ffi::c_uint = 0;
    k = (*x).fhe_data;
    if (*h).fh_keys() == 0 {
        fh_replacedata(x, (*h).fh_neginf);
    } else {
        fh_replacekey(h, x, INT_MIN as Coordinate);
    }
    fh_extractmin(h);
    return k;
}
unsafe extern "C" fn fh_extractminel(mut h: *mut FibHeap) -> *mut FibHeapNode {
    let mut ret: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut y: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut orig: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    ret = (*h).fh_min;
    orig = ::core::ptr::null_mut::<FibHeapNode>();
    x = (*ret).fhe_child;
    while x != orig && !x.is_null() {
        if orig.is_null() {
            orig = x;
        }
        y = (*x).fhe_right;
        (*x).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
        fh_insertrootlist(h, x);
        x = y;
    }
    fh_removerootlist(h, ret);
    (*h).fh_n -= 1;
    if (*h).fh_n == 0 as IDnum {
        (*h).fh_min = ::core::ptr::null_mut::<FibHeapNode>();
    } else {
        (*h).fh_min = (*ret).fhe_right;
        fh_consolidate(h);
    }
    return ret;
}
unsafe extern "C" fn fh_insertrootlist(mut h: *mut FibHeap, mut x: *mut FibHeapNode) {
    if (*h).fh_root.is_null() {
        (*h).fh_root = x;
        (*x).fhe_left = x;
        (*x).fhe_right = x;
        return;
    }
    fhe_insertafter((*h).fh_root, x);
}
unsafe extern "C" fn fh_removerootlist(mut h: *mut FibHeap, mut x: *mut FibHeapNode) {
    if (*x).fhe_left == x {
        (*h).fh_root = ::core::ptr::null_mut::<FibHeapNode>();
    } else {
        (*h).fh_root = fhe_remove(x);
    };
}
unsafe extern "C" fn fh_consolidate(mut h: *mut FibHeap) {
    let mut a: *mut *mut FibHeapNode = ::core::ptr::null_mut::<*mut FibHeapNode>();
    let mut w: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut y: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut x: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    let mut i: IDnum = 0;
    let mut d: IDnum = 0;
    let mut D: IDnum = 0;
    fh_checkcons(h);
    D = (*h).fh_Dl + 1 as IDnum;
    a = (*h).fh_cons;
    i = 0 as IDnum;
    while i < D {
        let ref mut fresh0 = *a.offset(i as isize);
        *fresh0 = ::core::ptr::null_mut::<FibHeapNode>();
        i += 1;
    }
    loop {
        w = (*h).fh_root;
        if w.is_null() {
            break;
        }
        x = w;
        fh_removerootlist(h, w);
        d = (*x).fhe_degree as IDnum;
        while !(*a.offset(d as isize)).is_null() {
            y = *a.offset(d as isize);
            if fh_compare(h, x, y) > 0 as ::core::ffi::c_int {
                let mut c: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
                c = x;
                x = y;
                y = c;
            }
            fh_heaplink(h, y, x);
            let ref mut fresh1 = *a.offset(d as isize);
            *fresh1 = ::core::ptr::null_mut::<FibHeapNode>();
            d += 1;
        }
        let ref mut fresh2 = *a.offset(d as isize);
        *fresh2 = x;
    }
    (*h).fh_min = ::core::ptr::null_mut::<FibHeapNode>();
    i = 0 as IDnum;
    while i < D {
        if !(*a.offset(i as isize)).is_null() {
            fh_insertrootlist(h, *a.offset(i as isize));
            if (*h).fh_min.is_null()
                || fh_compare(h, *a.offset(i as isize), (*h).fh_min) < 0 as ::core::ffi::c_int
            {
                (*h).fh_min = *a.offset(i as isize);
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn fh_heaplink(
    mut h: *mut FibHeap,
    mut y: *mut FibHeapNode,
    mut x: *mut FibHeapNode,
) {
    if (*x).fhe_child.is_null() {
        (*x).fhe_child = y;
    } else {
        fhe_insertbefore((*x).fhe_child, y);
    }
    (*y).fhe_p = x;
    (*x).fhe_degree += 1;
    (*y).fhe_mark = 0 as boolean;
}
unsafe extern "C" fn fh_cut(mut h: *mut FibHeap, mut x: *mut FibHeapNode, mut y: *mut FibHeapNode) {
    fhe_remove(x);
    (*y).fhe_degree -= 1;
    fh_insertrootlist(h, x);
    (*x).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
    (*x).fhe_mark = 0 as boolean;
}
unsafe extern "C" fn fh_cascading_cut(mut h: *mut FibHeap, mut y: *mut FibHeapNode) {
    let mut z: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    loop {
        z = (*y).fhe_p;
        if z.is_null() {
            break;
        }
        if (*y).fhe_mark as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            (*y).fhe_mark = 1 as boolean;
            return;
        } else {
            fh_cut(h, y, z);
            y = z;
        }
    }
}
unsafe extern "C" fn fhe_newelem(mut h: *mut FibHeap) -> *mut FibHeapNode {
    let mut e: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    e = allocateFibHeapEl(h);
    if e.is_null() {
        return ::core::ptr::null_mut::<FibHeapNode>();
    }
    fhe_initelem(e);
    return e;
}
unsafe extern "C" fn fhe_initelem(mut e: *mut FibHeapNode) {
    (*e).fhe_degree = 0 as ::core::ffi::c_int;
    (*e).fhe_mark = 0 as boolean;
    (*e).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
    (*e).fhe_child = ::core::ptr::null_mut::<FibHeapNode>();
    (*e).fhe_left = e;
    (*e).fhe_right = e;
    (*e).fhe_data = 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn fhe_insertafter(mut a: *mut FibHeapNode, mut b: *mut FibHeapNode) {
    if a == (*a).fhe_right {
        (*a).fhe_right = b;
        (*a).fhe_left = b;
        (*b).fhe_right = a;
        (*b).fhe_left = a;
    } else {
        (*b).fhe_right = (*a).fhe_right;
        (*(*a).fhe_right).fhe_left = b;
        (*a).fhe_right = b;
        (*b).fhe_left = a;
    };
}
#[inline]
unsafe extern "C" fn fhe_insertbefore(mut a: *mut FibHeapNode, mut b: *mut FibHeapNode) {
    fhe_insertafter((*a).fhe_left, b);
}
unsafe extern "C" fn fhe_remove(mut x: *mut FibHeapNode) -> *mut FibHeapNode {
    let mut ret: *mut FibHeapNode = ::core::ptr::null_mut::<FibHeapNode>();
    if x == (*x).fhe_left {
        ret = ::core::ptr::null_mut::<FibHeapNode>();
    } else {
        ret = (*x).fhe_left;
    }
    if !(*x).fhe_p.is_null() && (*(*x).fhe_p).fhe_child == x {
        (*(*x).fhe_p).fhe_child = ret;
    }
    (*(*x).fhe_right).fhe_left = (*x).fhe_left;
    (*(*x).fhe_left).fhe_right = (*x).fhe_right;
    (*x).fhe_p = ::core::ptr::null_mut::<FibHeapNode>();
    (*x).fhe_left = x;
    (*x).fhe_right = x;
    return ret;
}
unsafe extern "C" fn fh_checkcons(mut h: *mut FibHeap) {
    let mut oDl: IDnum = 0;
    if (*h).fh_Dl == -(1 as ::core::ffi::c_int) as IDnum
        || (*h).fh_n > ((1 as ::core::ffi::c_int) << (*h).fh_Dl) as IDnum
    {
        oDl = (*h).fh_Dl;
        (*h).fh_Dl = ceillog2((*h).fh_n) + 1 as IDnum;
        if (*h).fh_Dl < 8 as IDnum {
            (*h).fh_Dl = 8 as IDnum;
        }
        if oDl != (*h).fh_Dl {
            (*h).fh_cons = realloc(
                (*h).fh_cons as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut FibHeapNode>() as ::core::ffi::c_ulonglong)
                    .wrapping_mul(((*h).fh_Dl + 1 as IDnum) as ::core::ffi::c_ulonglong)
                    as size_t,
            ) as *mut *mut FibHeapNode;
        }
        if (*h).fh_cons.is_null() {
            abort();
        }
    }
}
unsafe extern "C" fn fh_compare(
    mut h: *mut FibHeap,
    mut a: *mut FibHeapNode,
    mut b: *mut FibHeapNode,
) -> ::core::ffi::c_int {
    if (*a).fhe_key < (*b).fhe_key {
        return -(1 as ::core::ffi::c_int);
    }
    if (*a).fhe_key == (*b).fhe_key {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn fh_comparedata(
    mut h: *mut FibHeap,
    mut key: Coordinate,
    mut data: ::core::ffi::c_uint,
    mut b: *mut FibHeapNode,
) -> ::core::ffi::c_int {
    let mut a: FibHeapNode = fibheap_el {
        fhe_degree: 0,
        fhe_mark: 0,
        fhe_p: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_child: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_left: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_right: ::core::ptr::null_mut::<FibHeapNode>(),
        fhe_key: 0,
        fhe_data: 0,
    };
    a.fhe_key = key;
    a.fhe_data = data;
    return fh_compare(h, &raw mut a, b);
}
unsafe extern "C" fn fh_insertel(mut h: *mut FibHeap, mut x: *mut FibHeapNode) {
    fh_insertrootlist(h, x);
    if (*h).fh_min.is_null()
        || (if (*h).fh_keys() as ::core::ffi::c_int != 0 {
            ((*x).fhe_key < (*(*h).fh_min).fhe_key) as ::core::ffi::c_int
        } else {
            ((*h).fh_cmp_fnct.expect("non-null function pointer")(
                (*x).fhe_data,
                (*(*h).fh_min).fhe_data,
            ) < 0 as Coordinate) as ::core::ffi::c_int
        }) != 0
    {
        (*h).fh_min = x;
    }
    (*h).fh_n += 1;
}
