use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    pub type __tamFile_t;
    fn calloc(__count: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn strdup(__s1: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn sscanf(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn hts_open(
        fn_0: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn hts_close(fp: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn sam_hdr_read(fp: *mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void;
    fn sam_hdr_destroy(header: *mut ::core::ffi::c_void);
    fn bam_init1() -> *mut ::core::ffi::c_void;
    fn bam_destroy1(b: *mut ::core::ffi::c_void);
    #[link_name = "sam_read1"]
    fn modern_sam_read1(
        fp: *mut ::core::ffi::c_void,
        header: *mut ::core::ffi::c_void,
        b: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn sam_format1(
        header: *const ::core::ffi::c_void,
        b: *const ::core::ffi::c_void,
        str: *mut modern_kstring_t,
    ) -> ::core::ffi::c_int;
}
pub type int32_t = i32;
pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BGZF {
    pub file_descriptor: ::core::ffi::c_int,
    pub open_mode: ::core::ffi::c_char,
    pub owned_file: bool,
    pub is_uncompressed: bool,
    pub file: *mut FILE,
    pub uncompressed_block_size: ::core::ffi::c_int,
    pub compressed_block_size: ::core::ffi::c_int,
    pub uncompressed_block: *mut ::core::ffi::c_void,
    pub compressed_block: *mut ::core::ffi::c_void,
    pub block_address: int64_t,
    pub block_length: ::core::ffi::c_int,
    pub block_offset: ::core::ffi::c_int,
    pub cache_size: ::core::ffi::c_int,
    pub error: *const ::core::ffi::c_char,
    pub cache: *mut ::core::ffi::c_void,
}
pub type bamFile = *mut BGZF;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bam_header_t {
    pub n_targets: int32_t,
    pub target_name: *mut *mut ::core::ffi::c_char,
    pub target_len: *mut uint32_t,
    pub dict: *mut ::core::ffi::c_void,
    pub hash: *mut ::core::ffi::c_void,
    pub rg2lib: *mut ::core::ffi::c_void,
    pub l_text: ::core::ffi::c_int,
    pub text: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct bam1_core_t {
    pub tid: int32_t,
    pub pos: int32_t,
    #[bitfield(name = "bin", ty = "uint32_t", bits = "0..=15")]
    #[bitfield(name = "qual", ty = "uint32_t", bits = "16..=23")]
    #[bitfield(name = "l_qname", ty = "uint32_t", bits = "24..=31")]
    #[bitfield(name = "flag", ty = "uint32_t", bits = "32..=47")]
    #[bitfield(name = "n_cigar", ty = "uint32_t", bits = "48..=63")]
    pub bin_qual_l_qname_flag_n_cigar: [u8; 8],
    pub l_qseq: int32_t,
    pub mtid: int32_t,
    pub mpos: int32_t,
    pub isize_0: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bam1_t {
    pub core: bam1_core_t,
    pub l_aux: ::core::ffi::c_int,
    pub data_len: ::core::ffi::c_int,
    pub m_data: ::core::ffi::c_int,
    pub data: *mut uint8_t,
}
pub type tamFile = *mut __tamFile_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct samfile_t {
    pub type_0: ::core::ffi::c_int,
    pub x: C2RustUnnamed,
    pub header: *mut bam_header_t,
    pub handle: *mut ::core::ffi::c_void,
    pub modern_header: *mut ::core::ffi::c_void,
    pub modern_record: *mut ::core::ffi::c_void,
    pub line: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub tamr: tamFile,
    pub bam: bamFile,
    pub tamw: *mut FILE,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct modern_kstring_t {
    pub l: size_t,
    pub m: size_t,
    pub s: *mut ::core::ffi::c_char,
}
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
#[no_mangle]
pub unsafe extern "C" fn samopen(
    mut fn_0: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
    mut aux: *const ::core::ffi::c_void,
) -> *mut samfile_t {
    let mut fp: *mut samfile_t = ::core::ptr::null_mut::<samfile_t>();
    fp = calloc(1 as size_t, ::core::mem::size_of::<samfile_t>() as size_t) as *mut samfile_t;
    if fp.is_null() {
        return ::core::ptr::null_mut::<samfile_t>();
    }
    (*fp).handle = hts_open(fn_0, b"r\0" as *const u8 as *const ::core::ffi::c_char);
    if (*fp).handle.is_null() {
        free(fp as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<samfile_t>();
    }
    (*fp).modern_header = sam_hdr_read((*fp).handle);
    (*fp).modern_record = bam_init1();
    if (*fp).modern_header.is_null() || (*fp).modern_record.is_null() {
        samclose(fp);
        return ::core::ptr::null_mut::<samfile_t>();
    }
    (*fp).header = (*fp).modern_header as *mut bam_header_t;
    (*fp).type_0 = if !mode.is_null()
        && *mode.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'r' as i32
        && *mode.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == 'b' as i32
    {
        1 as ::core::ffi::c_int
    } else {
        2 as ::core::ffi::c_int
    };
    return fp;
}
#[no_mangle]
pub unsafe extern "C" fn samclose(mut fp: *mut samfile_t) {
    if fp.is_null() {
        return;
    }
    if !(*fp).handle.is_null() {
        hts_close((*fp).handle);
    }
    if !(*fp).modern_header.is_null() {
        sam_hdr_destroy((*fp).modern_header);
    }
    if !(*fp).modern_record.is_null() {
        bam_destroy1((*fp).modern_record);
    }
    free((*fp).line as *mut ::core::ffi::c_void);
    free(fp as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn samread(mut fp: *mut samfile_t, mut b: *mut bam1_t) -> ::core::ffi::c_int {
    let mut line: modern_kstring_t = modern_kstring_t {
        l: 0 as size_t,
        m: 0 as size_t,
        s: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut flag: ::core::ffi::c_uint = 0;
    let mut qual: ::core::ffi::c_uint = 0;
    let mut status: ::core::ffi::c_int = 0;
    status = modern_sam_read1((*fp).handle, (*fp).modern_header, (*fp).modern_record);
    if status < 0 as ::core::ffi::c_int {
        return status;
    }
    if sam_format1((*fp).modern_header, (*fp).modern_record, &raw mut line)
        < 0 as ::core::ffi::c_int
    {
        free(line.s as *mut ::core::ffi::c_void);
        return -(1 as ::core::ffi::c_int);
    }
    free((*fp).line as *mut ::core::ffi::c_void);
    (*fp).line = line.s;
    if sscanf(
        (*fp).line,
        b"%*s %u %*s %*s %u\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut flag,
        &raw mut qual,
    ) == 2 as ::core::ffi::c_int
    {
        (*b).core.set_flag(flag as uint16_t as uint32_t as uint32_t);
        (*b).core.set_qual(qual as uint8_t as uint32_t as uint32_t);
    }
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn bam_format1_core_legacy(
    mut fp: *mut samfile_t,
    mut b: *const bam1_t,
) -> *mut ::core::ffi::c_char {
    return if (*fp).line.is_null() {
        ::core::ptr::null_mut::<::core::ffi::c_char>()
    } else {
        strdup((*fp).line)
    };
}
