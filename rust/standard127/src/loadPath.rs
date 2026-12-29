use ::c2rust_bitfields;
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
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __mode: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __nitems: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fscanf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn strtok(
        __str: *mut ::core::ffi::c_char,
        __sep: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn free(_: *mut ::core::ffi::c_void);
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn EdSmallerThanTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut num_ed: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut markersArray: *mut ::core::ffi::c_longlong;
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
pub type boolean = ::core::ffi::c_char;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn add1marker2edge(
    mut edgeno: ::core::ffi::c_uint,
    mut readid: ::core::ffi::c_longlong,
) {
    if (*edge_array.offset(edgeno as isize)).multi() as ::core::ffi::c_int
        == 255 as ::core::ffi::c_int
    {
        return;
    }
    let mut bal_ed: ::core::ffi::c_uint = getTwinEdge(edgeno);
    let mut counter = (*edge_array.offset(edgeno as isize)).multi() as ::core::ffi::c_uchar;
    (*edge_array.offset(edgeno as isize)).set_multi((*edge_array.offset(edgeno as isize)).multi().wrapping_add(1));
    *(*edge_array.offset(edgeno as isize)).markers.offset(counter as isize) = readid;
    counter = (*edge_array.offset(bal_ed as isize)).multi() as ::core::ffi::c_uchar;
    (*edge_array.offset(bal_ed as isize)).set_multi((*edge_array.offset(bal_ed as isize)).multi().wrapping_add(1));
    *(*edge_array.offset(bal_ed as isize)).markers.offset(counter as isize) = -readid;
}
#[no_mangle]
pub unsafe extern "C" fn loadPath(mut graphfile: *mut ::core::ffi::c_char) -> boolean {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut num1: ::core::ffi::c_uint = 0;
    let mut edgeno: ::core::ffi::c_uint = 0;
    let mut num2: ::core::ffi::c_uint = 0;
    let mut markCounter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut readid: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut seg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.markOnEdge\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = fopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp.is_null() {
        return 0 as boolean;
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        let ref mut fresh0 = *edge_array.offset(i as isize);
        (*fresh0).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        fscanf(fp, b"%d\0" as *const u8 as *const ::core::ffi::c_char, &raw mut num1);
        if EdSmallerThanTwin(i) != 0 {
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut num2,
            );
            bal_ed = getTwinEdge(i);
            if num1.wrapping_add(num2) >= 255 as ::core::ffi::c_uint {
                let ref mut fresh1 = *edge_array.offset(i as isize);
                (*fresh1)
                    .set_multi(255 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                let ref mut fresh2 = *edge_array.offset(bal_ed as isize);
                (*fresh2)
                    .set_multi(255 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
            } else {
                let ref mut fresh3 = *edge_array.offset(i as isize);
                (*fresh3)
                    .set_multi(
                        num1.wrapping_add(num2) as ::core::ffi::c_ushort
                            as ::core::ffi::c_ushort,
                    );
                let ref mut fresh4 = *edge_array.offset(bal_ed as isize);
                (*fresh4)
                    .set_multi(
                        num1.wrapping_add(num2) as ::core::ffi::c_ushort
                            as ::core::ffi::c_ushort,
                    );
                markCounter
                    += (2 as ::core::ffi::c_uint).wrapping_mul(num1.wrapping_add(num2))
                        as ::core::ffi::c_longlong;
            }
            i = i.wrapping_add(1);
        } else if (2 as ::core::ffi::c_uint).wrapping_mul(num1)
            >= 255 as ::core::ffi::c_uint
        {
            let ref mut fresh5 = *edge_array.offset(i as isize);
            (*fresh5).set_multi(255 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        } else {
            let ref mut fresh6 = *edge_array.offset(i as isize);
            (*fresh6)
                .set_multi(
                    (2 as ::core::ffi::c_uint).wrapping_mul(num1)
                        as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
            markCounter
                += (2 as ::core::ffi::c_uint).wrapping_mul(num1)
                    as ::core::ffi::c_longlong;
        }
        i = i.wrapping_add(1);
    }
    fclose(fp);
    fprintf(
        __stderrp,
        b"%lld markers overall.\n\0" as *const u8 as *const ::core::ffi::c_char,
        markCounter,
    );
    markersArray = ckalloc(
        (markCounter as ::core::ffi::c_ulonglong)
            .wrapping_mul(
                ::core::mem::size_of::<::core::ffi::c_longlong>()
                    as ::core::ffi::c_ulonglong,
            ),
    ) as *mut ::core::ffi::c_longlong;
    markCounter = 0 as ::core::ffi::c_longlong;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int
            == 255 as ::core::ffi::c_int)
        {
            let ref mut fresh7 = (*edge_array.offset(i as isize)).markers;
            *fresh7 = markersArray.offset(markCounter as isize);
            markCounter
                += (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_longlong;
            let ref mut fresh8 = *edge_array.offset(i as isize);
            (*fresh8).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        }
        i = i.wrapping_add(1);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.path\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = fopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp.is_null() {
        return 0 as boolean;
    }
    while !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        readid += 1;
        seg = strtok(
            &raw mut line as *mut ::core::ffi::c_char,
            b" \0" as *const u8 as *const ::core::ffi::c_char,
        );
        while !seg.is_null() {
            edgeno = atoi(seg) as ::core::ffi::c_uint;
            add1marker2edge(edgeno, readid);
            seg = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b" \0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    fclose(fp);
    markCounter = 0 as ::core::ffi::c_longlong;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int
            == 255 as ::core::ffi::c_int)
        {
            markCounter
                += (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_longlong;
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%lld marks loaded.\n\0" as *const u8 as *const ::core::ffi::c_char,
        markCounter,
    );
    return 1 as boolean;
}
unsafe extern "C" fn comp(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut m: ::core::ffi::c_longlong = 0;
    let mut n: ::core::ffi::c_longlong = 0;
    m = if *(a as *mut ::core::ffi::c_longlong) > 0 as ::core::ffi::c_longlong {
        *(a as *mut ::core::ffi::c_longlong)
    } else {
        -*(a as *mut ::core::ffi::c_longlong)
    };
    n = if *(b as *mut ::core::ffi::c_longlong) > 0 as ::core::ffi::c_longlong {
        *(b as *mut ::core::ffi::c_longlong)
    } else {
        -*(b as *mut ::core::ffi::c_longlong)
    };
    if m > n {
        return 1 as ::core::ffi::c_int
    } else if m < n {
        return -(1 as ::core::ffi::c_int)
    } else {
        return 0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn loadPathBin(
    mut graphfile: *mut ::core::ffi::c_char,
) -> boolean {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_ed: ::core::ffi::c_uint = 0;
    let mut num1: ::core::ffi::c_uint = 0;
    let mut num2: ::core::ffi::c_uint = 0;
    let mut markCounter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut readid: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut seg: ::core::ffi::c_uchar = 0;
    let mut ch: ::core::ffi::c_uchar = 0;
    let mut freadBuf: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.markOnEdge\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = fopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp.is_null() {
        return 0 as boolean;
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        let ref mut fresh13 = *edge_array.offset(i as isize);
        (*fresh13).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        let ref mut fresh14 = (*edge_array.offset(i as isize)).markers;
        *fresh14 = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        fscanf(fp, b"%d\0" as *const u8 as *const ::core::ffi::c_char, &raw mut num1);
        if EdSmallerThanTwin(i) != 0 {
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut num2,
            );
            bal_ed = getTwinEdge(i);
            if num1.wrapping_add(num2) >= 255 as ::core::ffi::c_uint {
                let ref mut fresh15 = *edge_array.offset(i as isize);
                (*fresh15)
                    .set_multi(255 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                let ref mut fresh16 = *edge_array.offset(bal_ed as isize);
                (*fresh16)
                    .set_multi(255 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
            } else {
                let ref mut fresh17 = *edge_array.offset(i as isize);
                (*fresh17)
                    .set_multi(
                        num1.wrapping_add(num2) as ::core::ffi::c_ushort
                            as ::core::ffi::c_ushort,
                    );
                let ref mut fresh18 = *edge_array.offset(bal_ed as isize);
                (*fresh18)
                    .set_multi(
                        num1.wrapping_add(num2) as ::core::ffi::c_ushort
                            as ::core::ffi::c_ushort,
                    );
                markCounter
                    += (2 as ::core::ffi::c_uint).wrapping_mul(num1.wrapping_add(num2))
                        as ::core::ffi::c_longlong;
            }
            i = i.wrapping_add(1);
        } else if (2 as ::core::ffi::c_uint).wrapping_mul(num1)
            >= 255 as ::core::ffi::c_uint
        {
            let ref mut fresh19 = *edge_array.offset(i as isize);
            (*fresh19).set_multi(255 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        } else {
            let ref mut fresh20 = *edge_array.offset(i as isize);
            (*fresh20)
                .set_multi(
                    (2 as ::core::ffi::c_uint).wrapping_mul(num1)
                        as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
                );
            markCounter
                += (2 as ::core::ffi::c_uint).wrapping_mul(num1)
                    as ::core::ffi::c_longlong;
        }
        i = i.wrapping_add(1);
    }
    fclose(fp);
    fprintf(
        __stderrp,
        b"%lld markers overall.\n\0" as *const u8 as *const ::core::ffi::c_char,
        markCounter,
    );
    markersArray = ckalloc(
        (markCounter as ::core::ffi::c_ulonglong)
            .wrapping_mul(
                ::core::mem::size_of::<::core::ffi::c_longlong>()
                    as ::core::ffi::c_ulonglong,
            ),
    ) as *mut ::core::ffi::c_longlong;
    markCounter = 0 as ::core::ffi::c_longlong;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int
            == 255 as ::core::ffi::c_int)
        {
            let ref mut fresh21 = (*edge_array.offset(i as isize)).markers;
            *fresh21 = markersArray.offset(markCounter as isize);
            markCounter
                += (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_longlong;
            let ref mut fresh22 = *edge_array.offset(i as isize);
            (*fresh22).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        }
        i = i.wrapping_add(1);
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.path\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = fopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp.is_null() {
        return 0 as boolean;
    }
    freadBuf = ckalloc(
        ((maxReadLen - overlaplen + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    while fread(
        &raw mut ch as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
        1 as size_t,
        fp,
    ) == 1 as ::core::ffi::c_ulong
    {
        if fread(
            freadBuf as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
            ch as size_t,
            fp,
        ) != ch as ::core::ffi::c_ulong
        {
            break;
        }
        readid += 1;
        seg = 0 as ::core::ffi::c_uchar;
        while (seg as ::core::ffi::c_int) < ch as ::core::ffi::c_int {
            add1marker2edge(*freadBuf.offset(seg as isize), readid);
            seg = seg.wrapping_add(1);
        }
    }
    fclose(fp);
    markCounter = 0 as ::core::ffi::c_longlong;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int
            == 255 as ::core::ffi::c_int)
        {
            markCounter
                += (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_longlong;
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i <= num_ed {
        if (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int
            >= 2 as ::core::ffi::c_int
            && (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int
                != 255 as ::core::ffi::c_int
        {
            qsort(
                (*edge_array.offset(i as isize)).markers as *mut ::core::ffi::c_void,
                (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int as size_t,
                ::core::mem::size_of::<::core::ffi::c_longlong>() as size_t,
                Some(
                    comp
                        as unsafe extern "C" fn(
                            *const ::core::ffi::c_void,
                            *const ::core::ffi::c_void,
                        ) -> ::core::ffi::c_int,
                ),
            );
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%lld markers loaded.\n\0" as *const u8 as *const ::core::ffi::c_char,
        markCounter,
    );
    free(freadBuf as *mut ::core::ffi::c_void);
    return 1 as boolean;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
