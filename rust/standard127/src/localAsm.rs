use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn memset(
        __b: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __len: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn time(_: *mut time_t) -> time_t;
    fn darrayPut(
        darray: *mut DARRAY,
        index: ::core::ffi::c_longlong,
    ) -> *mut ::core::ffi::c_void;
    fn darrayGet(
        darray: *mut DARRAY,
        index: ::core::ffi::c_longlong,
    ) -> *mut ::core::ffi::c_void;
    fn init_kmerset(
        init_size: ubyte8,
        load_factor: ::core::ffi::c_float,
    ) -> *mut KmerSet;
    fn search_kmerset(
        set: *mut KmerSet,
        seq: Kmer,
        rs: *mut *mut kmer_t,
    ) -> ::core::ffi::c_int;
    fn put_kmerset(
        set: *mut KmerSet,
        seq: Kmer,
        left: ubyte,
        right: ubyte,
        kmer_p: *mut *mut kmer_t,
    ) -> ::core::ffi::c_int;
    fn free_kmerset(set: *mut KmerSet);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn reverseComplementSeq(
        seq: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        bal_seq: *mut ::core::ffi::c_char,
    );
    fn getCharInTightString(
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    ) -> ::core::ffi::c_char;
    fn writeChar2tightString(
        nt: ::core::ffi::c_char,
        tightSeq: *mut ::core::ffi::c_char,
        pos: ::core::ffi::c_int,
    );
    fn PrintKmer(fp: *mut FILE, kmer: Kmer);
    fn getTwinCtg(ctg: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn createFilter(overlaplen: ::core::ffi::c_int) -> Kmer;
    fn KmerLarger(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerEqual(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerAnd(kmer1: Kmer, kmer2: Kmer) -> Kmer;
    fn KmerLeftBitMoveBy2(word: Kmer) -> Kmer;
    fn KmerRightBitMoveBy2(word: Kmer) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn lastCharInKmer(kmer: Kmer) -> ::core::ffi::c_char;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut contig_array: *mut CONTIG;
    static mut readSeqInGap: *mut DARRAY;
    static mut GLDiff: ::core::ffi::c_int;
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
pub type time_t = __darwin_time_t;
pub type boolean = ::core::ffi::c_char;
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
pub type ubyte = ::core::ffi::c_uchar;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dynamic_array {
    pub array: *mut ::core::ffi::c_void,
    pub array_size: ::core::ffi::c_longlong,
    pub item_size: size_t,
    pub item_c: ::core::ffi::c_longlong,
}
pub type DARRAY = dynamic_array;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer {
    pub high1: ::core::ffi::c_ulonglong,
    pub low1: ::core::ffi::c_ulonglong,
    pub high2: ::core::ffi::c_ulonglong,
    pub low2: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct connection {
    pub contigID: ::core::ffi::c_uint,
    pub gapLen: ::core::ffi::c_int,
    pub maxGap: ::core::ffi::c_ushort,
    pub minGap: ::core::ffi::c_uchar,
    #[bitfield(name = "bySmall", ty = "::core::ffi::c_uchar", bits = "0..=0")]
    #[bitfield(name = "weakPoint", ty = "::core::ffi::c_uchar", bits = "1..=1")]
    #[bitfield(name = "smallIns", ty = "::core::ffi::c_uchar", bits = "2..=2")]
    #[bitfield(name = "newIns", ty = "::core::ffi::c_uchar", bits = "3..=3")]
    pub bySmall_weakPoint_smallIns_newIns: [u8; 1],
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
    #[bitfield(name = "bubbleInScaff", ty = "::core::ffi::c_uchar", bits = "6..=6")]
    pub bal_edge_mask_flag_multi_inSubGraph_bubbleInScaff: [u8; 1],
    pub seq: *mut ::core::ffi::c_char,
    pub downwardConnect: *mut CONNECT,
    pub arcs: *mut preARC,
    pub closeReads: *mut STACK,
}
pub type CONTIG = contig;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct read_nearby {
    pub len: ::core::ffi::c_int,
    pub dis: ::core::ffi::c_int,
    pub seqStarter: ::core::ffi::c_longlong,
}
pub type READNEARBY = read_nearby;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct ctg4scaf {
    pub ctgID: ::core::ffi::c_uint,
    pub start: ::core::ffi::c_int,
    pub end: ::core::ffi::c_int,
    #[bitfield(name = "cutHead", ty = "::core::ffi::c_uint", bits = "0..=7")]
    #[bitfield(name = "cutTail", ty = "::core::ffi::c_uint", bits = "8..=14")]
    #[bitfield(name = "scaftig_start", ty = "::core::ffi::c_uint", bits = "15..=15")]
    #[bitfield(name = "mask", ty = "::core::ffi::c_uint", bits = "16..=16")]
    #[bitfield(name = "gapSeqLen", ty = "::core::ffi::c_uint", bits = "17..=31")]
    pub cutHead_cutTail_scaftig_start_mask_gapSeqLen: [u8; 4],
    pub gapSeqOffset: ::core::ffi::c_int,
}
pub type CTGinSCAF = ctg4scaf;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct l_link_pack {
    #[bitfield(name = "l_links", ty = "ubyte4", bits = "0..=23")]
    #[bitfield(name = "covs", ty = "ubyte4", bits = "24..=31")]
    pub l_links_covs: [u8; 4],
}
pub type L_link_pack = l_link_pack;
#[derive(Copy, Clone)]
#[repr(C)]
pub union l_link_union {
    pub l_links: L_link_pack,
    pub edgeId: ubyte4,
    pub contigId: ubyte4,
}
pub type L_link_union = l_link_union;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct kmer_st {
    pub seq: Kmer,
    pub l_links: L_link_union,
    #[bitfield(name = "r_links", ty = "ubyte4", bits = "0..=23")]
    #[bitfield(name = "linear", ty = "ubyte4", bits = "24..=24")]
    #[bitfield(name = "deleted", ty = "ubyte4", bits = "25..=25")]
    #[bitfield(name = "checked", ty = "ubyte4", bits = "26..=26")]
    #[bitfield(name = "single", ty = "ubyte4", bits = "27..=27")]
    #[bitfield(name = "twin", ty = "ubyte4", bits = "28..=29")]
    #[bitfield(name = "inEdge", ty = "ubyte4", bits = "30..=31")]
    pub r_links_linear_deleted_checked_single_twin_inEdge: [u8; 4],
}
pub type kmer_t = kmer_st;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmerSet_st {
    pub array: *mut kmer_t,
    pub flags: *mut ubyte4,
    pub size: ubyte8,
    pub count: ubyte8,
    pub max: ubyte8,
    pub load_factor: ::core::ffi::c_float,
    pub iter_ptr: ubyte8,
}
pub type KmerSet = kmerSet_st;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const EDGE_BIT_SIZE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const EDGE_XOR_MASK: ::core::ffi::c_uint = 0x3f as ::core::ffi::c_uint;
pub const CTGendLen: ::core::ffi::c_int = 35 as ::core::ffi::c_int;
pub const UPlimit: ::core::ffi::c_int = 5000 as ::core::ffi::c_int;
pub const MaxRouteNum: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
unsafe extern "C" fn prevKmerLocal(
    mut next: Kmer,
    mut ch: ::core::ffi::c_char,
    mut overlap: ::core::ffi::c_int,
) -> Kmer {
    let mut word: Kmer = KmerRightBitMoveBy2(next);
    if 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
        < 64 as ::core::ffi::c_int
    {
        word.low2
            |= ((ch as ubyte8)
                << 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int))
                as ::core::ffi::c_ulonglong;
    }
    if 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
        >= 64 as ::core::ffi::c_int
        && 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
            < 128 as ::core::ffi::c_int
    {
        word.high2
            |= ((ch as ubyte8)
                << 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
                    - 64 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
    }
    if 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
        >= 128 as ::core::ffi::c_int
        && 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
            < 192 as ::core::ffi::c_int
    {
        word.low1
            |= ((ch as ubyte8)
                << 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
                    - 128 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
    }
    if 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
        >= 192 as ::core::ffi::c_int
        && 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
            < 256 as ::core::ffi::c_int
    {
        word.high1
            |= ((ch as ubyte8)
                << 2 as ::core::ffi::c_int * (overlap - 1 as ::core::ffi::c_int)
                    - 192 as ::core::ffi::c_int) as ::core::ffi::c_ulonglong;
    }
    return word;
}
unsafe extern "C" fn nextKmerLocal(
    mut prev: Kmer,
    mut ch: ::core::ffi::c_char,
    mut WordFilter: Kmer,
) -> Kmer {
    let mut word: Kmer = KmerLeftBitMoveBy2(prev);
    word = KmerAnd(word, WordFilter);
    word.low2 |= ch as ::core::ffi::c_ulonglong;
    return word;
}
unsafe extern "C" fn singleKmer(
    mut t: ::core::ffi::c_int,
    mut kset: *mut KmerSet,
    mut flag: ::core::ffi::c_int,
    mut kmerBuffer: *mut Kmer,
    mut prevcBuffer: *mut ::core::ffi::c_char,
    mut nextcBuffer: *mut ::core::ffi::c_char,
) {
    let mut pos: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    put_kmerset(
        kset,
        *kmerBuffer.offset(t as isize),
        *prevcBuffer.offset(t as isize) as ubyte,
        *nextcBuffer.offset(t as isize) as ubyte,
        &raw mut pos,
    );
    if (*pos).inEdge() as ::core::ffi::c_int == flag {
        return
    } else if (*pos).inEdge() as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        (*pos).set_inEdge(flag as ubyte4 as ubyte4);
    } else if (*pos).inEdge() as ::core::ffi::c_int == 1 as ::core::ffi::c_int
        && flag == 2 as ::core::ffi::c_int
    {
        (*pos).set_inEdge(3 as ubyte4 as ubyte4);
    } else if (*pos).inEdge() as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        && flag == 1 as ::core::ffi::c_int
    {
        (*pos).set_inEdge(3 as ubyte4 as ubyte4);
    }
}
unsafe extern "C" fn putKmer2DBgraph(
    mut kset: *mut KmerSet,
    mut flag: ::core::ffi::c_int,
    mut kmer_c: ::core::ffi::c_int,
    mut kmerBuffer: *mut Kmer,
    mut prevcBuffer: *mut ::core::ffi::c_char,
    mut nextcBuffer: *mut ::core::ffi::c_char,
) {
    let mut t: ::core::ffi::c_int = 0;
    t = 0 as ::core::ffi::c_int;
    while t < kmer_c {
        singleKmer(t, kset, flag, kmerBuffer, prevcBuffer, nextcBuffer);
        t += 1;
    }
}
unsafe extern "C" fn getSeqFromRead(
    mut read: READNEARBY,
    mut src_seq: *mut ::core::ffi::c_char,
) {
    let mut len_seq: ::core::ffi::c_int = read.len;
    let mut j: ::core::ffi::c_int = 0;
    let mut tightSeq: *mut ::core::ffi::c_char = darrayGet(readSeqInGap, read.seqStarter)
        as *mut ::core::ffi::c_char;
    j = 0 as ::core::ffi::c_int;
    while j < len_seq {
        *src_seq.offset(j as isize) = getCharInTightString(tightSeq, j);
        j += 1;
    }
}
unsafe extern "C" fn chopKmer4Ctg(
    mut kmerCtg: *mut Kmer,
    mut lenCtg: ::core::ffi::c_int,
    mut overlap: ::core::ffi::c_int,
    mut src_seq: *mut ::core::ffi::c_char,
    mut WORDF: Kmer,
) {
    let mut index: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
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
    index = 0 as ::core::ffi::c_int;
    while index < overlap {
        word = KmerLeftBitMoveBy2(word);
        word.low2 |= *src_seq.offset(index as isize) as ::core::ffi::c_ulonglong;
        index += 1;
    }
    index = 0 as ::core::ffi::c_int;
    let fresh0 = index;
    index = index + 1;
    *kmerCtg.offset(fresh0 as isize) = word;
    j = 1 as ::core::ffi::c_int;
    while j <= lenCtg - overlap {
        word = nextKmerLocal(
            word,
            *src_seq.offset((j - 1 as ::core::ffi::c_int + overlap) as isize),
            WORDF,
        );
        let fresh1 = index;
        index = index + 1;
        *kmerCtg.offset(fresh1 as isize) = word;
        j += 1;
    }
}
unsafe extern "C" fn chopKmer4read(
    mut len_seq: ::core::ffi::c_int,
    mut overlap: ::core::ffi::c_int,
    mut src_seq: *mut ::core::ffi::c_char,
    mut bal_seq: *mut ::core::ffi::c_char,
    mut kmerBuffer: *mut Kmer,
    mut prevcBuffer: *mut ::core::ffi::c_char,
    mut nextcBuffer: *mut ::core::ffi::c_char,
    mut kmer_c: *mut ::core::ffi::c_int,
    mut WORDF: Kmer,
) {
    let mut j: ::core::ffi::c_int = 0;
    let mut bal_j: ::core::ffi::c_int = 0;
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
    let mut index: ::core::ffi::c_int = 0;
    let mut InvalidCh: ::core::ffi::c_char = 4 as ::core::ffi::c_char;
    if len_seq < overlap + 1 as ::core::ffi::c_int {
        *kmer_c = 0 as ::core::ffi::c_int;
        return;
    }
    word.low2 = 0 as ::core::ffi::c_ulonglong;
    word.high2 = word.low2;
    word.low1 = word.high2;
    word.high1 = word.low1;
    index = 0 as ::core::ffi::c_int;
    while index < overlap {
        word = KmerLeftBitMoveBy2(word);
        word.low2 |= *src_seq.offset(index as isize) as ::core::ffi::c_ulonglong;
        index += 1;
    }
    reverseComplementSeq(src_seq, len_seq, bal_seq);
    bal_word = reverseComplement(word, overlap);
    bal_j = len_seq - 0 as ::core::ffi::c_int - overlap;
    index = 0 as ::core::ffi::c_int;
    if KmerSmaller(word, bal_word) != 0 {
        *kmerBuffer.offset(index as isize) = word;
        *prevcBuffer.offset(index as isize) = InvalidCh;
        let fresh15 = index;
        index = index + 1;
        *nextcBuffer.offset(fresh15 as isize) = *src_seq
            .offset((0 as ::core::ffi::c_int + overlap) as isize);
    } else {
        *kmerBuffer.offset(index as isize) = bal_word;
        *prevcBuffer.offset(index as isize) = *bal_seq
            .offset((bal_j - 1 as ::core::ffi::c_int) as isize);
        let fresh16 = index;
        index = index + 1;
        *nextcBuffer.offset(fresh16 as isize) = InvalidCh;
    }
    j = 1 as ::core::ffi::c_int;
    while j <= len_seq - overlap {
        word = nextKmerLocal(
            word,
            *src_seq.offset((j - 1 as ::core::ffi::c_int + overlap) as isize),
            WORDF,
        );
        bal_j = len_seq - j - overlap;
        bal_word = prevKmerLocal(bal_word, *bal_seq.offset(bal_j as isize), overlap);
        if KmerSmaller(word, bal_word) != 0 {
            *kmerBuffer.offset(index as isize) = word;
            *prevcBuffer.offset(index as isize) = *src_seq
                .offset((j - 1 as ::core::ffi::c_int) as isize);
            if j < len_seq - overlap {
                let fresh17 = index;
                index = index + 1;
                *nextcBuffer.offset(fresh17 as isize) = *src_seq
                    .offset((j + overlap) as isize);
            } else {
                let fresh18 = index;
                index = index + 1;
                *nextcBuffer.offset(fresh18 as isize) = InvalidCh;
            }
        } else {
            *kmerBuffer.offset(index as isize) = bal_word;
            if bal_j > 0 as ::core::ffi::c_int {
                *prevcBuffer.offset(index as isize) = *bal_seq
                    .offset((bal_j - 1 as ::core::ffi::c_int) as isize);
            } else {
                *prevcBuffer.offset(index as isize) = InvalidCh;
            }
            let fresh19 = index;
            index = index + 1;
            *nextcBuffer.offset(fresh19 as isize) = *bal_seq
                .offset((bal_j + overlap) as isize);
        }
        j += 1;
    }
    *kmer_c = index;
}
unsafe extern "C" fn headTightStr(
    mut tightStr: *mut ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
    mut headLen: ::core::ffi::c_int,
    mut revS: ::core::ffi::c_int,
    mut src_seq: *mut ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if revS == 0 {
        i = start;
        while i < start + headLen {
            let fresh20 = index;
            index = index + 1;
            *src_seq.offset(fresh20 as isize) = getCharInTightString(tightStr, i);
            i += 1;
        }
    } else {
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= length - headLen - start {
            let fresh21 = index;
            index = index + 1;
            *src_seq.offset(fresh21 as isize) = (getCharInTightString(tightStr, i)
                as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                as ::core::ffi::c_char;
            i -= 1;
        }
    };
}
unsafe extern "C" fn getSeqFromCtg(
    mut ctg: *mut CTGinSCAF,
    mut fromHead: boolean,
    mut len: ::core::ffi::c_uint,
    mut originOverlap: ::core::ffi::c_int,
    mut src_seq: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut ctgId: ::core::ffi::c_uint = (*ctg).ctgID;
    let mut bal_ctg: ::core::ffi::c_uint = getTwinCtg(ctgId);
    if (*contig_array.offset(ctgId as isize)).length < 1 as ::core::ffi::c_uint {
        return 0 as ::core::ffi::c_int;
    }
    let mut length: ::core::ffi::c_uint = (*contig_array.offset(ctgId as isize))
        .length
        .wrapping_add(originOverlap as ::core::ffi::c_uint);
    len = if len < length { len } else { length };
    if fromHead != 0 {
        if !(*contig_array.offset(ctgId as isize)).seq.is_null() {
            headTightStr(
                (*contig_array.offset(ctgId as isize)).seq,
                length as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                len as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                src_seq,
            );
        } else {
            headTightStr(
                (*contig_array.offset(bal_ctg as isize)).seq,
                length as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                len as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                src_seq,
            );
        }
    } else if !(*contig_array.offset(ctgId as isize)).seq.is_null() {
        headTightStr(
            (*contig_array.offset(ctgId as isize)).seq,
            length as ::core::ffi::c_int,
            length.wrapping_sub(len) as ::core::ffi::c_int,
            len as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            src_seq,
        );
    } else {
        headTightStr(
            (*contig_array.offset(bal_ctg as isize)).seq,
            length as ::core::ffi::c_int,
            length.wrapping_sub(len) as ::core::ffi::c_int,
            len as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            src_seq,
        );
    }
    return len as ::core::ffi::c_int;
}
unsafe extern "C" fn readsInGap2DBgraph(
    mut rdArray: *mut READNEARBY,
    mut num: ::core::ffi::c_int,
    mut ctg1: *mut CTGinSCAF,
    mut ctg2: *mut CTGinSCAF,
    mut originOverlap: ::core::ffi::c_int,
    mut kmerCtg1: *mut Kmer,
    mut kmerCtg2: *mut Kmer,
    mut overlap: ::core::ffi::c_int,
    mut WordFilter: Kmer,
) -> *mut KmerSet {
    let mut kmer_c: ::core::ffi::c_int = 0;
    let mut kmerBuffer: *mut Kmer = ::core::ptr::null_mut::<Kmer>();
    let mut nextcBuffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut prevcBuffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut buffer_size: ::core::ffi::c_int = if maxReadLen > CTGendLen {
        maxReadLen
    } else {
        CTGendLen
    };
    let mut kmerS: *mut KmerSet = ::core::ptr::null_mut::<KmerSet>();
    let mut lenCtg1: ::core::ffi::c_int = 0;
    let mut lenCtg2: ::core::ffi::c_int = 0;
    let mut bal_seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut src_seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    src_seq = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    bal_seq = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    lenCtg1 = getSeqFromCtg(
        ctg1,
        0 as boolean,
        CTGendLen as ::core::ffi::c_uint,
        originOverlap,
        src_seq,
    );
    lenCtg2 = getSeqFromCtg(
        ctg2,
        1 as boolean,
        CTGendLen as ::core::ffi::c_uint,
        originOverlap,
        src_seq,
    );
    if lenCtg1 <= overlap || lenCtg2 <= overlap {
        free(src_seq as *mut ::core::ffi::c_void);
        free(bal_seq as *mut ::core::ffi::c_void);
        return kmerS;
    }
    kmerBuffer = ckalloc(
        (buffer_size as usize).wrapping_mul(::core::mem::size_of::<Kmer>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut Kmer;
    prevcBuffer = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    nextcBuffer = ckalloc(
        (buffer_size as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    kmerS = init_kmerset(1024 as ubyte8, 0.77f32);
    i = 0 as ::core::ffi::c_int;
    while i < num {
        getSeqFromRead(*rdArray.offset(i as isize), src_seq);
        chopKmer4read(
            (*rdArray.offset(i as isize)).len,
            overlap,
            src_seq,
            bal_seq,
            kmerBuffer,
            prevcBuffer,
            nextcBuffer,
            &raw mut kmer_c,
            WordFilter,
        );
        putKmer2DBgraph(
            kmerS,
            0 as ::core::ffi::c_int,
            kmer_c,
            kmerBuffer,
            prevcBuffer,
            nextcBuffer,
        );
        i += 1;
    }
    lenCtg1 = getSeqFromCtg(
        ctg1,
        0 as boolean,
        CTGendLen as ::core::ffi::c_uint,
        originOverlap,
        src_seq,
    );
    chopKmer4Ctg(kmerCtg1, lenCtg1, overlap, src_seq, WordFilter);
    chopKmer4read(
        lenCtg1,
        overlap,
        src_seq,
        bal_seq,
        kmerBuffer,
        prevcBuffer,
        nextcBuffer,
        &raw mut kmer_c,
        WordFilter,
    );
    putKmer2DBgraph(
        kmerS,
        1 as ::core::ffi::c_int,
        kmer_c,
        kmerBuffer,
        prevcBuffer,
        nextcBuffer,
    );
    lenCtg2 = getSeqFromCtg(
        ctg2,
        1 as boolean,
        CTGendLen as ::core::ffi::c_uint,
        originOverlap,
        src_seq,
    );
    chopKmer4Ctg(kmerCtg2, lenCtg2, overlap, src_seq, WordFilter);
    chopKmer4read(
        lenCtg2,
        overlap,
        src_seq,
        bal_seq,
        kmerBuffer,
        prevcBuffer,
        nextcBuffer,
        &raw mut kmer_c,
        WordFilter,
    );
    putKmer2DBgraph(
        kmerS,
        2 as ::core::ffi::c_int,
        kmer_c,
        kmerBuffer,
        prevcBuffer,
        nextcBuffer,
    );
    kmerSet_mark(kmerS);
    free(src_seq as *mut ::core::ffi::c_void);
    free(bal_seq as *mut ::core::ffi::c_void);
    free(kmerBuffer as *mut ::core::ffi::c_void);
    free(nextcBuffer as *mut ::core::ffi::c_void);
    free(prevcBuffer as *mut ::core::ffi::c_void);
    return kmerS;
}
unsafe extern "C" fn kmerSet_mark(mut set: *mut KmerSet) {
    let mut i: ::core::ffi::c_int = 0;
    let mut in_num: ::core::ffi::c_int = 0;
    let mut out_num: ::core::ffi::c_int = 0;
    let mut cvgSingle: ::core::ffi::c_int = 0;
    let mut rs: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut linear: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut word: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    (*set).iter_ptr = 0 as ubyte8;
    while (*set).iter_ptr < (*set).size {
        if *(*set).flags.offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
            >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
            & 0x1 as ubyte4 == 0
        {
            out_num = 0 as ::core::ffi::c_int;
            in_num = out_num;
            rs = (*set).array.offset((*set).iter_ptr as isize);
            word = (*rs).seq;
            i = 0 as ::core::ffi::c_int;
            while i < 4 as ::core::ffi::c_int {
                cvgSingle = (((*rs).l_links.l_links.l_links() as ::core::ffi::c_int
                    >> i * EDGE_BIT_SIZE) as ::core::ffi::c_uint & EDGE_XOR_MASK)
                    as ::core::ffi::c_int;
                if cvgSingle > 0 as ::core::ffi::c_int {
                    in_num += 1;
                }
                cvgSingle = (((*rs).r_links() as ::core::ffi::c_int >> i * EDGE_BIT_SIZE)
                    as ::core::ffi::c_uint & EDGE_XOR_MASK) as ::core::ffi::c_int;
                if cvgSingle > 0 as ::core::ffi::c_int {
                    out_num += 1;
                }
                i += 1;
            }
            if (*rs).single() != 0 {
                counter += 1;
            }
            if in_num == 1 as ::core::ffi::c_int && out_num == 1 as ::core::ffi::c_int {
                (*rs).set_linear(1 as ubyte4 as ubyte4);
                linear += 1;
            }
        }
        (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
    }
}
unsafe extern "C" fn searchNode(
    mut word: Kmer,
    mut kset: *mut KmerSet,
    mut overlap: ::core::ffi::c_int,
) -> *mut kmer_t {
    let mut bal_word: Kmer = reverseComplement(word, overlap);
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = 0;
    if KmerSmaller(word, bal_word) != 0 {
        found = search_kmerset(kset, word, &raw mut node) as boolean;
    } else {
        found = search_kmerset(kset, bal_word, &raw mut node) as boolean;
    }
    if found != 0 { return node } else { return ::core::ptr::null_mut::<kmer_t>() };
}
unsafe extern "C" fn searchKmerOnCtg(
    mut currW: Kmer,
    mut kmerDest: *mut Kmer,
    mut num: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < num {
        if KmerEqual(currW, *kmerDest.offset(i as isize)) != 0 {
            return i;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn nPick1(
    mut array: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut m: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    m = n - 1 as ::core::ffi::c_int;
    let mut value: ::core::ffi::c_int = *array.offset(m as isize);
    i = m;
    while i < n - 1 as ::core::ffi::c_int {
        *array.offset(i as isize) = *array
            .offset((i + 1 as ::core::ffi::c_int) as isize);
        i += 1;
    }
    return value;
}
unsafe extern "C" fn traceAlongDBgraph(
    mut currW: Kmer,
    mut steps: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut max_0: ::core::ffi::c_int,
    mut num_route: *mut ::core::ffi::c_int,
    mut kset: *mut KmerSet,
    mut kmerDest: *mut Kmer,
    mut num: ::core::ffi::c_int,
    mut overlap: ::core::ffi::c_int,
    mut WORDF: Kmer,
    mut foundRoutes: *mut *mut ::core::ffi::c_char,
    mut routeEndOnCtg2: *mut ::core::ffi::c_int,
    mut routeLens: *mut ::core::ffi::c_int,
    mut soFarSeq: *mut ::core::ffi::c_char,
    mut traceCounter: *mut ::core::ffi::c_int,
    mut maxRoute: ::core::ffi::c_int,
    mut soFarNode: *mut *mut kmer_t,
    mut multiOccu: *mut boolean,
    mut soFarLinks: *mut ::core::ffi::c_longlong,
    mut avgLinks: *mut ::core::ffi::c_double,
) {
    *traceCounter += 1;
    if *traceCounter > UPlimit {
        return;
    }
    if steps > max_0 || *num_route >= maxRoute {
        return;
    }
    let mut word: Kmer = reverseComplement(currW, overlap);
    let mut isSmaller: boolean = KmerSmaller(currW, word);
    let mut i: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_char = 0;
    let mut links: ::core::ffi::c_uchar = 0;
    if isSmaller != 0 {
        word = currW;
    }
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = search_kmerset(kset, word, &raw mut node) as boolean;
    if found == 0 {
        fprintf(
            __stderrp,
            b"%s Trace: can't find kmer \0" as *const u8 as *const ::core::ffi::c_char,
            b"traceAlongDBgraph\0" as *const u8 as *const ::core::ffi::c_char,
        );
        PrintKmer(__stderrp, word);
        fprintf(__stderrp, b" (input \0" as *const u8 as *const ::core::ffi::c_char);
        PrintKmer(__stderrp, currW);
        fprintf(
            __stderrp,
            b") at step %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            steps,
        );
        return;
    }
    if (*node).twin() as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        return;
    }
    if !soFarNode.is_null() {
        let ref mut fresh12 = *soFarNode.offset(steps as isize);
        *fresh12 = node;
    }
    if steps > 0 as ::core::ffi::c_int {
        *soFarSeq.offset((steps - 1 as ::core::ffi::c_int) as isize) = lastCharInKmer(
            currW,
        );
    }
    let mut index: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut linkCounter: ::core::ffi::c_int = *soFarLinks as ::core::ffi::c_int;
    if steps >= min && (*node).inEdge() as ::core::ffi::c_int > 1 as ::core::ffi::c_int
        && {
            end = searchKmerOnCtg(currW, kmerDest, num);
            end >= 0 as ::core::ffi::c_int
        }
    {
        index = *num_route;
        if steps > 0 as ::core::ffi::c_int {
            *avgLinks.offset(index as isize) = linkCounter as ::core::ffi::c_double
                / steps as ::core::ffi::c_double;
        } else {
            *avgLinks.offset(index as isize) = 0 as ::core::ffi::c_int
                as ::core::ffi::c_double;
        }
        *multiOccu.offset(index as isize) = 0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < steps + 1 as ::core::ffi::c_int {
            let ref mut fresh13 = **soFarNode.offset(i as isize);
            (*fresh13).set_deleted(0 as ubyte4 as ubyte4);
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < steps + 1 as ::core::ffi::c_int {
            if (**soFarNode.offset(i as isize)).deleted() != 0 {
                *multiOccu.offset(index as isize) = 1 as boolean;
                break;
            } else {
                let ref mut fresh14 = **soFarNode.offset(i as isize);
                (*fresh14).set_deleted(1 as ubyte4 as ubyte4);
                i += 1;
            }
        }
        *routeEndOnCtg2.offset(index as isize) = end;
        *routeLens.offset(index as isize) = steps;
        let mut array: *mut ::core::ffi::c_char = *foundRoutes.offset(index as isize);
        i = 0 as ::core::ffi::c_int;
        while i < steps {
            *array.offset(i as isize) = *soFarSeq.offset(i as isize);
            i += 1;
        }
        if i < max_0 {
            *array.offset(i as isize) = 4 as ::core::ffi::c_char;
        }
        index += 1;
        *num_route = index;
        return;
    }
    steps += 1;
    if isSmaller != 0 {
        let mut array_0: [::core::ffi::c_int; 4] = [
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
        ];
        i = 4 as ::core::ffi::c_int;
        while i > 0 as ::core::ffi::c_int {
            ch = nPick1(&raw mut array_0 as *mut ::core::ffi::c_int, i)
                as ::core::ffi::c_char;
            links = (((*node).r_links() as ::core::ffi::c_int
                >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
            if !(links == 0) {
                *soFarLinks = (linkCounter + links as ::core::ffi::c_int)
                    as ::core::ffi::c_longlong;
                word = nextKmerLocal(currW, ch, WORDF);
                traceAlongDBgraph(
                    word,
                    steps,
                    min,
                    max_0,
                    num_route,
                    kset,
                    kmerDest,
                    num,
                    overlap,
                    WORDF,
                    foundRoutes,
                    routeEndOnCtg2,
                    routeLens,
                    soFarSeq,
                    traceCounter,
                    maxRoute,
                    soFarNode,
                    multiOccu,
                    soFarLinks,
                    avgLinks,
                );
            }
            i -= 1;
        }
    } else {
        let mut array_1: [::core::ffi::c_int; 4] = [
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
        ];
        i = 4 as ::core::ffi::c_int;
        while i > 0 as ::core::ffi::c_int {
            ch = nPick1(&raw mut array_1 as *mut ::core::ffi::c_int, i)
                as ::core::ffi::c_char;
            links = (((*node).l_links.l_links.l_links() as ::core::ffi::c_int
                >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
            if !(links == 0) {
                *soFarLinks = (linkCounter + links as ::core::ffi::c_int)
                    as ::core::ffi::c_longlong;
                word = nextKmerLocal(
                    currW,
                    (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                        as ::core::ffi::c_char,
                    WORDF,
                );
                traceAlongDBgraph(
                    word,
                    steps,
                    min,
                    max_0,
                    num_route,
                    kset,
                    kmerDest,
                    num,
                    overlap,
                    WORDF,
                    foundRoutes,
                    routeEndOnCtg2,
                    routeLens,
                    soFarSeq,
                    traceCounter,
                    maxRoute,
                    soFarNode,
                    multiOccu,
                    soFarLinks,
                    avgLinks,
                );
            }
            i -= 1;
        }
    };
}
unsafe extern "C" fn searchFgap(
    mut kset: *mut KmerSet,
    mut ctg1: *mut CTGinSCAF,
    mut ctg2: *mut CTGinSCAF,
    mut kmerCtg1: *mut Kmer,
    mut kmerCtg2: *mut Kmer,
    mut origOverlap: ::core::ffi::c_uint,
    mut overlap: ::core::ffi::c_int,
    mut gapSeqArray: *mut DARRAY,
    mut len1: ::core::ffi::c_int,
    mut len2: ::core::ffi::c_int,
    mut WordFilter: Kmer,
    mut offset1: *mut ::core::ffi::c_int,
    mut offset2: *mut ::core::ffi::c_int,
    mut seqGap: *mut ::core::ffi::c_char,
    mut cut1: *mut ::core::ffi::c_int,
    mut cut2: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut soFarNode: *mut *mut kmer_t = ::core::ptr::null_mut::<*mut kmer_t>();
    let mut num_route: ::core::ffi::c_int = 0;
    let mut gapLen: ::core::ffi::c_int = (((*ctg2).start - (*ctg1).end)
        as ::core::ffi::c_uint)
        .wrapping_sub(origOverlap)
        .wrapping_add(overlap as ::core::ffi::c_uint) as ::core::ffi::c_int;
    let mut min: ::core::ffi::c_int = if gapLen - GLDiff > 0 as ::core::ffi::c_int {
        gapLen - GLDiff
    } else {
        0 as ::core::ffi::c_int
    };
    let mut max_0: ::core::ffi::c_int = if gapLen + GLDiff < 10 as ::core::ffi::c_int {
        10 as ::core::ffi::c_int
    } else {
        gapLen + GLDiff
    };
    let mut foundRoutes: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        *mut ::core::ffi::c_char,
    >();
    let mut soFarSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut traceCounter: ::core::ffi::c_int = 0;
    let mut routeEndOnCtg2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut routeLens: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<
        ::core::ffi::c_int,
    >();
    let mut multiOccu: *mut boolean = ::core::ptr::null_mut::<boolean>();
    let mut soFarLinks: ::core::ffi::c_longlong = 0;
    let mut avgLinks: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<
        ::core::ffi::c_double,
    >();
    routeEndOnCtg2 = ckalloc(
        (MaxRouteNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    routeLens = ckalloc(
        (MaxRouteNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    multiOccu = ckalloc(
        (MaxRouteNum as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    let mut MULTI1: *mut ::core::ffi::c_short = ckalloc(
        (MaxRouteNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_short>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_short;
    let mut MULTI2: *mut ::core::ffi::c_short = ckalloc(
        (MaxRouteNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_short>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_short;
    soFarSeq = ckalloc(
        (max_0 as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    soFarNode = ckalloc(
        ((max_0 + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<*mut kmer_t>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut kmer_t;
    foundRoutes = ckalloc(
        (MaxRouteNum as usize)
            .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut ::core::ffi::c_char;
    avgLinks = ckalloc(
        (MaxRouteNum as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_double;
    i = 0 as ::core::ffi::c_int;
    while i < MaxRouteNum {
        let ref mut fresh10 = *foundRoutes.offset(i as isize);
        *fresh10 = ckalloc(
            (max_0 as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        i += 1;
    }
    i = len1 - 1 as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        soFarLinks = 0 as ::core::ffi::c_longlong;
        traceCounter = soFarLinks as ::core::ffi::c_int;
        num_route = traceCounter;
        let mut steps: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        traceAlongDBgraph(
            *kmerCtg1.offset(i as isize),
            steps,
            min,
            max_0,
            &raw mut num_route,
            kset,
            kmerCtg2,
            len2,
            overlap,
            WordFilter,
            foundRoutes,
            routeEndOnCtg2,
            routeLens,
            soFarSeq,
            &raw mut traceCounter,
            MaxRouteNum,
            soFarNode,
            multiOccu,
            &raw mut soFarLinks,
            avgLinks,
        );
        if num_route > 0 as ::core::ffi::c_int {
            let mut m: ::core::ffi::c_int = 0;
            let mut minEnd: ::core::ffi::c_int = *routeEndOnCtg2
                .offset(0 as ::core::ffi::c_int as isize);
            m = 0 as ::core::ffi::c_int;
            while m < num_route {
                if !(*routeLens.offset(m as isize) < 0 as ::core::ffi::c_int) {
                    if *routeEndOnCtg2.offset(m as isize) < minEnd {
                        minEnd = *routeEndOnCtg2.offset(m as isize);
                    }
                }
                m += 1;
            }
            soFarLinks = 0 as ::core::ffi::c_longlong;
            traceCounter = soFarLinks as ::core::ffi::c_int;
            num_route = traceCounter;
            steps = 0 as ::core::ffi::c_int;
            trace4Repeat(
                *kmerCtg1.offset(i as isize),
                steps,
                min,
                max_0,
                &raw mut num_route,
                kset,
                *kmerCtg2.offset(minEnd as isize),
                overlap,
                WordFilter,
                &raw mut traceCounter,
                MaxRouteNum,
                soFarNode,
                MULTI1,
                MULTI2,
                routeLens,
                foundRoutes,
                soFarSeq,
                &raw mut soFarLinks,
                avgLinks,
            );
            let mut j: ::core::ffi::c_int = 0;
            let mut best: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut maxLen: ::core::ffi::c_int = *routeLens
                .offset(0 as ::core::ffi::c_int as isize);
            let mut maxLink: ::core::ffi::c_double = *avgLinks
                .offset(0 as ::core::ffi::c_int as isize);
            let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            let mut repeat: boolean = 0 as boolean;
            let mut sameLen: boolean = 1 as boolean;
            let mut leftMost: ::core::ffi::c_int = max_0;
            let mut rightMost: ::core::ffi::c_int = max_0;
            if !(num_route < 1 as ::core::ffi::c_int) {
                if num_route > 1 as ::core::ffi::c_int {
                    m = 0 as ::core::ffi::c_int;
                    while m < num_route {
                        if !(*routeLens.offset(m as isize) < 0 as ::core::ffi::c_int) {
                            if *MULTI1.offset(m as isize) as ::core::ffi::c_int
                                >= 0 as ::core::ffi::c_int
                                && *MULTI2.offset(m as isize) as ::core::ffi::c_int
                                    >= 0 as ::core::ffi::c_int
                            {
                                repeat = 1 as boolean;
                                leftMost = if leftMost
                                    > *MULTI1.offset(m as isize) as ::core::ffi::c_int
                                {
                                    *MULTI1.offset(m as isize) as ::core::ffi::c_int
                                } else {
                                    leftMost
                                };
                                rightMost = if rightMost
                                    > *MULTI2.offset(m as isize) as ::core::ffi::c_int
                                {
                                    *MULTI2.offset(m as isize) as ::core::ffi::c_int
                                } else {
                                    rightMost
                                };
                            }
                            if *routeLens.offset(m as isize) != maxLen {
                                sameLen = 0 as boolean;
                            }
                            if *routeLens.offset(m as isize) < maxLen {
                                maxLen = *routeLens.offset(m as isize);
                            }
                            if *avgLinks.offset(m as isize) > maxLink {
                                maxLink = *avgLinks.offset(m as isize);
                                best = m;
                            }
                        }
                        m += 1;
                    }
                }
                if repeat != 0 {
                    *cut2 = 0 as ::core::ffi::c_int;
                    *cut1 = *cut2;
                    *offset2 = *cut1;
                    *offset1 = *offset2;
                    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    let mut ch: ::core::ffi::c_char = 0;
                    j = 0 as ::core::ffi::c_int;
                    while j < leftMost {
                        if *routeLens.offset(0 as ::core::ffi::c_int as isize)
                            < j + overlap + 1 as ::core::ffi::c_int
                        {
                            break;
                        }
                        ch = *(*foundRoutes.offset(0 as ::core::ffi::c_int as isize))
                            .offset(j as isize);
                        m = 1 as ::core::ffi::c_int;
                        while m < num_route {
                            if !(*routeLens.offset(m as isize) < 0 as ::core::ffi::c_int)
                            {
                                if ch as ::core::ffi::c_int
                                    != *(*foundRoutes.offset(m as isize)).offset(j as isize)
                                        as ::core::ffi::c_int
                                {
                                    break;
                                }
                            }
                            m += 1;
                        }
                        if !(m == num_route) {
                            break;
                        }
                        let fresh11 = index;
                        index = index + 1;
                        *seqGap.offset(fresh11 as isize) = ch;
                        j += 1;
                    }
                    *offset1 = index;
                    index = 0 as ::core::ffi::c_int;
                    j = 0 as ::core::ffi::c_int;
                    while j < rightMost {
                        if (*routeLens.offset(0 as ::core::ffi::c_int as isize) - overlap
                            - 1 as ::core::ffi::c_int) < j
                        {
                            break;
                        }
                        ch = *(*foundRoutes.offset(0 as ::core::ffi::c_int as isize))
                            .offset(
                                (*routeLens.offset(0 as ::core::ffi::c_int as isize)
                                    - overlap - 1 as ::core::ffi::c_int - j) as isize,
                            );
                        m = 1 as ::core::ffi::c_int;
                        while m < num_route {
                            if !(*routeLens.offset(m as isize) < 0 as ::core::ffi::c_int)
                            {
                                if ch as ::core::ffi::c_int
                                    != *(*foundRoutes.offset(m as isize))
                                        .offset(
                                            (*routeLens.offset(m as isize) - overlap
                                                - 1 as ::core::ffi::c_int - j) as isize,
                                        ) as ::core::ffi::c_int
                                {
                                    break;
                                }
                            }
                            m += 1;
                        }
                        if !(m == num_route) {
                            break;
                        }
                        index += 1;
                        j += 1;
                    }
                    *offset2 = index;
                    j = 0 as ::core::ffi::c_int;
                    while j < *offset2 {
                        *seqGap
                            .offset(
                                (*offset1 + *offset2 - 1 as ::core::ffi::c_int - j) as isize,
                            ) = *(*foundRoutes.offset(0 as ::core::ffi::c_int as isize))
                            .offset(
                                (*routeLens.offset(0 as ::core::ffi::c_int as isize)
                                    - overlap - 1 as ::core::ffi::c_int - j) as isize,
                            );
                        j += 1;
                    }
                    if *offset1 > 0 as ::core::ffi::c_int
                        || *offset2 > 0 as ::core::ffi::c_int
                    {
                        *cut1 = len1 - i - 1 as ::core::ffi::c_int;
                        *cut2 = minEnd;
                        m = 0 as ::core::ffi::c_int;
                        while m < num_route {
                            j = 0 as ::core::ffi::c_int;
                            while j < max_0 {
                                if *(*foundRoutes.offset(m as isize)).offset(j as isize)
                                    as ::core::ffi::c_int > 3 as ::core::ffi::c_int
                                {
                                    break;
                                }
                                j += 1;
                            }
                            m += 1;
                        }
                    }
                    ret = 3 as ::core::ffi::c_int;
                    break;
                } else if !(overlap + (len1 - i - 1 as ::core::ffi::c_int) + minEnd
                    - *routeLens.offset(best as isize)
                    > origOverlap as ::core::ffi::c_int)
                {
                    (*ctg1).gapSeqOffset = (*gapSeqArray).item_c as ::core::ffi::c_int;
                    (*ctg1)
                        .set_gapSeqLen(
                            *routeLens.offset(best as isize) as ::core::ffi::c_uint
                                as ::core::ffi::c_uint,
                        );
                    if !darrayPut(
                            gapSeqArray,
                            ((*ctg1).gapSeqOffset + maxLen / 4 as ::core::ffi::c_int)
                                as ::core::ffi::c_longlong,
                        )
                        .is_null()
                    {
                        pt = darrayPut(
                            gapSeqArray,
                            (*ctg1).gapSeqOffset as ::core::ffi::c_longlong,
                        ) as *mut ::core::ffi::c_char;
                        j = 0 as ::core::ffi::c_int;
                        while j < max_0 {
                            if *(*foundRoutes.offset(best as isize)).offset(j as isize)
                                as ::core::ffi::c_int > 3 as ::core::ffi::c_int
                            {
                                break;
                            }
                            writeChar2tightString(
                                *(*foundRoutes.offset(best as isize)).offset(j as isize),
                                pt,
                                j,
                            );
                            j += 1;
                        }
                        (*ctg1)
                            .set_cutTail(
                                (len1 - i - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint
                                    as ::core::ffi::c_uint,
                            );
                        (*ctg2)
                            .set_cutHead(
                                (overlap + minEnd) as ::core::ffi::c_uint
                                    as ::core::ffi::c_uint,
                            );
                        (*ctg2)
                            .set_scaftig_start(
                                0 as ::core::ffi::c_uint as ::core::ffi::c_uint,
                            );
                        ret = 1 as ::core::ffi::c_int;
                        break;
                    }
                }
            }
        } else {
            node = searchNode(*kmerCtg1.offset(i as isize), kset, overlap);
            if !node.is_null() {
                (*node).set_twin(2 as ubyte4 as ubyte4);
            }
        }
        i -= 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MaxRouteNum {
        free(*foundRoutes.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(soFarSeq as *mut ::core::ffi::c_void);
    free(soFarNode as *mut ::core::ffi::c_void);
    free(multiOccu as *mut ::core::ffi::c_void);
    free(MULTI1 as *mut ::core::ffi::c_void);
    free(MULTI2 as *mut ::core::ffi::c_void);
    free(foundRoutes as *mut ::core::ffi::c_void);
    free(routeEndOnCtg2 as *mut ::core::ffi::c_void);
    free(routeLens as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn trace4Repeat(
    mut currW: Kmer,
    mut steps: ::core::ffi::c_int,
    mut min: ::core::ffi::c_int,
    mut max_0: ::core::ffi::c_int,
    mut num_route: *mut ::core::ffi::c_int,
    mut kset: *mut KmerSet,
    mut kmerDest: Kmer,
    mut overlap: ::core::ffi::c_int,
    mut WORDF: Kmer,
    mut traceCounter: *mut ::core::ffi::c_int,
    mut maxRoute: ::core::ffi::c_int,
    mut soFarNode: *mut *mut kmer_t,
    mut multiOccu1: *mut ::core::ffi::c_short,
    mut multiOccu2: *mut ::core::ffi::c_short,
    mut routeLens: *mut ::core::ffi::c_int,
    mut foundRoutes: *mut *mut ::core::ffi::c_char,
    mut soFarSeq: *mut ::core::ffi::c_char,
    mut soFarLinks: *mut ::core::ffi::c_longlong,
    mut avgLinks: *mut ::core::ffi::c_double,
) {
    *traceCounter += 1;
    if *traceCounter > UPlimit {
        return;
    }
    if steps > max_0 || *num_route >= maxRoute {
        return;
    }
    let mut word: Kmer = reverseComplement(currW, overlap);
    let mut isSmaller: boolean = KmerSmaller(currW, word);
    let mut ch: ::core::ffi::c_char = 0;
    let mut links: ::core::ffi::c_uchar = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if isSmaller != 0 {
        word = currW;
    }
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = search_kmerset(kset, word, &raw mut node) as boolean;
    if found == 0 {
        fprintf(
            __stderrp,
            b"%s Trace: can't find kmer \0" as *const u8 as *const ::core::ffi::c_char,
            b"trace4Repeat\0" as *const u8 as *const ::core::ffi::c_char,
        );
        PrintKmer(__stderrp, word);
        fprintf(__stderrp, b" (input \0" as *const u8 as *const ::core::ffi::c_char);
        PrintKmer(__stderrp, currW);
        fprintf(
            __stderrp,
            b") at step %d.\n\0" as *const u8 as *const ::core::ffi::c_char,
            steps,
        );
        return;
    }
    if !soFarNode.is_null() {
        let ref mut fresh4 = *soFarNode.offset(steps as isize);
        *fresh4 = node;
    }
    if !soFarSeq.is_null() && steps > 0 as ::core::ffi::c_int {
        *soFarSeq.offset((steps - 1 as ::core::ffi::c_int) as isize) = lastCharInKmer(
            currW,
        );
    }
    let mut linkCounter: ::core::ffi::c_int = 0;
    if !soFarLinks.is_null() {
        linkCounter = *soFarLinks as ::core::ffi::c_int;
    }
    if steps >= min && KmerEqual(currW, kmerDest) as ::core::ffi::c_int != 0 {
        index = *num_route;
        if !avgLinks.is_null() && steps > 0 as ::core::ffi::c_int {
            *avgLinks.offset(index as isize) = linkCounter as ::core::ffi::c_double
                / steps as ::core::ffi::c_double;
        } else if !avgLinks.is_null() {
            *avgLinks.offset(index as isize) = 0 as ::core::ffi::c_int
                as ::core::ffi::c_double;
        }
        if !multiOccu1.is_null() && !multiOccu2.is_null() {
            i = 0 as ::core::ffi::c_int;
            while i < steps + 1 as ::core::ffi::c_int {
                let ref mut fresh5 = **soFarNode.offset(i as isize);
                (*fresh5).set_deleted(0 as ubyte4 as ubyte4);
                i += 1;
            }
            let mut rightMost: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut MULTI: boolean = 0 as boolean;
            i = 0 as ::core::ffi::c_int;
            while i < steps + 1 as ::core::ffi::c_int {
                if (**soFarNode.offset(i as isize)).deleted() != 0 {
                    rightMost = if rightMost < i - 1 as ::core::ffi::c_int {
                        i - 1 as ::core::ffi::c_int
                    } else {
                        rightMost
                    };
                    MULTI = 1 as boolean;
                }
                let ref mut fresh6 = **soFarNode.offset(i as isize);
                (*fresh6).set_deleted(1 as ubyte4 as ubyte4);
                i += 1;
            }
            if MULTI == 0 {
                let ref mut fresh7 = *multiOccu2.offset(index as isize);
                *fresh7 = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                *multiOccu1.offset(index as isize) = *fresh7;
            } else {
                *multiOccu2.offset(index as isize) = (if steps - 2 as ::core::ffi::c_int
                    - rightMost < 0 as ::core::ffi::c_int
                {
                    0 as ::core::ffi::c_int
                } else {
                    steps - 2 as ::core::ffi::c_int - rightMost
                }) as ::core::ffi::c_short;
                i = 0 as ::core::ffi::c_int;
                while i < steps + 1 as ::core::ffi::c_int {
                    let ref mut fresh8 = **soFarNode.offset(i as isize);
                    (*fresh8).set_deleted(0 as ubyte4 as ubyte4);
                    i += 1;
                }
                let mut leftMost: ::core::ffi::c_int = steps - 2 as ::core::ffi::c_int;
                i = steps;
                while i >= 0 as ::core::ffi::c_int {
                    if (**soFarNode.offset(i as isize)).deleted() != 0 {
                        leftMost = if leftMost > i - 1 as ::core::ffi::c_int {
                            i - 1 as ::core::ffi::c_int
                        } else {
                            leftMost
                        };
                    }
                    let ref mut fresh9 = **soFarNode.offset(i as isize);
                    (*fresh9).set_deleted(1 as ubyte4 as ubyte4);
                    i -= 1;
                }
                *multiOccu1.offset(index as isize) = (if leftMost
                    < 0 as ::core::ffi::c_int
                {
                    0 as ::core::ffi::c_int
                } else {
                    leftMost
                }) as ::core::ffi::c_short;
            }
        }
        if !routeLens.is_null() {
            *routeLens.offset(index as isize) = steps;
        }
        if !soFarSeq.is_null() {
            let mut array: *mut ::core::ffi::c_char = *foundRoutes
                .offset(index as isize);
            i = 0 as ::core::ffi::c_int;
            while i < steps {
                *array.offset(i as isize) = *soFarSeq.offset(i as isize);
                i += 1;
            }
            if i < max_0 {
                *array.offset(i as isize) = 4 as ::core::ffi::c_char;
            }
        }
        index += 1;
        *num_route = index;
    }
    steps += 1;
    if isSmaller != 0 {
        let mut array_0: [::core::ffi::c_int; 4] = [
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
        ];
        i = 4 as ::core::ffi::c_int;
        while i > 0 as ::core::ffi::c_int {
            ch = nPick1(&raw mut array_0 as *mut ::core::ffi::c_int, i)
                as ::core::ffi::c_char;
            links = (((*node).r_links() as ::core::ffi::c_int
                >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
            if !(links == 0) {
                if !soFarLinks.is_null() {
                    *soFarLinks = (linkCounter + links as ::core::ffi::c_int)
                        as ::core::ffi::c_longlong;
                }
                word = nextKmerLocal(currW, ch, WORDF);
                trace4Repeat(
                    word,
                    steps,
                    min,
                    max_0,
                    num_route,
                    kset,
                    kmerDest,
                    overlap,
                    WORDF,
                    traceCounter,
                    maxRoute,
                    soFarNode,
                    multiOccu1,
                    multiOccu2,
                    routeLens,
                    foundRoutes,
                    soFarSeq,
                    soFarLinks,
                    avgLinks,
                );
            }
            i -= 1;
        }
    } else {
        let mut array_1: [::core::ffi::c_int; 4] = [
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
        ];
        i = 4 as ::core::ffi::c_int;
        while i > 0 as ::core::ffi::c_int {
            ch = nPick1(&raw mut array_1 as *mut ::core::ffi::c_int, i)
                as ::core::ffi::c_char;
            links = (((*node).l_links.l_links.l_links() as ::core::ffi::c_int
                >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
            if !(links == 0) {
                if !soFarLinks.is_null() {
                    *soFarLinks = (linkCounter + links as ::core::ffi::c_int)
                        as ::core::ffi::c_longlong;
                }
                word = nextKmerLocal(
                    currW,
                    (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                        as ::core::ffi::c_char,
                    WORDF,
                );
                trace4Repeat(
                    word,
                    steps,
                    min,
                    max_0,
                    num_route,
                    kset,
                    kmerDest,
                    overlap,
                    WORDF,
                    traceCounter,
                    maxRoute,
                    soFarNode,
                    multiOccu1,
                    multiOccu2,
                    routeLens,
                    foundRoutes,
                    soFarSeq,
                    soFarLinks,
                    avgLinks,
                );
            }
            i -= 1;
        }
    };
}
unsafe extern "C" fn maskRepeatNode(
    mut kset: *mut KmerSet,
    mut kmerCtg1: *mut Kmer,
    mut kmerCtg2: *mut Kmer,
    mut overlap: ::core::ffi::c_int,
    mut len1: ::core::ffi::c_int,
    mut len2: ::core::ffi::c_int,
    mut max_0: ::core::ffi::c_int,
    mut WordFilter: Kmer,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut num_route: ::core::ffi::c_int = 0;
    let mut steps: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut maxRoute: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut traceCounter: ::core::ffi::c_int = 0;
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
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = 0;
    let mut counter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < len1 {
        word = *kmerCtg1.offset(i as isize);
        bal_word = reverseComplement(word, overlap);
        if KmerLarger(word, bal_word) != 0 {
            word = bal_word;
        }
        found = search_kmerset(kset, word, &raw mut node) as boolean;
        if !(found == 0 || (*node).linear() as ::core::ffi::c_int != 0) {
            traceCounter = 0 as ::core::ffi::c_int;
            num_route = traceCounter;
            steps = 0 as ::core::ffi::c_int;
            trace4Repeat(
                word,
                steps,
                min,
                max_0,
                &raw mut num_route,
                kset,
                word,
                overlap,
                WordFilter,
                &raw mut traceCounter,
                maxRoute,
                ::core::ptr::null_mut::<*mut kmer_t>(),
                ::core::ptr::null_mut::<::core::ffi::c_short>(),
                ::core::ptr::null_mut::<::core::ffi::c_short>(),
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<::core::ffi::c_longlong>(),
                ::core::ptr::null_mut::<::core::ffi::c_double>(),
            );
            if !(num_route < 1 as ::core::ffi::c_int) {
                counter += 1;
                (*node).set_checked(1 as ubyte4 as ubyte4);
            }
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < len2 {
        word = *kmerCtg2.offset(i as isize);
        bal_word = reverseComplement(word, overlap);
        if KmerLarger(word, bal_word) != 0 {
            word = bal_word;
        }
        found = search_kmerset(kset, word, &raw mut node) as boolean;
        if !(found == 0 || (*node).linear() as ::core::ffi::c_int != 0) {
            traceCounter = 0 as ::core::ffi::c_int;
            num_route = traceCounter;
            steps = 0 as ::core::ffi::c_int;
            trace4Repeat(
                word,
                steps,
                min,
                max_0,
                &raw mut num_route,
                kset,
                word,
                overlap,
                WordFilter,
                &raw mut traceCounter,
                maxRoute,
                ::core::ptr::null_mut::<*mut kmer_t>(),
                ::core::ptr::null_mut::<::core::ffi::c_short>(),
                ::core::ptr::null_mut::<::core::ffi::c_short>(),
                ::core::ptr::null_mut::<::core::ffi::c_int>(),
                ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                ::core::ptr::null_mut::<::core::ffi::c_longlong>(),
                ::core::ptr::null_mut::<::core::ffi::c_double>(),
            );
            if !(num_route < 1 as ::core::ffi::c_int) {
                counter += 1;
                (*node).set_checked(1 as ubyte4 as ubyte4);
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn localGraph(
    mut rdArray: *mut READNEARBY,
    mut num: ::core::ffi::c_int,
    mut ctg1: *mut CTGinSCAF,
    mut ctg2: *mut CTGinSCAF,
    mut origOverlap: ::core::ffi::c_int,
    mut kmerCtg1: *mut Kmer,
    mut kmerCtg2: *mut Kmer,
    mut overlap: ::core::ffi::c_int,
    mut gapSeqArray: *mut DARRAY,
    mut seqCtg1: *mut ::core::ffi::c_char,
    mut seqCtg2: *mut ::core::ffi::c_char,
    mut seqGap: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut kmerSet: *mut KmerSet = ::core::ptr::null_mut::<KmerSet>();
    let mut WordFilter: Kmer = createFilter(overlap);
    kmerSet = readsInGap2DBgraph(
        rdArray,
        num,
        ctg1,
        ctg2,
        origOverlap,
        kmerCtg1,
        kmerCtg2,
        overlap,
        WordFilter,
    );
    if kmerSet.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    let mut tt: time_t = 0;
    time(&raw mut tt);
    let mut gapLen: ::core::ffi::c_int = (*ctg2).start - (*ctg1).end - origOverlap
        + overlap;
    let mut min: ::core::ffi::c_int = if gapLen - GLDiff > 0 as ::core::ffi::c_int {
        gapLen - GLDiff
    } else {
        0 as ::core::ffi::c_int
    };
    let mut max_0: ::core::ffi::c_int = if gapLen + GLDiff < 10 as ::core::ffi::c_int {
        10 as ::core::ffi::c_int
    } else {
        gapLen + GLDiff
    };
    let mut len1: ::core::ffi::c_int = 0;
    let mut len2: ::core::ffi::c_int = 0;
    len1 = (if (CTGendLen as ::core::ffi::c_uint)
        < (*contig_array.offset((*ctg1).ctgID as isize))
            .length
            .wrapping_add(origOverlap as ::core::ffi::c_uint)
    {
        CTGendLen as ::core::ffi::c_uint
    } else {
        (*contig_array.offset((*ctg1).ctgID as isize))
            .length
            .wrapping_add(origOverlap as ::core::ffi::c_uint)
    }) as ::core::ffi::c_int;
    len2 = (if (CTGendLen as ::core::ffi::c_uint)
        < (*contig_array.offset((*ctg2).ctgID as isize))
            .length
            .wrapping_add(origOverlap as ::core::ffi::c_uint)
    {
        CTGendLen as ::core::ffi::c_uint
    } else {
        (*contig_array.offset((*ctg2).ctgID as isize))
            .length
            .wrapping_add(origOverlap as ::core::ffi::c_uint)
    }) as ::core::ffi::c_int;
    len1 -= overlap - 1 as ::core::ffi::c_int;
    len2 -= overlap - 1 as ::core::ffi::c_int;
    let mut offset1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut offset2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cut1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut cut2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut pathNum: ::core::ffi::c_int = searchFgap(
        kmerSet,
        ctg1,
        ctg2,
        kmerCtg1,
        kmerCtg2,
        origOverlap as ::core::ffi::c_uint,
        overlap,
        gapSeqArray,
        len1,
        len2,
        WordFilter,
        &raw mut offset1,
        &raw mut offset2,
        seqGap,
        &raw mut cut1,
        &raw mut cut2,
    );
    if pathNum == 0 as ::core::ffi::c_int {
        free_kmerset(kmerSet);
        return 0 as ::core::ffi::c_int;
    } else if pathNum == 1 as ::core::ffi::c_int {
        free_kmerset(kmerSet);
        return 1 as ::core::ffi::c_int;
    }
    maskRepeatNode(kmerSet, kmerCtg1, kmerCtg2, overlap, len1, len2, max_0, WordFilter);
    let mut found: boolean = readsCrossGap(
        rdArray,
        num,
        origOverlap,
        gapSeqArray,
        kmerCtg1,
        kmerCtg2,
        overlap,
        ctg1,
        ctg2,
        kmerSet,
        WordFilter,
        min,
        max_0,
        offset1,
        offset2,
        seqGap,
        seqCtg1,
        seqCtg2,
        cut1,
        cut2,
    );
    if found != 0 {
        free_kmerset(kmerSet);
        return found as ::core::ffi::c_int;
    } else {
        free_kmerset(kmerSet);
        return 0 as ::core::ffi::c_int;
    };
}
pub const MAXREADLENGTH: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
static mut INDEL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut SIM: [[::core::ffi::c_int; 4]; 4] = [
    [
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ],
];
#[thread_local]
static mut fastSequence: [::core::ffi::c_char; 100] = [0; 100];
#[thread_local]
static mut slowSequence: [::core::ffi::c_char; 100] = [0; 100];
#[thread_local]
static mut Fmatrix: [[::core::ffi::c_int; 101]; 101] = [[0; 101]; 101];
unsafe extern "C" fn max(
    mut A: ::core::ffi::c_int,
    mut B: ::core::ffi::c_int,
    mut C: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    A = if A >= B { A } else { B };
    return if A >= C { A } else { C };
}
unsafe extern "C" fn compareSequences(
    mut sequence1: *mut ::core::ffi::c_char,
    mut sequence2: *mut ::core::ffi::c_char,
    mut length1: ::core::ffi::c_int,
    mut length2: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if length1 < 1 as ::core::ffi::c_int || length2 < 1 as ::core::ffi::c_int
        || length1 > MAXREADLENGTH || length2 > MAXREADLENGTH
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Choice1: ::core::ffi::c_int = 0;
    let mut Choice2: ::core::ffi::c_int = 0;
    let mut Choice3: ::core::ffi::c_int = 0;
    let mut maxScore: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i <= length1 {
        Fmatrix[i as usize][0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        i += 1;
    }
    j = 0 as ::core::ffi::c_int;
    while j <= length2 {
        Fmatrix[0 as ::core::ffi::c_int as usize][j as usize] = 0 as ::core::ffi::c_int;
        j += 1;
    }
    i = 1 as ::core::ffi::c_int;
    while i <= length1 {
        j = 1 as ::core::ffi::c_int;
        while j <= length2 {
            Choice1 = Fmatrix[(i - 1 as ::core::ffi::c_int)
                as usize][(j - 1 as ::core::ffi::c_int) as usize]
                + SIM[*sequence1.offset((i - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int
                    as usize][*sequence2.offset((j - 1 as ::core::ffi::c_int) as isize)
                    as ::core::ffi::c_int as usize];
            Choice2 = Fmatrix[(i - 1 as ::core::ffi::c_int) as usize][j as usize]
                + INDEL;
            Choice3 = Fmatrix[i as usize][(j - 1 as ::core::ffi::c_int) as usize]
                + INDEL;
            Fmatrix[i as usize][j as usize] = max(Choice1, Choice2, Choice3);
            j += 1;
        }
        i += 1;
    }
    maxScore = Fmatrix[length1 as usize][length2 as usize];
    return maxScore;
}
unsafe extern "C" fn chopReadFillGap(
    mut len_seq: ::core::ffi::c_int,
    mut overlap: ::core::ffi::c_int,
    mut src_seq: *mut ::core::ffi::c_char,
    mut bal_seq: *mut ::core::ffi::c_char,
    mut kset: *mut KmerSet,
    mut WORDF: Kmer,
    mut start: *mut ::core::ffi::c_int,
    mut end: *mut ::core::ffi::c_int,
    mut bal: *mut boolean,
    mut KmerCtg1: *mut Kmer,
    mut len1: ::core::ffi::c_int,
    mut KmerCtg2: *mut Kmer,
    mut len2: ::core::ffi::c_int,
    mut index1: *mut ::core::ffi::c_int,
    mut index2: *mut ::core::ffi::c_int,
) -> boolean {
    let mut index: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut bal_j: ::core::ffi::c_int = 0;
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
    let mut flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut bal_flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ctg1start: ::core::ffi::c_int = 0;
    let mut bal_ctg1start: ::core::ffi::c_int = 0;
    let mut ctg2end: ::core::ffi::c_int = 0;
    let mut bal_ctg2end: ::core::ffi::c_int = 0;
    let mut seqStart: ::core::ffi::c_int = 0;
    let mut bal_start: ::core::ffi::c_int = 0;
    let mut seqEnd: ::core::ffi::c_int = 0;
    let mut bal_end: ::core::ffi::c_int = 0;
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut found: boolean = 0;
    if len_seq < overlap + 1 as ::core::ffi::c_int {
        return 0 as boolean;
    }
    word.low2 = 0 as ::core::ffi::c_ulonglong;
    word.high2 = word.low2;
    word.low1 = word.high2;
    word.high1 = word.low1;
    index = 0 as ::core::ffi::c_int;
    while index < overlap {
        word = KmerLeftBitMoveBy2(word);
        word.low2 |= *src_seq.offset(index as isize) as ::core::ffi::c_ulonglong;
        index += 1;
    }
    reverseComplementSeq(src_seq, len_seq, bal_seq);
    bal_word = reverseComplement(word, overlap);
    bal_j = len_seq - 0 as ::core::ffi::c_int - overlap;
    bal_flag = 0 as ::core::ffi::c_int;
    flag = bal_flag;
    if KmerSmaller(word, bal_word) != 0 {
        found = search_kmerset(kset, word, &raw mut node) as boolean;
    } else {
        found = search_kmerset(kset, bal_word, &raw mut node) as boolean;
    }
    if found as ::core::ffi::c_int != 0 && (*node).linear() == 0
        && (*node).checked() == 0
    {
        if flag == 0 && (*node).inEdge() as ::core::ffi::c_int == 1 as ::core::ffi::c_int
        {
            ctg1start = searchKmerOnCtg(word, KmerCtg1, len1);
            if ctg1start >= 0 as ::core::ffi::c_int {
                flag = 1 as ::core::ffi::c_int;
                seqStart = j + overlap - 1 as ::core::ffi::c_int;
            }
        }
        if bal_flag == 0
            && (*node).inEdge() as ::core::ffi::c_int == 2 as ::core::ffi::c_int
        {
            bal_ctg2end = searchKmerOnCtg(bal_word, KmerCtg2, len2);
            if bal_ctg2end >= 0 as ::core::ffi::c_int {
                bal_flag = 2 as ::core::ffi::c_int;
                bal_end = bal_j + overlap - 1 as ::core::ffi::c_int;
            }
        }
    }
    j = 1 as ::core::ffi::c_int;
    while j <= len_seq - overlap {
        word = nextKmerLocal(
            word,
            *src_seq.offset((j - 1 as ::core::ffi::c_int + overlap) as isize),
            WORDF,
        );
        bal_j = len_seq - j - overlap;
        bal_word = prevKmerLocal(bal_word, *bal_seq.offset(bal_j as isize), overlap);
        if KmerSmaller(word, bal_word) != 0 {
            found = search_kmerset(kset, word, &raw mut node) as boolean;
        } else {
            found = search_kmerset(kset, bal_word, &raw mut node) as boolean;
        }
        if found as ::core::ffi::c_int != 0 && (*node).linear() == 0
            && (*node).checked() == 0
        {
            if flag == 0
                && (*node).inEdge() as ::core::ffi::c_int == 1 as ::core::ffi::c_int
            {
                ctg1start = searchKmerOnCtg(word, KmerCtg1, len1);
                if ctg1start >= 0 as ::core::ffi::c_int {
                    flag = 1 as ::core::ffi::c_int;
                    seqStart = j + overlap - 1 as ::core::ffi::c_int;
                }
            } else if flag == 1 as ::core::ffi::c_int
                && (*node).inEdge() as ::core::ffi::c_int == 1 as ::core::ffi::c_int
            {
                index = searchKmerOnCtg(word, KmerCtg1, len1);
                if index >= 0 as ::core::ffi::c_int && index > ctg1start {
                    ctg1start = index;
                    seqStart = j + overlap - 1 as ::core::ffi::c_int;
                }
            } else if flag == 1 as ::core::ffi::c_int
                && (*node).inEdge() as ::core::ffi::c_int == 2 as ::core::ffi::c_int
            {
                ctg2end = searchKmerOnCtg(word, KmerCtg2, len2);
                if ctg2end >= 0 as ::core::ffi::c_int {
                    flag = 3 as ::core::ffi::c_int;
                    seqEnd = j + overlap - 1 as ::core::ffi::c_int;
                    break;
                }
            }
            if bal_flag == 0
                && (*node).inEdge() as ::core::ffi::c_int == 2 as ::core::ffi::c_int
            {
                bal_ctg2end = searchKmerOnCtg(bal_word, KmerCtg2, len2);
                if bal_ctg2end >= 0 as ::core::ffi::c_int {
                    bal_flag = 2 as ::core::ffi::c_int;
                    bal_end = bal_j + overlap - 1 as ::core::ffi::c_int;
                }
            } else if bal_flag == 2 as ::core::ffi::c_int
                && (*node).inEdge() as ::core::ffi::c_int == 2 as ::core::ffi::c_int
            {
                index = searchKmerOnCtg(bal_word, KmerCtg2, len2);
                if index >= 0 as ::core::ffi::c_int && index < bal_ctg2end {
                    bal_ctg2end = index;
                    bal_end = bal_j + overlap - 1 as ::core::ffi::c_int;
                }
            } else if bal_flag == 2 as ::core::ffi::c_int
                && (*node).inEdge() as ::core::ffi::c_int == 1 as ::core::ffi::c_int
            {
                bal_ctg1start = searchKmerOnCtg(bal_word, KmerCtg1, len1);
                if bal_ctg1start >= 0 as ::core::ffi::c_int {
                    bal_flag = 3 as ::core::ffi::c_int;
                    bal_start = bal_j + overlap - 1 as ::core::ffi::c_int;
                    break;
                }
            }
        }
        j += 1;
    }
    if flag == 3 as ::core::ffi::c_int {
        *start = seqStart;
        *end = seqEnd;
        *bal = 0 as boolean;
        *index1 = ctg1start;
        *index2 = ctg2end;
        return 1 as boolean;
    } else if bal_flag == 3 as ::core::ffi::c_int {
        *start = bal_start;
        *end = bal_end;
        *bal = 1 as boolean;
        *index1 = bal_ctg1start;
        *index2 = bal_ctg2end;
        return 1 as boolean;
    }
    return 0 as boolean;
}
unsafe extern "C" fn cutSeqFromTightStr(
    mut tightStr: *mut ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
    mut revS: ::core::ffi::c_int,
    mut src_seq: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    end = if end < length { end } else { length - 1 as ::core::ffi::c_int };
    start = if start >= 0 as ::core::ffi::c_int {
        start
    } else {
        0 as ::core::ffi::c_int
    };
    if revS == 0 {
        i = start;
        while i <= end {
            let fresh2 = index;
            index = index + 1;
            *src_seq.offset(fresh2 as isize) = getCharInTightString(tightStr, i);
            i += 1;
        }
    } else {
        i = length - 1 as ::core::ffi::c_int - start;
        while i >= length - end - 1 as ::core::ffi::c_int {
            let fresh3 = index;
            index = index + 1;
            *src_seq.offset(fresh3 as isize) = (getCharInTightString(tightStr, i)
                as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                as ::core::ffi::c_char;
            i -= 1;
        }
    }
    return end - start + 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn cutSeqFromCtg(
    mut ctgID: ::core::ffi::c_uint,
    mut start: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
    mut sequence: *mut ::core::ffi::c_char,
    mut originOverlap: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut bal_ctg: ::core::ffi::c_uint = getTwinCtg(ctgID);
    if (*contig_array.offset(ctgID as isize)).length < 1 as ::core::ffi::c_uint {
        return 0 as ::core::ffi::c_int;
    }
    let mut length: ::core::ffi::c_int = (*contig_array.offset(ctgID as isize))
        .length
        .wrapping_add(originOverlap as ::core::ffi::c_uint) as ::core::ffi::c_int;
    if !(*contig_array.offset(ctgID as isize)).seq.is_null() {
        return cutSeqFromTightStr(
            (*contig_array.offset(ctgID as isize)).seq,
            length,
            start,
            end,
            0 as ::core::ffi::c_int,
            sequence,
        )
    } else {
        return cutSeqFromTightStr(
            (*contig_array.offset(bal_ctg as isize)).seq,
            length,
            start,
            end,
            1 as ::core::ffi::c_int,
            sequence,
        )
    };
}
unsafe extern "C" fn cutSeqFromRead(
    mut src_seq: *mut ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
    mut end: ::core::ffi::c_int,
    mut sequence: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if end >= length {
        fprintf(
            __stderrp,
            b"The index is bigger than the length: end %d length %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            end,
            length,
        );
    }
    end = if end < length { end } else { length - 1 as ::core::ffi::c_int };
    start = if start >= 0 as ::core::ffi::c_int {
        start
    } else {
        0 as ::core::ffi::c_int
    };
    let mut i: ::core::ffi::c_int = 0;
    i = start;
    while i <= end {
        *sequence.offset((i - start) as isize) = *src_seq.offset(i as isize);
        i += 1;
    }
    return end - start + 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn printSeq(
    mut fo: *mut FILE,
    mut seq: *mut ::core::ffi::c_char,
    mut len: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < len {
        fprintf(
            fo,
            b"%c\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(*b"ACTG\0")[*seq.offset(i as isize) as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int,
        );
        i += 1;
    }
    fprintf(fo, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn readsCrossGap(
    mut rdArray: *mut READNEARBY,
    mut num: ::core::ffi::c_int,
    mut originOverlap: ::core::ffi::c_int,
    mut gapSeqArray: *mut DARRAY,
    mut kmerCtg1: *mut Kmer,
    mut kmerCtg2: *mut Kmer,
    mut overlap: ::core::ffi::c_int,
    mut ctg1: *mut CTGinSCAF,
    mut ctg2: *mut CTGinSCAF,
    mut kmerS: *mut KmerSet,
    mut WordFilter: Kmer,
    mut min: ::core::ffi::c_int,
    mut max_0: ::core::ffi::c_int,
    mut offset1: ::core::ffi::c_int,
    mut offset2: ::core::ffi::c_int,
    mut seqGap: *mut ::core::ffi::c_char,
    mut seqCtg1: *mut ::core::ffi::c_char,
    mut seqCtg2: *mut ::core::ffi::c_char,
    mut cut1: ::core::ffi::c_int,
    mut cut2: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut start: ::core::ffi::c_int = 0;
    let mut end: ::core::ffi::c_int = 0;
    let mut startOnCtg1: ::core::ffi::c_int = 0;
    let mut endOnCtg2: ::core::ffi::c_int = 0;
    let mut bal_seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut src_seq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut pt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut bal: boolean = 0;
    let mut ret: boolean = 0 as boolean;
    let mut FILL: boolean = 0;
    let mut maxScore: ::core::ffi::c_double = 0.0f64;
    let mut maxIndex: ::core::ffi::c_int = 0;
    let mut lenCtg1: ::core::ffi::c_int = 0;
    let mut lenCtg2: ::core::ffi::c_int = 0;
    let mut buffer_size: ::core::ffi::c_int = if maxReadLen > 100 as ::core::ffi::c_int {
        maxReadLen
    } else {
        100 as ::core::ffi::c_int
    };
    let mut length: ::core::ffi::c_int = (*contig_array.offset((*ctg1).ctgID as isize))
        .length
        .wrapping_add(originOverlap as ::core::ffi::c_uint) as ::core::ffi::c_int;
    if buffer_size > offset1 {
        lenCtg1 = cutSeqFromCtg(
            (*ctg1).ctgID,
            length - cut1 - (buffer_size - offset1),
            length - 1 as ::core::ffi::c_int - cut1,
            seqCtg1,
            originOverlap,
        );
        i = 0 as ::core::ffi::c_int;
        while i < offset1 {
            *seqCtg1.offset((lenCtg1 + i) as isize) = *seqGap.offset(i as isize);
            i += 1;
        }
        lenCtg1 += offset1;
    } else {
        i = offset1 - buffer_size;
        while i < offset1 {
            *seqCtg1.offset((i + buffer_size - offset1) as isize) = *seqGap
                .offset(i as isize);
            i += 1;
        }
        lenCtg1 = buffer_size;
    }
    length = (*contig_array.offset((*ctg2).ctgID as isize))
        .length
        .wrapping_add(originOverlap as ::core::ffi::c_uint) as ::core::ffi::c_int;
    if buffer_size > offset2 {
        lenCtg2 = cutSeqFromCtg(
            (*ctg2).ctgID,
            cut2,
            buffer_size - offset2 - 1 as ::core::ffi::c_int + cut2,
            seqCtg2.offset(offset2 as isize) as *mut ::core::ffi::c_char,
            originOverlap,
        );
        i = 0 as ::core::ffi::c_int;
        while i < offset2 {
            *seqCtg2.offset(i as isize) = *seqGap.offset((i + offset1) as isize);
            i += 1;
        }
        lenCtg2 += offset2;
    } else {
        i = 0 as ::core::ffi::c_int;
        while i < buffer_size {
            *seqCtg2.offset(i as isize) = *seqGap.offset((i + offset1) as isize);
            i += 1;
        }
        lenCtg2 = buffer_size;
    }
    let mut len1: ::core::ffi::c_int = 0;
    let mut len2: ::core::ffi::c_int = 0;
    len1 = if CTGendLen < lenCtg1 { CTGendLen } else { lenCtg1 };
    len2 = if CTGendLen < lenCtg2 { CTGendLen } else { lenCtg2 };
    chopKmer4Ctg(
        kmerCtg1,
        len1,
        overlap,
        seqCtg1.offset((lenCtg1 - len1) as isize) as *mut ::core::ffi::c_char,
        WordFilter,
    );
    chopKmer4Ctg(kmerCtg2, len2, overlap, seqCtg2, WordFilter);
    len1 -= overlap - 1 as ::core::ffi::c_int;
    len2 -= overlap - 1 as ::core::ffi::c_int;
    src_seq = ckalloc(
        (maxReadLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    bal_seq = ckalloc(
        (maxReadLen as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    let mut START: *mut ::core::ffi::c_int = ckalloc(
        (num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    let mut END: *mut ::core::ffi::c_int = ckalloc(
        (num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    let mut INDEX1: *mut ::core::ffi::c_int = ckalloc(
        (num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    let mut INDEX2: *mut ::core::ffi::c_int = ckalloc(
        (num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_int;
    let mut SCORE: *mut ::core::ffi::c_double = ckalloc(
        (num as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_double;
    let mut BAL: *mut boolean = ckalloc(
        (num as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    memset(
        SCORE as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (num as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t),
    );
    i = 0 as ::core::ffi::c_int;
    while i < num {
        getSeqFromRead(*rdArray.offset(i as isize), src_seq);
        FILL = chopReadFillGap(
            (*rdArray.offset(i as isize)).len,
            overlap,
            src_seq,
            bal_seq,
            kmerS,
            WordFilter,
            &raw mut start,
            &raw mut end,
            &raw mut bal,
            kmerCtg1,
            len1,
            kmerCtg2,
            len2,
            &raw mut startOnCtg1,
            &raw mut endOnCtg2,
        );
        if !(FILL == 0 || end - start < min || end - start > max_0) {
            if !(overlap + (len1 - startOnCtg1 - 1 as ::core::ffi::c_int) + endOnCtg2
                - (end - start) > originOverlap)
            {
                *START.offset(i as isize) = start;
                *END.offset(i as isize) = end;
                *INDEX1.offset(i as isize) = startOnCtg1;
                *INDEX2.offset(i as isize) = endOnCtg2;
                *BAL.offset(i as isize) = bal;
                let mut matchLen: ::core::ffi::c_int = if 2 as ::core::ffi::c_int
                    * overlap < end - start + overlap
                {
                    2 as ::core::ffi::c_int * overlap
                } else {
                    end - start + overlap
                };
                let mut match_0: ::core::ffi::c_int = 0;
                let mut alignLen: ::core::ffi::c_int = matchLen;
                let mut ctgLeft: ::core::ffi::c_int = lenCtg1
                    - (len1 + overlap - 1 as ::core::ffi::c_int) + startOnCtg1;
                let mut readLeft: ::core::ffi::c_int = start - overlap
                    + 1 as ::core::ffi::c_int;
                let mut cmpLen: ::core::ffi::c_int = if ctgLeft < readLeft {
                    ctgLeft
                } else {
                    readLeft
                };
                cmpLen = if cmpLen <= MAXREADLENGTH { cmpLen } else { MAXREADLENGTH };
                cutSeqFromRead(
                    seqCtg1,
                    lenCtg1,
                    ctgLeft - cmpLen,
                    ctgLeft - 1 as ::core::ffi::c_int,
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                );
                if bal == 0 {
                    cutSeqFromRead(
                        src_seq,
                        (*rdArray.offset(i as isize)).len,
                        readLeft - cmpLen,
                        readLeft - 1 as ::core::ffi::c_int,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                } else {
                    cutSeqFromRead(
                        bal_seq,
                        (*rdArray.offset(i as isize)).len,
                        readLeft - cmpLen,
                        readLeft - 1 as ::core::ffi::c_int,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                }
                match_0 = compareSequences(
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                    &raw mut slowSequence as *mut ::core::ffi::c_char,
                    cmpLen,
                    cmpLen,
                );
                alignLen += cmpLen;
                matchLen += match_0;
                let mut ctgRight: ::core::ffi::c_int = len1 - startOnCtg1
                    - 1 as ::core::ffi::c_int;
                cmpLen = if ctgRight
                    < (*rdArray.offset(i as isize)).len - start - 1 as ::core::ffi::c_int
                {
                    ctgRight
                } else {
                    (*rdArray.offset(i as isize)).len - start - 1 as ::core::ffi::c_int
                };
                cmpLen = if cmpLen <= MAXREADLENGTH { cmpLen } else { MAXREADLENGTH };
                cutSeqFromRead(
                    seqCtg1,
                    lenCtg1,
                    ctgLeft + overlap,
                    ctgLeft + overlap + cmpLen - 1 as ::core::ffi::c_int,
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                );
                if bal == 0 {
                    cutSeqFromRead(
                        src_seq,
                        (*rdArray.offset(i as isize)).len,
                        start + 1 as ::core::ffi::c_int,
                        start + cmpLen,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                } else {
                    cutSeqFromRead(
                        bal_seq,
                        (*rdArray.offset(i as isize)).len,
                        start + 1 as ::core::ffi::c_int,
                        start + cmpLen,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                }
                match_0 = compareSequences(
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                    &raw mut slowSequence as *mut ::core::ffi::c_char,
                    cmpLen,
                    cmpLen,
                );
                alignLen += cmpLen;
                matchLen += match_0;
                ctgLeft = endOnCtg2;
                readLeft = end - overlap + 1 as ::core::ffi::c_int;
                cmpLen = if ctgLeft < readLeft { ctgLeft } else { readLeft };
                cmpLen = if ctgLeft <= MAXREADLENGTH { ctgLeft } else { MAXREADLENGTH };
                cutSeqFromRead(
                    seqCtg2,
                    lenCtg2,
                    endOnCtg2 - cmpLen,
                    endOnCtg2 - 1 as ::core::ffi::c_int,
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                );
                if bal == 0 {
                    cutSeqFromRead(
                        src_seq,
                        (*rdArray.offset(i as isize)).len,
                        readLeft - cmpLen,
                        readLeft - 1 as ::core::ffi::c_int,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                } else {
                    cutSeqFromRead(
                        bal_seq,
                        (*rdArray.offset(i as isize)).len,
                        readLeft - cmpLen,
                        readLeft - 1 as ::core::ffi::c_int,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                }
                match_0 = compareSequences(
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                    &raw mut slowSequence as *mut ::core::ffi::c_char,
                    cmpLen,
                    cmpLen,
                );
                alignLen += cmpLen;
                matchLen += match_0;
                ctgRight = lenCtg2 - endOnCtg2 - overlap;
                cmpLen = if ctgRight
                    < (*rdArray.offset(i as isize)).len - end - 1 as ::core::ffi::c_int
                {
                    ctgRight
                } else {
                    (*rdArray.offset(i as isize)).len - end - 1 as ::core::ffi::c_int
                };
                cmpLen = if cmpLen <= MAXREADLENGTH { cmpLen } else { MAXREADLENGTH };
                cutSeqFromRead(
                    seqCtg2,
                    lenCtg2,
                    endOnCtg2 + overlap,
                    endOnCtg2 + overlap + cmpLen - 1 as ::core::ffi::c_int,
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                );
                if bal == 0 {
                    cutSeqFromRead(
                        src_seq,
                        (*rdArray.offset(i as isize)).len,
                        end + 1 as ::core::ffi::c_int,
                        end + cmpLen,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                } else {
                    cutSeqFromRead(
                        bal_seq,
                        (*rdArray.offset(i as isize)).len,
                        end + 1 as ::core::ffi::c_int,
                        end + cmpLen,
                        &raw mut slowSequence as *mut ::core::ffi::c_char,
                    );
                }
                match_0 = compareSequences(
                    &raw mut fastSequence as *mut ::core::ffi::c_char,
                    &raw mut slowSequence as *mut ::core::ffi::c_char,
                    cmpLen,
                    cmpLen,
                );
                alignLen += cmpLen;
                matchLen += match_0;
                let mut score: ::core::ffi::c_double = matchLen as ::core::ffi::c_double
                    / alignLen as ::core::ffi::c_double;
                if maxScore < score {
                    maxScore = score;
                    maxIndex = i;
                }
                *SCORE.offset(i as isize) = score;
            }
        }
        i += 1;
    }
    if maxScore > 0.9f64 {
        getSeqFromRead(*rdArray.offset(maxIndex as isize), src_seq);
        reverseComplementSeq(src_seq, (*rdArray.offset(maxIndex as isize)).len, bal_seq);
        let mut leftRemain: ::core::ffi::c_int = if offset1
            - (len1 - *INDEX1.offset(maxIndex as isize) - 1 as ::core::ffi::c_int)
            > 0 as ::core::ffi::c_int
        {
            offset1
                - (len1 - *INDEX1.offset(maxIndex as isize) - 1 as ::core::ffi::c_int)
        } else {
            0 as ::core::ffi::c_int
        };
        let mut rightRemain: ::core::ffi::c_int = if offset2
            - (overlap + *INDEX2.offset(maxIndex as isize)) > 0 as ::core::ffi::c_int
        {
            offset2 - (overlap + *INDEX2.offset(maxIndex as isize))
        } else {
            0 as ::core::ffi::c_int
        };
        (*ctg1).gapSeqOffset = (*gapSeqArray).item_c as ::core::ffi::c_int;
        (*ctg1)
            .set_gapSeqLen(
                (*END.offset(maxIndex as isize) - *START.offset(maxIndex as isize)
                    + leftRemain + rightRemain) as ::core::ffi::c_uint
                    as ::core::ffi::c_uint,
            );
        if !darrayPut(
                gapSeqArray,
                ((*ctg1).gapSeqOffset
                    + (*END.offset(maxIndex as isize) - *START.offset(maxIndex as isize)
                        + leftRemain + rightRemain) / 4 as ::core::ffi::c_int)
                    as ::core::ffi::c_longlong,
            )
            .is_null()
        {
            pt = darrayPut(gapSeqArray, (*ctg1).gapSeqOffset as ::core::ffi::c_longlong)
                as *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < leftRemain {
                writeChar2tightString(*seqGap.offset(j as isize), pt, j);
                j += 1;
            }
            j = *START.offset(maxIndex as isize) + 1 as ::core::ffi::c_int;
            while j <= *END.offset(maxIndex as isize) {
                if *BAL.offset(maxIndex as isize) != 0 {
                    writeChar2tightString(
                        *bal_seq.offset(j as isize),
                        pt,
                        j - *START.offset(maxIndex as isize) - 1 as ::core::ffi::c_int
                            + leftRemain,
                    );
                } else {
                    writeChar2tightString(
                        *src_seq.offset(j as isize),
                        pt,
                        j - *START.offset(maxIndex as isize) - 1 as ::core::ffi::c_int
                            + leftRemain,
                    );
                }
                j += 1;
            }
            j = offset2 - rightRemain;
            while j < offset2 {
                writeChar2tightString(
                    *seqGap.offset((j + leftRemain) as isize),
                    pt,
                    j + *END.offset(maxIndex as isize) - *START.offset(maxIndex as isize)
                        + leftRemain,
                );
                j += 1;
            }
            (*ctg1)
                .set_cutTail(
                    (if len1 - *INDEX1.offset(maxIndex as isize)
                        - 1 as ::core::ffi::c_int - offset1 + cut1 > cut1
                    {
                        len1 - *INDEX1.offset(maxIndex as isize)
                            - 1 as ::core::ffi::c_int - offset1 + cut1
                    } else {
                        cut1
                    }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            (*ctg2)
                .set_cutHead(
                    (if overlap + *INDEX2.offset(maxIndex as isize) - offset2 + cut2
                        > cut2
                    {
                        overlap + *INDEX2.offset(maxIndex as isize) - offset2 + cut2
                    } else {
                        cut2
                    }) as ::core::ffi::c_uint as ::core::ffi::c_uint,
                );
            (*ctg2).set_scaftig_start(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
            ret = 1 as boolean;
        }
    }
    free(START as *mut ::core::ffi::c_void);
    free(END as *mut ::core::ffi::c_void);
    free(INDEX1 as *mut ::core::ffi::c_void);
    free(INDEX2 as *mut ::core::ffi::c_void);
    free(SCORE as *mut ::core::ffi::c_void);
    free(BAL as *mut ::core::ffi::c_void);
    free(src_seq as *mut ::core::ffi::c_void);
    free(bal_seq as *mut ::core::ffi::c_void);
    return ret;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
