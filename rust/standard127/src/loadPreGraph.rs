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
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fscanf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn strtok(
        __str: *mut ::core::ffi::c_char,
        __sep: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn free(_: *mut ::core::ffi::c_void);
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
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
    fn gzopen(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> gzFile;
    fn gzgets(
        file: gzFile,
        buf: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn gzclose(file: gzFile) -> ::core::ffi::c_int;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn getArcBetween(
        from_ed: ::core::ffi::c_uint,
        to_ed: ::core::ffi::c_uint,
    ) -> *mut ARC;
    fn allocateArc(edgeid: ::core::ffi::c_uint) -> *mut ARC;
    fn createArcMemo();
    fn writeChar2tightString(
        nt: ::core::ffi::c_char,
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    );
    fn PrintKmer(fp: *mut FILE, kmer: Kmer);
    fn KmerLarger(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerEqual(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    static mut overlaplen: ::core::ffi::c_int;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut minReadLen: ::core::ffi::c_int;
    static mut maxNameLen: ::core::ffi::c_int;
    static mut arcCounter: ::core::ffi::c_longlong;
    static mut num_ed: ::core::ffi::c_uint;
    static mut num_ed_limit: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut vt_array: *mut VERTEX;
    static mut num_vt: ::core::ffi::c_uint;
    static mut num_kmer_limit: ::core::ffi::c_uint;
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
pub type voidp = *mut ::core::ffi::c_void;
pub type gzFile = voidp;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn cmp_vertex(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut VERTEX = ::core::ptr::null_mut::<VERTEX>();
    let mut B: *mut VERTEX = ::core::ptr::null_mut::<VERTEX>();
    A = a as *mut VERTEX;
    B = b as *mut VERTEX;
    if KmerLarger((*A).kmer, (*B).kmer) != 0 {
        return 1 as ::core::ffi::c_int
    } else if KmerEqual((*A).kmer, (*B).kmer) != 0 {
        return 0 as ::core::ffi::c_int
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub unsafe extern "C" fn loadVertex(mut graphfile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut bal_word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut temp: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut num_kmer: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_char = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.preGraphBasic\0" as *const u8 as *const ::core::ffi::c_char,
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
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'V' as i32 {
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(6 as ::core::ffi::c_int as isize),
                b"%d %c %d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut num_kmer,
                &raw mut ch,
                &raw mut overlaplen,
            );
            fprintf(
                __stderrp,
                b"There are %d kmer(s) in vertex file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                num_kmer,
            );
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == 'E' as i32
        {
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(5 as ::core::ffi::c_int as isize),
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut num_ed,
            );
            fprintf(
                __stderrp,
                b"There are %d edge(s) in edge file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                num_ed,
            );
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == 'M' as i32
        {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"MaxReadLen %d MinReadLen %d MaxNameLen %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut maxReadLen,
                &raw mut minReadLen,
                &raw mut maxNameLen,
            );
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
            == 'B' as i32
        {
            if line[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'V' as i32
            {
                sscanf(
                    &raw mut line as *mut ::core::ffi::c_char,
                    b"Backup VERTEX %d %c %d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut num_kmer,
                    &raw mut ch,
                    &raw mut overlaplen,
                );
                fprintf(
                    __stderrp,
                    b"Backup there are %d kmer(s) in vertex file.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    num_kmer,
                );
            } else if line[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == 'E' as i32
            {
                sscanf(
                    &raw mut line as *mut ::core::ffi::c_char,
                    b"Backup EDGEs %d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut num_ed,
                );
                fprintf(
                    __stderrp,
                    b"Backup there are %d edge(s) in edge file.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    num_ed,
                );
            } else if line[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                == 'M' as i32
            {
                sscanf(
                    &raw mut line as *mut ::core::ffi::c_char,
                    b"Backup MaxReadLen %d MinReadLen %d MaxNameLen %d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut maxReadLen,
                    &raw mut minReadLen,
                    &raw mut maxNameLen,
                );
            }
        }
    }
    fclose(fp);
    vt_array = ckalloc(
        ((4 as ::core::ffi::c_int * num_kmer) as usize)
            .wrapping_mul(::core::mem::size_of::<VERTEX>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut VERTEX;
    num_kmer_limit = (4 as ::core::ffi::c_int * num_kmer) as ::core::ffi::c_uint;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.vertex\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_int;
    while i < num_kmer {
        fscanf(
            fp,
            b"%llx %llx %llx %llx\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut word.high1,
            &raw mut word.low1,
            &raw mut word.high2,
            &raw mut word.low2,
        );
        bal_word = reverseComplement(word, overlaplen);
        if KmerSmaller(word, bal_word) != 0 {
            (*vt_array.offset(i as isize)).kmer = word;
        } else {
            (*vt_array.offset(i as isize)).kmer = bal_word;
        }
        i += 1;
    }
    temp = (*vt_array.offset((num_kmer - 1 as ::core::ffi::c_int) as isize)).kmer;
    qsort(
        vt_array.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX
            as *mut ::core::ffi::c_void,
        num_kmer as size_t,
        ::core::mem::size_of::<VERTEX>() as size_t,
        Some(
            cmp_vertex
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    fprintf(__stderrp, b"Kmers sorted.\n\0" as *const u8 as *const ::core::ffi::c_char);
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
pub unsafe extern "C" fn bisearch(
    mut vts: *mut VERTEX,
    mut num: ::core::ffi::c_int,
    mut target: Kmer,
) -> ::core::ffi::c_int {
    let mut mid: ::core::ffi::c_int = 0;
    let mut low: ::core::ffi::c_int = 0;
    let mut high: ::core::ffi::c_int = 0;
    low = 0 as ::core::ffi::c_int;
    high = num - 1 as ::core::ffi::c_int;
    while low <= high {
        mid = (low + high) / 2 as ::core::ffi::c_int;
        if KmerEqual((*vts.offset(mid as isize)).kmer, target) != 0 {
            break;
        }
        if KmerLarger(target, (*vts.offset(mid as isize)).kmer) != 0 {
            low = mid + 1 as ::core::ffi::c_int;
        } else {
            high = mid - 1 as ::core::ffi::c_int;
        }
    }
    if low <= high { return mid } else { return -(1 as ::core::ffi::c_int) };
}
#[no_mangle]
pub unsafe extern "C" fn kmer2vt(mut kmer: Kmer) -> ::core::ffi::c_int {
    let mut bal_word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut vt_id: ::core::ffi::c_int = 0;
    bal_word = reverseComplement(kmer, overlaplen);
    if KmerSmaller(kmer, bal_word) != 0 {
        vt_id = bisearch(
            vt_array.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vt as ::core::ffi::c_int,
            kmer,
        );
        if vt_id < 0 as ::core::ffi::c_int {
            fprintf(
                __stderrp,
                b"There is no vertex for kmer \0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            PrintKmer(__stderrp, kmer);
            fprintf(__stderrp, b" .\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        return vt_id;
    } else {
        vt_id = bisearch(
            vt_array.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vt as ::core::ffi::c_int,
            bal_word,
        );
        if vt_id >= 0 as ::core::ffi::c_int {
            vt_id = (vt_id as ::core::ffi::c_uint).wrapping_add(num_vt)
                as ::core::ffi::c_int as ::core::ffi::c_int;
        } else {
            fprintf(
                __stderrp,
                b"There is no vertex for kmer \0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            PrintKmer(__stderrp, kmer);
            fprintf(__stderrp, b" .\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        return vt_id;
    };
}
unsafe extern "C" fn buildReverseComplementEdge(mut edgeno: ::core::ffi::c_uint) {
    let mut length: ::core::ffi::c_int = (*edge_array.offset(edgeno as isize)).length;
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sequence: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ch: ::core::ffi::c_char = 0;
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut kmer: Kmer = (*vt_array
        .offset((*edge_array.offset(edgeno as isize)).from_vt as isize))
        .kmer;
    sequence = ckalloc(
        ((overlaplen + length) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    let mut bit1: ::core::ffi::c_int = 0;
    let mut bit2: ::core::ffi::c_int = 0;
    let mut bit3: ::core::ffi::c_int = 0;
    let mut bit4: ::core::ffi::c_int = 0;
    if overlaplen < 32 as ::core::ffi::c_int {
        bit4 = overlaplen;
        bit3 = 0 as ::core::ffi::c_int;
        bit2 = 0 as ::core::ffi::c_int;
        bit1 = 0 as ::core::ffi::c_int;
    }
    if overlaplen >= 32 as ::core::ffi::c_int && overlaplen < 64 as ::core::ffi::c_int {
        bit4 = 32 as ::core::ffi::c_int;
        bit3 = overlaplen - 32 as ::core::ffi::c_int;
        bit2 = 0 as ::core::ffi::c_int;
        bit1 = 0 as ::core::ffi::c_int;
    }
    if overlaplen >= 64 as ::core::ffi::c_int && overlaplen < 96 as ::core::ffi::c_int {
        bit4 = 32 as ::core::ffi::c_int;
        bit3 = 32 as ::core::ffi::c_int;
        bit2 = overlaplen - 64 as ::core::ffi::c_int;
        bit1 = 0 as ::core::ffi::c_int;
    }
    if overlaplen >= 96 as ::core::ffi::c_int && overlaplen < 128 as ::core::ffi::c_int {
        bit4 = 32 as ::core::ffi::c_int;
        bit3 = 32 as ::core::ffi::c_int;
        bit2 = 32 as ::core::ffi::c_int;
        bit1 = overlaplen - 96 as ::core::ffi::c_int;
    }
    i = bit1 - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        ch = (kmer.high1 & 0x3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
        kmer.high1 >>= 2 as ::core::ffi::c_int;
        *sequence.offset(i as isize) = ch;
        i -= 1;
    }
    i = bit2 - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        ch = (kmer.low1 & 0x3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
        kmer.low1 >>= 2 as ::core::ffi::c_int;
        *sequence.offset((i + bit1) as isize) = ch;
        i -= 1;
    }
    i = bit3 - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        ch = (kmer.high2 & 0x3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
        kmer.high2 >>= 2 as ::core::ffi::c_int;
        *sequence.offset((i + bit1 + bit2) as isize) = ch;
        i -= 1;
    }
    i = bit4 - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        ch = (kmer.low2 & 0x3 as ::core::ffi::c_ulonglong) as ::core::ffi::c_char;
        kmer.low2 >>= 2 as ::core::ffi::c_int;
        *sequence.offset((i + bit1 + bit2 + bit3) as isize) = ch;
        i -= 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < length {
        *sequence.offset((i + overlaplen) as isize) = getCharInTightString(
            (*edge_array.offset(edgeno as isize)).seq,
            i,
        );
        i += 1;
    }
    tightSeq = ckalloc(
        ((length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    i = length - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        let fresh17 = index;
        index = index + 1;
        writeChar2tightString(
            (*sequence.offset(i as isize) as ::core::ffi::c_int
                ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char,
            tightSeq,
            fresh17,
        );
        i -= 1;
    }
    (*edge_array.offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize))
        .length = length;
    let ref mut fresh18 = *edge_array
        .offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh18)
        .set_cvg((*edge_array.offset(edgeno as isize)).cvg() as ::core::ffi::c_ushort);
    kmer = (*vt_array.offset((*edge_array.offset(edgeno as isize)).from_vt as isize))
        .kmer;
    (*edge_array.offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize)).to_vt = kmer2vt(
        reverseComplement(kmer, overlaplen),
    ) as ::core::ffi::c_uint;
    kmer = (*vt_array.offset((*edge_array.offset(edgeno as isize)).to_vt as isize)).kmer;
    (*edge_array.offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize))
        .from_vt = kmer2vt(reverseComplement(kmer, overlaplen)) as ::core::ffi::c_uint;
    let ref mut fresh19 = (*edge_array
        .offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize))
        .seq;
    *fresh19 = tightSeq;
    let ref mut fresh20 = *edge_array
        .offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh20).set_bal_edge(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh21 = (*edge_array
        .offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize))
        .rv;
    *fresh21 = ::core::ptr::null_mut::<READINTERVAL>();
    let ref mut fresh22 = (*edge_array
        .offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize))
        .arcs;
    *fresh22 = ::core::ptr::null_mut::<arc>();
    let ref mut fresh23 = *edge_array
        .offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh23).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh24 = *edge_array
        .offset(edgeno.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh24).set_deleted(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    free(sequence as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn loadEdge(mut graphfile: *mut ::core::ffi::c_char) {
    let mut c: ::core::ffi::c_char = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut str: [::core::ffi::c_char; 32] = [0; 32];
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut fp: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut from_kmer: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut to_kmer: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut cvg: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut bal_ed: ::core::ffi::c_int = 0;
    let mut edgeno: ::core::ffi::c_int = 0;
    let mut linelen: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_uint = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.edge.gz\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = gzopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut gzFile;
    num_ed_limit = (1.2f64 * num_ed as ::core::ffi::c_double) as ::core::ffi::c_uint;
    edge_array = ckalloc(
        (num_ed_limit.wrapping_add(3 as ::core::ffi::c_uint) as usize)
            .wrapping_mul(::core::mem::size_of::<EDGE>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut EDGE;
    j = num_ed.wrapping_add(1 as ::core::ffi::c_uint);
    while j <= num_ed_limit {
        let ref mut fresh0 = (*edge_array.offset(j as isize)).seq;
        *fresh0 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        j = j.wrapping_add(1);
    }
    while !gzgets(
            fp as gzFile,
            &raw mut line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        )
        .is_null()
    {
        if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            if index >= 0 as ::core::ffi::c_int {
                edgeno = index + 1 as ::core::ffi::c_int;
                (*edge_array.offset(edgeno as isize)).length = length;
                let ref mut fresh1 = *edge_array.offset(edgeno as isize);
                (*fresh1).set_cvg(cvg as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                (*edge_array.offset(edgeno as isize)).from_vt = kmer2vt(from_kmer)
                    as ::core::ffi::c_uint;
                (*edge_array.offset(edgeno as isize)).to_vt = kmer2vt(to_kmer)
                    as ::core::ffi::c_uint;
                let ref mut fresh2 = (*edge_array.offset(edgeno as isize)).seq;
                *fresh2 = tightSeq;
                let ref mut fresh3 = *edge_array.offset(edgeno as isize);
                (*fresh3)
                    .set_bal_edge(
                        (bal_ed + 1 as ::core::ffi::c_int) as ::core::ffi::c_ushort
                            as ::core::ffi::c_ushort,
                    );
                let ref mut fresh4 = (*edge_array.offset(edgeno as isize)).rv;
                *fresh4 = ::core::ptr::null_mut::<READINTERVAL>();
                let ref mut fresh5 = (*edge_array.offset(edgeno as isize)).arcs;
                *fresh5 = ::core::ptr::null_mut::<arc>();
                let ref mut fresh6 = *edge_array.offset(edgeno as isize);
                (*fresh6).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                let ref mut fresh7 = *edge_array.offset(edgeno as isize);
                (*fresh7)
                    .set_deleted(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                if bal_ed != 0 {
                    buildReverseComplementEdge(edgeno as ::core::ffi::c_uint);
                    index += 1;
                }
            }
            n = 0 as ::core::ffi::c_int;
            index += 1;
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(7 as ::core::ffi::c_int as isize),
                b"%d,%llx %llx %llx %llx,%llx %llx %llx %llx,%s %d,%d\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut length,
                &raw mut from_kmer.high1,
                &raw mut from_kmer.low1,
                &raw mut from_kmer.high2,
                &raw mut from_kmer.low2,
                &raw mut to_kmer.high1,
                &raw mut to_kmer.low1,
                &raw mut to_kmer.high2,
                &raw mut to_kmer.low2,
                &raw mut str as *mut ::core::ffi::c_char,
                &raw mut cvg,
                &raw mut bal_ed,
            );
            tightSeq = ckalloc(
                ((length / 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                    as ::core::ffi::c_ulonglong,
            ) as *mut ::core::ffi::c_char;
        } else {
            linelen = strlen(&raw mut line as *mut ::core::ffi::c_char)
                as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < linelen {
                if line[i as usize] as ::core::ffi::c_int >= 'a' as i32
                    && line[i as usize] as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((line[i as usize] as ::core::ffi::c_int - 'a' as i32
                        + 'A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh8 = n;
                    n = n + 1;
                    writeChar2tightString(c, tightSeq, fresh8);
                } else if line[i as usize] as ::core::ffi::c_int >= 'A' as i32
                    && line[i as usize] as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((line[i as usize] as ::core::ffi::c_int
                        & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_char;
                    let fresh9 = n;
                    n = n + 1;
                    writeChar2tightString(c, tightSeq, fresh9);
                }
                i += 1;
            }
        }
    }
    if index >= 0 as ::core::ffi::c_int {
        edgeno = index + 1 as ::core::ffi::c_int;
        (*edge_array.offset(edgeno as isize)).length = length;
        let ref mut fresh10 = *edge_array.offset(edgeno as isize);
        (*fresh10).set_cvg(cvg as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        (*edge_array.offset(edgeno as isize)).from_vt = kmer2vt(from_kmer)
            as ::core::ffi::c_uint;
        (*edge_array.offset(edgeno as isize)).to_vt = kmer2vt(to_kmer)
            as ::core::ffi::c_uint;
        let ref mut fresh11 = (*edge_array.offset(edgeno as isize)).seq;
        *fresh11 = tightSeq;
        let ref mut fresh12 = *edge_array.offset(edgeno as isize);
        (*fresh12)
            .set_bal_edge(
                (bal_ed + 1 as ::core::ffi::c_int) as ::core::ffi::c_ushort
                    as ::core::ffi::c_ushort,
            );
        if bal_ed != 0 {
            buildReverseComplementEdge(edgeno as ::core::ffi::c_uint);
            index += 1;
        }
    }
    fprintf(
        __stderrp,
        b"%d edge(s) input.\n\0" as *const u8 as *const ::core::ffi::c_char,
        index + 1 as ::core::ffi::c_int,
    );
    gzclose(fp as gzFile);
    createArcMemo();
    loadPreArcs(graphfile);
}
#[no_mangle]
pub unsafe extern "C" fn getTwinEdge(
    mut edgeno: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return edgeno
        .wrapping_add(
            (*edge_array.offset(edgeno as isize)).bal_edge() as ::core::ffi::c_uint,
        )
        .wrapping_sub(1 as ::core::ffi::c_uint);
}
#[no_mangle]
pub unsafe extern "C" fn EdSmallerThanTwin(mut edgeno: ::core::ffi::c_uint) -> boolean {
    return ((*edge_array.offset(edgeno as isize)).bal_edge() as ::core::ffi::c_int
        > 1 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn EdLargerThanTwin(mut edgeno: ::core::ffi::c_uint) -> boolean {
    return (((*edge_array.offset(edgeno as isize)).bal_edge() as ::core::ffi::c_int)
        < 1 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn EdSameAsTwin(mut edgeno: ::core::ffi::c_uint) -> boolean {
    return ((*edge_array.offset(edgeno as isize)).bal_edge() as ::core::ffi::c_int
        == 1 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
}
unsafe extern "C" fn add1Arc(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
    mut weight: ::core::ffi::c_uint,
) {
    if (*edge_array.offset(from_ed as isize)).to_vt
        != (*edge_array.offset(to_ed as isize)).from_vt
    {
        return;
    }
    let mut bal_fe: ::core::ffi::c_uint = getTwinEdge(from_ed);
    let mut bal_te: ::core::ffi::c_uint = getTwinEdge(to_ed);
    if from_ed > num_ed || to_ed > num_ed || bal_fe > num_ed || bal_te > num_ed {
        return;
    }
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut bal_parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    parc = getArcBetween(from_ed, to_ed);
    if !parc.is_null() {
        bal_parc = (*parc).bal_arc as *mut ARC;
        (*parc).multiplicity = (*parc).multiplicity.wrapping_add(weight);
        (*bal_parc).multiplicity = (*bal_parc).multiplicity.wrapping_add(weight);
        return;
    }
    parc = allocateArc(to_ed);
    (*parc).multiplicity = weight;
    (*parc).prev = ::core::ptr::null_mut::<arc>();
    if !(*edge_array.offset(from_ed as isize)).arcs.is_null() {
        let ref mut fresh13 = (*(*edge_array.offset(from_ed as isize)).arcs).prev;
        *fresh13 = parc as *mut arc;
    }
    (*parc).next = (*edge_array.offset(from_ed as isize)).arcs;
    let ref mut fresh14 = (*edge_array.offset(from_ed as isize)).arcs;
    *fresh14 = parc as *mut arc;
    if bal_te == from_ed {
        (*parc).bal_arc = parc as *mut arc;
        (*parc).multiplicity = (*parc).multiplicity.wrapping_add(weight);
        return;
    }
    bal_parc = allocateArc(bal_fe);
    (*bal_parc).multiplicity = weight;
    (*bal_parc).prev = ::core::ptr::null_mut::<arc>();
    if !(*edge_array.offset(bal_te as isize)).arcs.is_null() {
        let ref mut fresh15 = (*(*edge_array.offset(bal_te as isize)).arcs).prev;
        *fresh15 = bal_parc as *mut arc;
    }
    (*bal_parc).next = (*edge_array.offset(bal_te as isize)).arcs;
    let ref mut fresh16 = (*edge_array.offset(bal_te as isize)).arcs;
    *fresh16 = bal_parc as *mut arc;
    (*parc).bal_arc = bal_parc as *mut arc;
    (*bal_parc).bal_arc = parc as *mut arc;
}
unsafe extern "C" fn loadPreArcs(mut graphfile: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 1048576] = [0; 1048576];
    let mut target: ::core::ffi::c_uint = 0;
    let mut weight: ::core::ffi::c_uint = 0;
    let mut from_ed: ::core::ffi::c_uint = 0;
    let mut seg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.preArc\0" as *const u8 as *const ::core::ffi::c_char,
        graphfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    arcCounter = 0 as ::core::ffi::c_longlong;
    while !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 1048576]>()
                as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        seg = strtok(
            &raw mut line as *mut ::core::ffi::c_char,
            b" \0" as *const u8 as *const ::core::ffi::c_char,
        );
        from_ed = atoi(seg) as ::core::ffi::c_uint;
        loop {
            seg = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b" \0" as *const u8 as *const ::core::ffi::c_char,
            );
            if seg.is_null() {
                break;
            }
            target = atoi(seg) as ::core::ffi::c_uint;
            seg = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b" \0" as *const u8 as *const ::core::ffi::c_char,
            );
            if seg.is_null() {
                fprintf(
                    __stderrp,
                    b"Malformed pre-arc record for edge %u.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    from_ed,
                );
                fclose(fp);
                exit(-(1 as ::core::ffi::c_int));
            }
            weight = atoi(seg) as ::core::ffi::c_uint;
            add1Arc(from_ed, target, weight);
        }
    }
    fprintf(
        __stderrp,
        b"%lli pre-arcs loaded.\n\0" as *const u8 as *const ::core::ffi::c_char,
        arcCounter,
    );
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn free_edge_array(
    mut ed_array: *mut EDGE,
    mut ed_num: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 1 as ::core::ffi::c_int;
    while i <= ed_num {
        if !(*ed_array.offset(i as isize)).seq.is_null() {
            free((*ed_array.offset(i as isize)).seq as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
    free(ed_array as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
