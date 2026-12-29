use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn uniqueLenSearch(
        len_array: *mut ::core::ffi::c_uint,
        flag_array_0: *mut ::core::ffi::c_uint,
        num: ::core::ffi::c_int,
        target: ::core::ffi::c_uint,
    ) -> ::core::ffi::c_int;
    fn printKmerSeq(fp: *mut FILE, kmer: Kmer);
    fn print_kmer(fp: *mut FILE, kmer: Kmer, c: ::core::ffi::c_char);
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn EdSmallerThanTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    fn EdLargerThanTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut num_ed: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut vt_array: *mut VERTEX;
    static mut len_bar: ::core::ffi::c_int;
    static mut index_array: *mut ::core::ffi::c_uint;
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
pub struct kmer {
    pub high1: ::core::ffi::c_ulonglong,
    pub low1: ::core::ffi::c_ulonglong,
    pub high2: ::core::ffi::c_ulonglong,
    pub low2: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vertex {
    pub kmer: Kmer,
}
pub type VERTEX = vertex;
pub type ARC = arc;
static mut kmerSeq: *mut ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>()
    as *mut ::core::ffi::c_char;
static mut flag_array: *mut ::core::ffi::c_uint = ::core::ptr::null::<
    ::core::ffi::c_uint,
>() as *mut ::core::ffi::c_uint;
#[no_mangle]
pub unsafe extern "C" fn output_graph(mut outfile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal_i: ::core::ffi::c_uint = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.edge.gvz\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(fp, b"digraph G{\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(fp, b"\tsize=\"512,512\";\n\0" as *const u8 as *const ::core::ffi::c_char);
    i = num_ed;
    while i > 0 as ::core::ffi::c_uint {
        if !((*edge_array.offset(i as isize)).deleted() != 0) {
            bal_i = getTwinEdge(i);
            fprintf(
                fp,
                b"\tV%d -> V%d[label =\"%d(%d)\"];\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*edge_array.offset(i as isize)).from_vt,
                (*edge_array.offset(i as isize)).to_vt,
                i,
                (*edge_array.offset(i as isize)).length,
            );
        }
        i = i.wrapping_sub(1);
    }
    fprintf(fp, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(fp);
}
unsafe extern "C" fn output_1contig(
    mut id: ::core::ffi::c_int,
    mut edge: *mut EDGE,
    mut fp: *mut FILE,
    mut tip: boolean,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut kmer: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    fprintf(
        fp,
        b">%d length %d cvg_%.1f_tip_%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        id,
        (*edge).length + overlaplen,
        (*edge).cvg() as ::core::ffi::c_double
            / 10 as ::core::ffi::c_int as ::core::ffi::c_double,
        tip as ::core::ffi::c_int,
    );
    kmer = (*vt_array.offset((*edge).from_vt as isize)).kmer;
    printKmerSeq(fp, kmer);
    i = 0 as ::core::ffi::c_int;
    while i < (*edge).length {
        fprintf(
            fp,
            b"%c\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(
                *b"ACTG\0",
            )[getCharInTightString((*edge).seq, i) as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int,
        );
        if (i + overlaplen + 1 as ::core::ffi::c_int) % 100 as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i += 1;
    }
    if ((*edge).length + overlaplen) % 100 as ::core::ffi::c_int
        != 0 as ::core::ffi::c_int
    {
        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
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
        return 1 as ::core::ffi::c_int
    } else if *A == *B {
        return 0 as ::core::ffi::c_int
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub unsafe extern "C" fn cmp_edge(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut EDGE = ::core::ptr::null_mut::<EDGE>();
    let mut B: *mut EDGE = ::core::ptr::null_mut::<EDGE>();
    A = a as *mut EDGE;
    B = b as *mut EDGE;
    if (*A).length > (*B).length {
        return 1 as ::core::ffi::c_int
    } else if (*A).length == (*B).length {
        return 0 as ::core::ffi::c_int
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub unsafe extern "C" fn output_contig(
    mut ed_array: *mut EDGE,
    mut ed_num: ::core::ffi::c_uint,
    mut outfile: *mut ::core::ffi::c_char,
    mut cut_len: ::core::ffi::c_int,
) {
    let mut temp: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_contig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut flag: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut len_c: ::core::ffi::c_int = 0;
    let mut signI: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut diff_len: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut sum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut N90: ::core::ffi::c_longlong = 0;
    let mut N50: ::core::ffi::c_longlong = 0;
    let mut length_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut tip: boolean = 0;
    sprintf(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"%s.contig\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    let mut all_length_arr: *mut ::core::ffi::c_uint = ckalloc(
        (ed_num.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    index_array = ckalloc(
        (ed_num.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    flag_array = ckalloc(
        (ed_num.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i <= ed_num {
        *index_array.offset(i as isize) = (*ed_array.offset(i as isize)).length
            as ::core::ffi::c_uint;
        *all_length_arr.offset(i as isize) = (*ed_array.offset(i as isize)).length
            as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    qsort(
        all_length_arr.offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_uint as *mut ::core::ffi::c_void,
        ed_num as size_t,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= ed_num {
        j = i.wrapping_add(1 as ::core::ffi::c_uint);
        while j <= ed_num {
            if *all_length_arr.offset(i as isize) != *all_length_arr.offset(j as isize) {
                break;
            }
            j = j.wrapping_add(1);
        }
        diff_len = diff_len.wrapping_add(1);
        *all_length_arr.offset(diff_len as isize) = *all_length_arr.offset(i as isize);
        *flag_array.offset(diff_len as isize) = i;
        i = j.wrapping_sub(1 as ::core::ffi::c_uint);
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= ed_num {
        *index_array.offset(i as isize) = uniqueLenSearch(
            all_length_arr,
            flag_array,
            diff_len as ::core::ffi::c_int,
            *index_array.offset(i as isize),
        ) as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= ed_num {
        *flag_array.offset(*index_array.offset(i as isize) as isize) = i;
        i = i.wrapping_add(1);
    }
    free(all_length_arr as *mut ::core::ffi::c_void);
    length_array = ckalloc(
        (ed_num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    kmerSeq = ckalloc(
        (overlaplen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    len_c = 0 as ::core::ffi::c_int;
    count = len_c;
    i = 1 as ::core::ffi::c_uint;
    while i <= ed_num {
        if (*ed_array.offset(i as isize)).length + overlaplen >= len_bar {
            let fresh0 = len_c;
            len_c = len_c + 1;
            *length_array.offset(fresh0 as isize) = ((*ed_array.offset(i as isize))
                .length + overlaplen) as ::core::ffi::c_uint;
        }
        if !((*ed_array.offset(i as isize)).length < 1 as ::core::ffi::c_int
            || (*ed_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0)
        {
            count += 1;
            if EdSmallerThanTwin(i) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    sum = 0 as ::core::ffi::c_longlong;
    signI = len_c - 1 as ::core::ffi::c_int;
    while signI >= 0 as ::core::ffi::c_int {
        sum += *length_array.offset(signI as isize) as ::core::ffi::c_longlong;
        signI -= 1;
    }
    qsort(
        length_array as *mut ::core::ffi::c_void,
        len_c as size_t,
        ::core::mem::size_of::<::core::ffi::c_uint>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    if len_c > 0 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"\nThere are %d contig(s) longer than %d, sum up %lld bp, with average length %lld.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            len_c,
            len_bar,
            sum,
            sum / len_c as ::core::ffi::c_longlong,
        );
        fprintf(
            __stderrp,
            b"The longest length is %d bp, \0" as *const u8
                as *const ::core::ffi::c_char,
            *length_array.offset((len_c - 1 as ::core::ffi::c_int) as isize),
        );
    } else {
        fprintf(
            __stderrp,
            b"No contig was constructed!\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    N50 = (sum as ::core::ffi::c_double * 0.5f64) as ::core::ffi::c_longlong;
    N90 = (sum as ::core::ffi::c_double * 0.9f64) as ::core::ffi::c_longlong;
    flag = 0 as ::core::ffi::c_int;
    sum = flag as ::core::ffi::c_longlong;
    signI = len_c - 1 as ::core::ffi::c_int;
    while signI >= 0 as ::core::ffi::c_int {
        sum += *length_array.offset(signI as isize) as ::core::ffi::c_longlong;
        if flag == 0 && sum >= N50 {
            fprintf(
                __stderrp,
                b"contig N50 is %d bp,\0" as *const u8 as *const ::core::ffi::c_char,
                *length_array.offset(signI as isize),
            );
            flag = 1 as ::core::ffi::c_int;
        }
        if sum >= N90 {
            fprintf(
                __stderrp,
                b"contig N90 is %d bp.\n\0" as *const u8 as *const ::core::ffi::c_char,
                *length_array.offset(signI as isize),
            );
            break;
        } else {
            signI -= 1;
        }
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= ed_num {
        j = *flag_array.offset(i as isize);
        if !((*ed_array.offset(j as isize)).deleted() as ::core::ffi::c_int != 0
            || (*ed_array.offset(j as isize)).length < 1 as ::core::ffi::c_int)
        {
            if !(*ed_array.offset(j as isize)).arcs.is_null()
                && !(*ed_array.offset(getTwinEdge(j) as isize)).arcs.is_null()
            {
                tip = 0 as boolean;
            } else {
                tip = 1 as boolean;
            }
            output_1contig(
                i as ::core::ffi::c_int,
                ed_array.offset(j as isize) as *mut EDGE,
                fp,
                tip,
            );
            if EdSmallerThanTwin(j) != 0 {
                i = i.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    fclose(fp);
    free(kmerSeq as *mut ::core::ffi::c_void);
    free(length_array as *mut ::core::ffi::c_void);
    fprintf(
        __stderrp,
        b"%d contig(s) longer than %d output.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count,
        cut_len,
    );
    sprintf(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"%s.ContigIndex\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp_contig = ckopen(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fp_contig,
        b"Edge_num %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        ed_num,
        count,
    );
    fprintf(
        fp_contig,
        b"index\tlength\treverseComplement\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        j = *flag_array.offset(i as isize);
        fprintf(
            fp_contig,
            b"%d\t%d\t\0" as *const u8 as *const ::core::ffi::c_char,
            i,
            (*edge_array.offset(j as isize)).length + overlaplen,
        );
        if EdSmallerThanTwin(j) != 0 {
            fprintf(fp_contig, b"1\n\0" as *const u8 as *const ::core::ffi::c_char);
            i = i.wrapping_add(1);
        } else if EdLargerThanTwin(j) != 0 {
            fprintf(fp_contig, b"-1\n\0" as *const u8 as *const ::core::ffi::c_char);
        } else {
            fprintf(fp_contig, b"0\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
    fclose(fp_contig);
}
#[no_mangle]
pub unsafe extern "C" fn output_updated_edges(mut outfile: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut validCounter: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut edge: *mut EDGE = ::core::ptr::null_mut::<EDGE>();
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.updated.edge\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        validCounter = validCounter.wrapping_add(1);
        i = i.wrapping_add(1);
    }
    fprintf(
        fp,
        b"EDGEs %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        validCounter,
    );
    validCounter = 0 as ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        j = *flag_array.offset(i as isize);
        edge = edge_array.offset(j as isize) as *mut EDGE;
        if (*edge).length != 0 as ::core::ffi::c_int {
            fprintf(
                fp,
                b">length %d,\0" as *const u8 as *const ::core::ffi::c_char,
                (*edge).length + overlaplen,
            );
        } else {
            fprintf(
                fp,
                b">length %d,\0" as *const u8 as *const ::core::ffi::c_char,
                (*edge).length,
            );
        }
        if EdSmallerThanTwin(j) != 0 {
            fprintf(fp, b"1,\0" as *const u8 as *const ::core::ffi::c_char);
        } else if EdLargerThanTwin(j) != 0 {
            fprintf(fp, b"-1,\0" as *const u8 as *const ::core::ffi::c_char);
        } else {
            fprintf(fp, b"0,\0" as *const u8 as *const ::core::ffi::c_char);
        }
        fprintf(
            fp,
            b"%d,\0" as *const u8 as *const ::core::ffi::c_char,
            (*edge).cvg() as ::core::ffi::c_int,
        );
        print_kmer(
            fp,
            (*vt_array.offset((*edge).from_vt as isize)).kmer,
            ',' as i32 as ::core::ffi::c_char,
        );
        print_kmer(
            fp,
            (*vt_array.offset((*edge).to_vt as isize)).kmer,
            ',' as i32 as ::core::ffi::c_char,
        );
        fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        i = i.wrapping_add(1);
    }
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn output_heavyArcs(mut outfile: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut outfp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.Arc\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    outfp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        parc = (*edge_array.offset(*flag_array.offset(i as isize) as isize)).arcs
            as *mut ARC;
        if !parc.is_null() {
            j = 0 as ::core::ffi::c_uint;
            fprintf(outfp, b"%u\0" as *const u8 as *const ::core::ffi::c_char, i);
            while !parc.is_null() {
                fprintf(
                    outfp,
                    b" %u %u\0" as *const u8 as *const ::core::ffi::c_char,
                    *index_array.offset((*parc).to_ed as isize),
                    (*parc).multiplicity,
                );
                j = j.wrapping_add(1);
                if j.wrapping_rem(10 as ::core::ffi::c_uint) == 0 as ::core::ffi::c_uint
                {
                    fprintf(
                        outfp,
                        b"\n%u\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                    );
                }
                parc = (*parc).next as *mut ARC;
            }
            fprintf(outfp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i = i.wrapping_add(1);
    }
    fclose(outfp);
    free(index_array as *mut ::core::ffi::c_void);
    free(flag_array as *mut ::core::ffi::c_void);
}
