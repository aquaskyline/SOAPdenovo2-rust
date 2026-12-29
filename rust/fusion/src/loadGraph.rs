use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[cfg_attr(target_os = "linux", link_name = "stdout")]
    static mut __stdoutp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        _: *mut ::core::ffi::c_char,
        __size: ::core::ffi::c_int,
        _: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fscanf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rewind(_: *mut FILE);
    fn memset(_: *mut ::core::ffi::c_void, _: ::core::ffi::c_int, _: size_t) -> *mut ::core::ffi::c_void;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn free(_: *mut ::core::ffi::c_void);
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
    fn freeStack(astack: *mut STACK);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn writeChar2tightString(
        nt: ::core::ffi::c_char,
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    );
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn isSmallerThanTwin(ctg: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut vt_array: *mut VERTEX;
    static mut num_vt: ::core::ffi::c_uint;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut ctg_short: ::core::ffi::c_uint;
    static mut cvgAvg: ::core::ffi::c_int;
    static mut orig2new: boolean;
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
pub type Kmer = ::core::ffi::c_ulonglong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vertex {
    pub kmer: Kmer,
}
pub type VERTEX = vertex;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct connection {
    pub contigID: ::core::ffi::c_uint,
    pub gapLen: ::core::ffi::c_int,
    pub maxGap: ::core::ffi::c_ushort,
    pub minGap: ::core::ffi::c_uchar,
    #[bitfield(name = "bySmall", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "weakPoint", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    pub bySmall_weakPoint: [u8; 1],
    pub weightNotInherit: ::core::ffi::c_uchar,
    pub weight: ::core::ffi::c_uchar,
    pub maxSingleWeight: ::core::ffi::c_uchar,
    #[bitfield(name = "mask", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "used", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    #[bitfield(name = "weak", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    #[bitfield(name = "deleted", ty = "::core::ffi::c_uchar", bits = "3..=3")]
    #[bitfield(name = "prevInScaf", ty = "::core::ffi::c_uchar", bits = "4..=4")]
    #[bitfield(name = "inherit", ty = "::core::ffi::c_uchar", bits = "5..=5")]
    #[bitfield(name = "checking", ty = "::core::ffi::c_uchar", bits = "6..=6")]
    #[bitfield(name = "singleInScaf", ty = "::core::ffi::c_uchar", bits = "7..=7")]
    pub mask_used_weak_deleted_prevInScaf_inherit_checking_singleInScaf: [u8; 1],
    pub nextInScaf: *mut connection,
    pub next: *mut connection,
    pub nextInLookupTable: *mut connection,
    pub PE: *mut ::core::ffi::c_int,
}
pub type CONNECT = connection;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct prearc {
    pub to_ed: ::core::ffi::c_uint,
    pub multiplicity: ::core::ffi::c_uint,
    pub next: *mut prearc,
}
pub type preARC = prearc;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct contig {
    pub from_vt: ::core::ffi::c_uint,
    pub to_vt: ::core::ffi::c_uint,
    pub length: ::core::ffi::c_uint,
    pub indexInScaf: ::core::ffi::c_ushort,
    pub cvg: ::core::ffi::c_uchar,
    #[bitfield(name = "bal_edge", ty = "::core::ffi::c_uchar", bits = "0..=1")]
    #[bitfield(name = "mask", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    #[bitfield(name = "flag", ty = "::core::ffi::c_uchar", bits = "3..=3")]
    #[bitfield(name = "multi", ty = "::core::ffi::c_uchar", bits = "4..=4")]
    #[bitfield(name = "inSubGraph", ty = "::core::ffi::c_uchar", bits = "5..=5")]
    pub bal_edge_mask_flag_multi_inSubGraph: [u8; 1],
    pub seq: *mut ::core::ffi::c_char,
    pub downwardConnect: *mut CONNECT,
    pub arcs: *mut preARC,
    pub closeReads: *mut STACK,
}
pub type CONTIG = contig;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn loadUpdatedVertex(mut graphfile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut word: Kmer = 0;
    let mut bal_word: Kmer = 0;
    let mut num_kmer: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_char = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.updated.vertex\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if !(line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'V' as i32) {
            continue;
        }
        sscanf(
            (&raw mut line as *mut ::core::ffi::c_char).offset(6 as ::core::ffi::c_int as isize),
            b"%d %c %d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut num_kmer,
            &raw mut ch,
            &raw mut overlaplen,
        );
        printf(
            b"there're %d kmers in vertex file\n\0" as *const u8 as *const ::core::ffi::c_char,
            num_kmer,
        );
        break;
    }
    vt_array = ckalloc(
        ((2 as ::core::ffi::c_int * num_kmer) as usize)
            .wrapping_mul(::core::mem::size_of::<VERTEX>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut VERTEX;
    i = 0 as ::core::ffi::c_int;
    while i < num_kmer {
        fscanf(
            fp,
            b"%llx \0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut word,
        );
        (*vt_array.offset(i as isize)).kmer = word;
        i += 1;
    }
    fclose(fp);
    i = 0 as ::core::ffi::c_int;
    while i < num_kmer {
        bal_word = reverseComplement((*vt_array.offset(i as isize)).kmer, overlaplen);
        (*vt_array.offset((i + num_kmer) as isize)).kmer = bal_word;
        i += 1;
    }
    num_vt = num_kmer as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn cmp_int(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut B: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    A = a as *mut ::core::ffi::c_int;
    B = b as *mut ::core::ffi::c_int;
    if *A > *B {
        return 1 as ::core::ffi::c_int;
    } else if *A == *B {
        return 0 as ::core::ffi::c_int;
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn uniqueLenSearch(
    mut len_array: *mut ::core::ffi::c_uint,
    mut flag_array: *mut ::core::ffi::c_uint,
    mut num: ::core::ffi::c_int,
    mut target: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut mid: ::core::ffi::c_int = 0;
    let mut low: ::core::ffi::c_int = 0;
    let mut high: ::core::ffi::c_int = 0;
    low = 1 as ::core::ffi::c_int;
    high = num;
    while low <= high {
        mid = (low + high) / 2 as ::core::ffi::c_int;
        if *len_array.offset(mid as isize) == target {
            break;
        }
        if target > *len_array.offset(mid as isize) {
            low = mid + 1 as ::core::ffi::c_int;
        } else {
            high = mid - 1 as ::core::ffi::c_int;
        }
    }
    if low > high {
        return -(1 as ::core::ffi::c_int);
    }
    let ref mut fresh14 = *flag_array.offset(mid as isize);
    let fresh15 = *fresh14;
    *fresh14 = (*fresh14).wrapping_add(1);
    return fresh15 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn lengthSearch(
    mut len_array: *mut ::core::ffi::c_uint,
    mut flag_array: *mut ::core::ffi::c_uint,
    mut num: ::core::ffi::c_int,
    mut target: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut mid: ::core::ffi::c_int = 0;
    let mut low: ::core::ffi::c_int = 0;
    let mut high: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    low = 1 as ::core::ffi::c_int;
    high = num;
    while low <= high {
        mid = (low + high) / 2 as ::core::ffi::c_int;
        if *len_array.offset(mid as isize) == target {
            break;
        }
        if target > *len_array.offset(mid as isize) {
            low = mid + 1 as ::core::ffi::c_int;
        } else {
            high = mid - 1 as ::core::ffi::c_int;
        }
    }
    if low > high {
        return -(1 as ::core::ffi::c_int);
    }
    if *flag_array.offset(mid as isize) == 0 {
        i = mid - 1 as ::core::ffi::c_int;
        while i > 0 as ::core::ffi::c_int {
            if *len_array.offset(i as isize) != *len_array.offset(mid as isize)
                || *flag_array.offset(i as isize) != 0
            {
                break;
            }
            i -= 1;
        }
        *flag_array.offset((i + 1 as ::core::ffi::c_int) as isize) = 1 as ::core::ffi::c_uint;
        return i + 1 as ::core::ffi::c_int;
    } else {
        i = mid + 1 as ::core::ffi::c_int;
        while i <= num {
            if *flag_array.offset(i as isize) == 0 {
                break;
            }
            i += 1;
        }
        *flag_array.offset(i as isize) = 1 as ::core::ffi::c_uint;
        return i;
    };
}
#[no_mangle]
pub unsafe extern "C" fn quick_sort_int(
    mut length_array: *mut ::core::ffi::c_uint,
    mut low: ::core::ffi::c_int,
    mut high: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut pivot: Kmer = 0;
    if low < high {
        pivot = *length_array.offset(low as isize) as Kmer;
        i = low;
        j = high;
        while i < j {
            while i < j && *length_array.offset(j as isize) as Kmer >= pivot {
                j -= 1;
            }
            if i < j {
                let fresh16 = i;
                i = i + 1;
                *length_array.offset(fresh16 as isize) = *length_array.offset(j as isize);
            }
            while i < j && *length_array.offset(i as isize) as Kmer <= pivot {
                i += 1;
            }
            if i < j {
                let fresh17 = j;
                j = j - 1;
                *length_array.offset(fresh17 as isize) = *length_array.offset(i as isize);
            }
        }
        *length_array.offset(i as isize) = pivot as ::core::ffi::c_uint;
        quick_sort_int(length_array, low, i - 1 as ::core::ffi::c_int);
        quick_sort_int(length_array, i + 1 as ::core::ffi::c_int, high);
    }
}
#[no_mangle]
pub unsafe extern "C" fn loadUpdatedEdges(mut graphfile: *mut ::core::ffi::c_char) {
    let mut c: ::core::ffi::c_char = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut bal_ed: ::core::ffi::c_int = 0;
    let mut cvg: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut out_fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut from_kmer: ::core::ffi::c_ulonglong = 0;
    let mut to_kmer: ::core::ffi::c_ulonglong = 0;
    let mut num_ctgge: ::core::ffi::c_uint = 0;
    let mut length: ::core::ffi::c_uint = 0;
    let mut index: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut num_kmer: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint = 0;
    let mut newIndex: ::core::ffi::c_uint = 0;
    let mut length_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut flag_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut diff_len: ::core::ffi::c_uint = 0;
    let mut outfile: *mut ::core::ffi::c_char = graphfile;
    let mut cvgSum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    if ctg_short == 0 as ::core::ffi::c_uint {
        ctg_short = (overlaplen + 2 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    }
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.updated.edge\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.newContigIndex\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    out_fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if !(line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'E' as i32) {
            continue;
        }
        sscanf(
            (&raw mut line as *mut ::core::ffi::c_char).offset(5 as ::core::ffi::c_int as isize),
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut num_ctgge,
        );
        break;
    }
    index_array = ckalloc(
        (num_ctgge.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    length_array = ckalloc(
        (num_ctgge.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    flag_array = ckalloc(
        (num_ctgge.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(7 as ::core::ffi::c_int as isize),
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut length,
            );
            index = index.wrapping_add(1);
            *index_array.offset(index as isize) = length;
            i = i.wrapping_add(1);
            *length_array.offset(i as isize) = length;
        }
    }
    num_ctg = index;
    orig2new = 1 as boolean;
    qsort(
        length_array.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_uint
            as *mut ::core::ffi::c_void,
        num_ctg as size_t,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    diff_len = 0 as ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        j = i.wrapping_add(1 as ::core::ffi::c_uint);
        while j <= num_ctg {
            if *length_array.offset(j as isize) != *length_array.offset(i as isize) {
                break;
            }
            j = j.wrapping_add(1);
        }
        diff_len = diff_len.wrapping_add(1);
        *length_array.offset(diff_len as isize) = *length_array.offset(i as isize);
        *flag_array.offset(diff_len as isize) = i;
        i = j.wrapping_sub(1 as ::core::ffi::c_uint);
        i = i.wrapping_add(1);
    }
    contig_array = ckalloc(
        (num_ctg.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<CONTIG>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut CONTIG;
    index = 0 as ::core::ffi::c_uint;
    rewind(fp);
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b">length %u,%d,%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut length,
                &raw mut bal_ed,
                &raw mut cvg,
            );
            newIndex = uniqueLenSearch(
                length_array,
                flag_array,
                diff_len as ::core::ffi::c_int,
                length,
            ) as ::core::ffi::c_uint;
            index = index.wrapping_add(1);
            *index_array.offset(index as isize) = newIndex;
            (*contig_array.offset(newIndex as isize)).length = length;
            let ref mut fresh0 = *contig_array.offset(newIndex as isize);
            (*fresh0).set_bal_edge(
                (bal_ed + 1 as ::core::ffi::c_int) as ::core::ffi::c_uchar as ::core::ffi::c_uchar,
            );
            let ref mut fresh1 = (*contig_array.offset(newIndex as isize)).downwardConnect;
            *fresh1 = ::core::ptr::null_mut::<CONNECT>();
            let ref mut fresh2 = *contig_array.offset(newIndex as isize);
            (*fresh2).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            let ref mut fresh3 = *contig_array.offset(newIndex as isize);
            (*fresh3).set_flag(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            let ref mut fresh4 = (*contig_array.offset(newIndex as isize)).arcs;
            *fresh4 = ::core::ptr::null_mut::<preARC>();
            let ref mut fresh5 = (*contig_array.offset(newIndex as isize)).seq;
            *fresh5 = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let ref mut fresh6 = *contig_array.offset(newIndex as isize);
            (*fresh6).set_multi(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            let ref mut fresh7 = *contig_array.offset(newIndex as isize);
            (*fresh7).set_inSubGraph(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
            (*contig_array.offset(newIndex as isize)).cvg =
                (cvg / 10 as ::core::ffi::c_int) as ::core::ffi::c_uchar;
            if cvg != 0 {
                counter += length as ::core::ffi::c_longlong;
                cvgSum +=
                    (cvg as ::core::ffi::c_uint).wrapping_mul(length) as ::core::ffi::c_longlong;
            }
            fprintf(
                out_fp,
                b"%d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                index,
                newIndex,
                (*contig_array.offset(newIndex as isize)).bal_edge() as ::core::ffi::c_int,
            );
        }
    }
    if counter != 0 {
        cvgAvg = (if cvgSum / counter / 10 as ::core::ffi::c_longlong > 2 as ::core::ffi::c_longlong
        {
            cvgSum / counter / 10 as ::core::ffi::c_longlong
        } else {
            3 as ::core::ffi::c_longlong
        }) as ::core::ffi::c_int;
    }
    let mut bal_i: ::core::ffi::c_int = 0;
    counter = 0 as ::core::ffi::c_longlong;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !((*contig_array.offset(i as isize)).mask() != 0) {
            bal_i = getTwinCtg(i) as ::core::ffi::c_int;
            if (*contig_array.offset(i as isize)).length < ctg_short {
                let ref mut fresh8 = *contig_array.offset(i as isize);
                (*fresh8).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                let ref mut fresh9 = *contig_array.offset(bal_i as isize);
                (*fresh9).set_mask(1 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
                counter += 2 as ::core::ffi::c_longlong;
            }
            if isSmallerThanTwin(i) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    printf(
        b"[%s]Number of contig(s) masked because of shortie: %lld\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"loadUpdatedEdges\0" as *const u8 as *const ::core::ffi::c_char,
        counter,
    );
    loadContig(graphfile);
    fflush(__stdoutp);
    free(length_array as *mut ::core::ffi::c_void);
    free(flag_array as *mut ::core::ffi::c_void);
    fclose(fp);
    fclose(out_fp);
}
unsafe extern "C" fn loadContig(mut graphfile: *mut ::core::ffi::c_char) {
    let mut c: ::core::ffi::c_char = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut length: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut edgeno: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut newIndex: ::core::ffi::c_uint = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.contig\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            if index >= 0 as ::core::ffi::c_int {
                newIndex = *index_array.offset(edgeno as isize);
                let ref mut fresh10 = (*contig_array.offset(newIndex as isize)).seq;
                *fresh10 = tightSeq;
            }
            n = 0 as ::core::ffi::c_int;
            index += 1;
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize),
                b"%d %s %d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut edgeno,
                &raw mut name as *mut ::core::ffi::c_char,
                &raw mut length,
            );
            tightSeq = ckalloc(
                ((length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    as ::core::ffi::c_ulonglong,
            ) as *mut ::core::ffi::c_char;
            memset(tightSeq as *mut ::core::ffi::c_void, 0, (length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t);
        } else {
            let mut tmp_len: ::core::ffi::c_int =
                strlen(&raw mut line as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_uint;
            while i < tmp_len as ::core::ffi::c_uint {
                if line[i as usize] as ::core::ffi::c_int >= 'a' as i32
                    && line[i as usize] as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((line[i as usize] as ::core::ffi::c_int - 'a' as i32 + 'A' as i32
                        & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh11 = n;
                    n = n + 1;
                    writeChar2tightString(c, tightSeq, fresh11);
                } else if line[i as usize] as ::core::ffi::c_int >= 'A' as i32
                    && line[i as usize] as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((line[i as usize] as ::core::ffi::c_int & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh12 = n;
                    n = n + 1;
                    writeChar2tightString(c, tightSeq, fresh12);
                }
                i = i.wrapping_add(1);
            }
        }
    }
    if index >= 0 as ::core::ffi::c_int {
        newIndex = *index_array.offset(edgeno as isize);
        let ref mut fresh13 = (*contig_array.offset(newIndex as isize)).seq;
        *fresh13 = tightSeq;
    }
    printf(
        b"[%s]input %d contigs\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"loadContig\0" as *const u8 as *const ::core::ffi::c_char,
        index + 1 as ::core::ffi::c_int,
    );
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn freeContig_array() {
    if contig_array.is_null() {
        return;
    }
    let mut i: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ctg {
        if !(*contig_array.offset(i as isize)).seq.is_null() {
            free((*contig_array.offset(i as isize)).seq as *mut ::core::ffi::c_void);
        }
        if !(*contig_array.offset(i as isize)).closeReads.is_null() {
            freeStack((*contig_array.offset(i as isize)).closeReads);
        }
        i = i.wrapping_add(1);
    }
    free(contig_array as *mut ::core::ffi::c_void);
    contig_array = ::core::ptr::null_mut::<CONTIG>();
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
