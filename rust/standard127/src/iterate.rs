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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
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
    fn time(_: *mut time_t) -> time_t;
    fn init_kmerset2(init_size: ubyte8, load_factor: ::core::ffi::c_float) -> *mut KmerSet2;
    fn search_kmerset2(set: *mut KmerSet2, seq: Kmer, rs: *mut *mut kmer_t2) -> ::core::ffi::c_int;
    fn put_kmerset2(
        set: *mut KmerSet2,
        seq: Kmer,
        id: ::core::ffi::c_int,
        flag: ::core::ffi::c_char,
        kmer_p: *mut *mut kmer_t2,
    ) -> ::core::ffi::c_int;
    fn count_kmerset2(set: *mut KmerSet2) -> byte8;
    fn free_kmerset2(set: *mut KmerSet2);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckrealloc(
        p: *mut ::core::ffi::c_void,
        new_size: size_t,
        old_size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn cmp_int(a: *const ::core::ffi::c_void, b: *const ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn cmp_vertex(
        a: *const ::core::ffi::c_void,
        b: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn getArcBetween(from_ed: ::core::ffi::c_uint, to_ed: ::core::ffi::c_uint) -> *mut ARC;
    fn allocateArc(edgeid: ::core::ffi::c_uint) -> *mut ARC;
    fn deleteArc(arc_list: *mut ARC, arc: *mut ARC) -> *mut ARC;
    fn compactEdgeArray();
    fn writeChar2tightString(
        nt: ::core::ffi::c_char,
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    );
    fn destroyEdge2(edgeid: ::core::ffi::c_uint);
    fn Read2edge2(
        libfile: *mut ::core::ffi::c_char,
        graph: *mut ::core::ffi::c_char,
        lastTime: ::core::ffi::c_int,
        maxk: ::core::ffi::c_int,
    );
    fn Read2edge(
        libfile: *mut ::core::ffi::c_char,
        graph: *mut ::core::ffi::c_char,
        maxk: ::core::ffi::c_int,
    );
    fn removeDeadArcs2();
    fn arcCount2(edgeid: ::core::ffi::c_uint, num: *mut ::core::ffi::c_uint) -> *mut ARC;
    fn copyEdge(source: ::core::ffi::c_uint, target: ::core::ffi::c_uint);
    fn removeWeakEdges2(
        lenCutoff: ::core::ffi::c_int,
        multiCutoff: ::core::ffi::c_uint,
        mink: ::core::ffi::c_int,
    );
    fn removeLowCovEdges2(
        lenCutoff: ::core::ffi::c_int,
        covCutoff: ::core::ffi::c_ushort,
        mink: ::core::ffi::c_int,
        last: boolean,
    );
    fn cutTipsInGraph2(cutLen: ::core::ffi::c_int, strict: boolean, last: boolean);
    fn createFilter(overlaplen_0: ::core::ffi::c_int) -> Kmer;
    fn printKmerSeq(fp: *mut FILE, kmer: Kmer);
    fn KmerLarger(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerEqual(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerAnd(kmer1: Kmer, kmer2: Kmer) -> Kmer;
    fn KmerLeftBitMoveBy2(word: Kmer) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn prevKmer(next: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn KmerRightBitMove(word: Kmer, dis: ::core::ffi::c_int) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn hash_kmer(kmer: Kmer) -> ubyte8;
    fn bisearch(vts: *mut VERTEX, num: ::core::ffi::c_int, target: Kmer) -> ::core::ffi::c_int;
    fn lastCharInKmer(kmer: Kmer) -> ::core::ffi::c_char;
    fn getTwinEdge(edgeno: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn EdSmallerThanTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    fn EdSameAsTwin(edgeno: ::core::ffi::c_uint) -> boolean;
    static mut overlaplen: ::core::ffi::c_int;
    static mut WORDFILTER: Kmer;
    static mut deLowEdge: boolean;
    static mut num_ed: ::core::ffi::c_uint;
    static mut num_ed_limit: ::core::ffi::c_uint;
    static mut edge_array: *mut EDGE;
    static mut vt_array: *mut VERTEX;
    static mut num_vt: ::core::ffi::c_uint;
    static mut len_bar: ::core::ffi::c_int;
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut num_vtnew: ::core::ffi::c_uint;
    static mut kmer_cnew: ::core::ffi::c_uint;
    static step: ::core::ffi::c_int;
    static mut edge_id: *mut ::core::ffi::c_uint;
    static mut vt_arraynew: *mut VERTEX;
    static mut KmerSetsNew: *mut KmerSet2;
    static mut nowstep2: ::core::ffi::c_int;
    static mut num_ed_temp: ::core::ffi::c_uint;
    static mut num_kmer_limit: ::core::ffi::c_uint;
}
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
pub type __darwin_time_t = ::core::ffi::c_long;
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
pub type time_t = __darwin_time_t;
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
pub struct edge_sub {
    pub from_vt: ::core::ffi::c_uint,
    pub to_vt: ::core::ffi::c_uint,
    pub length: ::core::ffi::c_int,
    pub seq: *mut ::core::ffi::c_char,
}
pub type EDGE_SUB = edge_sub;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vertex {
    pub kmer: Kmer,
}
pub type VERTEX = vertex;
pub type ARC = arc;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct edgeID {
    pub edge: ::core::ffi::c_uint,
    pub flag: ::core::ffi::c_char,
    pub next: *mut edgeID,
}
pub type EDGEID = edgeID;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut kmerBuffer: *mut Kmer = ::core::ptr::null::<Kmer>() as *mut Kmer;
static mut hashBanBuffer: *mut ubyte8 = ::core::ptr::null::<ubyte8>() as *mut ubyte8;
static mut flagBuffer: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut foundcount: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
#[no_mangle]
pub static mut notfoundcount: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
#[no_mangle]
pub static mut newfoundcount: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
#[no_mangle]
pub static mut newnotfoundcount: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
#[no_mangle]
pub static mut edgeaddnumber: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
#[no_mangle]
pub static mut arcBuffer: *mut *mut ::core::ffi::c_uint =
    ::core::ptr::null::<*mut ::core::ffi::c_uint>() as *mut *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut arcBufferCount: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub static mut delarcBuffer: *mut *mut ::core::ffi::c_uint =
    ::core::ptr::null::<*mut ::core::ffi::c_uint>() as *mut *mut ::core::ffi::c_uint;
#[no_mangle]
pub static mut delarcBufferCount: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub unsafe extern "C" fn freshpreGraphBasic(
    mut iterate: boolean,
    mut maxk: ::core::ffi::c_int,
    mut graph: *mut ::core::ffi::c_char,
) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut line: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut num_kmer: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_char = 0;
    let mut min: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut max: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut numed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut maxreadlen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut minreadlen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut maxnamelen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.preGraphBasic\0" as *const u8 as *const ::core::ffi::c_char,
        graph,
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
                &raw mut min,
            );
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'E' as i32 {
            sscanf(
                (&raw mut line as *mut ::core::ffi::c_char)
                    .offset(5 as ::core::ffi::c_int as isize),
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut numed,
            );
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'M' as i32 {
            sscanf(
                &raw mut line as *mut ::core::ffi::c_char,
                b"MaxReadLen %d MinReadLen %d MaxNameLen %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut maxreadlen,
                &raw mut minreadlen,
                &raw mut maxnamelen,
            );
        } else if line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'B' as i32 {
            if line[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'V' as i32 {
                sscanf(
                    &raw mut line as *mut ::core::ffi::c_char,
                    b"Backup VERTEX %d %c %d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut num_kmer,
                    &raw mut ch,
                    &raw mut min,
                );
            } else if line[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'E' as i32 {
                sscanf(
                    &raw mut line as *mut ::core::ffi::c_char,
                    b"Backup EDGEs %d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut numed,
                );
            } else if line[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == 'M' as i32 {
                sscanf(
                    &raw mut line as *mut ::core::ffi::c_char,
                    b"Backup MaxReadLen %d MinReadLen %d MaxNameLen %d\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut maxreadlen,
                    &raw mut minreadlen,
                    &raw mut maxnamelen,
                );
            }
        }
    }
    fclose(fp);
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.preGraphBasic\0" as *const u8 as *const ::core::ffi::c_char,
        graph,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if iterate != 0 {
        fprintf(
            fp,
            b"VERTEX %d K %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            num_vt,
            maxk,
        );
        fprintf(
            fp,
            b"\nEDGEs %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            num_ed,
        );
        fprintf(
            fp,
            b"\nMaxReadLen %d MinReadLen %d MaxNameLen %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            maxreadlen,
            minreadlen,
            maxnamelen,
        );
        fprintf(
            fp,
            b"\nBackup VERTEX %d K %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            num_kmer,
            min,
        );
        fprintf(
            fp,
            b"\nBackup EDGEs %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            numed,
        );
        fprintf(
            fp,
            b"\nBackup MaxReadLen %d MinReadLen %d MaxNameLen %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            maxreadlen,
            minreadlen,
            maxnamelen,
        );
    } else {
        fprintf(
            fp,
            b"VERTEX %d K %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            num_kmer,
            min,
        );
        fprintf(
            fp,
            b"\nEDGEs %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            numed,
        );
        fprintf(
            fp,
            b"\nMaxReadLen %d MinReadLen %d MaxNameLen %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            maxreadlen,
            minreadlen,
            maxnamelen,
        );
    }
    fclose(fp);
}
#[inline]
unsafe extern "C" fn KmerOr(mut kmer1: Kmer, mut kmer2: Kmer) -> Kmer {
    kmer1.high1 |= kmer2.high1;
    kmer1.low1 |= kmer2.low1;
    kmer1.high2 |= kmer2.high2;
    kmer1.low2 |= kmer2.low2;
    return kmer1;
}
#[inline]
unsafe extern "C" fn KmerPlusHead(
    mut prev: Kmer,
    mut ch: ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) -> Kmer {
    let mut word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    word.low2 = 0 as ::core::ffi::c_ulonglong;
    word.high2 = word.low2;
    word.low1 = word.high2;
    word.high1 = word.low1;
    if 2 as ::core::ffi::c_int * len < 64 as ::core::ffi::c_int {
        word.low2 =
            (ch as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
        word.low2 <<= 2 as ::core::ffi::c_int * len;
    } else if 2 as ::core::ffi::c_int * len < 128 as ::core::ffi::c_int {
        word.high2 =
            (ch as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
        word.high2 <<= 2 as ::core::ffi::c_int * len - 64 as ::core::ffi::c_int;
    } else if 2 as ::core::ffi::c_int * len < 192 as ::core::ffi::c_int {
        word.low1 =
            (ch as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
        word.low1 <<= 2 as ::core::ffi::c_int * len - 128 as ::core::ffi::c_int;
    } else {
        word.high1 =
            (ch as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
        word.high1 <<= 2 as ::core::ffi::c_int * len - 192 as ::core::ffi::c_int;
    }
    word = KmerOr(word, prev);
    return word;
}
#[inline]
unsafe extern "C" fn KmerPlusTail(mut prev: Kmer, mut ch: ::core::ffi::c_char) -> Kmer {
    let mut word: Kmer = KmerLeftBitMoveBy2(prev);
    word.low2 = word.low2.wrapping_add(
        (ch as ::core::ffi::c_int & 0x3 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong,
    );
    return word;
}
static mut kmerZero: Kmer = kmer {
    high1: 0 as ::core::ffi::c_ulonglong,
    low1: 0 as ::core::ffi::c_ulonglong,
    high2: 0 as ::core::ffi::c_ulonglong,
    low2: 0 as ::core::ffi::c_ulonglong,
};
#[no_mangle]
pub unsafe extern "C" fn getFromKmer(mut index: ::core::ffi::c_uint) -> Kmer {
    let mut temp: Kmer = kmerZero;
    temp = (*vt_array.offset((*edge_array.offset(index as isize)).from_vt as isize)).kmer;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut c: ::core::ffi::c_char = 0;
    i = 0 as ::core::ffi::c_int;
    while i < step {
        c = getCharInTightString((*edge_array.offset(index as isize)).seq, i);
        temp = KmerPlusTail(temp, c);
        i += 1;
    }
    return temp;
}
#[no_mangle]
pub unsafe extern "C" fn getToKmer(mut index: ::core::ffi::c_uint) -> Kmer {
    let mut temp: Kmer = kmerZero;
    let mut temp2: Kmer = kmerZero;
    let mut len: ::core::ffi::c_int =
        (*edge_array.offset(index as isize)).length - overlaplen + step;
    let mut c: ::core::ffi::c_char = 0;
    temp = (*vt_array.offset((*edge_array.offset(index as isize)).to_vt as isize)).kmer;
    temp2 = (*vt_array.offset((*edge_array.offset(index as isize)).from_vt as isize)).kmer;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if len >= step {
        i = 0 as ::core::ffi::c_int;
        while i < step {
            c = getCharInTightString(
                (*edge_array.offset(index as isize)).seq,
                len - i - 1 as ::core::ffi::c_int,
            );
            temp = KmerPlusHead(temp, c, i + overlaplen - step);
            i += 1;
        }
    } else if len > 0 as ::core::ffi::c_int && len < step {
        i = 0 as ::core::ffi::c_int;
        while i < len {
            c = getCharInTightString(
                (*edge_array.offset(index as isize)).seq,
                len - i - 1 as ::core::ffi::c_int,
            );
            temp = KmerPlusHead(temp, c, i + overlaplen - step);
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < step - len {
            c = lastCharInKmer(KmerRightBitMove(temp2, i << 1 as ::core::ffi::c_int));
            temp = KmerPlusHead(temp, c, i + overlaplen - step + len);
            i += 1;
        }
    } else {
        i = 0 as ::core::ffi::c_int;
        while i < step {
            c = lastCharInKmer(KmerRightBitMove(temp2, i - len << 1 as ::core::ffi::c_int));
            temp = KmerPlusHead(temp, c, i + overlaplen - step);
            i += 1;
        }
    }
    return temp;
}
#[inline]
unsafe extern "C" fn delete1Edge(mut index: ::core::ffi::c_uint) {
    let ref mut fresh8 = *edge_array.offset(index as isize);
    (*fresh8).set_deleted(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
}
#[no_mangle]
pub unsafe extern "C" fn kmer2vtnew(
    mut index: ::core::ffi::c_uint,
    mut from: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut kmer: Kmer = kmer {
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
    let mut vt_id: ::core::ffi::c_int = 0;
    let mut found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut node: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    if from != 0 {
        kmer = getFromKmer(index);
    } else {
        kmer = getToKmer(index);
    }
    bal_word = reverseComplement(kmer, overlaplen);
    if KmerSmaller(kmer, bal_word) != 0 {
        vt_id = bisearch(
            vt_arraynew.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vtnew as ::core::ffi::c_int,
            kmer,
        );
        if vt_id < 0 as ::core::ffi::c_int {
            notfoundcount += 1;
            fprintf(
                __stderrp,
                b"Updating edge, small vertex \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, kmer);
            fprintf(
                __stderrp,
                b" is not found, it's twin is \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, reverseComplement(kmer, overlaplen));
            fprintf(
                __stderrp,
                b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            found = search_kmerset2(KmerSetsNew, kmer, &raw mut node);
            if found != 0 {
                fprintf(
                    __stderrp,
                    b"The kmer is in kmer set but not in vt_array.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                fprintf(
                    __stderrp,
                    b"The kmer is not in kmer set and vt_array.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        } else {
            foundcount += 1;
        }
        return vt_id;
    } else {
        vt_id = bisearch(
            vt_arraynew.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vtnew as ::core::ffi::c_int,
            bal_word,
        );
        if vt_id >= 0 as ::core::ffi::c_int {
            vt_id = (vt_id as ::core::ffi::c_uint).wrapping_add(num_vtnew) as ::core::ffi::c_int
                as ::core::ffi::c_int;
            foundcount += 1;
        } else {
            notfoundcount += 1;
            fprintf(
                __stderrp,
                b"Updating edge, big vertex \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, reverseComplement(bal_word, overlaplen));
            fprintf(
                __stderrp,
                b" is not found, it's twin is \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, bal_word);
            fprintf(
                __stderrp,
                b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            found = search_kmerset2(KmerSetsNew, bal_word, &raw mut node);
            if found != 0 {
                fprintf(
                    __stderrp,
                    b"The kmer is in kmer set but not in vt_array.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            } else {
                fprintf(
                    __stderrp,
                    b"The kmer is not in kmer set and vt_array.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
        return vt_id;
    };
}
#[no_mangle]
pub unsafe extern "C" fn update1Edge(mut index: ::core::ffi::c_uint) {
    let mut templength: ::core::ffi::c_int = (*edge_array.offset(index as isize)).length;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut temp_from_vt: ::core::ffi::c_int = 0;
    let mut temp_to_vt: ::core::ffi::c_int = 0;
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    temp_from_vt = kmer2vtnew(index, 1 as ::core::ffi::c_int);
    temp_to_vt = kmer2vtnew(index, 0 as ::core::ffi::c_int);
    if temp_from_vt < 0 as ::core::ffi::c_int || temp_to_vt < 0 as ::core::ffi::c_int {
        destroyEdge2(index);
        delete1Edge(index);
        fprintf(
            __stderrp,
            b"Warning : Kmer is not found, from_vt %d, to_vt %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            temp_from_vt,
            temp_to_vt,
        );
        return;
    }
    (*edge_array.offset(index as isize)).from_vt = temp_from_vt as ::core::ffi::c_uint;
    (*edge_array.offset(index as isize)).to_vt = temp_to_vt as ::core::ffi::c_uint;
    (*edge_array.offset(index as isize)).length -= step;
    if (*edge_array.offset(index as isize)).length == 1 as ::core::ffi::c_int
        || (*edge_array.offset(index as isize)).length == 0 as ::core::ffi::c_int
    {
        let ref mut fresh69 = *edge_array.offset(index as isize);
        (*fresh69).set_cvg(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    }
    tightSeq = ckalloc(
        (((*edge_array.offset(index as isize)).length / 4 as ::core::ffi::c_int
            + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    i = 0 as ::core::ffi::c_int;
    while i < (*edge_array.offset(index as isize)).length {
        writeChar2tightString(
            getCharInTightString((*edge_array.offset(index as isize)).seq, i + step),
            tightSeq,
            i,
        );
        i += 1;
    }
    if !(*edge_array.offset(index as isize)).seq.is_null() {
        free((*edge_array.offset(index as isize)).seq as *mut ::core::ffi::c_void);
        let ref mut fresh70 = (*edge_array.offset(index as isize)).seq;
        *fresh70 = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let ref mut fresh71 = (*edge_array.offset(index as isize)).seq;
    *fresh71 = tightSeq;
    let ref mut fresh72 = (*edge_array.offset(index as isize)).rv;
    *fresh72 = ::core::ptr::null_mut::<READINTERVAL>();
    let mut currArc: *mut ARC = (*edge_array.offset(index as isize)).arcs as *mut ARC;
    let mut tempArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    while !currArc.is_null() {
        tempArc = currArc;
        currArc = (*currArc).next as *mut ARC;
        let ref mut fresh73 = (*edge_array.offset(index as isize)).arcs;
        *fresh73 = deleteArc(
            (*edge_array.offset(index as isize)).arcs as *mut ARC,
            tempArc,
        ) as *mut arc;
    }
    let ref mut fresh74 = (*edge_array.offset(index as isize)).arcs;
    *fresh74 = ::core::ptr::null_mut::<arc>();
    let ref mut fresh75 = (*edge_array.offset(index as isize)).markers;
    *fresh75 = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
}
#[no_mangle]
pub unsafe extern "C" fn getNewHash() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut hash_ban: ubyte8 = 0;
    let mut bal_hash_ban: ubyte8 = 0;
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
    let mut node: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    let mut deletecount: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    kmer_cnew = 0 as ::core::ffi::c_uint;
    kmerBuffer = ckalloc(
        ((2 as ::core::ffi::c_uint).wrapping_mul(num_ed.wrapping_add(1 as ::core::ffi::c_uint))
            as usize)
            .wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    hashBanBuffer = ckalloc(
        ((2 as ::core::ffi::c_uint).wrapping_mul(num_ed.wrapping_add(1 as ::core::ffi::c_uint))
            as usize)
            .wrapping_mul(::core::mem::size_of::<ubyte8>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ubyte8;
    edge_id = ckalloc(
        ((2 as ::core::ffi::c_uint).wrapping_mul(num_ed.wrapping_add(1 as ::core::ffi::c_uint))
            as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    flagBuffer = ckalloc(
        ((2 as ::core::ffi::c_uint).wrapping_mul(num_ed.wrapping_add(1 as ::core::ffi::c_uint))
            as usize)
            .wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean as *mut ::core::ffi::c_char;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() != 0) {
            if (*edge_array.offset(i as isize)).length < step {
                destroyEdge2(i);
                delete1Edge(i);
                deletecount = deletecount.wrapping_add(1);
            } else {
                word = kmerZero;
                bal_word = kmerZero;
                if (*edge_array.offset(i as isize)).length == step {
                    word = getFromKmer(i);
                    bal_word = reverseComplement(word, overlaplen);
                    if KmerSmaller(word, bal_word) != 0 {
                        hash_ban = hash_kmer(word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = word;
                        *flagBuffer.offset(kmer_cnew as isize) = 4 as ::core::ffi::c_char;
                    } else {
                        bal_hash_ban = hash_kmer(bal_word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = bal_hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = bal_word;
                        *flagBuffer.offset(kmer_cnew as isize) = 5 as ::core::ffi::c_char;
                    }
                    *edge_id.offset(kmer_cnew as isize) = i;
                    kmer_cnew = kmer_cnew.wrapping_add(1);
                } else if (*edge_array.offset(i as isize)).bal_edge() as ::core::ffi::c_int
                    == 1 as ::core::ffi::c_int
                {
                    word = getFromKmer(i);
                    bal_word = reverseComplement(word, overlaplen);
                    if KmerSmaller(word, bal_word) != 0 {
                        hash_ban = hash_kmer(word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = word;
                        *flagBuffer.offset(kmer_cnew as isize) = 6 as ::core::ffi::c_char;
                    } else {
                        bal_hash_ban = hash_kmer(bal_word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = bal_hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = bal_word;
                        *flagBuffer.offset(kmer_cnew as isize) = 7 as ::core::ffi::c_char;
                    }
                    *edge_id.offset(kmer_cnew as isize) = i;
                    kmer_cnew = kmer_cnew.wrapping_add(1);
                    word = kmerZero;
                    bal_word = kmerZero;
                    word = getToKmer(i);
                    bal_word = reverseComplement(word, overlaplen);
                    if KmerSmaller(word, bal_word) != 0 {
                        hash_ban = hash_kmer(word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = word;
                        *flagBuffer.offset(kmer_cnew as isize) = 8 as ::core::ffi::c_char;
                    } else {
                        bal_hash_ban = hash_kmer(bal_word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = bal_hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = bal_word;
                        *flagBuffer.offset(kmer_cnew as isize) = 9 as ::core::ffi::c_char;
                    }
                    *edge_id.offset(kmer_cnew as isize) = i;
                    kmer_cnew = kmer_cnew.wrapping_add(1);
                } else {
                    word = getFromKmer(i);
                    bal_word = reverseComplement(word, overlaplen);
                    if KmerSmaller(word, bal_word) != 0 {
                        hash_ban = hash_kmer(word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = word;
                        *flagBuffer.offset(kmer_cnew as isize) = 3 as ::core::ffi::c_char;
                    } else {
                        bal_hash_ban = hash_kmer(bal_word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = bal_hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = bal_word;
                        *flagBuffer.offset(kmer_cnew as isize) = 1 as ::core::ffi::c_char;
                    }
                    *edge_id.offset(kmer_cnew as isize) = i;
                    kmer_cnew = kmer_cnew.wrapping_add(1);
                    word = kmerZero;
                    bal_word = kmerZero;
                    word = getToKmer(i);
                    bal_word = reverseComplement(word, overlaplen);
                    if KmerSmaller(word, bal_word) != 0 {
                        hash_ban = hash_kmer(word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = word;
                        *flagBuffer.offset(kmer_cnew as isize) = 2 as ::core::ffi::c_char;
                    } else {
                        bal_hash_ban = hash_kmer(bal_word);
                        *hashBanBuffer.offset(kmer_cnew as isize) = bal_hash_ban;
                        *kmerBuffer.offset(kmer_cnew as isize) = bal_word;
                        *flagBuffer.offset(kmer_cnew as isize) = 0 as ::core::ffi::c_char;
                    }
                    *edge_id.offset(kmer_cnew as isize) = i;
                    kmer_cnew = kmer_cnew.wrapping_add(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%lld edge(s) deleted in length of 0.\n\0" as *const u8 as *const ::core::ffi::c_char,
        deletecount,
    );
    KmerSetsNew = init_kmerset2(1024 as ubyte8, 0.77f32);
    i = 0 as ::core::ffi::c_uint;
    while i < kmer_cnew {
        put_kmerset2(
            KmerSetsNew,
            *kmerBuffer.offset(i as isize),
            *edge_id.offset(i as isize) as ::core::ffi::c_int,
            *flagBuffer.offset(i as isize),
            &raw mut node,
        );
        i = i.wrapping_add(1);
    }
    num_vtnew = count_kmerset2(KmerSetsNew) as ::core::ffi::c_uint;
    fprintf(
        __stderrp,
        b"%u new kmer(s).\n\0" as *const u8 as *const ::core::ffi::c_char,
        num_vtnew,
    );
    free(kmerBuffer as *mut ::core::ffi::c_void);
    kmerBuffer = ::core::ptr::null_mut::<Kmer>();
    free(hashBanBuffer as *mut ::core::ffi::c_void);
    hashBanBuffer = ::core::ptr::null_mut::<ubyte8>();
    free(edge_id as *mut ::core::ffi::c_void);
    edge_id = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    free(flagBuffer as *mut ::core::ffi::c_void);
    flagBuffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn getNewVertex() {
    let mut i: ::core::ffi::c_uint = 0;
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
    vt_arraynew = ckalloc(
        ((4 as ::core::ffi::c_uint).wrapping_mul(num_vtnew.wrapping_add(1 as ::core::ffi::c_uint))
            as usize)
            .wrapping_mul(::core::mem::size_of::<VERTEX>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut VERTEX;
    num_kmer_limit = (4 as ::core::ffi::c_uint).wrapping_mul(num_vtnew);
    let mut set: *mut KmerSet2 = ::core::ptr::null_mut::<KmerSet2>();
    let mut node: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    set = KmerSetsNew;
    (*set).iter_ptr = 0 as ubyte8;
    while (*set).iter_ptr < (*set).size {
        if *(*set)
            .flags
            .offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
            >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4
            == 0
        {
            node = (*set).array.offset((*set).iter_ptr as isize);
            if !node.is_null() {
                word = (*node).seq;
                bal_word = reverseComplement(word, overlaplen);
                if KmerSmaller(word, bal_word) != 0 {
                    (*vt_arraynew.offset(count as isize)).kmer = word;
                } else {
                    (*vt_arraynew.offset(count as isize)).kmer = bal_word;
                }
                count = count.wrapping_add(1);
            }
        }
        (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
    }
    num_vtnew = count;
    qsort(
        vt_arraynew.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX
            as *mut ::core::ffi::c_void,
        num_vtnew as size_t,
        ::core::mem::size_of::<VERTEX>() as size_t,
        Some(
            cmp_vertex
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < num_vtnew {
        bal_word = reverseComplement((*vt_arraynew.offset(i as isize)).kmer, overlaplen);
        (*vt_arraynew.offset(i.wrapping_add(num_vtnew) as isize)).kmer = bal_word;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn buildGraphHash() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    fprintf(
        __stderrp,
        b"Construct new kmer hash.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    getNewHash();
    getNewVertex();
    foundcount = 0 as ::core::ffi::c_longlong;
    notfoundcount = 0 as ::core::ffi::c_longlong;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() != 0) {
            if (*edge_array.offset(i as isize)).length < step {
                destroyEdge2(i);
                delete1Edge(i);
            } else {
                update1Edge(i);
                count = count.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
    if notfoundcount != 0 {
        fprintf(
            __stderrp,
            b"There are %lld kmer(s) found.\n\0" as *const u8 as *const ::core::ffi::c_char,
            foundcount,
        );
        fprintf(
            __stderrp,
            b"There are %lld kmer(s) not found.\n\0" as *const u8 as *const ::core::ffi::c_char,
            notfoundcount,
        );
    }
    fprintf(
        __stderrp,
        b"%u edge(s) updated to %dmer edge.\n\0" as *const u8 as *const ::core::ffi::c_char,
        count,
        overlaplen,
    );
    if !vt_array.is_null() {
        free(vt_array as *mut ::core::ffi::c_void);
        vt_array = ::core::ptr::null_mut::<VERTEX>();
    }
    vt_array = vt_arraynew;
    num_vt = num_vtnew;
}
#[no_mangle]
pub unsafe extern "C" fn addArc(
    mut libfile: *mut ::core::ffi::c_char,
    mut graph: *mut ::core::ffi::c_char,
    mut flag: ::core::ffi::c_int,
    mut last: ::core::ffi::c_int,
    mut maxk: ::core::ffi::c_int,
) {
    if flag != 0 {
        Read2edge2(libfile, graph, last, maxk);
    } else {
        Read2edge(libfile, graph, maxk);
    }
    let mut i: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if (*edge_array.offset(i as isize)).deleted() != 0 {
            destroyEdge2(i);
        }
        i = i.wrapping_add(1);
    }
    removeDeadArcs2();
}
#[no_mangle]
pub unsafe extern "C" fn kmer2edge(
    mut from: ::core::ffi::c_int,
    mut index: ::core::ffi::c_uint,
    mut ch: ::core::ffi::c_char,
    mut backup: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut kmer: Kmer = kmerZero;
    let mut bal_word: Kmer = kmerZero;
    let mut vt_id: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if from <= 2 as ::core::ffi::c_int {
        kmer = (*vt_array.offset((*edge_array.offset(index as isize)).from_vt as isize)).kmer;
        *backup = lastCharInKmer(kmer);
        kmer = prevKmer(kmer, ch);
    } else {
        kmer = (*vt_array.offset((*edge_array.offset(index as isize)).to_vt as isize)).kmer;
        *backup = ch;
        kmer = nextKmer(kmer, ch);
    }
    bal_word = reverseComplement(kmer, overlaplen);
    if KmerSmaller(kmer, bal_word) != 0 {
        vt_id = bisearch(
            vt_array.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vt as ::core::ffi::c_int,
            kmer,
        );
        if vt_id < 0 as ::core::ffi::c_int {
            newnotfoundcount += 1;
            fprintf(
                __stderrp,
                b"When extending edge 'small vertex' is not found, edge %d kmer \0" as *const u8
                    as *const ::core::ffi::c_char,
                index,
            );
            printKmerSeq(__stderrp, kmer);
            fprintf(
                __stderrp,
                b" , it's twin \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, bal_word);
            fprintf(
                __stderrp,
                b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            newfoundcount += 1;
        }
    } else {
        vt_id = bisearch(
            vt_array.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vt as ::core::ffi::c_int,
            bal_word,
        );
        if vt_id >= 0 as ::core::ffi::c_int {
            vt_id = (vt_id as ::core::ffi::c_uint).wrapping_add(num_vt) as ::core::ffi::c_int
                as ::core::ffi::c_int;
            newfoundcount += 1;
        } else {
            newnotfoundcount += 1;
            fprintf(
                __stderrp,
                b"When extending edge 'big vertex' is not found, edge %d kmer \0" as *const u8
                    as *const ::core::ffi::c_char,
                index,
            );
            printKmerSeq(__stderrp, kmer);
            fprintf(
                __stderrp,
                b" , it's twin \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, bal_word);
            fprintf(
                __stderrp,
                b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if vt_id < 0 as ::core::ffi::c_int {
        return vt_id;
    }
    let mut backup1: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    let mut ch1: ::core::ffi::c_char =
        (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int) as ::core::ffi::c_char;
    let mut kmer1: Kmer = kmerZero;
    let mut bal_word1: Kmer = kmerZero;
    let mut vt_id1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tightSeq1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if from <= 2 as ::core::ffi::c_int {
        kmer1 = (*vt_array.offset(
            (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).to_vt
                as isize,
        ))
        .kmer;
        backup1 = ch1;
        kmer1 = nextKmer(kmer1, ch1);
    } else {
        kmer1 = (*vt_array.offset(
            (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).from_vt
                as isize,
        ))
        .kmer;
        backup1 = lastCharInKmer(kmer1);
        kmer1 = prevKmer(kmer1, ch1);
    }
    bal_word1 = reverseComplement(kmer1, overlaplen);
    if KmerSmaller(kmer1, bal_word1) != 0 {
        vt_id1 = bisearch(
            vt_array.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vt as ::core::ffi::c_int,
            kmer1,
        );
        if vt_id1 < 0 as ::core::ffi::c_int {
            newnotfoundcount += 1;
            fprintf(
                __stderrp,
                b"When extending edge 'small vertex' is not found, edge %d kmer \0" as *const u8
                    as *const ::core::ffi::c_char,
                index.wrapping_add(1 as ::core::ffi::c_uint),
            );
            printKmerSeq(__stderrp, kmer1);
            fprintf(
                __stderrp,
                b" , it's twin \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, bal_word1);
            fprintf(
                __stderrp,
                b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            newfoundcount += 1;
        }
    } else {
        vt_id1 = bisearch(
            vt_array.offset(0 as ::core::ffi::c_int as isize) as *mut VERTEX,
            num_vt as ::core::ffi::c_int,
            bal_word1,
        );
        if vt_id1 >= 0 as ::core::ffi::c_int {
            vt_id1 = (vt_id1 as ::core::ffi::c_uint).wrapping_add(num_vt) as ::core::ffi::c_int
                as ::core::ffi::c_int;
            newfoundcount += 1;
        } else {
            newnotfoundcount += 1;
            fprintf(
                __stderrp,
                b"When extending edge big vertex is not found, edge %d kmer \0" as *const u8
                    as *const ::core::ffi::c_char,
                index.wrapping_add(1 as ::core::ffi::c_uint),
            );
            printKmerSeq(__stderrp, kmer1);
            fprintf(
                __stderrp,
                b" , it's twin \0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, bal_word1);
            fprintf(
                __stderrp,
                b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if vt_id1 < 0 as ::core::ffi::c_int {
        return vt_id1;
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if from <= 2 as ::core::ffi::c_int {
        (*edge_array.offset(index as isize)).from_vt = vt_id as ::core::ffi::c_uint;
        tightSeq = ckalloc(
            ((((*edge_array.offset(index as isize)).length + 1 as ::core::ffi::c_int)
                / 4 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        writeChar2tightString(*backup, tightSeq, 0 as ::core::ffi::c_int);
        i = 0 as ::core::ffi::c_int;
        while i < (*edge_array.offset(index as isize)).length {
            writeChar2tightString(
                getCharInTightString((*edge_array.offset(index as isize)).seq, i),
                tightSeq,
                i + 1 as ::core::ffi::c_int,
            );
            i += 1;
        }
        if !(*edge_array.offset(index as isize)).seq.is_null() {
            free((*edge_array.offset(index as isize)).seq as *mut ::core::ffi::c_void);
            let ref mut fresh45 = (*edge_array.offset(index as isize)).seq;
            *fresh45 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        let ref mut fresh46 = (*edge_array.offset(index as isize)).seq;
        *fresh46 = tightSeq;
        (*edge_array.offset(index as isize)).length += 1 as ::core::ffi::c_int;
        (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).to_vt =
            vt_id1 as ::core::ffi::c_uint;
        tightSeq1 = ckalloc(
            ((((*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).length
                + 1 as ::core::ffi::c_int)
                / 4 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i = 0 as ::core::ffi::c_int;
        while i < (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).length
        {
            writeChar2tightString(
                getCharInTightString(
                    (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq,
                    i,
                ),
                tightSeq1,
                i,
            );
            i += 1;
        }
        writeChar2tightString(backup1, tightSeq1, i);
        if !(*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize))
            .seq
            .is_null()
        {
            free(
                (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq
                    as *mut ::core::ffi::c_void,
            );
            let ref mut fresh47 =
                (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq;
            *fresh47 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        let ref mut fresh48 =
            (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq;
        *fresh48 = tightSeq1;
        (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).length +=
            1 as ::core::ffi::c_int;
    } else {
        (*edge_array.offset(index as isize)).to_vt = vt_id as ::core::ffi::c_uint;
        tightSeq = ckalloc(
            ((((*edge_array.offset(index as isize)).length + 1 as ::core::ffi::c_int)
                / 4 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i = 0 as ::core::ffi::c_int;
        while i < (*edge_array.offset(index as isize)).length {
            writeChar2tightString(
                getCharInTightString((*edge_array.offset(index as isize)).seq, i),
                tightSeq,
                i,
            );
            i += 1;
        }
        writeChar2tightString(*backup, tightSeq, i);
        if !(*edge_array.offset(index as isize)).seq.is_null() {
            free((*edge_array.offset(index as isize)).seq as *mut ::core::ffi::c_void);
            let ref mut fresh49 = (*edge_array.offset(index as isize)).seq;
            *fresh49 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        let ref mut fresh50 = (*edge_array.offset(index as isize)).seq;
        *fresh50 = tightSeq;
        (*edge_array.offset(index as isize)).length += 1 as ::core::ffi::c_int;
        (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).from_vt =
            vt_id1 as ::core::ffi::c_uint;
        tightSeq1 = ckalloc(
            ((((*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).length
                + 1 as ::core::ffi::c_int)
                / 4 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int) as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        writeChar2tightString(backup1, tightSeq1, 0 as ::core::ffi::c_int);
        i = 0 as ::core::ffi::c_int;
        while i < (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).length
        {
            writeChar2tightString(
                getCharInTightString(
                    (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq,
                    i,
                ),
                tightSeq1,
                i + 1 as ::core::ffi::c_int,
            );
            i += 1;
        }
        if !(*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize))
            .seq
            .is_null()
        {
            free(
                (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq
                    as *mut ::core::ffi::c_void,
            );
            let ref mut fresh51 =
                (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq;
            *fresh51 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
        let ref mut fresh52 =
            (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq;
        *fresh52 = tightSeq1;
        (*edge_array.offset(index.wrapping_add(1 as ::core::ffi::c_uint) as isize)).length +=
            1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn addEdge(
    mut from: ::core::ffi::c_uint,
    mut to: ::core::ffi::c_uint,
    mut ch: ::core::ffi::c_char,
    mut bal_edge: ::core::ffi::c_int,
    mut cvg: ::core::ffi::c_uint,
) {
    if num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) > num_ed_limit {
        let mut new_num_ed: ::core::ffi::c_uint =
            (num_ed_limit as ::core::ffi::c_double * 1.2f64) as ::core::ffi::c_uint;
        edge_array = ckrealloc(
            edge_array as *mut ::core::ffi::c_void,
            (new_num_ed.wrapping_add(3 as ::core::ffi::c_uint) as size_t)
                .wrapping_mul(::core::mem::size_of::<EDGE>() as size_t),
            (num_ed_limit.wrapping_add(3 as ::core::ffi::c_uint) as size_t)
                .wrapping_mul(::core::mem::size_of::<EDGE>() as size_t),
        ) as *mut EDGE;
        num_ed_limit = new_num_ed;
        let mut j: ::core::ffi::c_int = 0;
        j = num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        while j as ::core::ffi::c_uint <= num_ed_limit {
            let ref mut fresh35 = (*edge_array.offset(j as isize)).seq;
            *fresh35 = ::core::ptr::null_mut::<::core::ffi::c_char>();
            j += 1;
        }
        fprintf(
            __stderrp,
            b"Realloc edge array.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    let mut tightSeq: *mut ::core::ffi::c_char =
        ckalloc(::core::mem::size_of::<::core::ffi::c_char>() as ::core::ffi::c_ulonglong)
            as *mut ::core::ffi::c_char;
    writeChar2tightString(ch, tightSeq, 0 as ::core::ffi::c_int);
    (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).from_vt =
        from;
    (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).to_vt = to;
    (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).length =
        1 as ::core::ffi::c_int;
    let ref mut fresh36 =
        *edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh36).set_cvg(cvg as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh37 =
        *edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh37).set_bal_edge(bal_edge as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh38 =
        *edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh38).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh39 =
        *edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh39).set_deleted(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh40 =
        *edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    (*fresh40).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    if !(*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize))
        .seq
        .is_null()
    {
        free(
            (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq
                as *mut ::core::ffi::c_void,
        );
    }
    let ref mut fresh41 =
        (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).seq;
    *fresh41 = tightSeq;
    let ref mut fresh42 =
        (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).rv;
    *fresh42 = ::core::ptr::null_mut::<READINTERVAL>();
    let ref mut fresh43 =
        (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).arcs;
    *fresh43 = ::core::ptr::null_mut::<arc>();
    let ref mut fresh44 =
        (*edge_array.offset(num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint) as isize)).markers;
    *fresh44 = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
    num_ed_temp = num_ed_temp.wrapping_add(1);
}
#[no_mangle]
pub unsafe extern "C" fn checkEqual(
    mut from: ::core::ffi::c_uint,
    mut to: ::core::ffi::c_uint,
    mut ch: ::core::ffi::c_char,
    mut index: ::core::ffi::c_uint,
    mut getIndex: *mut ::core::ffi::c_uint,
) -> boolean {
    if (*edge_array.offset(index as isize)).length == 1 as ::core::ffi::c_int
        && ((*edge_array.offset(index as isize)).from_vt == from
            && (*edge_array.offset(index as isize)).to_vt == to)
    {
        return true_0 as boolean;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn EdgeExist(
    mut from: ::core::ffi::c_uint,
    mut to: ::core::ffi::c_uint,
    mut ch: ::core::ffi::c_char,
    mut node: *mut kmer_t2,
    mut index: *mut ::core::ffi::c_uint,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut temp: *mut EDGEID = (*node).edgeId as *mut EDGEID;
    while !temp.is_null() {
        *index = (*temp).edge;
        if checkEqual(from, to, ch, (*temp).edge, index) != 0 {
            return true_0 as boolean;
        }
        temp = (*temp).next as *mut EDGEID;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn updateNode(mut node: *mut kmer_t2, mut node1: *mut kmer_t2) {
    let mut edgeid: *mut edgeID = ::core::ptr::null_mut::<edgeID>();
    edgeid = malloc(::core::mem::size_of::<edgeID>() as size_t) as *mut edgeID;
    (*edgeid).edge = num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint);
    (*edgeid).flag = 0 as ::core::ffi::c_char;
    (*edgeid).next = ::core::ptr::null_mut::<edgeID>();
    if !(*node).edgeId.is_null() {
        (*edgeid).next = (*node).edgeId;
    }
    (*node).edgeId = edgeid;
    (*node).count += 1;
    edgeid = malloc(::core::mem::size_of::<edgeID>() as size_t) as *mut edgeID;
    (*edgeid).edge = num_ed_temp.wrapping_add(2 as ::core::ffi::c_uint);
    (*edgeid).flag = 1 as ::core::ffi::c_char;
    (*edgeid).next = ::core::ptr::null_mut::<edgeID>();
    if !(*node).edgeId.is_null() {
        (*edgeid).next = (*node).edgeId;
    }
    (*node).edgeId = edgeid;
    (*node).count += 1;
    edgeid = malloc(::core::mem::size_of::<edgeID>() as size_t) as *mut edgeID;
    (*edgeid).edge = num_ed_temp.wrapping_add(1 as ::core::ffi::c_uint);
    (*edgeid).flag = 2 as ::core::ffi::c_char;
    (*edgeid).next = ::core::ptr::null_mut::<edgeID>();
    if !(*node1).edgeId.is_null() {
        (*edgeid).next = (*node1).edgeId;
    }
    (*node1).edgeId = edgeid;
    (*node1).count += 1;
    edgeid = malloc(::core::mem::size_of::<edgeID>() as size_t) as *mut edgeID;
    (*edgeid).edge = num_ed_temp.wrapping_add(2 as ::core::ffi::c_uint);
    (*edgeid).flag = 3 as ::core::ffi::c_char;
    (*edgeid).next = ::core::ptr::null_mut::<edgeID>();
    if !(*node1).edgeId.is_null() {
        (*edgeid).next = (*node1).edgeId;
    }
    (*node1).edgeId = edgeid;
    (*node1).count += 1;
}
#[no_mangle]
pub unsafe extern "C" fn checkindegree(
    mut from: ::core::ffi::c_int,
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
    mut node: *mut kmer_t2,
    mut node1: *mut kmer_t2,
    mut maxk: ::core::ffi::c_int,
) {
    let mut arcLeft_n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arcRight_n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut exist: boolean = false_0 as boolean;
    let mut ch: ::core::ffi::c_char = lastCharInKmer(
        (*vt_array.offset((*edge_array.offset(to_ed as isize)).from_vt as isize)).kmer,
    );
    let mut backup: ::core::ffi::c_char = lastCharInKmer(KmerRightBitMove(
        (*vt_array.offset((*edge_array.offset(from_ed as isize)).to_vt as isize)).kmer,
        (overlaplen - 1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
    ));
    let mut index: ::core::ffi::c_uint = 0;
    let mut originalArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    if from <= 2 as ::core::ffi::c_int {
        arcCount2(from_ed, &raw mut arcRight_n as *mut ::core::ffi::c_uint);
        if arcRight_n > 1 as ::core::ffi::c_int {
            exist = EdgeExist(
                (*edge_array.offset(from_ed as isize)).to_vt,
                (*edge_array.offset(to_ed as isize)).from_vt,
                ch,
                node,
                &raw mut index,
            );
            if exist == 0 {
                updateNode(node, node1);
                originalArc = getArcBetween(from_ed, to_ed);
                edgeaddnumber += 2 as ::core::ffi::c_longlong;
                addEdge(
                    (*edge_array.offset(from_ed as isize)).to_vt,
                    (*edge_array.offset(to_ed as isize)).from_vt,
                    ch,
                    2 as ::core::ffi::c_int,
                    (*originalArc)
                        .multiplicity
                        .wrapping_mul(10 as ::core::ffi::c_uint),
                );
                *(*arcBuffer.offset(0 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = from_ed;
                *(*arcBuffer.offset(1 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = num_ed_temp;
                let fresh31 = arcBufferCount;
                arcBufferCount = arcBufferCount.wrapping_add(1);
                *(*arcBuffer.offset(2 as ::core::ffi::c_int as isize)).offset(fresh31 as isize) =
                    to_ed;
                addEdge(
                    (*edge_array.offset(getTwinEdge(to_ed) as isize)).to_vt,
                    (*edge_array.offset(getTwinEdge(from_ed) as isize)).from_vt,
                    (backup as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                        as ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                    (*originalArc)
                        .multiplicity
                        .wrapping_mul(10 as ::core::ffi::c_uint),
                );
            } else {
                *(*arcBuffer.offset(0 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = from_ed;
                *(*arcBuffer.offset(1 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = index;
                let fresh32 = arcBufferCount;
                arcBufferCount = arcBufferCount.wrapping_add(1);
                *(*arcBuffer.offset(2 as ::core::ffi::c_int as isize)).offset(fresh32 as isize) =
                    to_ed;
            }
        }
    } else {
        arcCount2(
            getTwinEdge(to_ed),
            &raw mut arcLeft_n as *mut ::core::ffi::c_uint,
        );
        if arcLeft_n > 1 as ::core::ffi::c_int {
            exist = EdgeExist(
                (*edge_array.offset(from_ed as isize)).to_vt,
                (*edge_array.offset(to_ed as isize)).from_vt,
                ch,
                node,
                &raw mut index,
            );
            if exist == 0 {
                updateNode(node, node1);
                originalArc = getArcBetween(from_ed, to_ed);
                edgeaddnumber += 2 as ::core::ffi::c_longlong;
                addEdge(
                    (*edge_array.offset(from_ed as isize)).to_vt,
                    (*edge_array.offset(to_ed as isize)).from_vt,
                    ch,
                    2 as ::core::ffi::c_int,
                    (*originalArc)
                        .multiplicity
                        .wrapping_mul(10 as ::core::ffi::c_uint),
                );
                *(*arcBuffer.offset(0 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = from_ed;
                *(*arcBuffer.offset(1 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = num_ed_temp;
                let fresh33 = arcBufferCount;
                arcBufferCount = arcBufferCount.wrapping_add(1);
                *(*arcBuffer.offset(2 as ::core::ffi::c_int as isize)).offset(fresh33 as isize) =
                    to_ed;
                addEdge(
                    (*edge_array.offset(getTwinEdge(to_ed) as isize)).to_vt,
                    (*edge_array.offset(getTwinEdge(from_ed) as isize)).from_vt,
                    (backup as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                        as ::core::ffi::c_char,
                    0 as ::core::ffi::c_int,
                    (*originalArc)
                        .multiplicity
                        .wrapping_mul(10 as ::core::ffi::c_uint),
                );
            } else {
                *(*arcBuffer.offset(0 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = from_ed;
                *(*arcBuffer.offset(1 as ::core::ffi::c_int as isize))
                    .offset(arcBufferCount as isize) = index;
                let fresh34 = arcBufferCount;
                arcBufferCount = arcBufferCount.wrapping_add(1);
                *(*arcBuffer.offset(2 as ::core::ffi::c_int as isize)).offset(fresh34 as isize) =
                    to_ed;
            }
        }
    };
}
unsafe extern "C" fn add1Arc2(
    mut from_ed: ::core::ffi::c_uint,
    mut to_ed: ::core::ffi::c_uint,
    mut weight: ::core::ffi::c_uint,
) {
    if (*edge_array.offset(from_ed as isize)).to_vt != (*edge_array.offset(to_ed as isize)).from_vt
    {
        fprintf(
            __stderrp,
            b"Warning : Inconsistant joins between %d and %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            from_ed,
            to_ed,
        );
    }
    let mut bal_fe: ::core::ffi::c_uint = getTwinEdge(from_ed);
    let mut bal_te: ::core::ffi::c_uint = getTwinEdge(to_ed);
    if from_ed > num_ed_temp || to_ed > num_ed_temp || bal_fe > num_ed_temp || bal_te > num_ed_temp
    {
        fprintf(
            __stderrp,
            b"Error : Edge id is out of range.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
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
        let ref mut fresh22 = (*(*edge_array.offset(from_ed as isize)).arcs).prev;
        *fresh22 = parc as *mut arc;
    }
    (*parc).next = (*edge_array.offset(from_ed as isize)).arcs;
    let ref mut fresh23 = (*edge_array.offset(from_ed as isize)).arcs;
    *fresh23 = parc as *mut arc;
    if bal_te == from_ed {
        (*parc).bal_arc = parc as *mut arc;
        (*parc).multiplicity = (*parc).multiplicity.wrapping_add(weight);
        return;
    }
    bal_parc = allocateArc(bal_fe);
    (*bal_parc).multiplicity = weight;
    (*bal_parc).prev = ::core::ptr::null_mut::<arc>();
    if !(*edge_array.offset(bal_te as isize)).arcs.is_null() {
        let ref mut fresh24 = (*(*edge_array.offset(bal_te as isize)).arcs).prev;
        *fresh24 = bal_parc as *mut arc;
    }
    (*bal_parc).next = (*edge_array.offset(bal_te as isize)).arcs;
    let ref mut fresh25 = (*edge_array.offset(bal_te as isize)).arcs;
    *fresh25 = bal_parc as *mut arc;
    (*parc).bal_arc = bal_parc as *mut arc;
    (*bal_parc).bal_arc = parc as *mut arc;
}
#[no_mangle]
pub unsafe extern "C" fn countstep(
    mut to_vt: ::core::ffi::c_uint,
    mut from_vt: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    if to_vt == from_vt {
        return 0 as ::core::ffi::c_int;
    }
    let mut to: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut from: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut filtertemp: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    to = (*vt_array.offset(to_vt as isize)).kmer;
    from = (*vt_array.offset(from_vt as isize)).kmer;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i <= nowstep2 {
        filtertemp = createFilter(overlaplen - i);
        if KmerEqual(
            KmerRightBitMove(from, i << 1 as ::core::ffi::c_int),
            KmerAnd(to, filtertemp),
        ) != 0
        {
            return i;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn freshEdge(mut maxk: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut found: boolean = 0 as boolean;
    let mut node: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    let mut node1: *mut kmer_t2 = ::core::ptr::null_mut::<kmer_t2>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ch: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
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
    let mut from_vt_id: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut to_vt_id: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut from_backup: ::core::ffi::c_char = 0;
    let mut to_backup: ::core::ffi::c_char = 0;
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut bal_ed: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arcLeft_n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arcRight_n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut temparc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut tempto_ed: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    fprintf(
        __stderrp,
        b"There are %d edge(s).\n\0" as *const u8 as *const ::core::ffi::c_char,
        num_ed,
    );
    arcBuffer = ckalloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_uint>() as usize).wrapping_mul(3 as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_uint;
    let ref mut fresh26 = *arcBuffer.offset(0 as ::core::ffi::c_int as isize);
    *fresh26 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let ref mut fresh27 = *arcBuffer.offset(1 as ::core::ffi::c_int as isize);
    *fresh27 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let ref mut fresh28 = *arcBuffer.offset(2 as ::core::ffi::c_int as isize);
    *fresh28 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let mut count_noextend: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    num_ed_temp = num_ed;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0
            || EdSameAsTwin(i) as ::core::ffi::c_int != 0)
        {
            bal_ed = getTwinEdge(i) as ::core::ffi::c_int;
            arcCount2(i, &raw mut arcRight_n as *mut ::core::ffi::c_uint);
            arcCount2(
                bal_ed as ::core::ffi::c_uint,
                &raw mut arcLeft_n as *mut ::core::ffi::c_uint,
            );
            if arcLeft_n == 1 as ::core::ffi::c_int {
                if (*edge_array.offset(bal_ed as isize)).to_vt
                    != (*edge_array
                        .offset((*(*edge_array.offset(bal_ed as isize)).arcs).to_ed as isize))
                    .from_vt
                {
                    ch = lastCharInKmer(KmerRightBitMove(
                        (*vt_array.offset(
                            (*edge_array.offset(getTwinEdge(
                                (*(*edge_array.offset(bal_ed as isize)).arcs).to_ed,
                            ) as isize))
                            .to_vt as isize,
                        ))
                        .kmer,
                        (overlaplen - 1 as ::core::ffi::c_int) << 1 as ::core::ffi::c_int,
                    ));
                    let mut temp: ::core::ffi::c_int =
                        kmer2edge(1 as ::core::ffi::c_int, i, ch, &raw mut from_backup);
                    if temp != 0 as ::core::ffi::c_int {
                        count_noextend += 1;
                    }
                }
            } else if arcLeft_n > 1 as ::core::ffi::c_int {
                word = (*vt_array.offset((*edge_array.offset(i as isize)).from_vt as isize)).kmer;
                bal_word = reverseComplement(word, overlaplen);
                if KmerSmaller(word, bal_word) != 0 {
                    found = search_kmerset2(KmerSetsNew, word, &raw mut node) as boolean;
                } else {
                    found = search_kmerset2(KmerSetsNew, bal_word, &raw mut node) as boolean;
                }
                if found == 0 {
                    fprintf(
                        __stderrp,
                        b"When refreshing edges, 'from vertex' is not found, to_vt %d kmer \0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*edge_array.offset(i as isize)).from_vt,
                    );
                    printKmerSeq(
                        __stderrp,
                        (*vt_array.offset((*edge_array.offset(i as isize)).from_vt as isize)).kmer,
                    );
                    fprintf(
                        __stderrp,
                        b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(-(1 as ::core::ffi::c_int));
                }
                temparc = (*edge_array.offset(bal_ed as isize)).arcs as *mut ARC;
                while !temparc.is_null() {
                    tempto_ed = getTwinEdge((*temparc).to_ed);
                    word = (*vt_array
                        .offset((*edge_array.offset(tempto_ed as isize)).to_vt as isize))
                    .kmer;
                    bal_word = reverseComplement(word, overlaplen);
                    if KmerSmaller(word, bal_word) != 0 {
                        found = search_kmerset2(KmerSetsNew, word, &raw mut node1) as boolean;
                    } else {
                        found = search_kmerset2(KmerSetsNew, bal_word, &raw mut node1) as boolean;
                    }
                    if found == 0 {
                        fprintf(
                            __stderrp,
                            b"When refreshing edges, 'to vertex' is not found, to_vt %d kmer \0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            (*edge_array.offset(tempto_ed as isize)).to_vt,
                        );
                        printKmerSeq(
                            __stderrp,
                            (*vt_array
                                .offset((*edge_array.offset(tempto_ed as isize)).to_vt as isize))
                            .kmer,
                        );
                        fprintf(
                            __stderrp,
                            b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        exit(-(1 as ::core::ffi::c_int));
                    }
                    if !node1.is_null() && !node.is_null() {
                        checkindegree(1 as ::core::ffi::c_int, tempto_ed, i, node1, node, maxk);
                    }
                    temparc = (*temparc).next as *mut ARC;
                }
            }
            if arcRight_n == 1 as ::core::ffi::c_int {
                if (*edge_array.offset(i as isize)).to_vt
                    != (*edge_array.offset((*(*edge_array.offset(i as isize)).arcs).to_ed as isize))
                        .from_vt
                {
                    ch = lastCharInKmer(
                        (*vt_array.offset(
                            (*edge_array
                                .offset((*(*edge_array.offset(i as isize)).arcs).to_ed as isize))
                            .from_vt as isize,
                        ))
                        .kmer,
                    );
                    let mut temp_0: ::core::ffi::c_int =
                        kmer2edge(3 as ::core::ffi::c_int, i, ch, &raw mut to_backup);
                    if temp_0 != 0 as ::core::ffi::c_int {
                        count_noextend += 1;
                    }
                }
            } else if arcRight_n > 1 as ::core::ffi::c_int {
                word = (*vt_array.offset((*edge_array.offset(i as isize)).to_vt as isize)).kmer;
                bal_word = reverseComplement(word, overlaplen);
                if KmerSmaller(word, bal_word) != 0 {
                    found = search_kmerset2(KmerSetsNew, word, &raw mut node) as boolean;
                } else {
                    found = search_kmerset2(KmerSetsNew, bal_word, &raw mut node) as boolean;
                }
                if found == 0 {
                    fprintf(
                        __stderrp,
                        b"When refreshing edges, 'to vertex' is not found, to_vt %d kmer \0"
                            as *const u8 as *const ::core::ffi::c_char,
                        (*edge_array.offset(i as isize)).to_vt,
                    );
                    printKmerSeq(
                        __stderrp,
                        (*vt_array.offset((*edge_array.offset(i as isize)).to_vt as isize)).kmer,
                    );
                    fprintf(
                        __stderrp,
                        b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(-(1 as ::core::ffi::c_int));
                }
                temparc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
                while !temparc.is_null() {
                    tempto_ed = (*temparc).to_ed;
                    word = (*vt_array
                        .offset((*edge_array.offset(tempto_ed as isize)).from_vt as isize))
                    .kmer;
                    bal_word = reverseComplement(word, overlaplen);
                    if KmerSmaller(word, bal_word) != 0 {
                        found = search_kmerset2(KmerSetsNew, word, &raw mut node1) as boolean;
                    } else {
                        found = search_kmerset2(KmerSetsNew, bal_word, &raw mut node1) as boolean;
                    }
                    if found == 0 {
                        fprintf(
                            __stderrp,
                            b"When refreshing edges, 'from vertex' is not found, from_vt %d kmer \0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            (*edge_array.offset(tempto_ed as isize)).from_vt,
                        );
                        printKmerSeq(
                            __stderrp,
                            (*vt_array
                                .offset((*edge_array.offset(tempto_ed as isize)).from_vt as isize))
                            .kmer,
                        );
                        fprintf(
                            __stderrp,
                            b" .\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        exit(-(1 as ::core::ffi::c_int));
                    }
                    if !node1.is_null() && !node.is_null() {
                        checkindegree(3 as ::core::ffi::c_int, i, tempto_ed, node, node1, maxk);
                    }
                    temparc = (*temparc).next as *mut ARC;
                }
            }
            i = i.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    if count_noextend != 0 {
        fprintf(
            __stderrp,
            b"%d edge(s) not extended.\n\0" as *const u8 as *const ::core::ffi::c_char,
            count_noextend,
        );
    }
    let mut tempArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut tempBalArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut originalArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut temp_1: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut bal_temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut from: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut mid: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut to: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut count_arcdelete: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count_arcadd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arcmulti: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arcnotfound: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_uint;
    while i < arcBufferCount {
        from = *(*arcBuffer.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize);
        mid = *(*arcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize);
        to = *(*arcBuffer.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize);
        if from > num_ed || mid > num_ed_temp || to > num_ed {
            fprintf(
                __stderrp,
                b"Error : Edge id is out of range.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        originalArc = getArcBetween(from, to);
        if !originalArc.is_null() {
            arcmulti = (*originalArc).multiplicity as ::core::ffi::c_int;
            count_arcdelete += 1;
            let ref mut fresh29 = (*edge_array.offset(from as isize)).arcs;
            *fresh29 = deleteArc(
                (*edge_array.offset(from as isize)).arcs as *mut ARC,
                originalArc,
            ) as *mut arc;
            count_arcadd += 2 as ::core::ffi::c_int;
            add1Arc2(from, mid, arcmulti as ::core::ffi::c_uint);
            add1Arc2(mid, to, arcmulti as ::core::ffi::c_uint);
        } else {
            originalArc = getArcBetween(getTwinEdge(to), getTwinEdge(from));
            if !originalArc.is_null() {
                arcmulti = (*originalArc).multiplicity as ::core::ffi::c_int;
                count_arcdelete += 1;
                let ref mut fresh30 = (*edge_array.offset(getTwinEdge(to) as isize)).arcs;
                *fresh30 = deleteArc(
                    (*edge_array.offset(getTwinEdge(to) as isize)).arcs as *mut ARC,
                    originalArc,
                ) as *mut arc;
            } else {
                arcnotfound += 1;
                arcmulti = 2 as ::core::ffi::c_int;
            }
            count_arcadd += 2 as ::core::ffi::c_int;
            add1Arc2(from, mid, arcmulti as ::core::ffi::c_uint);
            add1Arc2(mid, to, arcmulti as ::core::ffi::c_uint);
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"Add edges to the graph: %d arc(s) deleted, %d arc(s) added.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count_arcdelete,
        count_arcadd,
    );
    if arcnotfound != 0 {
        fprintf(
            __stderrp,
            b"Warning : %d arc(s) are not found when checking.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            arcnotfound,
        );
    }
    arcBufferCount = 0 as ::core::ffi::c_uint;
    num_ed = num_ed_temp;
    free(*arcBuffer.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*arcBuffer.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*arcBuffer.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(arcBuffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn copy1Edge(mut source: *mut EDGE, mut target: *mut EDGE) {
    (*target).from_vt = (*source).from_vt;
    (*target).to_vt = (*source).to_vt;
    (*target).length = (*source).length;
    (*target).set_cvg((*source).cvg() as ::core::ffi::c_ushort);
    (*target).set_multi((*source).multi() as ::core::ffi::c_ushort);
    if !(*target).seq.is_null() {
        free((*target).seq as *mut ::core::ffi::c_void);
    }
    (*target).seq = (*source).seq;
    (*source).seq = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*target).arcs = (*source).arcs;
    (*source).arcs = ::core::ptr::null_mut::<arc>();
    (*target).set_deleted((*source).deleted() as ::core::ffi::c_ushort);
}
#[no_mangle]
pub unsafe extern "C" fn BaseEqual(
    mut ch1: ::core::ffi::c_char,
    mut ch2: ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if ch1 as ::core::ffi::c_int == ch2 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    } else if ch1 as ::core::ffi::c_int > ch2 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn EdgeEqual(
    mut prev: ::core::ffi::c_uint,
    mut next: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut length: ::core::ffi::c_int = (*edge_array.offset(prev as isize)).length;
    let mut ch1: ::core::ffi::c_char = 0;
    let mut ch2: ::core::ffi::c_char = 0;
    let mut equal: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < length {
        ch1 = ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"ACTG\0")
            [getCharInTightString((*edge_array.offset(prev as isize)).seq, i) as ::core::ffi::c_int
                as usize];
        ch2 = ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"ACTG\0")
            [getCharInTightString((*edge_array.offset(next as isize)).seq, i) as ::core::ffi::c_int
                as usize];
        equal = BaseEqual(ch1, ch2);
        if equal != 0 {
            return equal;
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn swapedge() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut bal_arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut temp_arc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut count_swap: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count_equal: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0
            || EdSameAsTwin(i) as ::core::ffi::c_int != 0)
        {
            if EdSmallerThanTwin(i) != 0 {
                if KmerLarger(
                    (*vt_array.offset((*edge_array.offset(i as isize)).from_vt as isize)).kmer,
                    (*vt_array.offset(
                        (*edge_array.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                            .from_vt as isize,
                    ))
                    .kmer,
                ) != 0
                {
                    count_swap += 1;
                    copyEdge(
                        i,
                        num_ed
                            .wrapping_add(1 as ::core::ffi::c_uint)
                            .wrapping_add(1 as ::core::ffi::c_uint),
                    );
                    copyEdge(
                        i.wrapping_add(1 as ::core::ffi::c_uint),
                        num_ed.wrapping_add(1 as ::core::ffi::c_uint),
                    );
                    copyEdge(num_ed.wrapping_add(1 as ::core::ffi::c_uint), i);
                    copyEdge(
                        num_ed
                            .wrapping_add(1 as ::core::ffi::c_uint)
                            .wrapping_add(1 as ::core::ffi::c_uint),
                        i.wrapping_add(1 as ::core::ffi::c_uint),
                    );
                    let ref mut fresh0 = *edge_array.offset(i as isize);
                    (*fresh0).set_bal_edge(2 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    let ref mut fresh1 =
                        *edge_array.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize);
                    (*fresh1).set_bal_edge(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    arc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
                    while !arc.is_null() {
                        (*(*arc).bal_arc).to_ed = i.wrapping_add(1 as ::core::ffi::c_uint);
                        arc = (*arc).next as *mut ARC;
                    }
                    arc = (*edge_array.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                        .arcs as *mut ARC;
                    while !arc.is_null() {
                        (*(*arc).bal_arc).to_ed = i;
                        arc = (*arc).next as *mut ARC;
                    }
                } else if KmerEqual(
                    (*vt_array.offset((*edge_array.offset(i as isize)).from_vt as isize)).kmer,
                    (*vt_array.offset(
                        (*edge_array.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                            .from_vt as isize,
                    ))
                    .kmer,
                ) != 0
                {
                    let mut temp: ::core::ffi::c_int =
                        EdgeEqual(i, i.wrapping_add(1 as ::core::ffi::c_uint));
                    if temp == 0 as ::core::ffi::c_int {
                        count_equal += 1;
                        let ref mut fresh2 = *edge_array.offset(i as isize);
                        (*fresh2).set_bal_edge(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                        delete1Edge(i.wrapping_add(1 as ::core::ffi::c_uint));
                        arc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
                        while !arc.is_null() {
                            (*(*arc).bal_arc).to_ed = i;
                            arc = (*arc).next as *mut ARC;
                        }
                        bal_arc = (*edge_array
                            .offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                        .arcs as *mut ARC;
                        let ref mut fresh3 = (*edge_array
                            .offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                        .arcs;
                        *fresh3 = ::core::ptr::null_mut::<arc>();
                        while !bal_arc.is_null() {
                            temp_arc = bal_arc;
                            bal_arc = (*bal_arc).next as *mut ARC;
                            if !(*edge_array.offset(i as isize)).arcs.is_null() {
                                let ref mut fresh4 = (*(*edge_array.offset(i as isize)).arcs).prev;
                                *fresh4 = temp_arc as *mut arc;
                            }
                            (*temp_arc).next = (*edge_array.offset(i as isize)).arcs;
                            let ref mut fresh5 = (*edge_array.offset(i as isize)).arcs;
                            *fresh5 = temp_arc as *mut arc;
                        }
                    } else if temp > 0 as ::core::ffi::c_int {
                        count_swap += 1;
                        copyEdge(
                            i,
                            num_ed
                                .wrapping_add(1 as ::core::ffi::c_uint)
                                .wrapping_add(1 as ::core::ffi::c_uint),
                        );
                        copyEdge(
                            i.wrapping_add(1 as ::core::ffi::c_uint),
                            num_ed.wrapping_add(1 as ::core::ffi::c_uint),
                        );
                        copyEdge(num_ed.wrapping_add(1 as ::core::ffi::c_uint), i);
                        copyEdge(
                            num_ed
                                .wrapping_add(1 as ::core::ffi::c_uint)
                                .wrapping_add(1 as ::core::ffi::c_uint),
                            i.wrapping_add(1 as ::core::ffi::c_uint),
                        );
                        let ref mut fresh6 = *edge_array.offset(i as isize);
                        (*fresh6).set_bal_edge(2 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                        let ref mut fresh7 =
                            *edge_array.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize);
                        (*fresh7).set_bal_edge(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                        arc = (*edge_array.offset(i as isize)).arcs as *mut ARC;
                        while !arc.is_null() {
                            (*(*arc).bal_arc).to_ed = i.wrapping_add(1 as ::core::ffi::c_uint);
                            arc = (*arc).next as *mut ARC;
                        }
                        arc = (*edge_array
                            .offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                        .arcs as *mut ARC;
                        while !arc.is_null() {
                            (*(*arc).bal_arc).to_ed = i;
                            arc = (*arc).next as *mut ARC;
                        }
                    }
                }
                i = i.wrapping_add(1);
            } else {
                delete1Edge(i);
                fprintf(
                    __stderrp,
                    b"Warning : Front edge %d is larger than %d.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    i.wrapping_add(1 as ::core::ffi::c_uint),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%d none-palindrome edge(s) swapped, %d palindrome edge(s) processed.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count_swap,
        count_equal,
    );
}
unsafe extern "C" fn cmp_seq(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut EDGE_SUB = ::core::ptr::null_mut::<EDGE_SUB>();
    let mut B: *mut EDGE_SUB = ::core::ptr::null_mut::<EDGE_SUB>();
    A = a as *mut EDGE_SUB;
    B = b as *mut EDGE_SUB;
    if KmerLarger(
        (*vt_array.offset((*A).from_vt as isize)).kmer,
        (*vt_array.offset((*B).from_vt as isize)).kmer,
    ) != 0
    {
        return 1 as ::core::ffi::c_int;
    } else if KmerSmaller(
        (*vt_array.offset((*A).from_vt as isize)).kmer,
        (*vt_array.offset((*B).from_vt as isize)).kmer,
    ) != 0
    {
        return -(1 as ::core::ffi::c_int);
    } else if *(*A).seq.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        > *(*B).seq.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    {
        return 1 as ::core::ffi::c_int;
    } else if *(*A).seq.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == *(*B).seq.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
    {
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        i = 1 as ::core::ffi::c_int;
        while i < (*A).length && i < (*B).length {
            if getCharInTightString((*A).seq, i) as ::core::ffi::c_int
                > getCharInTightString((*B).seq, i) as ::core::ffi::c_int
            {
                return 1 as ::core::ffi::c_int;
            } else if (getCharInTightString((*A).seq, i) as ::core::ffi::c_int)
                < getCharInTightString((*B).seq, i) as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
            i += 1;
        }
        if (*A).length == 0 as ::core::ffi::c_int || i == (*A).length && i < (*B).length {
            return -(1 as ::core::ffi::c_int);
        } else if (*B).length == 0 as ::core::ffi::c_int || i < (*A).length && i == (*B).length {
            return 1 as ::core::ffi::c_int;
        } else {
            printKmerSeq(__stderrp, (*vt_array.offset((*A).from_vt as isize)).kmer);
            fprintf(
                __stderrp,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printKmerSeq(__stderrp, (*vt_array.offset((*B).from_vt as isize)).kmer);
            fprintf(
                __stderrp,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            i = 0 as ::core::ffi::c_int;
            while i < (*A).length {
                fprintf(
                    __stderrp,
                    b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"ACTG\0")
                        [getCharInTightString((*A).seq, i) as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int,
                );
                i += 1;
            }
            fprintf(
                __stderrp,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            i = 0 as ::core::ffi::c_int;
            while i < (*B).length {
                fprintf(
                    __stderrp,
                    b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"ACTG\0")
                        [getCharInTightString((*B).seq, i) as ::core::ffi::c_int as usize]
                        as ::core::ffi::c_int,
                );
                i += 1;
            }
            fprintf(
                __stderrp,
                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                __stderrp,
                b"cmp_seq:\terr\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    } else {
        return -(1 as ::core::ffi::c_int);
    };
}
unsafe extern "C" fn copyOneEdge(mut target: *mut EDGE, mut source: *mut EDGE) {
    (*target).from_vt = (*source).from_vt;
    (*target).to_vt = (*source).to_vt;
    (*target).length = (*source).length;
    (*target).set_cvg((*source).cvg() as ::core::ffi::c_ushort);
    (*target).set_multi((*source).multi() as ::core::ffi::c_ushort);
    (*target).set_flag((*source).flag() as ::core::ffi::c_ushort);
    (*target).set_bal_edge((*source).bal_edge() as ::core::ffi::c_ushort);
    (*target).seq = (*source).seq;
    (*source).seq = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*target).arcs = (*source).arcs;
    (*source).arcs = ::core::ptr::null_mut::<arc>();
    (*target).markers = (*source).markers;
    (*source).markers = ::core::ptr::null_mut::<::core::ffi::c_longlong>();
    (*target).set_deleted((*source).deleted() as ::core::ffi::c_ushort);
}
unsafe extern "C" fn updateArcToEd(mut ed_index: ::core::ffi::c_uint) {
    let mut arc: *mut ARC = (*edge_array.offset(ed_index as isize)).arcs as *mut ARC;
    while !arc.is_null() {
        (*arc).to_ed = *index_array.offset((*arc).to_ed as isize);
        arc = (*arc).next as *mut ARC;
    }
}
#[no_mangle]
pub unsafe extern "C" fn sortedge() {
    let mut index: ::core::ffi::c_uint = 0;
    let mut sort_edge: *mut EDGE_SUB = ::core::ptr::null_mut::<EDGE_SUB>();
    sort_edge = ckalloc(
        (::core::mem::size_of::<EDGE_SUB>() as usize)
            .wrapping_mul(num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut EDGE_SUB;
    let mut i: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
    index = 1 as ::core::ffi::c_uint;
    while index <= num_ed {
        (*sort_edge.offset(i as isize)).from_vt = (*edge_array.offset(index as isize)).from_vt;
        let ref mut fresh9 = (*sort_edge.offset(i as isize)).seq;
        *fresh9 = (*edge_array.offset(index as isize)).seq;
        (*sort_edge.offset(i as isize)).to_vt = index;
        (*sort_edge.offset(i as isize)).length = (*edge_array.offset(index as isize)).length;
        i = i.wrapping_add(1);
        if EdSameAsTwin(index) == 0 {
            index = index.wrapping_add(1);
        }
        index = index.wrapping_add(1);
    }
    qsort(
        sort_edge.offset(1 as ::core::ffi::c_int as isize) as *mut EDGE_SUB
            as *mut ::core::ffi::c_void,
        i.wrapping_sub(1 as ::core::ffi::c_uint) as size_t,
        ::core::mem::size_of::<EDGE_SUB>() as size_t,
        Some(
            cmp_seq
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    index_array = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let mut new_index: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
    let mut old_index: ::core::ffi::c_uint = 0;
    index = 1 as ::core::ffi::c_uint;
    while index <= i.wrapping_sub(1 as ::core::ffi::c_uint) {
        old_index = (*sort_edge.offset(index as isize)).to_vt;
        let ref mut fresh10 = (*sort_edge.offset(index as isize)).seq;
        *fresh10 = ::core::ptr::null_mut::<::core::ffi::c_char>();
        let fresh11 = new_index;
        new_index = new_index.wrapping_add(1);
        *index_array.offset(old_index as isize) = fresh11;
        if EdSameAsTwin(old_index) == 0 {
            let fresh12 = new_index;
            new_index = new_index.wrapping_add(1);
            *index_array.offset(old_index.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
                fresh12;
        }
        index = index.wrapping_add(1);
    }
    let mut copy_array: *mut bool = ckalloc(
        (::core::mem::size_of::<bool>() as usize)
            .wrapping_mul(num_ed.wrapping_add(1 as ::core::ffi::c_uint) as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut bool;
    let mut old_edge: *mut EDGE =
        ckalloc(::core::mem::size_of::<EDGE>() as ::core::ffi::c_ulonglong) as *mut EDGE;
    let mut new_edge: *mut EDGE =
        ckalloc(::core::mem::size_of::<EDGE>() as ::core::ffi::c_ulonglong) as *mut EDGE;
    let mut next_index: ::core::ffi::c_uint = 0;
    index = 1 as ::core::ffi::c_uint;
    while index <= num_ed {
        if !*copy_array.offset(index as isize) {
            next_index = index;
            new_index = *index_array.offset(next_index as isize);
            if !*copy_array.offset(next_index as isize) {
                if *copy_array.offset(new_index as isize) {
                    fprintf(
                        __stderrp,
                        b"Copy error: never reach here.\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                *copy_array.offset(next_index as isize) = 1 as ::core::ffi::c_int != 0;
                if next_index != new_index {
                    copyOneEdge(old_edge, edge_array.offset(new_index as isize) as *mut EDGE);
                    copyOneEdge(
                        edge_array.offset(new_index as isize) as *mut EDGE,
                        edge_array.offset(next_index as isize) as *mut EDGE,
                    );
                }
                updateArcToEd(new_index);
                next_index = new_index;
                new_index = *index_array.offset(next_index as isize);
                while !*copy_array.offset(next_index as isize) {
                    if next_index == new_index {
                        fprintf(
                            __stderrp,
                            b"Index error: never reach here.\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    *copy_array.offset(next_index as isize) = 1 as ::core::ffi::c_int != 0;
                    copyOneEdge(new_edge, edge_array.offset(new_index as isize) as *mut EDGE);
                    copyOneEdge(edge_array.offset(new_index as isize) as *mut EDGE, old_edge);
                    updateArcToEd(new_index);
                    copyOneEdge(old_edge, new_edge);
                    next_index = new_index;
                    new_index = *index_array.offset(next_index as isize);
                }
            }
        }
        index = index.wrapping_add(1);
    }
    free(copy_array as *mut ::core::ffi::c_void);
    free(old_edge as *mut ::core::ffi::c_void);
    free(new_edge as *mut ::core::ffi::c_void);
    free(index_array as *mut ::core::ffi::c_void);
    free(sort_edge as *mut ::core::ffi::c_void);
    fprintf(
        __stderrp,
        b"%d edge(s) sorted.\n\0" as *const u8 as *const ::core::ffi::c_char,
        num_ed,
    );
}
#[no_mangle]
pub unsafe extern "C" fn delete0Edge() {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut arc_left: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut arc_right: *mut ARC = ::core::ptr::null_mut::<ARC>();
    arcBufferCount = 0 as ::core::ffi::c_uint;
    arcBuffer = ckalloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_uint>() as usize).wrapping_mul(3 as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_uint;
    let ref mut fresh18 = *arcBuffer.offset(0 as ::core::ffi::c_int as isize);
    *fresh18 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let ref mut fresh19 = *arcBuffer.offset(1 as ::core::ffi::c_int as isize);
    *fresh19 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let ref mut fresh20 = *arcBuffer.offset(2 as ::core::ffi::c_int as isize);
    *fresh20 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0
            || EdSameAsTwin(i) as ::core::ffi::c_int != 0)
        {
            if (*edge_array.offset(i as isize)).length == 0 as ::core::ffi::c_int {
                arc_left = (*edge_array.offset(i.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                    .arcs as *mut ARC;
                while !arc_left.is_null() {
                    arc_right = (*edge_array.offset(i as isize)).arcs as *mut ARC;
                    while !arc_right.is_null() {
                        *(*arcBuffer.offset(0 as ::core::ffi::c_int as isize))
                            .offset(arcBufferCount as isize) = getTwinEdge((*arc_left).to_ed);
                        *(*arcBuffer.offset(1 as ::core::ffi::c_int as isize))
                            .offset(arcBufferCount as isize) = (*arc_left)
                            .multiplicity
                            .wrapping_add((*arc_right).multiplicity)
                            .wrapping_add(1 as ::core::ffi::c_uint)
                            .wrapping_div(2 as ::core::ffi::c_uint);
                        let fresh21 = arcBufferCount;
                        arcBufferCount = arcBufferCount.wrapping_add(1);
                        *(*arcBuffer.offset(2 as ::core::ffi::c_int as isize))
                            .offset(fresh21 as isize) = (*arc_right).to_ed;
                        arc_right = (*arc_right).next as *mut ARC;
                    }
                    arc_left = (*arc_left).next as *mut ARC;
                }
            }
            i = i.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    let mut from: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut multi: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut to: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut count_edgedelete: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count_arcadd: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() as ::core::ffi::c_int != 0
            || EdSameAsTwin(i) as ::core::ffi::c_int != 0)
        {
            if (*edge_array.offset(i as isize)).length == 0 as ::core::ffi::c_int {
                destroyEdge2(i);
                count_edgedelete += 2 as ::core::ffi::c_int;
            }
        }
        i = i.wrapping_add(1);
    }
    removeDeadArcs2();
    i = 0 as ::core::ffi::c_uint;
    while i < arcBufferCount {
        from = *(*arcBuffer.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize);
        multi = *(*arcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize);
        to = *(*arcBuffer.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize);
        if from == 0 as ::core::ffi::c_uint || to == 0 as ::core::ffi::c_uint {
            fprintf(
                __stderrp,
                b"Error : Edge id is zero.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else if from > num_ed || to > num_ed {
            fprintf(
                __stderrp,
                b"Error : Edge id is out of range.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            count_arcadd += 1;
            add1Arc2(from, to, multi);
        }
        i = i.wrapping_add(1);
    }
    arcBufferCount = 0 as ::core::ffi::c_uint;
    fprintf(
        __stderrp,
        b"%d edge(s) in length of 0, %d arc(s) added.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        count_edgedelete,
        count_arcadd,
    );
    free(*arcBuffer.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*arcBuffer.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*arcBuffer.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(arcBuffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn fresh(mut maxk: ::core::ffi::c_int) {
    let mut num: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut arc_temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    newfoundcount = 0 as ::core::ffi::c_longlong;
    newnotfoundcount = 0 as ::core::ffi::c_longlong;
    edgeaddnumber = 0 as ::core::ffi::c_longlong;
    freshEdge(maxk);
    fprintf(
        __stderrp,
        b"Refresh edge: %lld edge(s) added.\n\0" as *const u8 as *const ::core::ffi::c_char,
        edgeaddnumber,
    );
    if newnotfoundcount != 0 {
        fprintf(
            __stderrp,
            b"Refresh edge: %d kmer(s) found.\n\0" as *const u8 as *const ::core::ffi::c_char,
            newfoundcount,
        );
        fprintf(
            __stderrp,
            b"Refresh edge: %d kmer(s) not found.\n\0" as *const u8 as *const ::core::ffi::c_char,
            newnotfoundcount,
        );
    }
    if overlaplen + step > maxk {
        delete0Edge();
    }
    swapedge();
    compactEdgeArray();
}
#[no_mangle]
pub unsafe extern "C" fn statistics(mut ed_array: *mut EDGE, mut ed_num: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut length_array: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<::core::ffi::c_uint>();
    let mut flag: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut len_c: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut N90: ::core::ffi::c_longlong = 0;
    let mut N50: ::core::ffi::c_longlong = 0;
    let mut signI: ::core::ffi::c_int = 0;
    length_array = ckalloc(
        (ed_num as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    len_c = 0 as ::core::ffi::c_int;
    count = len_c;
    i = 1 as ::core::ffi::c_uint;
    while i <= ed_num {
        if (*ed_array.offset(i as isize)).length + overlaplen - 1 as ::core::ffi::c_int >= len_bar {
            let fresh17 = len_c;
            len_c = len_c + 1;
            *length_array.offset(fresh17 as isize) =
                ((*ed_array.offset(i as isize)).length + overlaplen - 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint;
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
    fprintf(
        __stderrp,
        b"The longest length is %d bp, \0" as *const u8 as *const ::core::ffi::c_char,
        *length_array.offset((len_c - 1 as ::core::ffi::c_int) as isize),
    );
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
                b"contig N50 is %d bp, \0" as *const u8 as *const ::core::ffi::c_char,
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
    free(length_array as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn sort_arc(mut list: *mut ARC) -> *mut ARC {
    if list.is_null() {
        return list;
    }
    let mut head: *mut ARC =
        ckalloc(::core::mem::size_of::<ARC>() as ::core::ffi::c_ulonglong) as *mut ARC;
    (*head).next = list as *mut arc;
    (*list).prev = head as *mut arc;
    let mut curr: *mut ARC = list;
    let mut temp: *mut ARC = list;
    let mut temp1: *mut ARC = ::core::ptr::null_mut::<ARC>();
    while !curr.is_null() {
        temp = curr;
        if !temp.is_null() {
            temp1 = (*temp).next as *mut ARC;
            while !temp1.is_null() {
                if (*temp).to_ed > (*temp1).to_ed {
                    temp = temp1;
                }
                temp1 = (*temp1).next as *mut ARC;
            }
        }
        if !temp.is_null() && temp != curr {
            if !(*temp).next.is_null() {
                (*(*temp).prev).next = (*temp).next;
                (*(*temp).next).prev = (*temp).prev;
            } else {
                (*(*temp).prev).next = ::core::ptr::null_mut::<arc>();
            }
            (*temp).next = curr as *mut arc;
            (*temp).prev = (*curr).prev;
            (*(*curr).prev).next = temp as *mut arc;
            (*curr).prev = temp as *mut arc;
        } else {
            curr = (*curr).next as *mut ARC;
        }
    }
    list = (*head).next as *mut ARC;
    (*list).prev = ::core::ptr::null_mut::<arc>();
    (*head).next = ::core::ptr::null_mut::<arc>();
    free(head as *mut ::core::ffi::c_void);
    return list;
}
#[no_mangle]
pub unsafe extern "C" fn freshArc() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut arc_temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut parc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() != 0) {
            let ref mut fresh13 = (*edge_array.offset(i as isize)).arcs;
            *fresh13 = sort_arc((*edge_array.offset(i as isize)).arcs as *mut ARC) as *mut arc;
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"Arcs sorted.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn deleteUnlikeArc() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal: ::core::ffi::c_uint = 0;
    let mut arc_temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_uint;
    while i < delarcBufferCount {
        arc_temp = getArcBetween(
            *(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
            *(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize),
        );
        if !arc_temp.is_null() {
            let ref mut fresh53 = (*edge_array.offset(
                *(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize)
                    as isize,
            ))
            .arcs;
            *fresh53 = deleteArc(
                (*edge_array.offset(
                    *(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize)
                        as isize,
                ))
                .arcs as *mut ARC,
                arc_temp,
            ) as *mut arc;
            count += 1;
        }
        arc_temp = getArcBetween(
            getTwinEdge(
                *(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize),
            ),
            getTwinEdge(
                *(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
            ),
        );
        if !arc_temp.is_null() {
            let ref mut fresh54 = (*edge_array.offset(getTwinEdge(
                *(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize),
            ) as isize))
            .arcs;
            *fresh54 = deleteArc(
                (*edge_array.offset(getTwinEdge(
                    *(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize),
                ) as isize))
                .arcs as *mut ARC,
                arc_temp,
            ) as *mut arc;
            count += 1;
        }
        i = i.wrapping_add(1);
    }
    fprintf(
        __stderrp,
        b"%d unreliable arc(s) deleted.\n\0" as *const u8 as *const ::core::ffi::c_char,
        count,
    );
    free(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(delarcBuffer as *mut ::core::ffi::c_void);
    delarcBufferCount = 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn forward(mut index: ::core::ffi::c_uint, mut first: ::core::ffi::c_int) {
    let mut fArc: *mut ARC = ::core::ptr::null_mut::<ARC>();
    let mut temp: *mut ARC = ::core::ptr::null_mut::<ARC>();
    fArc = (*edge_array.offset(index as isize)).arcs as *mut ARC;
    let mut twin: ::core::ffi::c_uint = getTwinEdge(index);
    if (*edge_array.offset(index as isize)).multi() as ::core::ffi::c_int != 1 as ::core::ffi::c_int
    {
        let ref mut fresh64 = *edge_array.offset(index as isize);
        (*fresh64).set_multi(2 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    }
    if (*edge_array.offset(twin as isize)).multi() as ::core::ffi::c_int != 1 as ::core::ffi::c_int
    {
        let ref mut fresh65 = *edge_array.offset(twin as isize);
        (*fresh65).set_multi(2 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    }
    let ref mut fresh66 = *edge_array.offset(index as isize);
    (*fresh66).set_flag(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    let ref mut fresh67 = *edge_array.offset(twin as isize);
    (*fresh67).set_flag(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    while !fArc.is_null() {
        temp = fArc;
        fArc = (*fArc).next as *mut ARC;
        *(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize))
            .offset(delarcBufferCount as isize) = index;
        let fresh68 = delarcBufferCount;
        delarcBufferCount = delarcBufferCount.wrapping_add(1);
        *(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(fresh68 as isize) =
            (*temp).to_ed;
        if (*edge_array.offset((*temp).to_ed as isize)).flag() != 0 {
            continue;
        }
        forward(getTwinEdge((*temp).to_ed), 0 as ::core::ffi::c_int);
    }
}
unsafe extern "C" fn getUnlikeArc() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut bal: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() != 0) {
            if EdSameAsTwin(i) != 0 {
                let ref mut fresh55 = *edge_array.offset(i as isize);
                (*fresh55).set_multi(1 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
            }
        }
        i = i.wrapping_add(1);
    }
    delarcBuffer = ckalloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_uint>() as usize).wrapping_mul(2 as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_uint;
    let ref mut fresh56 = *delarcBuffer.offset(0 as ::core::ffi::c_int as isize);
    *fresh56 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let ref mut fresh57 = *delarcBuffer.offset(1 as ::core::ffi::c_int as isize);
    *fresh57 = ckalloc(
        (::core::mem::size_of::<::core::ffi::c_uint>() as usize)
            .wrapping_mul(num_ed as usize)
            .wrapping_mul(3 as usize) as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_uint;
    let mut last: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut curr: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        if !((*edge_array.offset(i as isize)).deleted() != 0) {
            if (*edge_array.offset(i as isize)).multi() as ::core::ffi::c_int
                == 1 as ::core::ffi::c_int
            {
                last = delarcBufferCount;
                forward(i, 1 as ::core::ffi::c_int);
                if EdSameAsTwin(i) == 0 {
                    forward(getTwinEdge(i), 1 as ::core::ffi::c_int);
                    i = i.wrapping_add(1);
                }
                curr = delarcBufferCount;
                let mut j: ::core::ffi::c_uint = 0;
                let ref mut fresh58 = *edge_array.offset(i as isize);
                (*fresh58).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                let ref mut fresh59 = *edge_array.offset(getTwinEdge(i) as isize);
                (*fresh59).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                j = last;
                while j < curr {
                    let ref mut fresh60 = *edge_array.offset(
                        *(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize)).offset(j as isize)
                            as isize,
                    );
                    (*fresh60).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    let ref mut fresh61 = *edge_array.offset(getTwinEdge(
                        *(*delarcBuffer.offset(0 as ::core::ffi::c_int as isize))
                            .offset(j as isize),
                    ) as isize);
                    (*fresh61).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    let ref mut fresh62 = *edge_array.offset(
                        *(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize)).offset(j as isize)
                            as isize,
                    );
                    (*fresh62).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    let ref mut fresh63 = *edge_array.offset(getTwinEdge(
                        *(*delarcBuffer.offset(1 as ::core::ffi::c_int as isize))
                            .offset(j as isize),
                    ) as isize);
                    (*fresh63).set_flag(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
                    j = j.wrapping_add(1);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn Iterate(
    mut libfile: *mut ::core::ffi::c_char,
    mut graph: *mut ::core::ffi::c_char,
    mut maxk: ::core::ffi::c_int,
    mut M: ::core::ffi::c_int,
) {
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    let mut time_bef: time_t = 0;
    let mut time_aft: time_t = 0;
    let mut inner_start: time_t = 0;
    let mut inner_stop: time_t = 0;
    time(&raw mut start_t);
    let mut i: ::core::ffi::c_uint = 0;
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        let ref mut fresh14 = *edge_array.offset(i as isize);
        (*fresh14).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        i = i.wrapping_add(1);
    }
    let mut cutlen: ::core::ffi::c_int = 2 as ::core::ffi::c_int * overlaplen;
    let mut mink: ::core::ffi::c_int = overlaplen;
    overlaplen += step;
    nowstep2 = step;
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    statistics(edge_array, num_ed);
    fprintf(
        __stderrp,
        b"\nIteration start.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut round: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while overlaplen <= maxk {
        let mut j: ::core::ffi::c_uint = 0;
        time(&raw mut inner_start);
        WORDFILTER = createFilter(overlaplen);
        fprintf(
            __stderrp,
            b"\n***************************\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        let fresh15 = round;
        round = round + 1;
        fprintf(
            __stderrp,
            b"Iteration %d, kmer: %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            fresh15,
            overlaplen,
        );
        fprintf(
            __stderrp,
            b"Edge number: %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            num_ed,
        );
        time(&raw mut time_bef);
        fprintf(
            __stderrp,
            b"Construct %dmer graph.\n\0" as *const u8 as *const ::core::ffi::c_char,
            overlaplen,
        );
        buildGraphHash();
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on building hash graph: %ds.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
        time(&raw mut time_bef);
        fprintf(
            __stderrp,
            b"\nAdd arcs to graph.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        addArc(libfile, graph, flag, maxk - overlaplen, maxk);
        getUnlikeArc();
        deleteUnlikeArc();
        flag += 1;
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on adding arcs: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
        time(&raw mut time_bef);
        fprintf(
            __stderrp,
            b"Sort arcs.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        freshArc();
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on sorting arcs: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
        if deLowEdge != 0 {
            time(&raw mut time_bef);
            fprintf(
                __stderrp,
                b"\nRemove weak edges and low coverage edges.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            removeWeakEdges2(cutlen, 1 as ::core::ffi::c_uint, mink);
            removeLowCovEdges2(
                cutlen,
                deLowEdge as ::core::ffi::c_ushort,
                mink,
                0 as boolean,
            );
            time(&raw mut time_aft);
            fprintf(
                __stderrp,
                b"Time spent on removing Edges: %ds\n\0" as *const u8 as *const ::core::ffi::c_char,
                (time_aft - time_bef) as ::core::ffi::c_int,
            );
        }
        if overlaplen + step > maxk {
            time(&raw mut time_bef);
            fprintf(
                __stderrp,
                b"Cut tips of the graph.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            cutTipsInGraph2(cutlen, 0 as boolean, 0 as boolean);
            time(&raw mut time_aft);
            fprintf(
                __stderrp,
                b"Time spent on cutting tips: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
                (time_aft - time_bef) as ::core::ffi::c_int,
            );
        }
        time(&raw mut time_bef);
        fprintf(
            __stderrp,
            b"Refresh edges.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        fresh(maxk);
        time(&raw mut time_aft);
        fprintf(
            __stderrp,
            b"Time spent on refreshing edges: %ds.\n\0" as *const u8 as *const ::core::ffi::c_char,
            (time_aft - time_bef) as ::core::ffi::c_int,
        );
        free_kmerset2(KmerSetsNew);
        overlaplen += step;
        nowstep2 += step;
        statistics(edge_array, num_ed);
        time(&raw mut inner_stop);
        fprintf(
            __stderrp,
            b"Time spent on this round: %dm.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            (inner_stop - inner_start) as ::core::ffi::c_int / 60 as ::core::ffi::c_int,
        );
    }
    i = 1 as ::core::ffi::c_uint;
    while i <= num_ed {
        let ref mut fresh16 = *edge_array.offset(i as isize);
        (*fresh16).set_multi(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
        i = i.wrapping_add(1);
    }
    overlaplen = maxk;
    time(&raw mut stop_t);
    fprintf(
        __stderrp,
        b"Iteration finished.\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        __stderrp,
        b"Time spent on iteration: %dm.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int / 60 as ::core::ffi::c_int,
    );
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
