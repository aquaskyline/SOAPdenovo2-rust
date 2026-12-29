extern "C" {
    pub type __sFILEX;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[cfg_attr(target_os = "linux", link_name = "stdout")]
    static mut __stdoutp: *mut FILE;
    fn fflush(_: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __mode: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn bcopy(_: *const ::core::ffi::c_void, _: *mut ::core::ffi::c_void, __n: size_t);
    fn calloc(__count: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn exit(_: ::core::ffi::c_int) -> !;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn ckopen(
    mut name: *mut ::core::ffi::c_char,
    mut mode: *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    fp = fopen(name, mode) as *mut FILE;
    if fp.is_null() {
        printf(
            b"Cannot open file %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        exit(-(1 as ::core::ffi::c_int));
    }
    return fp;
}
#[no_mangle]
pub unsafe extern "C" fn ckalloc(mut amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = calloc(1 as size_t, amount as size_t);
    if p.is_null() && amount != 0 as ::core::ffi::c_ulonglong {
        printf(b"Out of memory\0" as *const u8 as *const ::core::ffi::c_char);
        fflush(__stdoutp);
        exit(-(1 as ::core::ffi::c_int));
    }
    return p;
}
#[no_mangle]
pub unsafe extern "C" fn ckrealloc(
    mut p: *mut ::core::ffi::c_void,
    mut new_size: size_t,
    mut old_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut q: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    q = realloc(p, new_size);
    if new_size == 0 as size_t || !q.is_null() {
        return q;
    }
    q = ckalloc(new_size as ::core::ffi::c_ulonglong);
    bcopy(p, q, old_size);
    free(p);
    return q;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
