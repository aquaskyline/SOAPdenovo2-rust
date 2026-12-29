extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        _: *mut ::core::ffi::c_char,
        __size: ::core::ffi::c_int,
        _: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn sscanf(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn strcpy(
        __dst: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nel: size_t,
        __width: size_t,
        __compar: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_void,
                *const ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
    );
    fn system(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    static mut overlaplen: ::core::ffi::c_int;
    static mut graphfile: *mut ::core::ffi::c_char;
    static mut ctg_file: *mut ::core::ffi::c_char;
    #[cfg(not(target_os = "linux"))]
    fn __toupper(_: __darwin_ct_rune_t) -> __darwin_ct_rune_t;
}
pub type __int64_t = i64;
pub type __darwin_ct_rune_t = ::core::ffi::c_int;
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
pub struct io_ctg {
    pub seq: *mut ::core::ffi::c_char,
    pub len: ::core::ffi::c_int,
    pub bal: ::core::ffi::c_int,
    pub name: *mut ::core::ffi::c_char,
}
pub type IO_CTG = io_ctg;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[cfg(target_os = "linux")]
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn toupper(mut _c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if _c >= b'a' as ::core::ffi::c_int && _c <= b'z' as ::core::ffi::c_int {
        return _c - (b'a' - b'A') as ::core::ffi::c_int;
    }
    return _c;
}
#[cfg(not(target_os = "linux"))]
#[no_mangle]
#[inline]
#[linkage = "external"]
pub unsafe extern "C" fn toupper(mut _c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return __toupper(_c as __darwin_ct_rune_t) as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut rev: [::core::ffi::c_char; 110] = [
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    'T' as i32 as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    'G' as i32 as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    'C' as i32 as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    'N' as i32 as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    'A' as i32 as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
];
unsafe extern "C" fn cmp_ctg(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut IO_CTG = a as *mut IO_CTG;
    let mut B: *mut IO_CTG = b as *mut IO_CTG;
    return (*A).len - (*B).len;
}
#[no_mangle]
pub unsafe extern "C" fn data_prepare() -> ::core::ffi::c_int {
    let mut file_name: [::core::ffi::c_char; 256] = [0; 256];
    let mut basic: *mut FILE = ::core::ptr::null_mut::<FILE>();
    sprintf(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"%s.preGraphBasic\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    basic = ckopen(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        basic,
        b"VERTEX 605681 K %d\0" as *const u8 as *const ::core::ffi::c_char,
        overlaplen,
    );
    fprintf(
        basic,
        b"\nEDGEs 1861091\n\nMaxReadLen 100 MinReadLen 0 MaxNameLen 256\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fclose(basic);
    let mut ctg_fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    ctg_fp = ckopen(
        ctg_file,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    let mut update: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut index: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut new_ctg: *mut FILE = ::core::ptr::null_mut::<FILE>();
    sprintf(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"%s.contig\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    new_ctg = ckopen(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    let mut conver: *mut FILE = ::core::ptr::null_mut::<FILE>();
    sprintf(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"%s.conver\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    conver = ckopen(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    let mut line: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    line = ckalloc(
        (100000000 as ::core::ffi::c_int as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    let mut orig_name: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut pre_ctg: *mut IO_CTG = ckalloc(
        (1000000000 as ::core::ffi::c_int as usize)
            .wrapping_mul(::core::mem::size_of::<IO_CTG>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut IO_CTG;
    seq = malloc(
        (1000000000 as ::core::ffi::c_int as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    ) as *mut ::core::ffi::c_char;
    let mut cul_id: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut total: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    fgets(
        line,
        (100000000 as ::core::ffi::c_int as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_int,
        ctg_fp,
    );
    sscanf(
        line,
        b">%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut orig_name as *mut ::core::ffi::c_char,
    );
    let mut len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while !fgets(
        line,
        (100000000 as ::core::ffi::c_int as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_int,
        ctg_fp,
    )
    .is_null()
    {
        if *line.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '>' as i32 {
            if len < overlaplen {
                sscanf(
                    line,
                    b">%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut orig_name as *mut ::core::ffi::c_char,
                );
                *seq.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
                len = 0 as ::core::ffi::c_int;
            } else {
                let mut flag: boolean = upper_rev(seq, len);
                let mut one_seq: *mut ::core::ffi::c_char = ckalloc(
                    ((len + 100 as ::core::ffi::c_int) as usize)
                        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                        as ::core::ffi::c_ulonglong,
                )
                    as *mut ::core::ffi::c_char;
                strcpy(one_seq, seq);
                if flag as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    total += 1;
                    let ref mut fresh0 = (*pre_ctg.offset(total as isize)).seq;
                    *fresh0 = one_seq;
                    (*pre_ctg.offset(total as isize)).bal = 2 as ::core::ffi::c_int;
                    (*pre_ctg.offset(total as isize)).len = len;
                    let ref mut fresh1 = (*pre_ctg.offset(total as isize)).name;
                    *fresh1 = malloc(
                        strlen(&raw mut orig_name as *mut ::core::ffi::c_char)
                            .wrapping_add(1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                    ) as *mut ::core::ffi::c_char;
                    strcpy(
                        (*pre_ctg.offset(total as isize)).name,
                        &raw mut orig_name as *mut ::core::ffi::c_char,
                    );
                    cul_id += 2 as ::core::ffi::c_int;
                } else {
                    total += 1;
                    let ref mut fresh2 = (*pre_ctg.offset(total as isize)).seq;
                    *fresh2 = one_seq;
                    (*pre_ctg.offset(total as isize)).len = len;
                    (*pre_ctg.offset(total as isize)).bal = 1 as ::core::ffi::c_int;
                    let ref mut fresh3 = (*pre_ctg.offset(total as isize)).name;
                    *fresh3 = malloc(
                        strlen(&raw mut orig_name as *mut ::core::ffi::c_char)
                            .wrapping_add(1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
                    ) as *mut ::core::ffi::c_char;
                    strcpy(
                        (*pre_ctg.offset(total as isize)).name,
                        &raw mut orig_name as *mut ::core::ffi::c_char,
                    );
                    cul_id += 1;
                }
                sscanf(
                    line,
                    b">%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut orig_name as *mut ::core::ffi::c_char,
                );
                *seq.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
                len = 0 as ::core::ffi::c_int;
            }
        } else {
            let mut single_len: ::core::ffi::c_int = strlen(line) as ::core::ffi::c_int;
            *line.offset((single_len - 1 as ::core::ffi::c_int) as isize) =
                '\0' as i32 as ::core::ffi::c_char;
            strcpy(seq.offset(len as isize) as *mut ::core::ffi::c_char, line);
            len += single_len - 1 as ::core::ffi::c_int;
        }
    }
    if len > overlaplen {
        let mut flag_0: boolean = upper_rev(seq, len);
        let mut one_seq_0: *mut ::core::ffi::c_char = ckalloc(
            ((len + 100 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        strcpy(one_seq_0, seq);
        if flag_0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            total += 1;
            let ref mut fresh4 = (*pre_ctg.offset(total as isize)).seq;
            *fresh4 = one_seq_0;
            (*pre_ctg.offset(total as isize)).bal = 2 as ::core::ffi::c_int;
            (*pre_ctg.offset(total as isize)).len = len;
            let ref mut fresh5 = (*pre_ctg.offset(total as isize)).name;
            *fresh5 = malloc(
                strlen(&raw mut orig_name as *mut ::core::ffi::c_char)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            ) as *mut ::core::ffi::c_char;
            strcpy(
                (*pre_ctg.offset(total as isize)).name,
                &raw mut orig_name as *mut ::core::ffi::c_char,
            );
            cul_id += 2 as ::core::ffi::c_int;
        } else {
            total += 1;
            let ref mut fresh6 = (*pre_ctg.offset(total as isize)).seq;
            *fresh6 = one_seq_0;
            (*pre_ctg.offset(total as isize)).len = len;
            (*pre_ctg.offset(total as isize)).bal = 1 as ::core::ffi::c_int;
            let ref mut fresh7 = (*pre_ctg.offset(total as isize)).name;
            *fresh7 = malloc(
                strlen(&raw mut orig_name as *mut ::core::ffi::c_char)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
            ) as *mut ::core::ffi::c_char;
            strcpy(
                (*pre_ctg.offset(total as isize)).name,
                &raw mut orig_name as *mut ::core::ffi::c_char,
            );
            cul_id += 1;
        }
    }
    fprintf(
        __stderrp,
        b"All contigs loaded.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    sprintf(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"%s.updated.edge\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    update = ckopen(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"%s.ContigIndex\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    index = ckopen(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        update,
        b"EDGEs %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        cul_id,
    );
    fprintf(
        index,
        b"Edge_num %d %d\nindex\tlength\treverseComplement\n\0" as *const u8
            as *const ::core::ffi::c_char,
        cul_id,
        total,
    );
    qsort(
        pre_ctg.offset(1 as ::core::ffi::c_int as isize) as *mut IO_CTG as *mut ::core::ffi::c_void,
        total as size_t,
        ::core::mem::size_of::<IO_CTG>() as size_t,
        Some(
            cmp_ctg
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    cul_id = 0 as ::core::ffi::c_int;
    while i <= total {
        if (*pre_ctg.offset(i as isize)).bal == 2 as ::core::ffi::c_int {
            len = (*pre_ctg.offset(i as isize)).len;
            cul_id += 1;
            fprintf(
                new_ctg,
                b">%d length %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                cul_id,
                len,
            );
            print_seq(new_ctg, (*pre_ctg.offset(i as isize)).seq, len);
            fprintf(
                conver,
                b"%s\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*pre_ctg.offset(i as isize)).name,
                cul_id,
                len,
            );
            fprintf(
                update,
                b">length %d,1,8\n\0" as *const u8 as *const ::core::ffi::c_char,
                len,
            );
            fprintf(
                update,
                b">length %d,-1,8\n\0" as *const u8 as *const ::core::ffi::c_char,
                len,
            );
            let fresh8 = cul_id;
            cul_id = cul_id + 1;
            fprintf(
                index,
                b"%d\t%d\t1\n\0" as *const u8 as *const ::core::ffi::c_char,
                fresh8,
                len,
            );
        } else {
            cul_id += 1;
            fprintf(
                new_ctg,
                b">%d length %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                cul_id,
                len,
            );
            len = (*pre_ctg.offset(i as isize)).len;
            print_seq(new_ctg, (*pre_ctg.offset(i as isize)).seq, len);
            fprintf(
                conver,
                b"%s\t%d\t%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                (*pre_ctg.offset(i as isize)).name,
                cul_id,
                len,
            );
            if overlaplen <= 31 as ::core::ffi::c_int {
                fprintf(
                    update,
                    b">length %d,fffffffffff,fffffffffff,0,8\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    len,
                );
            } else {
                fprintf(
                    update,
                    b">length %d,0,8\n\0" as *const u8 as *const ::core::ffi::c_char,
                    len,
                );
            }
            fprintf(
                index,
                b"%d\t%d\t0\n\0" as *const u8 as *const ::core::ffi::c_char,
                cul_id,
                len,
            );
        }
        i += 1;
    }
    sprintf(
        &raw mut file_name as *mut ::core::ffi::c_char,
        b"touch %s.Arc\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    system(&raw mut file_name as *mut ::core::ffi::c_char);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn upper_rev(
    mut in_0: *mut ::core::ffi::c_char,
    mut in_len: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut it_num: ::core::ffi::c_int = 0;
    let mut ret_flag: boolean = 1 as boolean;
    it_num = in_len / 2 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < it_num {
        *in_0.offset(i as isize) =
            toupper(*in_0.offset(i as isize) as ::core::ffi::c_int) as ::core::ffi::c_char;
        *in_0.offset((in_len - i - 1 as ::core::ffi::c_int) as isize) = toupper(
            *in_0.offset((in_len - i - 1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int,
        )
            as ::core::ffi::c_char;
        if *in_0.offset(i as isize) as ::core::ffi::c_int
            != rev[*in_0.offset((in_len - i - 1 as ::core::ffi::c_int) as isize) as usize]
                as ::core::ffi::c_int
        {
            ret_flag = 0 as boolean;
        }
        i += 1;
    }
    return ret_flag;
}
#[no_mangle]
pub unsafe extern "C" fn print_seq(
    mut out_file: *mut FILE,
    mut sequence: *mut ::core::ffi::c_char,
    mut sequence_len: ::core::ffi::c_int,
) {
    let mut it_num: ::core::ffi::c_int =
        sequence_len / 100 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < it_num {
        let mut tmp: ::core::ffi::c_char = 0;
        tmp =
            *sequence.offset(((i + 1 as ::core::ffi::c_int) * 100 as ::core::ffi::c_int) as isize);
        *sequence.offset(((i + 1 as ::core::ffi::c_int) * 100 as ::core::ffi::c_int) as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        fprintf(
            out_file,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            sequence.offset((i * 100 as ::core::ffi::c_int) as isize) as *mut ::core::ffi::c_char,
        );
        *sequence.offset(((i + 1 as ::core::ffi::c_int) * 100 as ::core::ffi::c_int) as isize) =
            tmp;
        i += 1;
    }
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
