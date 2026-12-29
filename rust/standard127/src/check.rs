extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgetc(_: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __mode: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn pclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn popen(_: *const ::core::ffi::c_char, _: *const ::core::ffi::c_char) -> *mut FILE;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
pub type boolean = ::core::ffi::c_char;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
#[no_mangle]
pub unsafe extern "C" fn ckopen(
    mut name: *mut ::core::ffi::c_char,
    mut mode: *mut ::core::ffi::c_char,
) -> *mut FILE {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    fp = fopen(name, mode) as *mut FILE;
    if fp.is_null() {
        fprintf(
            __stderrp,
            b"Cannot open %s. Now exit to system...\n\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        exit(-(1 as ::core::ffi::c_int));
    }
    return fp;
}
unsafe extern "C" fn GetFileSize(mut fp: *mut FILE) -> ::core::ffi::c_int {
    let mut c: ::core::ffi::c_char = fgetc(fp) as ::core::ffi::c_char;
    if c as ::core::ffi::c_int == EOF {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn check_file(mut name: *mut ::core::ffi::c_char) -> boolean {
    let mut linkF: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if strlen(name) > 3 as size_t
        && strcmp(
            name.offset(strlen(name) as isize)
                .offset(-(3 as ::core::ffi::c_int as isize)),
            b".gz\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        let mut cmd: [::core::ffi::c_char; 1000] = [0; 1000];
        sprintf(
            &raw mut cmd as *mut ::core::ffi::c_char,
            b"gzip -dc %s\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        linkF = popen(
            &raw mut cmd as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !linkF.is_null() {
            if GetFileSize(linkF) != 0 as ::core::ffi::c_int {
                pclose(linkF);
                return 1 as boolean;
            }
            pclose(linkF);
        }
        return 0 as boolean;
    } else {
        linkF = fopen(name, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
        if !linkF.is_null() {
            if GetFileSize(linkF) != 0 as ::core::ffi::c_int {
                fclose(linkF);
                return 1 as boolean;
            }
            fclose(linkF);
        }
        return 0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ckalloc(mut amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void {
    let mut p: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    p = calloc(1 as size_t, amount as size_t);
    if p.is_null() && amount != 0 as ::core::ffi::c_ulonglong {
        fprintf(
            __stderrp,
            b"Ran out of memory while applying %lldbytes\n\0" as *const u8
                as *const ::core::ffi::c_char,
            amount,
        );
        fprintf(
            __stderrp,
            b"There may be errors as follows:\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        fprintf(
            __stderrp,
            b"1) Not enough memory.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        fprintf(
            __stderrp,
            b"2) The ARRAY may be overrode.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        fprintf(
            __stderrp,
            b"3) The wild pointers.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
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
