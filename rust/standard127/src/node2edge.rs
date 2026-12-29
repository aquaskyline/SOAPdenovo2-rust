use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        _: *mut ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn stackBackup(astack: *mut STACK);
    fn stackRecover(astack: *mut STACK);
    fn stackPush(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn stackPop(astack: *mut STACK) -> *mut ::core::ffi::c_void;
    fn freeStack(astack: *mut STACK);
    fn emptyStack(astack: *mut STACK);
    fn createStack(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut STACK;
    fn gzopen(
        path: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> gzFile;
    fn gzclose(file: gzFile) -> ::core::ffi::c_int;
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
    fn dislink2nextUncertain(
        node: *mut kmer_t,
        ch: ::core::ffi::c_char,
        smaller: boolean,
    );
    fn dislink2prevUncertain(
        node: *mut kmer_t,
        ch: ::core::ffi::c_char,
        smaller: boolean,
    );
    fn firstCharInKmer(kmer: Kmer) -> ::core::ffi::c_char;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn output_1edge(edge: *mut preEDGE, fp: *mut gzFile);
    fn PrintKmer(fp: *mut FILE, kmer: Kmer);
    fn KmerLarger(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerSmaller(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerEqual(kmer1: Kmer, kmer2: Kmer) -> boolean;
    fn KmerPlus(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn nextKmer(prev: Kmer, ch: ::core::ffi::c_char) -> Kmer;
    fn reverseComplement(word: Kmer, overlap: ::core::ffi::c_int) -> Kmer;
    fn hash_kmer(kmer: Kmer) -> ubyte8;
    fn lastCharInKmer(kmer: Kmer) -> ::core::ffi::c_char;
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut KmerSets: *mut *mut KmerSet;
    static mut KmerSetsPatch: *mut *mut KmerSet;
    static mut num_ed: ::core::ffi::c_uint;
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
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct preedge {
    pub from_node: Kmer,
    pub to_node: Kmer,
    pub seq: *mut ::core::ffi::c_char,
    pub length: ::core::ffi::c_int,
    #[bitfield(name = "cvg", ty = "::core::ffi::c_ushort", bits = "0..=13")]
    #[bitfield(name = "bal_edge", ty = "::core::ffi::c_uint", bits = "14..=15")]
    pub cvg_bal_edge: [u8; 2],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 2],
}
pub type preEDGE = preedge;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer_pt {
    pub node: *mut kmer_t,
    pub kmer: Kmer,
    pub isSmaller: boolean,
    pub next: *mut kmer_pt,
}
pub type KMER_PT = kmer_pt;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const MaxEdgeCov: ::core::ffi::c_int = 16000 as ::core::ffi::c_int;
pub const K_LOAD_FACTOR: ::core::ffi::c_double = 0.75f64;
pub const EDGE_BIT_SIZE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const EDGE_XOR_MASK: ::core::ffi::c_uint = 0x3f as ::core::ffi::c_uint;
pub const KMERPTBLOCKSIZE: ::core::ffi::c_int = 1000 as ::core::ffi::c_int;
static mut nodeCounter: ::core::ffi::c_int = 0;
static mut edge_length_limit: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;
static mut edge_c: ::core::ffi::c_int = 0;
static mut edgeCounter: ::core::ffi::c_int = 0;
static mut temp_edge: preEDGE = preedge {
    from_node: kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    },
    to_node: kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    },
    seq: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    length: 0,
    cvg_bal_edge: [0; 2],
    c2rust_padding: [0; 2],
};
static mut edge_seq: [::core::ffi::c_char; 100000] = [0; 100000];
static mut nodeStack: *mut STACK = ::core::ptr::null::<STACK>() as *mut STACK;
static mut bal_nodeStack: *mut STACK = ::core::ptr::null::<STACK>() as *mut STACK;
#[no_mangle]
pub unsafe extern "C" fn kmer2edges(mut outfile: *mut ::core::ffi::c_char) {
    let mut fp: *mut gzFile = ::core::ptr::null_mut::<gzFile>();
    let mut temp: [::core::ffi::c_char; 256] = [0; 256];
    sprintf(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"%s.edge.gz\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = gzopen(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut gzFile;
    make_edge(fp);
    gzclose(fp as gzFile);
    num_ed = edge_c as ::core::ffi::c_uint;
}
unsafe extern "C" fn stringBeads(
    mut firstBead: *mut KMER_PT,
    mut nextch: ::core::ffi::c_char,
    mut node_c: *mut ::core::ffi::c_int,
) {
    let mut smaller: boolean = 0;
    let mut found: boolean = 0;
    let mut tempKmer: Kmer = kmer {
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
    let mut word: Kmer = (*firstBead).kmer;
    let mut hash_ban: ubyte8 = 0;
    let mut outgoing_node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut nodeCounter_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut setPicker: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_char = 0;
    let mut flag: ::core::ffi::c_uchar = 0;
    let mut temp_pt: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    let mut prev_pt: *mut KMER_PT = firstBead;
    word = (*prev_pt).kmer;
    nodeCounter_0 = 1 as ::core::ffi::c_int;
    word = nextKmer(word, nextch);
    bal_word = reverseComplement(word, overlaplen);
    if KmerLarger(word, bal_word) != 0 {
        tempKmer = bal_word;
        bal_word = word;
        word = tempKmer;
        smaller = 0 as boolean;
    } else {
        smaller = 1 as boolean;
    }
    hash_ban = hash_kmer(word);
    setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
    found = search_kmerset(
        *KmerSets.offset(setPicker as isize),
        word,
        &raw mut outgoing_node,
    ) as boolean;
    while found as ::core::ffi::c_int != 0
        && (*outgoing_node).linear() as ::core::ffi::c_int != 0
    {
        nodeCounter_0 += 1;
        temp_pt = stackPush(nodeStack) as *mut KMER_PT;
        (*temp_pt).node = outgoing_node;
        (*temp_pt).isSmaller = smaller;
        if smaller != 0 {
            (*temp_pt).kmer = word;
        } else {
            (*temp_pt).kmer = bal_word;
        }
        prev_pt = temp_pt;
        if smaller != 0 {
            ch = 0 as ::core::ffi::c_char;
            while (ch as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
                flag = (((*outgoing_node).r_links() as ::core::ffi::c_int
                    >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                    & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
                if flag != 0 {
                    break;
                }
                ch += 1;
            }
            word = nextKmer((*prev_pt).kmer, ch);
            bal_word = reverseComplement(word, overlaplen);
            if KmerLarger(word, bal_word) != 0 {
                tempKmer = bal_word;
                bal_word = word;
                word = tempKmer;
                smaller = 0 as boolean;
            } else {
                smaller = 1 as boolean;
            }
            hash_ban = hash_kmer(word);
            setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
            found = search_kmerset(
                *KmerSets.offset(setPicker as isize),
                word,
                &raw mut outgoing_node,
            ) as boolean;
        } else {
            ch = 0 as ::core::ffi::c_char;
            while (ch as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
                flag = (((*outgoing_node).l_links.l_links.l_links() as ::core::ffi::c_int
                    >> ch as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                    & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
                if flag != 0 {
                    break;
                }
                ch += 1;
            }
            word = nextKmer(
                (*prev_pt).kmer,
                (ch as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
            );
            bal_word = reverseComplement(word, overlaplen);
            if KmerLarger(word, bal_word) != 0 {
                tempKmer = bal_word;
                bal_word = word;
                word = tempKmer;
                smaller = 0 as boolean;
            } else {
                smaller = 1 as boolean;
            }
            hash_ban = hash_kmer(word);
            setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
            found = search_kmerset(
                *KmerSets.offset(setPicker as isize),
                word,
                &raw mut outgoing_node,
            ) as boolean;
        }
    }
    if !outgoing_node.is_null() {
        nodeCounter_0 += 1;
        temp_pt = stackPush(nodeStack) as *mut KMER_PT;
        (*temp_pt).node = outgoing_node;
        (*temp_pt).isSmaller = smaller;
        if smaller != 0 {
            (*temp_pt).kmer = word;
        } else {
            (*temp_pt).kmer = bal_word;
        }
    }
    *node_c = nodeCounter_0;
}
unsafe extern "C" fn startEdgeFromNode(
    mut node1: *mut kmer_t,
    mut fp: *mut gzFile,
) -> ::core::ffi::c_int {
    let mut node_c: ::core::ffi::c_int = 0;
    let mut palindrome: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_uchar = 0;
    let mut ite_pt: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    let mut temp_pt: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    let mut word1: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut bal_word1: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut ch1: ::core::ffi::c_char = 0;
    word1 = (*node1).seq;
    bal_word1 = reverseComplement(word1, overlaplen);
    ch1 = 0 as ::core::ffi::c_char;
    while (ch1 as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
        flag = (((*node1).r_links() as ::core::ffi::c_int
            >> ch1 as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
            & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
        if !(flag == 0) {
            emptyStack(nodeStack);
            temp_pt = stackPush(nodeStack) as *mut KMER_PT;
            (*temp_pt).node = node1;
            (*temp_pt).isSmaller = 1 as boolean;
            (*temp_pt).kmer = word1;
            stringBeads(temp_pt, ch1, &raw mut node_c);
            if node_c < 2 as ::core::ffi::c_int {
                fprintf(
                    __stderrp,
                    b"%d nodes in this line!!!!!!!!!!!\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    node_c,
                );
            } else {
                stackBackup(nodeStack);
                emptyStack(bal_nodeStack);
                loop {
                    ite_pt = stackPop(nodeStack) as *mut KMER_PT;
                    if ite_pt.is_null() {
                        break;
                    }
                    temp_pt = stackPush(bal_nodeStack) as *mut KMER_PT;
                    (*temp_pt).kmer = reverseComplement((*ite_pt).kmer, overlaplen);
                }
                stackRecover(nodeStack);
                palindrome = check_iden_kmerList(nodeStack, bal_nodeStack);
                stackRecover(nodeStack);
                if palindrome != 0 {
                    merge_linearV2(0 as ::core::ffi::c_char, nodeStack, node_c, fp);
                } else {
                    merge_linearV2(1 as ::core::ffi::c_char, nodeStack, node_c, fp);
                }
            }
        }
        ch1 += 1;
    }
    ch1 = 0 as ::core::ffi::c_char;
    while (ch1 as ::core::ffi::c_int) < 4 as ::core::ffi::c_int {
        flag = (((*node1).l_links.l_links.l_links() as ::core::ffi::c_int
            >> ch1 as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
            & EDGE_XOR_MASK) as ::core::ffi::c_uchar;
        if !(flag == 0) {
            emptyStack(nodeStack);
            temp_pt = stackPush(nodeStack) as *mut KMER_PT;
            (*temp_pt).node = node1;
            (*temp_pt).isSmaller = 0 as boolean;
            (*temp_pt).kmer = bal_word1;
            stringBeads(
                temp_pt,
                (ch1 as ::core::ffi::c_int ^ 0x2 as ::core::ffi::c_int)
                    as ::core::ffi::c_char,
                &raw mut node_c,
            );
            if node_c < 2 as ::core::ffi::c_int {
                fprintf(
                    __stderrp,
                    b"%d nodes in this line!!!!!!!!!!!\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    node_c,
                );
            } else {
                stackBackup(nodeStack);
                emptyStack(bal_nodeStack);
                loop {
                    ite_pt = stackPop(nodeStack) as *mut KMER_PT;
                    if ite_pt.is_null() {
                        break;
                    }
                    temp_pt = stackPush(bal_nodeStack) as *mut KMER_PT;
                    (*temp_pt).kmer = reverseComplement((*ite_pt).kmer, overlaplen);
                }
                stackRecover(nodeStack);
                palindrome = check_iden_kmerList(nodeStack, bal_nodeStack);
                stackRecover(nodeStack);
                if palindrome != 0 {
                    merge_linearV2(0 as ::core::ffi::c_char, nodeStack, node_c, fp);
                } else {
                    merge_linearV2(1 as ::core::ffi::c_char, nodeStack, node_c, fp);
                }
            }
        }
        ch1 += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn make_edge(mut fp: *mut gzFile) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut node1: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut set: *mut KmerSet = ::core::ptr::null_mut::<KmerSet>();
    KmerSetsPatch = ckalloc(
        (thrd_num as usize).wrapping_mul(::core::mem::size_of::<*mut KmerSet>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut *mut KmerSet;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        let ref mut fresh0 = *KmerSetsPatch.offset(i as isize);
        *fresh0 = init_kmerset(1000 as ubyte8, K_LOAD_FACTOR as ::core::ffi::c_float);
        i += 1;
    }
    nodeStack = createStack(
        KMERPTBLOCKSIZE,
        ::core::mem::size_of::<KMER_PT>() as size_t,
    );
    bal_nodeStack = createStack(
        KMERPTBLOCKSIZE,
        ::core::mem::size_of::<KMER_PT>() as size_t,
    );
    nodeCounter = 0 as ::core::ffi::c_int;
    edge_c = nodeCounter;
    edgeCounter = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < thrd_num {
        set = *KmerSets.offset(i as isize);
        (*set).iter_ptr = 0 as ubyte8;
        while (*set).iter_ptr < (*set).size {
            if *(*set)
                .flags
                .offset(((*set).iter_ptr >> 4 as ::core::ffi::c_int) as isize)
                >> (((*set).iter_ptr & 0xf as ubyte8) << 1 as ::core::ffi::c_int)
                & 0x1 as ubyte4 == 0
            {
                node1 = (*set).array.offset((*set).iter_ptr as isize);
                if (*node1).linear() == 0 && (*node1).deleted() == 0 {
                    startEdgeFromNode(node1, fp);
                }
            }
            (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
        }
        i += 1;
    }
    fprintf(
        __stderrp,
        b"%d (%d) edge(s) and %d extra node(s) constructed.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        edge_c,
        edgeCounter,
        nodeCounter,
    );
    freeStack(nodeStack);
    freeStack(bal_nodeStack);
}
unsafe extern "C" fn merge_linearV2(
    mut bal_edge: ::core::ffi::c_char,
    mut nStack: *mut STACK,
    mut count: ::core::ffi::c_int,
    mut fp: *mut gzFile,
) {
    let mut length: ::core::ffi::c_int = 0;
    let mut char_index: ::core::ffi::c_int = 0;
    let mut newedge: *mut preEDGE = ::core::ptr::null_mut::<preEDGE>();
    let mut del_node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut longNode: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut tightSeq: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut firstCh: ::core::ffi::c_char = 0;
    let mut symbol: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    let mut len_tSeq: ::core::ffi::c_int = 0;
    let mut wordplus: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut bal_wordplus: Kmer = kmer {
        high1: 0,
        low1: 0,
        high2: 0,
        low2: 0,
    };
    let mut hash_ban: ubyte8 = 0;
    let mut last_np: *mut KMER_PT = stackPop(nStack) as *mut KMER_PT;
    let mut second_last_np: *mut KMER_PT = stackPop(nStack) as *mut KMER_PT;
    let mut first_np: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    let mut second_np: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    let mut temp: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    let mut found: boolean = 0;
    let mut setPicker: ::core::ffi::c_int = 0;
    length = count - 1 as ::core::ffi::c_int;
    len_tSeq = length;
    if len_tSeq >= edge_length_limit {
        tightSeq = ckalloc(
            (len_tSeq as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
    } else {
        tightSeq = &raw mut edge_seq as *mut ::core::ffi::c_char;
    }
    char_index = length - 1 as ::core::ffi::c_int;
    newedge = &raw mut temp_edge;
    (*newedge).to_node = (*last_np).kmer;
    (*newedge).length = length;
    (*newedge).set_bal_edge(bal_edge as ::core::ffi::c_uint as ::core::ffi::c_uint);
    let fresh1 = char_index;
    char_index = char_index - 1;
    *tightSeq.offset(fresh1 as isize) = lastCharInKmer((*last_np).kmer);
    firstCh = firstCharInKmer((*second_last_np).kmer);
    dislink2prevUncertain((*last_np).node, firstCh, (*last_np).isSmaller);
    stackRecover(nStack);
    while (*nStack).item_c > 1 as ::core::ffi::c_int {
        second_np = stackPop(nStack) as *mut KMER_PT;
    }
    first_np = stackPop(nStack) as *mut KMER_PT;
    dislink2nextUncertain(
        (*first_np).node,
        lastCharInKmer((*second_np).kmer),
        (*first_np).isSmaller,
    );
    (*newedge).from_node = (*first_np).kmer;
    if length == 1 as ::core::ffi::c_int {
        nodeCounter += 1;
        wordplus = KmerPlus((*newedge).from_node, lastCharInKmer((*newedge).to_node));
        bal_wordplus = reverseComplement(wordplus, overlaplen + 1 as ::core::ffi::c_int);
        edge_c += 1;
        edgeCounter += 1;
        if KmerSmaller(wordplus, bal_wordplus) != 0 {
            hash_ban = hash_kmer(wordplus);
            setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
            found = put_kmerset(
                *KmerSetsPatch.offset(setPicker as isize),
                wordplus,
                4 as ubyte,
                4 as ubyte,
                &raw mut longNode,
            ) as boolean;
            if found != 0 {
                fprintf(
                    __stderrp,
                    b"LongNode \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, wordplus);
                fprintf(
                    __stderrp,
                    b" already exist.\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*longNode).l_links.edgeId = edge_c as ubyte4;
            (*longNode)
                .set_twin(
                    (bal_edge as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as ubyte4 as ubyte4,
                );
        } else {
            hash_ban = hash_kmer(bal_wordplus);
            setPicker = hash_ban.wrapping_rem(thrd_num as ubyte8) as ::core::ffi::c_int;
            found = put_kmerset(
                *KmerSetsPatch.offset(setPicker as isize),
                bal_wordplus,
                4 as ubyte,
                4 as ubyte,
                &raw mut longNode,
            ) as boolean;
            if found != 0 {
                fprintf(
                    __stderrp,
                    b"LongNode \0" as *const u8 as *const ::core::ffi::c_char,
                );
                PrintKmer(__stderrp, wordplus);
                fprintf(
                    __stderrp,
                    b" already exist.\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            (*longNode).l_links.edgeId = (edge_c + bal_edge as ::core::ffi::c_int)
                as ubyte4;
            (*longNode)
                .set_twin(
                    (-(bal_edge as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as ubyte4 as ubyte4,
                );
        }
    } else {
        edge_c += 1;
        edgeCounter += 1;
    }
    stackRecover(nStack);
    temp = stackPop(nStack) as *mut KMER_PT;
    while (*nStack).item_c > 1 as ::core::ffi::c_int {
        temp = stackPop(nStack) as *mut KMER_PT;
        del_node = (*temp).node;
        (*del_node).set_inEdge(1 as ubyte4 as ubyte4);
        symbol
            += (((*del_node).l_links.l_links.l_links() as ::core::ffi::c_int
                >> 0 as ::core::ffi::c_int * EDGE_BIT_SIZE) as ::core::ffi::c_uint
                & EDGE_XOR_MASK)
                .wrapping_add(
                    ((*del_node).l_links.l_links.l_links() as ::core::ffi::c_int
                        >> 1 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                        as ::core::ffi::c_uint & EDGE_XOR_MASK,
                )
                .wrapping_add(
                    ((*del_node).l_links.l_links.l_links() as ::core::ffi::c_int
                        >> 2 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                        as ::core::ffi::c_uint & EDGE_XOR_MASK,
                )
                .wrapping_add(
                    ((*del_node).l_links.l_links.l_links() as ::core::ffi::c_int
                        >> 3 as ::core::ffi::c_int * EDGE_BIT_SIZE)
                        as ::core::ffi::c_uint & EDGE_XOR_MASK,
                ) as ::core::ffi::c_longlong;
        let fresh2 = char_index;
        char_index = char_index - 1;
        *tightSeq.offset(fresh2 as isize) = lastCharInKmer((*temp).kmer);
    }
    stackRecover(nStack);
    temp = stackPop(nStack) as *mut KMER_PT;
    while (*nStack).item_c > 1 as ::core::ffi::c_int {
        temp = stackPop(nStack) as *mut KMER_PT;
        del_node = (*temp).node;
        (*del_node).set_inEdge(1 as ubyte4 as ubyte4);
        if (*temp).isSmaller != 0 {
            (*del_node).l_links.edgeId = edge_c as ubyte4;
            (*del_node)
                .set_twin(
                    (bal_edge as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as ubyte4 as ubyte4,
                );
        } else {
            (*del_node).l_links.edgeId = (edge_c + bal_edge as ::core::ffi::c_int)
                as ubyte4;
            (*del_node)
                .set_twin(
                    (-(bal_edge as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar as ubyte4 as ubyte4,
                );
        }
    }
    (*newedge).seq = tightSeq;
    if length > 1 as ::core::ffi::c_int {
        (*newedge)
            .set_cvg(
                (if symbol
                    / (length - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                    * 10 as ::core::ffi::c_longlong
                    > MaxEdgeCov as ::core::ffi::c_longlong
                {
                    MaxEdgeCov as ::core::ffi::c_longlong
                } else {
                    symbol
                        / (length - 1 as ::core::ffi::c_int) as ::core::ffi::c_longlong
                        * 10 as ::core::ffi::c_longlong
                }) as ::core::ffi::c_ushort as ::core::ffi::c_ushort,
            );
    } else {
        (*newedge).set_cvg(0 as ::core::ffi::c_ushort as ::core::ffi::c_ushort);
    }
    output_1edge(newedge, fp);
    if len_tSeq >= edge_length_limit {
        free(tightSeq as *mut ::core::ffi::c_void);
    }
    edge_c += bal_edge as ::core::ffi::c_int;
    if edge_c % 10000000 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"--- %d edge(s) built.\n\0" as *const u8 as *const ::core::ffi::c_char,
            edge_c,
        );
    }
}
unsafe extern "C" fn check_iden_kmerList(
    mut stack1: *mut STACK,
    mut stack2: *mut STACK,
) -> ::core::ffi::c_int {
    let mut ite1: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    let mut ite2: *mut KMER_PT = ::core::ptr::null_mut::<KMER_PT>();
    if (*stack1).item_c == 0 || (*stack2).item_c == 0 {
        return 0 as ::core::ffi::c_int;
    }
    loop {
        ite1 = stackPop(stack1) as *mut KMER_PT;
        if !(!ite1.is_null()
            && {
                ite2 = stackPop(stack2) as *mut KMER_PT;
                !ite2.is_null()
            })
        {
            break;
        }
        if KmerEqual((*ite1).kmer, (*ite2).kmer) == 0 {
            return 0 as ::core::ffi::c_int;
        }
    }
    if (*stack1).item_c != 0 || (*stack2).item_c != 0 {
        return 0 as ::core::ffi::c_int
    } else {
        return 1 as ::core::ffi::c_int
    };
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
