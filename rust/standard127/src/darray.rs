extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckrealloc(
        p: *mut ::core::ffi::c_void,
        new_size: size_t,
        old_size: size_t,
    ) -> *mut ::core::ffi::c_void;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dynamic_array {
    pub array: *mut ::core::ffi::c_void,
    pub array_size: ::core::ffi::c_longlong,
    pub item_size: size_t,
    pub item_c: ::core::ffi::c_longlong,
}
pub type DARRAY = dynamic_array;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
#[no_mangle]
pub unsafe extern "C" fn createDarray(
    mut num_items: ::core::ffi::c_int,
    mut unit_size: size_t,
) -> *mut DARRAY {
    let mut newDarray: *mut DARRAY =
        malloc((1 as size_t).wrapping_mul(::core::mem::size_of::<DARRAY>() as size_t))
            as *mut DARRAY;
    (*newDarray).array_size = num_items as ::core::ffi::c_longlong;
    (*newDarray).item_size = unit_size;
    (*newDarray).item_c = 0 as ::core::ffi::c_longlong;
    (*newDarray).array =
        ckalloc((num_items as size_t).wrapping_mul(unit_size) as ::core::ffi::c_ulonglong);
    return newDarray;
}
#[no_mangle]
pub unsafe extern "C" fn darrayPut(
    mut darray: *mut DARRAY,
    mut index: ::core::ffi::c_longlong,
) -> *mut ::core::ffi::c_void {
    let mut i: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    if index + 1 as ::core::ffi::c_longlong > (*darray).item_c {
        (*darray).item_c = index + 1 as ::core::ffi::c_longlong;
    }
    if index < (*darray).array_size {
        return (*darray).array.offset(
            ((*darray).item_size as ::core::ffi::c_ulonglong)
                .wrapping_mul(index as ::core::ffi::c_ulonglong) as isize,
        );
    }
    while index > i as ::core::ffi::c_longlong * (*darray).array_size {
        i += 1;
    }
    (*darray).array = ckrealloc(
        (*darray).array,
        ((i as ::core::ffi::c_longlong * (*darray).array_size) as ::core::ffi::c_ulonglong)
            .wrapping_mul((*darray).item_size as ::core::ffi::c_ulonglong) as size_t,
        ((*darray).array_size as ::core::ffi::c_ulonglong)
            .wrapping_mul((*darray).item_size as ::core::ffi::c_ulonglong) as size_t,
    );
    (*darray).array_size *= i as ::core::ffi::c_longlong;
    return (*darray).array.offset(
        ((*darray).item_size as ::core::ffi::c_ulonglong)
            .wrapping_mul(index as ::core::ffi::c_ulonglong) as isize,
    );
}
#[no_mangle]
pub unsafe extern "C" fn darrayGet(
    mut darray: *mut DARRAY,
    mut index: ::core::ffi::c_longlong,
) -> *mut ::core::ffi::c_void {
    if index < (*darray).array_size {
        return (*darray).array.offset(
            ((*darray).item_size as ::core::ffi::c_ulonglong)
                .wrapping_mul(index as ::core::ffi::c_ulonglong) as isize,
        );
    }
    fprintf(
        __stderrp,
        b"Index %lld of the array is out of range and the size is %lld.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        index,
        (*darray).array_size,
    );
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn emptyDarray(mut darray: *mut DARRAY) {
    (*darray).item_c = 0 as ::core::ffi::c_longlong;
}
#[no_mangle]
pub unsafe extern "C" fn freeDarray(mut darray: *mut DARRAY) {
    if darray.is_null() {
        return;
    }
    if !(*darray).array.is_null() {
        free((*darray).array);
    }
    free(darray as *mut ::core::ffi::c_void);
}
