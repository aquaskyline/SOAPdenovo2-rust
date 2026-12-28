use ::c2rust_bitfields;
extern "C" {
    pub type __sFILEX;
    pub type __tamFile_t;
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn feof(_: *mut FILE) -> ::core::ffi::c_int;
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
    fn pclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn popen(_: *const ::core::ffi::c_char, _: *const ::core::ffi::c_char) -> *mut FILE;
    fn memcpy(
        __dst: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strtok(
        __str: *mut ::core::ffi::c_char,
        __sep: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn calloc(__count: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn atoi(_: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn exit(_: ::core::ffi::c_int) -> !;
    fn bam_get_library(
        header: *mut bam_header_t,
        b: *const bam1_t,
    ) -> *const ::core::ffi::c_char;
    fn bam_aux_get(b: *const bam1_t, tag: *const ::core::ffi::c_char) -> *mut uint8_t;
    fn samopen(
        fn_0: *const ::core::ffi::c_char,
        mode: *const ::core::ffi::c_char,
        aux: *const ::core::ffi::c_void,
    ) -> *mut samfile_t;
    fn samclose(fp: *mut samfile_t);
    fn samread(fp: *mut samfile_t, b: *mut bam1_t) -> ::core::ffi::c_int;
    fn bam_format1_core_legacy(
        fp: *mut samfile_t,
        b: *const bam1_t,
    ) -> *mut ::core::ffi::c_char;
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    fn reverseComplementSeq(
        seq: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        bal_seq: *mut ::core::ffi::c_char,
    );
    static mut gLineLen: ::core::ffi::c_int;
    static mut gStr: *mut ::core::ffi::c_char;
    static mut n_solexa: ::core::ffi::c_longlong;
    static mut pes: *mut PE_INFO;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut maxReadLen4all: ::core::ffi::c_int;
    static mut num_libs: ::core::ffi::c_int;
    static mut lib_array: *mut LIB_INFO;
    static mut readNumBack: ::core::ffi::c_longlong;
    static mut gradsCounter: ::core::ffi::c_int;
}
pub type __int64_t = i64;
pub type __darwin_size_t = usize;
pub type __darwin_off_t = __int64_t;
pub type int32_t = i32;
pub type int64_t = i64;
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
pub type uint32_t = u32;
pub type uint8_t = u8;
pub type boolean = ::core::ffi::c_char;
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
pub struct lib_info {
    pub min_ins: ::core::ffi::c_int,
    pub max_ins: ::core::ffi::c_int,
    pub avg_ins: ::core::ffi::c_int,
    pub rd_len_cutoff: ::core::ffi::c_int,
    pub reverse: ::core::ffi::c_int,
    pub asm_flag: ::core::ffi::c_int,
    pub map_len: ::core::ffi::c_int,
    pub pair_num_cut: ::core::ffi::c_int,
    pub rank: ::core::ffi::c_int,
    pub curr_type: ::core::ffi::c_int,
    pub curr_index: ::core::ffi::c_int,
    pub fp1: *mut FILE,
    pub fp2: *mut FILE,
    pub f1_start: boolean,
    pub f2_start: boolean,
    pub paired: ::core::ffi::c_int,
    pub a1_fname: *mut *mut ::core::ffi::c_char,
    pub a2_fname: *mut *mut ::core::ffi::c_char,
    pub num_a1_file: ::core::ffi::c_int,
    pub num_a2_file: ::core::ffi::c_int,
    pub q1_fname: *mut *mut ::core::ffi::c_char,
    pub q2_fname: *mut *mut ::core::ffi::c_char,
    pub num_q1_file: ::core::ffi::c_int,
    pub num_q2_file: ::core::ffi::c_int,
    pub p_fname: *mut *mut ::core::ffi::c_char,
    pub num_p_file: ::core::ffi::c_int,
    pub s_a_fname: *mut *mut ::core::ffi::c_char,
    pub num_s_a_file: ::core::ffi::c_int,
    pub s_q_fname: *mut *mut ::core::ffi::c_char,
    pub num_s_q_file: ::core::ffi::c_int,
    pub fp3: *mut samfile_t,
    pub b_fname: *mut *mut ::core::ffi::c_char,
    pub num_b_file: ::core::ffi::c_int,
}
pub type LIB_INFO = lib_info;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pe_info {
    pub insertS: ::core::ffi::c_int,
    pub PE_bound: ::core::ffi::c_longlong,
    pub rank: ::core::ffi::c_int,
    pub pair_num_cut: ::core::ffi::c_int,
}
pub type PE_INFO = pe_info;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut g_flag_on: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut g_min_mapQ: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut g_flag_off: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut g_rg: *mut ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>()
    as *mut ::core::ffi::c_char;
static mut g_library: *mut ::core::ffi::c_char = ::core::ptr::null::<
    ::core::ffi::c_char,
>() as *mut ::core::ffi::c_char;
#[inline]
unsafe extern "C" fn __g_skip_aln(
    mut h: *const bam_header_t,
    mut b: *const bam1_t,
) -> ::core::ffi::c_int {
    if ((*b).core.qual() as ::core::ffi::c_int) < g_min_mapQ
        || (*b).core.flag() as ::core::ffi::c_int & g_flag_on != g_flag_on
        || (*b).core.flag() as ::core::ffi::c_int & g_flag_off != 0
    {
        return 1 as ::core::ffi::c_int;
    }
    if !g_rg.is_null() {
        let mut s: *mut uint8_t = bam_aux_get(
            b,
            b"RG\0" as *const u8 as *const ::core::ffi::c_char,
        );
        if !s.is_null()
            && strcmp(
                g_rg,
                s.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    if !g_library.is_null() {
        let mut p: *const ::core::ffi::c_char = bam_get_library(
            h as *mut bam_header_t,
            b,
        );
        return if !p.is_null() && strcmp(p, g_library) == 0 as ::core::ffi::c_int {
            0 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        };
    }
    return 0 as ::core::ffi::c_int;
}
static mut src_rc_seq: [::core::ffi::c_char; 1024] = [0; 1024];
static mut state: ::core::ffi::c_int = -(3 as ::core::ffi::c_int);
static mut readstate: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut change: boolean = 1 as boolean;
#[no_mangle]
pub unsafe extern "C" fn readseq1by1(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut fp: *mut FILE,
    mut num_seq: ::core::ffi::c_longlong,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut strL: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut lineLen: ::core::ffi::c_int = gLineLen;
    let vla = lineLen as usize;
    let mut tmpStr: Vec<::core::ffi::c_char> = if gStr.is_null() { ::std::vec::from_elem(0, vla) } else { Vec::new() };
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if gStr.is_null() {
        str = tmpStr.as_mut_ptr();
    } else {
        str = gStr;
        lineLen = maxReadLen + 1 as ::core::ffi::c_int;
    }
    n = 0 as ::core::ffi::c_int;
    k = num_seq as ::core::ffi::c_int;
    while !fgets(str, lineLen, fp).is_null() {
        if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '#' as i32
        {
            continue;
        }
        if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '>' as i32
        {
            *len_seq = n;
            n = 0 as ::core::ffi::c_int;
            sscanf(
                str.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                src_name,
            );
            return;
        } else {
            strL = strlen(str) as ::core::ffi::c_int;
            if strL + n > maxReadLen {
                strL = maxReadLen - n;
            }
            i = 0 as ::core::ffi::c_int;
            while i < strL {
                if *str.offset(i as isize) as ::core::ffi::c_int >= 'a' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int - 'a' as i32
                        + 'A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh22 = n;
                    n = n + 1;
                    *src_seq.offset(fresh22 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int >= 'A' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int
                        & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_char;
                    let fresh23 = n;
                    n = n + 1;
                    *src_seq.offset(fresh23 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int == '.' as i32 {
                    c = (('A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh24 = n;
                    n = n + 1;
                    *src_seq.offset(fresh24 as isize) = c;
                }
                i += 1;
            }
        }
    }
    if k >= 0 as ::core::ffi::c_int {
        *len_seq = n;
        return;
    }
    *len_seq = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn readseqInBuf(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_char,
    mut start: *mut ::core::ffi::c_int,
    mut offset: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut strL: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut lineLen: ::core::ffi::c_int = gLineLen;
    let vla = lineLen as usize;
    let mut tmpStr: Vec<::core::ffi::c_char> = if gStr.is_null() { ::std::vec::from_elem(0, vla) } else { Vec::new() };
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if gStr.is_null() {
        str = tmpStr.as_mut_ptr();
    } else {
        str = gStr;
        lineLen = maxReadLen + 1 as ::core::ffi::c_int;
    }
    n = 0 as ::core::ffi::c_int;
    m = *start;
    while m < offset {
        if *buf.offset(m as isize) as ::core::ffi::c_int == '>' as i32 {
            p = m;
        } else if *buf.offset(m as isize) as ::core::ffi::c_int == '\n' as i32
            && *buf.offset(p as isize) as ::core::ffi::c_int == '>' as i32
        {
            memcpy(
                src_name as *mut ::core::ffi::c_void,
                buf.offset((p + 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (m - p - 1 as ::core::ffi::c_int) as size_t,
            );
            p = m;
        } else if *buf.offset(m as isize) as ::core::ffi::c_int == '\n' as i32
            && *buf.offset(p as isize) as ::core::ffi::c_int == '\n' as i32
        {
            memcpy(
                str as *mut ::core::ffi::c_void,
                buf.offset((p + 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (m - p - 1 as ::core::ffi::c_int) as size_t,
            );
            *str.offset((m - p - 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            *start = m + 1 as ::core::ffi::c_int;
            strL = strlen(str) as ::core::ffi::c_int;
            if strL + n > maxReadLen {
                strL = maxReadLen - n;
            }
            i = 0 as ::core::ffi::c_int;
            while i < strL {
                if *str.offset(i as isize) as ::core::ffi::c_int >= 'a' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int - 'a' as i32
                        + 'A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh16 = n;
                    n = n + 1;
                    *src_seq.offset(fresh16 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int >= 'A' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int
                        & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_char;
                    let fresh17 = n;
                    n = n + 1;
                    *src_seq.offset(fresh17 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int == '.' as i32 {
                    c = (('A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh18 = n;
                    n = n + 1;
                    *src_seq.offset(fresh18 as isize) = c;
                }
                i += 1;
            }
            break;
        }
        m += 1;
    }
    *len_seq = n;
}
#[no_mangle]
pub unsafe extern "C" fn readseqpar(
    mut max_leg: *mut ::core::ffi::c_int,
    mut min_leg: *mut ::core::ffi::c_int,
    mut max_name_leg: *mut ::core::ffi::c_int,
    mut fp: *mut FILE,
) -> ::core::ffi::c_longlong {
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_longlong = 0;
    let mut str: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut src_name: [::core::ffi::c_char; 5000] = [0; 5000];
    n = 0 as ::core::ffi::c_int;
    k = -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong;
    while !fgets(
            &raw mut str as *mut ::core::ffi::c_char,
            4950 as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        if str[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            if k >= 0 as ::core::ffi::c_longlong {
                if n > *max_leg {
                    *max_leg = n;
                }
                if n < *min_leg {
                    *min_leg = n;
                }
            }
            n = 0 as ::core::ffi::c_int;
            k += 1;
            sscanf(
                (&raw mut str as *mut ::core::ffi::c_char)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut src_name as *mut ::core::ffi::c_char,
            );
            l = strlen(&raw mut src_name as *mut ::core::ffi::c_char)
                as ::core::ffi::c_int;
            if l > *max_name_leg {
                *max_name_leg = l;
            }
        } else {
            n = (n as size_t)
                .wrapping_add(
                    strlen(&raw mut str as *mut ::core::ffi::c_char)
                        .wrapping_sub(1 as size_t),
                ) as ::core::ffi::c_int as ::core::ffi::c_int;
        }
    }
    if n > *max_leg {
        *max_leg = n;
    }
    if n < *min_leg {
        *min_leg = n;
    }
    k += 1;
    return k;
}
#[no_mangle]
pub unsafe extern "C" fn readseqfq(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_char,
    mut start: *mut ::core::ffi::c_int,
    mut offset: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut strL: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut c: ::core::ffi::c_char = 0;
    let mut lineLen: ::core::ffi::c_int = gLineLen;
    let vla = lineLen as usize;
    let mut tmpStr: Vec<::core::ffi::c_char> = if gStr.is_null() { ::std::vec::from_elem(0, vla) } else { Vec::new() };
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if gStr.is_null() {
        str = tmpStr.as_mut_ptr();
    } else {
        str = gStr;
        lineLen = maxReadLen + 1 as ::core::ffi::c_int;
    }
    n = 0 as ::core::ffi::c_int;
    m = *start;
    while m < offset {
        if *buf.offset(m as isize) as ::core::ffi::c_int == '@' as i32 {
            p = m;
        } else if *buf.offset(m as isize) as ::core::ffi::c_int == '\n' as i32
            && *buf.offset(p as isize) as ::core::ffi::c_int == '@' as i32
        {
            memcpy(
                src_name as *mut ::core::ffi::c_void,
                buf.offset((p + 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (m - p - 1 as ::core::ffi::c_int) as size_t,
            );
            p = m;
        } else if *buf.offset(m as isize) as ::core::ffi::c_int == '\n' as i32
            && *buf.offset(p as isize) as ::core::ffi::c_int == '\n' as i32 && m > p
        {
            memcpy(
                str as *mut ::core::ffi::c_void,
                buf.offset((p + 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (m - p - 1 as ::core::ffi::c_int) as size_t,
            );
            *str.offset((m - p - 1 as ::core::ffi::c_int) as isize) = '\0' as i32
                as ::core::ffi::c_char;
            strL = strlen(str) as ::core::ffi::c_int;
            if strL + n > maxReadLen {
                strL = maxReadLen - n;
            }
            i = 0 as ::core::ffi::c_int;
            while i < strL {
                if *str.offset(i as isize) as ::core::ffi::c_int >= 'a' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int - 'a' as i32
                        + 'A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh19 = n;
                    n = n + 1;
                    *src_seq.offset(fresh19 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int >= 'A' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int
                        & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_char;
                    let fresh20 = n;
                    n = n + 1;
                    *src_seq.offset(fresh20 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int == '.' as i32 {
                    c = (('A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh21 = n;
                    n = n + 1;
                    *src_seq.offset(fresh21 as isize) = c;
                }
                i += 1;
            }
            m += 1;
            while *buf.offset(m as isize) as ::core::ffi::c_int != '\n' as i32 {
                m += 1;
            }
            *start = ((m + 2 as ::core::ffi::c_int) as size_t).wrapping_add(strlen(str))
                as ::core::ffi::c_int;
            break;
        }
        m += 1;
    }
    *len_seq = n;
}
#[no_mangle]
pub unsafe extern "C" fn read1seqfq(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut fp: *mut FILE,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut strL: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut lineLen: ::core::ffi::c_int = gLineLen;
    let vla = lineLen as usize;
    let mut tmpStr: Vec<::core::ffi::c_char> = if gStr.is_null() { ::std::vec::from_elem(0, vla) } else { Vec::new() };
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if gStr.is_null() {
        str = tmpStr.as_mut_ptr();
    } else {
        str = gStr;
        lineLen = maxReadLen + 1 as ::core::ffi::c_int;
    }
    let mut flag: boolean = 0 as boolean;
    while !fgets(str, lineLen, fp).is_null() {
        if !(*str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '@' as i32)
        {
            continue;
        }
        flag = 1 as boolean;
        sscanf(
            str.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            src_name,
        );
        break;
    }
    if flag == 0 {
        *len_seq = 0 as ::core::ffi::c_int;
        return;
    }
    n = 0 as ::core::ffi::c_int;
    while !fgets(str, lineLen, fp).is_null() {
        if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '+' as i32
        {
            fgets(str, lineLen, fp);
            *len_seq = n;
            return;
        } else {
            strL = strlen(str) as ::core::ffi::c_int;
            if strL + n > maxReadLen {
                strL = maxReadLen - n;
            }
            i = 0 as ::core::ffi::c_int;
            while i < strL {
                if *str.offset(i as isize) as ::core::ffi::c_int >= 'a' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int - 'a' as i32
                        + 'A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh25 = n;
                    n = n + 1;
                    *src_seq.offset(fresh25 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int >= 'A' as i32
                    && *str.offset(i as isize) as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((*str.offset(i as isize) as ::core::ffi::c_int
                        & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_char;
                    let fresh26 = n;
                    n = n + 1;
                    *src_seq.offset(fresh26 as isize) = c;
                } else if *str.offset(i as isize) as ::core::ffi::c_int == '.' as i32 {
                    c = (('A' as i32 & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh27 = n;
                    n = n + 1;
                    *src_seq.offset(fresh27 as isize) = c;
                }
                i += 1;
            }
        }
    }
    *len_seq = n;
}
#[no_mangle]
pub unsafe extern "C" fn read1seqbam(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut in_0: *mut samfile_t,
    mut type_0: *mut ::core::ffi::c_int,
    mut asm_flag: ::core::ffi::c_int,
) {
    let mut b: *mut bam1_t = calloc(
        1 as size_t,
        ::core::mem::size_of::<bam1_t>() as size_t,
    ) as *mut bam1_t;
    let mut c: ::core::ffi::c_char = 0;
    let mut line1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut len: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut seq1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut flag1: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    *type_0 = 0 as ::core::ffi::c_int;
    readstate = 0 as ::core::ffi::c_int;
    let mut isGood: boolean = true_0 as boolean;
    loop {
        readstate = samread(in_0, b);
        if !(readstate >= 0 as ::core::ffi::c_int) {
            break;
        }
        if __g_skip_aln((*in_0).header, b) == 0 {
            line1 = bam_format1_core_legacy(in_0, b);
        }
        seq1 = strtok(line1, b"\t\0" as *const u8 as *const ::core::ffi::c_char);
        i = 0 as ::core::ffi::c_int;
        while i < 10 as ::core::ffi::c_int {
            if i == 0 as ::core::ffi::c_int {
                sscanf(
                    seq1,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    src_name,
                );
            } else if i == 1 as ::core::ffi::c_int {
                flag1 = atoi(seq1) as ::core::ffi::c_uint;
                if flag1 & 0x200 as ::core::ffi::c_uint != 0 {
                    if asm_flag == 1 as ::core::ffi::c_int {
                        isGood = false_0 as boolean;
                        break;
                    } else {
                        match state {
                            -3 => {
                                state = -(2 as ::core::ffi::c_int);
                            }
                            -2 => {
                                state = 0 as ::core::ffi::c_int;
                            }
                            -1 => {
                                state = 2 as ::core::ffi::c_int;
                            }
                            _ => {
                                state = -(3 as ::core::ffi::c_int);
                            }
                        }
                    }
                } else {
                    isGood = true_0 as boolean;
                    match state {
                        -3 => {
                            state = -(1 as ::core::ffi::c_int);
                        }
                        -2 => {
                            state = 1 as ::core::ffi::c_int;
                        }
                        -1 => {
                            state = 3 as ::core::ffi::c_int;
                        }
                        _ => {
                            state = -(3 as ::core::ffi::c_int);
                        }
                    }
                }
            } else if i == 9 as ::core::ffi::c_int {
                len = strlen(seq1) as ::core::ffi::c_int;
                if len + n > maxReadLen {
                    len = maxReadLen - n;
                }
                j = 0 as ::core::ffi::c_int;
                while j < len {
                    if *seq1.offset(j as isize) as ::core::ffi::c_int >= 'a' as i32
                        && *seq1.offset(j as isize) as ::core::ffi::c_int <= 'z' as i32
                    {
                        c = ((*seq1.offset(j as isize) as ::core::ffi::c_int - 'a' as i32
                            + 'A' as i32 & 0x6 as ::core::ffi::c_int)
                            >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        let fresh28 = n;
                        n = n + 1;
                        *src_seq.offset(fresh28 as isize) = c;
                    } else if *seq1.offset(j as isize) as ::core::ffi::c_int
                        >= 'A' as i32
                        && *seq1.offset(j as isize) as ::core::ffi::c_int <= 'Z' as i32
                    {
                        c = ((*seq1.offset(j as isize) as ::core::ffi::c_int
                            & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                        let fresh29 = n;
                        n = n + 1;
                        *src_seq.offset(fresh29 as isize) = c;
                    } else if *seq1.offset(j as isize) as ::core::ffi::c_int
                        == '.' as i32
                    {
                        c = (('A' as i32 & 0x6 as ::core::ffi::c_int)
                            >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                        let fresh30 = n;
                        n = n + 1;
                        *src_seq.offset(fresh30 as isize) = c;
                    }
                    j += 1;
                }
                if 3 as ::core::ffi::c_int == state {
                    state = -(3 as ::core::ffi::c_int);
                } else if 0 as ::core::ffi::c_int == state
                    || 1 as ::core::ffi::c_int == state
                    || 2 as ::core::ffi::c_int == state
                {
                    state = -(3 as ::core::ffi::c_int);
                    *type_0 = -(1 as ::core::ffi::c_int);
                }
            }
            seq1 = strtok(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                b"\t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            i += 1;
        }
        if isGood != 0 {
            break;
        }
    }
    if readstate < 0 as ::core::ffi::c_int {
        state = -(3 as ::core::ffi::c_int);
    }
    free(line1 as *mut ::core::ffi::c_void);
    if !b.is_null() {
        free((*b).data as *mut ::core::ffi::c_void);
        free(b as *mut ::core::ffi::c_void);
    }
    *len_seq = n;
}
#[no_mangle]
pub unsafe extern "C" fn nextValidIndex(
    mut libNo: ::core::ffi::c_int,
    mut pair: boolean,
    mut asm_ctg: ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = libNo;
    while i < num_libs {
        if asm_ctg as ::core::ffi::c_int == 1 as ::core::ffi::c_int
            && ((*lib_array.offset(i as isize)).asm_flag != 1 as ::core::ffi::c_int
                && (*lib_array.offset(i as isize)).asm_flag != 3 as ::core::ffi::c_int)
        {
            i += 1;
        } else if asm_ctg as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && ((*lib_array.offset(i as isize)).asm_flag != 2 as ::core::ffi::c_int
                && (*lib_array.offset(i as isize)).asm_flag != 3 as ::core::ffi::c_int)
        {
            i += 1;
        } else if asm_ctg as ::core::ffi::c_int > 1 as ::core::ffi::c_int
            && (*lib_array.offset(i as isize)).asm_flag != asm_ctg as ::core::ffi::c_int
        {
            i += 1;
        } else {
            if (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int
                && (*lib_array.offset(i as isize)).curr_index
                    < (*lib_array.offset(i as isize)).num_a1_file
            {
                return i;
            }
            if (*lib_array.offset(i as isize)).curr_type == 2 as ::core::ffi::c_int
                && (*lib_array.offset(i as isize)).curr_index
                    < (*lib_array.offset(i as isize)).num_q1_file
            {
                return i;
            }
            if (*lib_array.offset(i as isize)).curr_type == 3 as ::core::ffi::c_int
                && (*lib_array.offset(i as isize)).curr_index
                    < (*lib_array.offset(i as isize)).num_p_file
            {
                return i;
            }
            if (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int
                && (*lib_array.offset(i as isize)).curr_index
                    < (*lib_array.offset(i as isize)).num_b_file
            {
                return i;
            }
            if pair != 0 {
                if (*lib_array.offset(i as isize)).curr_type < 4 as ::core::ffi::c_int {
                    let ref mut fresh0 = (*lib_array.offset(i as isize)).curr_type;
                    *fresh0 += 1;
                    (*lib_array.offset(i as isize)).curr_index = 0 as ::core::ffi::c_int;
                } else {
                    i += 1;
                }
            } else {
                if (*lib_array.offset(i as isize)).curr_type == 5 as ::core::ffi::c_int
                    && (*lib_array.offset(i as isize)).curr_index
                        < (*lib_array.offset(i as isize)).num_s_a_file
                {
                    return i;
                }
                if (*lib_array.offset(i as isize)).curr_type == 6 as ::core::ffi::c_int
                    && (*lib_array.offset(i as isize)).curr_index
                        < (*lib_array.offset(i as isize)).num_s_q_file
                {
                    return i;
                }
                if (*lib_array.offset(i as isize)).curr_type < 6 as ::core::ffi::c_int {
                    let ref mut fresh1 = (*lib_array.offset(i as isize)).curr_type;
                    *fresh1 += 1;
                    (*lib_array.offset(i as isize)).curr_index = 0 as ::core::ffi::c_int;
                } else {
                    i += 1;
                }
            }
        }
    }
    return i;
}
unsafe extern "C" fn openFile4read(mut fname: *mut ::core::ffi::c_char) -> *mut FILE {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut str_sub: [::core::ffi::c_char; 4] = [0; 4];
    i = strlen(fname).wrapping_sub(1 as size_t) as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        if !(*fname.offset(i as isize) as ::core::ffi::c_int == ' ' as i32) {
            break;
        }
        j += 1;
        i -= 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        str_sub[i as usize] = *fname
            .offset(
                strlen(fname)
                    .wrapping_sub(3 as size_t)
                    .wrapping_sub(j as size_t)
                    .wrapping_add(i as size_t) as isize,
            );
        i += 1;
    }
    str_sub[3 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    if strlen(fname) > 3 as size_t
        && strcmp(
            &raw mut str_sub as *mut ::core::ffi::c_char,
            b".gz\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        let mut cmd: *mut ::core::ffi::c_char = ckalloc(
            strlen(fname)
                .wrapping_add(20 as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        sprintf(cmd, b"gzip -dc %s\0" as *const u8 as *const ::core::ffi::c_char, fname);
        fp = popen(cmd, b"r\0" as *const u8 as *const ::core::ffi::c_char);
        free(cmd as *mut ::core::ffi::c_void);
        return fp;
    } else {
        *fname.offset(strlen(fname).wrapping_sub(j as size_t) as isize) = '\0' as i32
            as ::core::ffi::c_char;
        return ckopen(
            fname,
            b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    };
}
unsafe extern "C" fn openFile4readb(
    mut fname: *mut ::core::ffi::c_char,
) -> *mut samfile_t {
    let mut in_0: *mut samfile_t = ::core::ptr::null_mut::<samfile_t>();
    let mut fn_list: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    in_0 = samopen(
        fname,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        fn_list as *const ::core::ffi::c_void,
    );
    if in_0.is_null() {
        fprintf(
            __stderrp,
            b"Cannot open %s. Now exit to system...\n\0" as *const u8
                as *const ::core::ffi::c_char,
            fname,
        );
        exit(-(1 as ::core::ffi::c_int));
    }
    if (*in_0).header.is_null() {
        fprintf(
            __stderrp,
            b"Cannot read the header.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        exit(-(1 as ::core::ffi::c_int));
    }
    return in_0;
}
#[no_mangle]
pub unsafe extern "C" fn openFileInLib(mut libNo: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = libNo;
    if (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .a1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .a2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh2 = (*lib_array.offset(i as isize)).fp1;
        *fresh2 = openFile4read(
            *(*lib_array.offset(i as isize))
                .a1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh3 = (*lib_array.offset(i as isize)).fp2;
        *fresh3 = openFile4read(
            *(*lib_array.offset(i as isize))
                .a2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh4 = (*lib_array.offset(i as isize)).curr_index;
        *fresh4 += 1;
        (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 2 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .q1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .q2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh5 = (*lib_array.offset(i as isize)).fp1;
        *fresh5 = openFile4read(
            *(*lib_array.offset(i as isize))
                .q1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh6 = (*lib_array.offset(i as isize)).fp2;
        *fresh6 = openFile4read(
            *(*lib_array.offset(i as isize))
                .q2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh7 = (*lib_array.offset(i as isize)).curr_index;
        *fresh7 += 1;
        (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 3 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .p_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh8 = (*lib_array.offset(i as isize)).fp1;
        *fresh8 = openFile4read(
            *(*lib_array.offset(i as isize))
                .p_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh9 = (*lib_array.offset(i as isize)).curr_index;
        *fresh9 += 1;
        (*lib_array.offset(i as isize)).paired = 0 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 5 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .s_a_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh10 = (*lib_array.offset(i as isize)).fp1;
        *fresh10 = openFile4read(
            *(*lib_array.offset(i as isize))
                .s_a_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh11 = (*lib_array.offset(i as isize)).curr_index;
        *fresh11 += 1;
        (*lib_array.offset(i as isize)).paired = 0 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 6 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .s_q_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh12 = (*lib_array.offset(i as isize)).fp1;
        *fresh12 = openFile4read(
            *(*lib_array.offset(i as isize))
                .s_q_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh13 = (*lib_array.offset(i as isize)).curr_index;
        *fresh13 += 1;
        (*lib_array.offset(i as isize)).paired = 0 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"Import reads from file:\n %s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .b_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh14 = (*lib_array.offset(i as isize)).fp3;
        *fresh14 = openFile4readb(
            *(*lib_array.offset(i as isize))
                .b_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh15 = (*lib_array.offset(i as isize)).curr_index;
        *fresh15 += 1;
        (*lib_array.offset(i as isize)).paired = 0 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn reverse2k(
    mut src_seq: *mut ::core::ffi::c_char,
    mut len_seq: ::core::ffi::c_int,
) {
    if len_seq == 0 {
        return;
    }
    let mut i: ::core::ffi::c_int = 0;
    reverseComplementSeq(
        src_seq,
        len_seq,
        &raw mut src_rc_seq as *mut ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_int;
    while i < len_seq {
        *src_seq.offset(i as isize) = src_rc_seq[i as usize];
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn closeFp1InLab(mut libNo: ::core::ffi::c_int) {
    let mut ftype: ::core::ffi::c_int = (*lib_array.offset(libNo as isize)).curr_type;
    let mut index: ::core::ffi::c_int = (*lib_array.offset(libNo as isize)).curr_index
        - 1 as ::core::ffi::c_int;
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut str_sub: [::core::ffi::c_char; 4] = [0; 4];
    if ftype == 1 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).a1_fname.offset(index as isize);
    } else if ftype == 2 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).q1_fname.offset(index as isize);
    } else if ftype == 3 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).p_fname.offset(index as isize);
    } else if ftype == 5 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).s_a_fname.offset(index as isize);
    } else if ftype == 6 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).s_q_fname.offset(index as isize);
    } else if ftype == 4 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).b_fname.offset(index as isize);
    } else {
        return
    }
    if ftype == 4 as ::core::ffi::c_int {
        samclose((*lib_array.offset(libNo as isize)).fp3);
    } else {
        i = strlen(fname).wrapping_sub(1 as size_t) as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            if !(*fname.offset(i as isize) as ::core::ffi::c_int == ' ' as i32) {
                break;
            }
            j += 1;
            i -= 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            str_sub[i as usize] = *fname
                .offset(
                    strlen(fname)
                        .wrapping_sub(3 as size_t)
                        .wrapping_sub(j as size_t)
                        .wrapping_add(i as size_t) as isize,
                );
            i += 1;
        }
        str_sub[3 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        if strlen(fname) > 3 as size_t
            && strcmp(
                &raw mut str_sub as *mut ::core::ffi::c_char,
                b".gz\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
        {
            pclose((*lib_array.offset(libNo as isize)).fp1);
        } else {
            fclose((*lib_array.offset(libNo as isize)).fp1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn closeFp2InLab(mut libNo: ::core::ffi::c_int) {
    let mut ftype: ::core::ffi::c_int = (*lib_array.offset(libNo as isize)).curr_type;
    let mut index: ::core::ffi::c_int = (*lib_array.offset(libNo as isize)).curr_index
        - 1 as ::core::ffi::c_int;
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut str_sub: [::core::ffi::c_char; 4] = [0; 4];
    if ftype == 1 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).a2_fname.offset(index as isize);
    } else if ftype == 2 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize)).q2_fname.offset(index as isize);
    } else {
        return
    }
    i = strlen(fname).wrapping_sub(1 as size_t) as ::core::ffi::c_int;
    while i >= 0 as ::core::ffi::c_int {
        if !(*fname.offset(i as isize) as ::core::ffi::c_int == ' ' as i32) {
            break;
        }
        j += 1;
        i -= 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        str_sub[i as usize] = *fname
            .offset(
                strlen(fname)
                    .wrapping_sub(3 as size_t)
                    .wrapping_sub(j as size_t)
                    .wrapping_add(i as size_t) as isize,
            );
        i += 1;
    }
    str_sub[3 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
    if strlen(fname) > 3 as size_t
        && strcmp(
            &raw mut str_sub as *mut ::core::ffi::c_char,
            b".gz\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        pclose((*lib_array.offset(libNo as isize)).fp2);
    } else {
        fclose((*lib_array.offset(libNo as isize)).fp2);
    };
}
#[no_mangle]
pub unsafe extern "C" fn readseqInLib(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_char,
    mut start: *mut ::core::ffi::c_int,
    mut offset: ::core::ffi::c_int,
    mut i: ::core::ffi::c_int,
) -> boolean {
    if (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int {
        if (*lib_array.offset(i as isize)).paired == 1 as ::core::ffi::c_int {
            readseqInBuf(src_seq, src_name, len_seq, buf, start, offset);
            if *len_seq < 1 as ::core::ffi::c_int {
                return 0 as boolean;
            }
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 2 as ::core::ffi::c_int;
            n_solexa += 1;
            return 1 as boolean;
        } else {
            readseqInBuf(src_seq, src_name, len_seq, buf, start, offset);
            if *len_seq < 1 as ::core::ffi::c_int {
                return 0 as boolean;
            }
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
            n_solexa += 1;
            return 1 as boolean;
        }
    }
    if (*lib_array.offset(i as isize)).curr_type == 2 as ::core::ffi::c_int {
        if (*lib_array.offset(i as isize)).paired == 1 as ::core::ffi::c_int {
            readseqfq(src_seq, src_name, len_seq, buf, start, offset);
            if *len_seq < 1 as ::core::ffi::c_int {
                return 0 as boolean;
            }
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 2 as ::core::ffi::c_int;
            n_solexa += 1;
            return 1 as boolean;
        } else {
            readseqfq(src_seq, src_name, len_seq, buf, start, offset);
            if *len_seq < 1 as ::core::ffi::c_int {
                return 0 as boolean;
            }
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
            n_solexa += 1;
            return 1 as boolean;
        }
    }
    if (*lib_array.offset(i as isize)).curr_type == 6 as ::core::ffi::c_int {
        readseqfq(src_seq, src_name, len_seq, buf, start, offset);
        if *len_seq < 1 as ::core::ffi::c_int {
            return 0 as boolean;
        }
    } else {
        readseqInBuf(src_seq, src_name, len_seq, buf, start, offset);
        if *len_seq < 1 as ::core::ffi::c_int {
            return 0 as boolean;
        }
    }
    if (*lib_array.offset(i as isize)).reverse != 0 {
        reverse2k(src_seq, *len_seq);
    }
    n_solexa += 1;
    return 1 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn read1seqInLib(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut libNo: *mut ::core::ffi::c_int,
    mut pair: boolean,
    mut asm_ctg: ::core::ffi::c_uchar,
    mut type_0: *mut ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = *libNo;
    let mut prevLib: ::core::ffi::c_int = i;
    if (*lib_array.offset(i as isize)).curr_type != 4 as ::core::ffi::c_int
        && (*lib_array.offset(i as isize)).fp1.is_null()
        || (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int
            && (*lib_array.offset(i as isize)).fp3.is_null()
        || (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int
            && readstate < 0 as ::core::ffi::c_int
        || (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int
            && feof((*lib_array.offset(i as isize)).fp1) != 0
            && feof((*lib_array.offset(i as isize)).fp2) != 0
        || (*lib_array.offset(i as isize)).curr_type == 2 as ::core::ffi::c_int
            && (feof((*lib_array.offset(i as isize)).fp1) != 0
                || feof((*lib_array.offset(i as isize)).fp2) != 0)
        || (*lib_array.offset(i as isize)).curr_type != 1 as ::core::ffi::c_int
            && (*lib_array.offset(i as isize)).curr_type != 2 as ::core::ffi::c_int
            && (*lib_array.offset(i as isize)).curr_type != 4 as ::core::ffi::c_int
            && feof((*lib_array.offset(i as isize)).fp1) != 0
    {
        if (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int {
            if !(*lib_array.offset(i as isize)).fp3.is_null()
                && readstate < 0 as ::core::ffi::c_int
            {
                closeFp1InLab(i);
            }
            readstate = 0 as ::core::ffi::c_int;
        } else if !(*lib_array.offset(i as isize)).fp1.is_null()
            && feof((*lib_array.offset(i as isize)).fp1) != 0
        {
            closeFp1InLab(i);
            if !(*lib_array.offset(i as isize)).fp2.is_null() {
                closeFp2InLab(i);
            }
        } else if !(*lib_array.offset(i as isize)).fp2.is_null()
            && feof((*lib_array.offset(i as isize)).fp2) != 0
        {
            closeFp2InLab(i);
            if !(*lib_array.offset(i as isize)).fp1.is_null() {
                closeFp1InLab(i);
            }
        }
        *libNo = nextValidIndex(i, pair, asm_ctg);
        i = *libNo;
        if (*lib_array.offset(i as isize)).rd_len_cutoff > 0 as ::core::ffi::c_int {
            maxReadLen = if (*lib_array.offset(i as isize)).rd_len_cutoff
                < maxReadLen4all
            {
                (*lib_array.offset(i as isize)).rd_len_cutoff
            } else {
                maxReadLen4all
            };
        } else {
            maxReadLen = maxReadLen4all;
        }
        if pair as ::core::ffi::c_int != 0 && i != prevLib {
            if readNumBack < n_solexa {
                (*pes.offset(gradsCounter as isize)).PE_bound = n_solexa;
                (*pes.offset(gradsCounter as isize)).rank = (*lib_array
                    .offset(prevLib as isize))
                    .rank;
                (*pes.offset(gradsCounter as isize)).pair_num_cut = (*lib_array
                    .offset(prevLib as isize))
                    .pair_num_cut;
                let fresh31 = gradsCounter;
                gradsCounter = gradsCounter + 1;
                (*pes.offset(fresh31 as isize)).insertS = (*lib_array
                    .offset(prevLib as isize))
                    .avg_ins;
                readNumBack = n_solexa;
            }
        }
        if i >= num_libs {
            return 0 as boolean;
        }
        openFileInLib(i);
        if (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int {
            readseq1by1(
                src_seq,
                src_name,
                len_seq,
                (*lib_array.offset(i as isize)).fp1,
                -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
            );
            readseq1by1(
                src_seq,
                src_name,
                len_seq,
                (*lib_array.offset(i as isize)).fp2,
                -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
            );
        } else if (*lib_array.offset(i as isize)).curr_type == 3 as ::core::ffi::c_int
            || (*lib_array.offset(i as isize)).curr_type == 5 as ::core::ffi::c_int
        {
            readseq1by1(
                src_seq,
                src_name,
                len_seq,
                (*lib_array.offset(i as isize)).fp1,
                -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
            );
        }
    }
    if (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int {
        if (*lib_array.offset(i as isize)).paired == 1 as ::core::ffi::c_int {
            readseq1by1(
                src_seq,
                src_name,
                len_seq,
                (*lib_array.offset(i as isize)).fp1,
                1 as ::core::ffi::c_longlong,
            );
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 2 as ::core::ffi::c_int;
            if *len_seq > 0 as ::core::ffi::c_int
                || feof((*lib_array.offset(i as isize)).fp1) == 0
            {
                n_solexa += 1;
                return 1 as boolean;
            } else {
                return read1seqInLib(
                    src_seq,
                    src_name,
                    len_seq,
                    libNo,
                    pair,
                    asm_ctg,
                    type_0,
                )
            }
        } else {
            readseq1by1(
                src_seq,
                src_name,
                len_seq,
                (*lib_array.offset(i as isize)).fp2,
                1 as ::core::ffi::c_longlong,
            );
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
            n_solexa += 1;
            return 1 as boolean;
        }
    }
    if (*lib_array.offset(i as isize)).curr_type == 2 as ::core::ffi::c_int {
        if (*lib_array.offset(i as isize)).paired == 1 as ::core::ffi::c_int {
            read1seqfq(src_seq, src_name, len_seq, (*lib_array.offset(i as isize)).fp1);
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 2 as ::core::ffi::c_int;
            if *len_seq > 0 as ::core::ffi::c_int
                || feof((*lib_array.offset(i as isize)).fp1) == 0
            {
                n_solexa += 1;
                return 1 as boolean;
            } else {
                return read1seqInLib(
                    src_seq,
                    src_name,
                    len_seq,
                    libNo,
                    pair,
                    asm_ctg,
                    type_0,
                )
            }
        } else {
            read1seqfq(src_seq, src_name, len_seq, (*lib_array.offset(i as isize)).fp2);
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
            n_solexa += 1;
            return 1 as boolean;
        }
    }
    if (*lib_array.offset(i as isize)).curr_type == 6 as ::core::ffi::c_int {
        read1seqfq(src_seq, src_name, len_seq, (*lib_array.offset(i as isize)).fp1);
    } else if (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int {
        read1seqbam(
            src_seq,
            src_name,
            len_seq,
            (*lib_array.offset(i as isize)).fp3,
            type_0,
            (*lib_array.offset(i as isize)).asm_flag,
        );
    } else {
        readseq1by1(
            src_seq,
            src_name,
            len_seq,
            (*lib_array.offset(i as isize)).fp1,
            1 as ::core::ffi::c_longlong,
        );
    }
    if (*lib_array.offset(i as isize)).reverse != 0 {
        reverse2k(src_seq, *len_seq);
    }
    if (*lib_array.offset(i as isize)).curr_type != 4 as ::core::ffi::c_int
        && (*len_seq > 0 as ::core::ffi::c_int
            || feof((*lib_array.offset(i as isize)).fp1) == 0)
    {
        n_solexa += 1;
        return 1 as boolean;
    } else if (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int
        && (*len_seq > 0 as ::core::ffi::c_int || readstate >= 0 as ::core::ffi::c_int)
    {
        n_solexa += 1;
        return 1 as boolean;
    } else {
        return read1seqInLib(src_seq, src_name, len_seq, libNo, pair, asm_ctg, type_0)
    };
}
#[no_mangle]
pub unsafe extern "C" fn read1seqInLibBam(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut libNo: *mut ::core::ffi::c_int,
    mut pair: boolean,
    mut asm_ctg: ::core::ffi::c_uchar,
    mut type_0: *mut ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = *libNo;
    if (*lib_array.offset(i as isize)).fp3.is_null() {
        fprintf(
            __stderrp,
            b"Empty file handle.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return 0 as boolean;
    }
    if !(*lib_array.offset(i as isize)).fp3.is_null()
        && readstate < 0 as ::core::ffi::c_int
    {
        closeFp1InLab(i);
        readstate = 0 as ::core::ffi::c_int;
        return 0 as boolean;
    }
    read1seqbam(
        src_seq,
        src_name,
        len_seq,
        (*lib_array.offset(i as isize)).fp3,
        type_0,
        (*lib_array.offset(i as isize)).asm_flag,
    );
    if (*lib_array.offset(i as isize)).reverse != 0 {
        reverse2k(src_seq, *len_seq);
    }
    if *len_seq > 0 as ::core::ffi::c_int || readstate >= 0 as ::core::ffi::c_int {
        n_solexa += 1;
        return 1 as boolean;
    } else {
        return read1seqInLibBam(src_seq, src_name, len_seq, libNo, pair, asm_ctg, type_0)
    };
}
#[no_mangle]
pub static mut file: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
#[no_mangle]
pub unsafe extern "C" fn read1seqInLibpos(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut file_No: *mut ::core::ffi::c_int,
    mut file_num: ::core::ffi::c_int,
    mut fileName: *mut *mut ::core::ffi::c_char,
    mut fileType: *mut ::core::ffi::c_int,
    mut maxLen: *mut ::core::ffi::c_int,
    mut pos_seq: *mut ::core::ffi::c_long,
) -> boolean {
    if *file_No < 0 as ::core::ffi::c_int || feof(file) != 0 {
        *file_No += 1;
        if *file_No >= file_num {
            return 0 as boolean;
        }
        maxReadLen = *maxLen.offset(*file_No as isize);
        if !file.is_null() {
            fclose(file);
        }
        file = openFile4read(*fileName.offset(*file_No as isize));
        if !file.is_null() {
            fprintf(
                __stderrp,
                b"Import reads from file:\n %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                *fileName.offset(*file_No as isize),
            );
        }
        if *fileType.offset(*file_No as isize) == 1 as ::core::ffi::c_int
            || *fileType.offset(*file_No as isize) == 3 as ::core::ffi::c_int
        {
            readseq1by1(src_seq, src_name, len_seq, file, 1 as ::core::ffi::c_longlong);
        }
    }
    *len_seq = 0 as ::core::ffi::c_int;
    if *fileType.offset(*file_No as isize) == 1 as ::core::ffi::c_int {
        readseq1by1(src_seq, src_name, len_seq, file, 1 as ::core::ffi::c_longlong);
    } else if *fileType.offset(*file_No as isize) == 2 as ::core::ffi::c_int {
        read1seqfq(src_seq, src_name, len_seq, file);
    } else if *fileType.offset(*file_No as isize) == 3 as ::core::ffi::c_int {
        readseq1by1(src_seq, src_name, len_seq, file, 1 as ::core::ffi::c_longlong);
    } else if *fileType.offset(*file_No as isize) == 4 as ::core::ffi::c_int {
        read1seqfq(src_seq, src_name, len_seq, file);
    } else {
        return 0 as boolean
    }
    if *len_seq > 0 as ::core::ffi::c_int || feof(file) != 0 {
        n_solexa += 1;
        return 1 as boolean;
    } else {
        return read1seqInLibpos(
            src_seq,
            src_name,
            len_seq,
            file_No,
            file_num,
            fileName,
            fileType,
            maxLen,
            pos_seq,
        )
    };
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
