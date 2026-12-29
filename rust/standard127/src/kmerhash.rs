extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sqrt(_: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__count: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn abort() -> !;
    fn KmerEqual(kmer1: Kmer, kmer2: Kmer) -> boolean;
    static mut initKmerSetSize: ::core::ffi::c_int;
}
pub type __uint128_t = u128;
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
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
pub type byte8 = ::core::ffi::c_longlong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer {
    pub high1: ::core::ffi::c_ulonglong,
    pub low1: ::core::ffi::c_ulonglong,
    pub high2: ::core::ffi::c_ulonglong,
    pub low2: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct edgeID {
    pub edge: ::core::ffi::c_uint,
    pub flag: ::core::ffi::c_char,
    pub next: *mut edgeID,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer_st2 {
    pub seq: Kmer,
    pub l_links: ubyte4,
    pub r_links: ubyte4,
    pub count: ::core::ffi::c_int,
    pub edgeId: *mut edgeID,
}
pub type kmer_t2 = kmer_st2;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmerSet_st2 {
    pub array: *mut kmer_t2,
    pub flags: *mut ubyte4,
    pub size: ubyte8,
    pub count: ubyte8,
    pub max: ubyte8,
    pub load_factor: ::core::ffi::c_double,
    pub iter_ptr: ubyte8,
}
pub type KmerSet2 = kmerSet_st2;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
static mut empty_kmer2: kmer_t2 = kmer_st2 {
    seq: kmer {
        high1: 0 as ::core::ffi::c_ulonglong,
        low1: 0 as ::core::ffi::c_ulonglong,
        high2: 0 as ::core::ffi::c_ulonglong,
        low2: 0 as ::core::ffi::c_ulonglong,
    },
    l_links: 0 as ubyte4,
    r_links: 0 as ubyte4,
    count: 0 as ::core::ffi::c_int,
    edgeId: ::core::ptr::null::<edgeID>() as *mut edgeID,
};
#[inline]
unsafe extern "C" fn modular(mut set: *mut KmerSet2, mut seq: Kmer) -> ubyte8 {
    let mut temp: ubyte8 = 0;
    temp = (seq.high1.wrapping_rem((*set).size as ::core::ffi::c_ulonglong)
        << 32 as ::core::ffi::c_int
        | seq.low1 >> 32 as ::core::ffi::c_int & 0xffffffff as ::core::ffi::c_ulonglong)
        as ubyte8;
    temp = ((temp as ::core::ffi::c_ulonglong)
        .wrapping_rem((*set).size as ::core::ffi::c_ulonglong)
        << 32 as ::core::ffi::c_int | seq.low1 & 0xffffffff as ::core::ffi::c_ulonglong)
        as ubyte8;
    temp = ((temp as ::core::ffi::c_ulonglong)
        .wrapping_rem((*set).size as ::core::ffi::c_ulonglong)
        << 32 as ::core::ffi::c_int
        | seq.high2 >> 32 as ::core::ffi::c_int & 0xffffffff as ::core::ffi::c_ulonglong)
        as ubyte8;
    temp = ((temp as ::core::ffi::c_ulonglong)
        .wrapping_rem((*set).size as ::core::ffi::c_ulonglong)
        << 32 as ::core::ffi::c_int | seq.high2 & 0xffffffff as ::core::ffi::c_ulonglong)
        as ubyte8;
    temp = ((temp as ::core::ffi::c_ulonglong)
        .wrapping_rem((*set).size as ::core::ffi::c_ulonglong)
        << 32 as ::core::ffi::c_int
        | seq.low2 >> 32 as ::core::ffi::c_int & 0xffffffff as ::core::ffi::c_ulonglong)
        as ubyte8;
    temp = ((temp as ::core::ffi::c_ulonglong)
        .wrapping_rem((*set).size as ::core::ffi::c_ulonglong)
        << 32 as ::core::ffi::c_int | seq.low2 & 0xffffffff as ::core::ffi::c_ulonglong)
        as ubyte8;
    temp = temp.wrapping_rem((*set).size);
    return temp;
}
#[no_mangle]
pub unsafe extern "C" fn update_kmer2(
    mut mer: *mut kmer_t2,
    mut id: ::core::ffi::c_int,
    mut flag: ::core::ffi::c_char,
) {
    let mut edgeid: *mut edgeID = ::core::ptr::null_mut::<edgeID>();
    edgeid = malloc(::core::mem::size_of::<edgeID>() as size_t) as *mut edgeID;
    (*edgeid).edge = id as ::core::ffi::c_uint;
    (*edgeid).flag = flag;
    (*edgeid).next = ::core::ptr::null_mut::<edgeID>();
    if !(*mer).edgeId.is_null() {
        (*edgeid).next = (*mer).edgeId;
    }
    (*mer).edgeId = edgeid;
    (*mer).count += 1;
}
#[no_mangle]
pub unsafe extern "C" fn set_new_kmer2(
    mut mer: *mut kmer_t2,
    mut seq: Kmer,
    mut id: ::core::ffi::c_int,
    mut flag: ::core::ffi::c_char,
) {
    *mer = empty_kmer2;
    (*mer).seq = seq;
    update_kmer2(mer, id, flag);
}
#[inline]
unsafe extern "C" fn is_prime_kh(mut num: ubyte8) -> ::core::ffi::c_int {
    let mut i: ubyte8 = 0;
    let mut max: ubyte8 = 0;
    if num < 4 as ubyte8 {
        return 1 as ::core::ffi::c_int;
    }
    if num.wrapping_rem(2 as ubyte8) == 0 as ubyte8 {
        return 0 as ::core::ffi::c_int;
    }
    max = sqrt(num as ::core::ffi::c_float as ::core::ffi::c_double) as ubyte8;
    i = 3 as ubyte8;
    while i < max {
        if num.wrapping_rem(i) == 0 as ubyte8 {
            return 0 as ::core::ffi::c_int;
        }
        i = i.wrapping_add(2 as ubyte8);
    }
    return 1 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn find_next_prime_kh(mut num: ubyte8) -> ubyte8 {
    if num.wrapping_rem(2 as ubyte8) == 0 as ubyte8 {
        num = num.wrapping_add(1);
    }
    loop {
        if is_prime_kh(num) != 0 {
            return num;
        }
        num = num.wrapping_add(2 as ubyte8);
    };
}
#[no_mangle]
pub unsafe extern "C" fn init_kmerset2(
    mut init_size: ubyte8,
    mut load_factor: ::core::ffi::c_float,
) -> *mut KmerSet2 {
    let mut set: *mut KmerSet2 = ::core::ptr::null_mut::<KmerSet2>();
    if init_size < 3 as ubyte8 {
        init_size = 3 as ubyte8;
    } else {
        init_size = find_next_prime_kh(init_size);
    }
    set = malloc(::core::mem::size_of::<KmerSet2>() as size_t) as *mut KmerSet2;
    (*set).size = init_size;
    (*set).count = 0 as ubyte8;
    (*set).max = ((*set).size as ::core::ffi::c_float * load_factor) as ubyte8;
    if load_factor <= 0 as ::core::ffi::c_int as ::core::ffi::c_float {
        load_factor = 0.25f32;
    } else if load_factor >= 1 as ::core::ffi::c_int as ::core::ffi::c_float {
        load_factor = 0.75f32;
    }
    (*set).load_factor = load_factor as ::core::ffi::c_double;
    (*set).iter_ptr = 0 as ubyte8;
    (*set).array = calloc(
        (*set).size as size_t,
        ::core::mem::size_of::<kmer_t2>() as size_t,
    ) as *mut kmer_t2;
    (*set).flags = malloc(
        (*set)
            .size
            .wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    ) as *mut ubyte4;
    memset(
        (*set).flags as *mut ::core::ffi::c_void,
        0x55 as ::core::ffi::c_int,
        (*set)
            .size
            .wrapping_add(15 as ubyte8)
            .wrapping_div(16 as ubyte8)
            .wrapping_mul(4 as ubyte8) as size_t,
    );
    return set;
}
#[no_mangle]
pub unsafe extern "C" fn search_kmerset2(
    mut set: *mut KmerSet2,
    mut seq: Kmer,
    mut rs: *mut *mut kmer_t2,
) -> ::core::ffi::c_int {
    let mut hc: ubyte8 = 0;
    hc = modular(set, seq);
    loop {
        if *(*set).flags.offset((hc >> 4 as ::core::ffi::c_int) as isize)
            >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int) & 0x1 as ubyte4 != 0
        {
            return 0 as ::core::ffi::c_int
        } else if KmerEqual((*(*set).array.offset(hc as isize)).seq, seq) != 0 {
            *rs = (*set).array.offset(hc as isize);
            return 1 as ::core::ffi::c_int;
        }
        hc = hc.wrapping_add(1);
        if hc == (*set).size {
            hc = 0 as ubyte8;
        }
    };
}
#[inline]
unsafe extern "C" fn encap_kmerset2(mut set: *mut KmerSet2, mut num: ubyte8) {
    let mut flags: *mut ubyte4 = ::core::ptr::null_mut::<ubyte4>();
    let mut f: *mut ubyte4 = ::core::ptr::null_mut::<ubyte4>();
    let mut i: ubyte8 = 0;
    let mut n: ubyte8 = 0;
    let mut size: ubyte8 = 0;
    let mut hc: ubyte8 = 0;
    let mut key: kmer_t2 = kmer_st2 {
        seq: kmer {
            high1: 0,
            low1: 0,
            high2: 0,
            low2: 0,
        },
        l_links: 0,
        r_links: 0,
        count: 0,
        edgeId: ::core::ptr::null_mut::<edgeID>(),
    };
    let mut tmp: kmer_t2 = kmer_st2 {
        seq: kmer {
            high1: 0,
            low1: 0,
            high2: 0,
            low2: 0,
        },
        l_links: 0,
        r_links: 0,
        count: 0,
        edgeId: ::core::ptr::null_mut::<edgeID>(),
    };
    if (*set).count.wrapping_add(num) <= (*set).max {
        return;
    }
    if initKmerSetSize != 0 as ::core::ffi::c_int {
        if (*set).load_factor < 0.88f64 {
            (*set).load_factor = 0.88f64;
            (*set).max = ((*set).size as ::core::ffi::c_double * (*set).load_factor)
                as ubyte8;
            return;
        } else {
            fprintf(
                __stderrp,
                b"-- Static memory pool exploded, please define a larger value. --\nloadFactor\t%f\nsize\t%llu\ncnt\t%llu\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                (*set).load_factor,
                (*set).size,
                (*set).count,
            );
            abort();
        }
    }
    n = (*set).size;
    loop {
        if n < 0xfffffff as ubyte8 {
            n <<= 1 as ::core::ffi::c_int;
        } else {
            n = n.wrapping_add(0xffffff as ubyte8);
        }
        n = find_next_prime_kh(n);
        if !(n as ::core::ffi::c_double * (*set).load_factor
            < (*set).count.wrapping_add(num) as ::core::ffi::c_double)
        {
            break;
        }
    }
    (*set).array = realloc(
        (*set).array as *mut ::core::ffi::c_void,
        n.wrapping_mul(::core::mem::size_of::<kmer_t2>() as ubyte8) as size_t,
    ) as *mut kmer_t2;
    if (*set).array.is_null() {
        fprintf(
            __stderrp,
            b"-- Out of memory --\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        abort();
    }
    flags = malloc(
        n.wrapping_add(15 as ubyte8).wrapping_div(16 as ubyte8).wrapping_mul(4 as ubyte8)
            as size_t,
    ) as *mut ubyte4;
    memset(
        flags as *mut ::core::ffi::c_void,
        0x55 as ::core::ffi::c_int,
        n.wrapping_add(15 as ubyte8).wrapping_div(16 as ubyte8).wrapping_mul(4 as ubyte8)
            as size_t,
    );
    size = (*set).size;
    (*set).size = n;
    (*set).max = (n as ::core::ffi::c_double * (*set).load_factor) as ubyte8;
    f = (*set).flags;
    (*set).flags = flags;
    flags = f;
    let mut temp: __uint128_t = 0;
    i = 0 as ubyte8;
    while i < size {
        if !(*flags.offset((i >> 4 as ::core::ffi::c_int) as isize)
            >> ((i & 0xf as ubyte8) << 1 as ::core::ffi::c_int) & 0x3 as ubyte4 != 0)
        {
            key = *(*set).array.offset(i as isize);
            let ref mut fresh1 = *flags.offset((i >> 4 as ::core::ffi::c_int) as isize);
            *fresh1
                |= (0x2 as ::core::ffi::c_uint)
                    << ((i & 0xf as ubyte8) << 1 as ::core::ffi::c_int);
            loop {
                hc = modular(set, key.seq);
                hc = modular(set, key.seq);
                while *(*set).flags.offset((hc >> 4 as ::core::ffi::c_int) as isize)
                    >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int) & 0x1 as ubyte4
                    == 0
                {
                    hc = hc.wrapping_add(1);
                    if hc == (*set).size {
                        hc = 0 as ubyte8;
                    }
                }
                let ref mut fresh2 = *(*set)
                    .flags
                    .offset((hc >> 4 as ::core::ffi::c_int) as isize);
                *fresh2
                    &= !((0x1 as ::core::ffi::c_uint)
                        << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int));
                if hc < size
                    && *flags.offset((hc >> 4 as ::core::ffi::c_int) as isize)
                        >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                        & 0x3 as ubyte4 == 0
                {
                    tmp = key;
                    key = *(*set).array.offset(hc as isize);
                    *(*set).array.offset(hc as isize) = tmp;
                    let ref mut fresh3 = *flags
                        .offset((hc >> 4 as ::core::ffi::c_int) as isize);
                    *fresh3
                        |= (0x2 as ::core::ffi::c_uint)
                            << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int);
                } else {
                    *(*set).array.offset(hc as isize) = key;
                    break;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    free(flags as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn put_kmerset2(
    mut set: *mut KmerSet2,
    mut seq: Kmer,
    mut id: ::core::ffi::c_int,
    mut flag: ::core::ffi::c_char,
    mut kmer_p: *mut *mut kmer_t2,
) -> ::core::ffi::c_int {
    let mut hc: ubyte8 = 0;
    if (*set).count.wrapping_add(1 as ubyte8) > (*set).max {
        encap_kmerset2(set, 1 as ubyte8);
    }
    hc = modular(set, seq);
    loop {
        if *(*set).flags.offset((hc >> 4 as ::core::ffi::c_int) as isize)
            >> ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int) & 0x1 as ubyte4 != 0
        {
            let ref mut fresh0 = *(*set)
                .flags
                .offset((hc >> 4 as ::core::ffi::c_int) as isize);
            *fresh0
                &= !((0x1 as ::core::ffi::c_uint)
                    << ((hc & 0xf as ubyte8) << 1 as ::core::ffi::c_int));
            set_new_kmer2((*set).array.offset(hc as isize), seq, id, flag);
            (*set).count = (*set).count.wrapping_add(1);
            *kmer_p = (*set).array.offset(hc as isize);
            return 0 as ::core::ffi::c_int;
        } else if KmerEqual((*(*set).array.offset(hc as isize)).seq, seq) != 0 {
            update_kmer2((*set).array.offset(hc as isize), id, flag);
            *kmer_p = (*set).array.offset(hc as isize);
            return 1 as ::core::ffi::c_int;
        }
        hc = hc.wrapping_add(1);
        if hc == (*set).size {
            hc = 0 as ubyte8;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn count_kmerset2(mut set: *mut KmerSet2) -> byte8 {
    return (*set).count as byte8;
}
#[no_mangle]
pub unsafe extern "C" fn free_kmerset2(mut set: *mut KmerSet2) {
    let mut i: ::core::ffi::c_int = 0;
    let mut temp: *mut edgeID = ::core::ptr::null_mut::<edgeID>();
    let mut temp_next: *mut edgeID = ::core::ptr::null_mut::<edgeID>();
    let mut node: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    (*set).iter_ptr = 0 as ubyte8;
    while (*set).iter_ptr < (*set).size {
        if *(*set).flags.offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
            >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4 == 0
        {
            node = (*set).array.offset((*set).iter_ptr as isize);
            if !node.is_null() {
                temp = (*node).edgeId;
                while !temp.is_null() {
                    temp_next = (*temp).next;
                    free(temp as *mut ::core::ffi::c_void);
                    temp = temp_next;
                }
            }
        }
        (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
    }
    free((*set).array as *mut ::core::ffi::c_void);
    (*set).array = ::core::ptr::null_mut::<kmer_t2>();
    free((*set).flags as *mut ::core::ffi::c_void);
    (*set).flags = ::core::ptr::null_mut::<ubyte4>();
    free(set as *mut ::core::ffi::c_void);
    set = ::core::ptr::null_mut::<KmerSet2>();
}
#[no_mangle]
pub unsafe extern "C" fn free_Sets2(
    mut sets: *mut *mut KmerSet2,
    mut num: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < num {
        free_kmerset2(*sets.offset(i as isize));
        let ref mut fresh4 = *sets.offset(i as isize);
        *fresh4 = ::core::ptr::null_mut::<KmerSet2>();
        i += 1;
    }
    free(sets as *mut ::core::ffi::c_void);
    sets = ::core::ptr::null_mut::<*mut KmerSet2>();
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
