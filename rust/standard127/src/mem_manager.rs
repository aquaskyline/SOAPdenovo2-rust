extern "C" {
    fn free(_: *mut ::core::ffi::c_void);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
}
pub type __darwin_size_t = usize;
pub type size_t = __darwin_size_t;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn createMem_manager(
    mut num_items: ::core::ffi::c_int,
    mut unit_size: size_t,
) -> *mut MEM_MANAGER {
    let mut mem_Manager: *mut MEM_MANAGER = ckalloc(
        (1 as usize).wrapping_mul(::core::mem::size_of::<MEM_MANAGER>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut MEM_MANAGER;
    (*mem_Manager).block_list = ::core::ptr::null_mut::<BLOCK_START>();
    (*mem_Manager).items_per_block = num_items;
    (*mem_Manager).item_size = unit_size;
    (*mem_Manager).recycle_list = ::core::ptr::null_mut::<RECYCLE_MARK>();
    (*mem_Manager).counter = 0 as ::core::ffi::c_ulonglong;
    return mem_Manager;
}
#[no_mangle]
pub unsafe extern "C" fn freeMem_manager(mut mem_Manager: *mut MEM_MANAGER) {
    let mut ite_block: *mut BLOCK_START = ::core::ptr::null_mut::<BLOCK_START>();
    let mut temp_block: *mut BLOCK_START = ::core::ptr::null_mut::<BLOCK_START>();
    if mem_Manager.is_null() {
        return;
    }
    ite_block = (*mem_Manager).block_list;
    while !ite_block.is_null() {
        temp_block = ite_block;
        ite_block = (*ite_block).next as *mut BLOCK_START;
        free(temp_block as *mut ::core::ffi::c_void);
    }
    free(mem_Manager as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn getItem(
    mut mem_Manager: *mut MEM_MANAGER,
) -> *mut ::core::ffi::c_void {
    let mut mark: *mut RECYCLE_MARK = ::core::ptr::null_mut::<RECYCLE_MARK>();
    let mut block: *mut BLOCK_START = ::core::ptr::null_mut::<BLOCK_START>();
    if mem_Manager.is_null() {
        return NULL;
    }
    if !(*mem_Manager).recycle_list.is_null() {
        mark = (*mem_Manager).recycle_list;
        (*mem_Manager).recycle_list = (*mark).next as *mut RECYCLE_MARK;
        return mark as *mut ::core::ffi::c_void;
    }
    (*mem_Manager).counter = (*mem_Manager).counter.wrapping_add(1);
    if (*mem_Manager).block_list.is_null()
        || (*mem_Manager).index_in_block == (*mem_Manager).items_per_block
    {
        block = ckalloc(
            (::core::mem::size_of::<BLOCK_START>() as usize)
                .wrapping_add(
                    ((*mem_Manager).items_per_block as usize)
                        .wrapping_mul((*mem_Manager).item_size as usize),
                ) as ::core::ffi::c_ulonglong,
        ) as *mut BLOCK_START;
        (*block).next = (*mem_Manager).block_list as *mut block_start;
        (*mem_Manager).block_list = block;
        (*mem_Manager).index_in_block = 1 as ::core::ffi::c_int;
        return (block as *mut ::core::ffi::c_void)
            .offset(::core::mem::size_of::<BLOCK_START>() as usize as isize)
            as *mut RECYCLE_MARK as *mut ::core::ffi::c_void;
    }
    block = (*mem_Manager).block_list;
    let fresh0 = (*mem_Manager).index_in_block;
    (*mem_Manager).index_in_block = (*mem_Manager).index_in_block + 1;
    return (block as *mut ::core::ffi::c_void)
        .offset(::core::mem::size_of::<BLOCK_START>() as usize as isize)
        .offset((*mem_Manager).item_size.wrapping_mul(fresh0 as size_t) as isize)
        as *mut RECYCLE_MARK as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn returnItem(
    mut mem_Manager: *mut MEM_MANAGER,
    mut item: *mut ::core::ffi::c_void,
) {
    let mut mark: *mut RECYCLE_MARK = ::core::ptr::null_mut::<RECYCLE_MARK>();
    mark = item as *mut RECYCLE_MARK;
    (*mark).next = (*mem_Manager).recycle_list as *mut recycle_mark;
    (*mem_Manager).recycle_list = mark;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
