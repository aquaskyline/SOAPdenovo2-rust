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
    fn gzprintf(
        file: gzFile,
        format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn print_kmer_gz(fp: *mut gzFile, kmer: Kmer, c: ::core::ffi::c_char);
    fn print_kmer(fp: *mut FILE, kmer: Kmer, c: ::core::ffi::c_char);
    static mut overlaplen: ::core::ffi::c_int;
    static mut thrd_num: ::core::ffi::c_int;
    static mut maxReadLen4all: ::core::ffi::c_int;
    static mut minReadLen: ::core::ffi::c_int;
    static mut maxNameLen: ::core::ffi::c_int;
    static mut KmerSets: *mut *mut KmerSet;
    static mut num_ed: ::core::ffi::c_uint;
}
pub type __int64_t = i64;
pub type __darwin_off_t = __int64_t;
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
pub type ubyte8 = ::core::ffi::c_ulonglong;
pub type ubyte4 = ::core::ffi::c_uint;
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
static mut outvCounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn output1vt(mut node1: *mut kmer_t, mut fp: *mut FILE) {
    if node1.is_null() {
        return;
    }
    if (*node1).linear() == 0 && (*node1).deleted() == 0 {
        outvCounter += 1;
        print_kmer(fp, (*node1).seq, ' ' as i32 as ::core::ffi::c_char);
        if outvCounter % 8 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn output_vertex(mut outfile: *mut ::core::ffi::c_char) {
    let mut temp: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut node: *mut kmer_t = ::core::ptr::null_mut::<kmer_t>();
    let mut set: *mut KmerSet = ::core::ptr::null_mut::<KmerSet>();
    sprintf(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"%s.vertex\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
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
                node = (*set).array.offset((*set).iter_ptr as isize);
                output1vt(node, fp);
            }
            (*set).iter_ptr = (*set).iter_ptr.wrapping_add(1);
        }
        i += 1;
    }
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        __stderrp,
        b"%d vertex(es) output.\n\0" as *const u8 as *const ::core::ffi::c_char,
        outvCounter,
    );
    fclose(fp);
    sprintf(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"%s.preGraphBasic\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut temp as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"VERTEX %d K %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        outvCounter,
        overlaplen,
    );
    fprintf(fp, b"\nEDGEs %d\n\0" as *const u8 as *const ::core::ffi::c_char, num_ed);
    fprintf(
        fp,
        b"\nMaxReadLen %d MinReadLen %d MaxNameLen %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        maxReadLen4all,
        minReadLen,
        maxNameLen,
    );
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn output_1edge(mut edge: *mut preEDGE, mut fp: *mut gzFile) {
    let mut i: ::core::ffi::c_int = 0;
    gzprintf(
        fp as gzFile,
        b">length %d,\0" as *const u8 as *const ::core::ffi::c_char,
        (*edge).length,
    );
    print_kmer_gz(fp, (*edge).from_node, ',' as i32 as ::core::ffi::c_char);
    print_kmer_gz(fp, (*edge).to_node, ',' as i32 as ::core::ffi::c_char);
    gzprintf(
        fp as gzFile,
        b"cvg %d, %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        (*edge).cvg() as ::core::ffi::c_int,
        (*edge).bal_edge() as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_int;
    while i < (*edge).length {
        gzprintf(
            fp as gzFile,
            b"%c\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::transmute::<
                [u8; 5],
                [::core::ffi::c_char; 5],
            >(*b"ACTG\0")[*(*edge).seq.offset(i as isize) as ::core::ffi::c_int as usize]
                as ::core::ffi::c_int,
        );
        if (i + 1 as ::core::ffi::c_int) % 100 as ::core::ffi::c_int
            == 0 as ::core::ffi::c_int
        {
            gzprintf(fp as gzFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
        i += 1;
    }
    if (*edge).length % 100 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        gzprintf(fp as gzFile, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
