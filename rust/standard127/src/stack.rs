extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
}
pub type __darwin_size_t = usize;
pub type size_t = __darwin_size_t;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
#[no_mangle]
pub unsafe extern "C" fn createStack(
    mut num_items: ::core::ffi::c_int,
    mut unit_size: size_t,
) -> *mut STACK {
    let mut newStack: *mut STACK = malloc(
        (1 as size_t).wrapping_mul(::core::mem::size_of::<STACK>() as size_t),
    ) as *mut STACK;
    (*newStack).block_list = ::core::ptr::null_mut::<BLOCK_STARTER>();
    (*newStack).items_per_block = num_items;
    (*newStack).item_size = unit_size;
    (*newStack).item_c = 0 as ::core::ffi::c_int;
    return newStack;
}
#[no_mangle]
pub unsafe extern "C" fn emptyStack(mut astack: *mut STACK) {
    let mut block: *mut BLOCK_STARTER = ::core::ptr::null_mut::<BLOCK_STARTER>();
    if astack.is_null() || (*astack).block_list.is_null() {
        return;
    }
    block = (*astack).block_list;
    if !(*block).next.is_null() {
        block = (*block).next as *mut BLOCK_STARTER;
    }
    (*astack).block_list = block;
    (*astack).item_c = 0 as ::core::ffi::c_int;
    (*astack).index_in_block = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn freeStack(mut astack: *mut STACK) {
    let mut ite_block: *mut BLOCK_STARTER = ::core::ptr::null_mut::<BLOCK_STARTER>();
    let mut temp_block: *mut BLOCK_STARTER = ::core::ptr::null_mut::<BLOCK_STARTER>();
    if astack.is_null() {
        return;
    }
    ite_block = (*astack).block_list;
    if !ite_block.is_null() {
        while !(*ite_block).next.is_null() {
            ite_block = (*ite_block).next as *mut BLOCK_STARTER;
        }
    }
    while !ite_block.is_null() {
        temp_block = ite_block;
        ite_block = (*ite_block).prev as *mut BLOCK_STARTER;
        free(temp_block as *mut ::core::ffi::c_void);
    }
    free(astack as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn stackBackup(mut astack: *mut STACK) {
    (*astack).block_backup = (*astack).block_list;
    (*astack).index_backup = (*astack).index_in_block;
    (*astack).item_c_backup = (*astack).item_c;
}
#[no_mangle]
pub unsafe extern "C" fn stackRecover(mut astack: *mut STACK) {
    (*astack).block_list = (*astack).block_backup;
    (*astack).index_in_block = (*astack).index_backup;
    (*astack).item_c = (*astack).item_c_backup;
}
#[no_mangle]
pub unsafe extern "C" fn stackPop(mut astack: *mut STACK) -> *mut ::core::ffi::c_void {
    let mut block: *mut BLOCK_STARTER = ::core::ptr::null_mut::<BLOCK_STARTER>();
    if astack.is_null() || (*astack).block_list.is_null() || (*astack).item_c == 0 {
        return NULL;
    }
    (*astack).item_c -= 1;
    block = (*astack).block_list;
    if (*astack).index_in_block == 1 as ::core::ffi::c_int {
        if !(*block).next.is_null() {
            (*astack).block_list = (*block).next as *mut BLOCK_STARTER;
            (*astack).index_in_block = (*astack).items_per_block;
        } else {
            (*astack).index_in_block = 0 as ::core::ffi::c_int;
            (*astack).item_c = 0 as ::core::ffi::c_int;
        }
        return (block as *mut ::core::ffi::c_void)
            .offset(::core::mem::size_of::<BLOCK_STARTER>() as usize as isize);
    }
    (*astack).index_in_block -= 1;
    return (block as *mut ::core::ffi::c_void)
        .offset(::core::mem::size_of::<BLOCK_STARTER>() as usize as isize)
        .offset(
            (*astack).item_size.wrapping_mul((*astack).index_in_block as size_t) as isize,
        );
}
#[no_mangle]
pub unsafe extern "C" fn stackPush(mut astack: *mut STACK) -> *mut ::core::ffi::c_void {
    let mut block: *mut BLOCK_STARTER = ::core::ptr::null_mut::<BLOCK_STARTER>();
    if astack.is_null() {
        return NULL;
    }
    (*astack).item_c += 1;
    if (*astack).block_list.is_null()
        || (*astack).index_in_block == (*astack).items_per_block
            && (*(*astack).block_list).prev.is_null()
    {
        block = malloc(
            (::core::mem::size_of::<BLOCK_STARTER>() as size_t)
                .wrapping_add(
                    ((*astack).items_per_block as size_t)
                        .wrapping_mul((*astack).item_size),
                ),
        ) as *mut BLOCK_STARTER;
        (*block).prev = ::core::ptr::null_mut::<block_starter>();
        if !(*astack).block_list.is_null() {
            (*(*astack).block_list).prev = block as *mut block_starter;
        }
        (*block).next = (*astack).block_list as *mut block_starter;
        (*astack).block_list = block;
        (*astack).index_in_block = 1 as ::core::ffi::c_int;
        return (block as *mut ::core::ffi::c_void)
            .offset(::core::mem::size_of::<BLOCK_STARTER>() as usize as isize);
    } else if (*astack).index_in_block == (*astack).items_per_block
        && !(*(*astack).block_list).prev.is_null()
    {
        (*astack).block_list = (*(*astack).block_list).prev as *mut BLOCK_STARTER;
        (*astack).index_in_block = 1 as ::core::ffi::c_int;
        return ((*astack).block_list as *mut ::core::ffi::c_void)
            .offset(::core::mem::size_of::<BLOCK_STARTER>() as usize as isize);
    }
    block = (*astack).block_list;
    let fresh0 = (*astack).index_in_block;
    (*astack).index_in_block = (*astack).index_in_block + 1;
    return (block as *mut ::core::ffi::c_void)
        .offset(::core::mem::size_of::<BLOCK_STARTER>() as usize as isize)
        .offset((*astack).item_size.wrapping_mul(fresh0 as size_t) as isize);
}
