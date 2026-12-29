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
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn createMem_manager(num_items: ::core::ffi::c_int, unit_size: size_t) -> *mut MEM_MANAGER;
    fn getItem(mem_Manager: *mut MEM_MANAGER) -> *mut ::core::ffi::c_void;
    fn freeMem_manager(mem_Manager: *mut MEM_MANAGER);
    static mut cn_mem_manager: *mut MEM_MANAGER;
    static mut num_ctg: ::core::ffi::c_uint;
    static mut contig_array: *mut CONTIG;
    static mut cntLookupTable: *mut *mut CONNECT;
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
pub struct block_start {
    pub next: *mut block_start,
}
pub type BLOCK_START = block_start;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct recycle_mark {
    pub next: *mut recycle_mark,
}
pub type RECYCLE_MARK = recycle_mark;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mem_manager {
    pub block_list: *mut BLOCK_START,
    pub index_in_block: ::core::ffi::c_int,
    pub items_per_block: ::core::ffi::c_int,
    pub item_size: size_t,
    pub recycle_list: *mut RECYCLE_MARK,
    pub counter: ::core::ffi::c_ulonglong,
}
pub type MEM_MANAGER = mem_manager;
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
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const CNBLOCKSIZE: ::core::ffi::c_int = 100000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn createCntMemManager() {
    if cn_mem_manager.is_null() {
        cn_mem_manager =
            createMem_manager(CNBLOCKSIZE, ::core::mem::size_of::<CONNECT>() as size_t);
    } else {
        fprintf(
            __stderrp,
            b"The cn_mem_manger created.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn destroyConnectMem() {
    freeMem_manager(cn_mem_manager);
    cn_mem_manager = ::core::ptr::null_mut::<MEM_MANAGER>();
}
#[no_mangle]
pub unsafe extern "C" fn allocateCN(
    mut contigId: ::core::ffi::c_uint,
    mut gap: ::core::ffi::c_int,
) -> *mut CONNECT {
    let mut newCN: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    newCN = getItem(cn_mem_manager) as *mut CONNECT;
    (*newCN).contigID = contigId;
    (*newCN).gapLen = gap;
    (*newCN).minGap = 0 as ::core::ffi::c_uchar;
    (*newCN).maxGap = 0 as ::core::ffi::c_ushort;
    (*newCN).set_bySmall(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_smallIns(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_weakPoint(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).weight = 1 as ::core::ffi::c_uchar;
    (*newCN).weightNotInherit = 0 as ::core::ffi::c_uchar;
    (*newCN).set_mask(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_used(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_checking(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_deleted(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_prevInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_inherit(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).set_singleInScaf(0 as ::core::ffi::c_uchar as ::core::ffi::c_uchar);
    (*newCN).nextInScaf = ::core::ptr::null_mut::<connection>();
    return newCN;
}
#[no_mangle]
pub unsafe extern "C" fn output_cntGVZ(mut outfile: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut connect: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    let mut flag: boolean = 0;
    sprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        b"%s.scaffold.gvz\0" as *const u8 as *const ::core::ffi::c_char,
        outfile,
    );
    fp = ckopen(
        &raw mut name as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"digraph G{\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"\tsize=\"512,512\";\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = num_ctg;
    while i > 0 as ::core::ffi::c_uint {
        if !(*contig_array.offset(i as isize)).downwardConnect.is_null() {
            connect = (*contig_array.offset(i as isize)).downwardConnect;
            while !connect.is_null() {
                if (*connect).deleted() != 0 {
                    connect = (*connect).next as *mut CONNECT;
                } else {
                    if (*connect).prevInScaf() as ::core::ffi::c_int != 0
                        || !(*connect).nextInScaf.is_null()
                    {
                        flag = 1 as boolean;
                    } else {
                        flag = 0 as boolean;
                    }
                    if (*connect).mask() == 0 {
                        fprintf(
                            fp,
                            b"\tC%d_%d -> C%d_%d [label = \"%d(%d_%d)\"];\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            (*contig_array.offset(i as isize)).length,
                            (*connect).contigID,
                            (*contig_array.offset((*connect).contigID as isize)).length,
                            (*connect).gapLen,
                            flag as ::core::ffi::c_int,
                            (*connect).weight as ::core::ffi::c_int,
                        );
                    } else {
                        fprintf(
                            fp,
                            b"\tC%d_%d -> C%d_%d [label = \"%d(%d_%d)\", color = red];\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            (*contig_array.offset(i as isize)).length,
                            (*connect).contigID,
                            (*contig_array.offset((*connect).contigID as isize)).length,
                            (*connect).gapLen,
                            flag as ::core::ffi::c_int,
                            (*connect).weight as ::core::ffi::c_int,
                        );
                    }
                    connect = (*connect).next as *mut CONNECT;
                }
            }
        }
        i = i.wrapping_sub(1);
    }
    fprintf(fp, b"}\n\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn createCntLookupTable() {
    if cntLookupTable.is_null() {
        cntLookupTable = ckalloc(
            ((3 as ::core::ffi::c_uint)
                .wrapping_mul(num_ctg)
                .wrapping_add(1 as ::core::ffi::c_uint) as usize)
                .wrapping_mul(::core::mem::size_of::<*mut CONNECT>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut *mut CONNECT;
    }
}
#[no_mangle]
pub unsafe extern "C" fn deleteCntLookupTable() {
    if !cntLookupTable.is_null() {
        free(cntLookupTable as *mut ::core::ffi::c_void);
        cntLookupTable = ::core::ptr::null_mut::<*mut CONNECT>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn putCnt2LookupTable(
    mut from_c: ::core::ffi::c_uint,
    mut cnt: *mut CONNECT,
) {
    if cnt.is_null() || cntLookupTable.is_null() {
        return;
    }
    let mut index: ::core::ffi::c_uint = (2 as ::core::ffi::c_uint)
        .wrapping_mul(from_c)
        .wrapping_add((*cnt).contigID);
    (*cnt).nextInLookupTable = *cntLookupTable.offset(index as isize) as *mut connection;
    let ref mut fresh0 = *cntLookupTable.offset(index as isize);
    *fresh0 = cnt;
}
unsafe extern "C" fn getCntInLookupTable(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
) -> *mut CONNECT {
    let mut index: ::core::ffi::c_uint = (2 as ::core::ffi::c_uint)
        .wrapping_mul(from_c)
        .wrapping_add(to_c);
    let mut ite_cnt: *mut CONNECT = *cntLookupTable.offset(index as isize);
    while !ite_cnt.is_null() {
        if (*ite_cnt).contigID == to_c {
            return ite_cnt;
        }
        ite_cnt = (*ite_cnt).nextInLookupTable as *mut CONNECT;
    }
    return ::core::ptr::null_mut::<CONNECT>();
}
#[no_mangle]
pub unsafe extern "C" fn getCntBetween(
    mut from_c: ::core::ffi::c_uint,
    mut to_c: ::core::ffi::c_uint,
) -> *mut CONNECT {
    let mut pcnt: *mut CONNECT = ::core::ptr::null_mut::<CONNECT>();
    if !cntLookupTable.is_null() {
        pcnt = getCntInLookupTable(from_c, to_c);
        return pcnt;
    }
    pcnt = (*contig_array.offset(from_c as isize)).downwardConnect;
    while !pcnt.is_null() {
        if (*pcnt).contigID == to_c {
            return pcnt;
        }
        pcnt = (*pcnt).next as *mut CONNECT;
    }
    return pcnt;
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
