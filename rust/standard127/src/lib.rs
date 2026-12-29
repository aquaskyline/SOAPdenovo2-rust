extern "C" {
    pub type __sFILEX;
    pub type __tamFile_t;
    #[cfg_attr(target_os = "linux", link_name = "stderr")]
    static mut __stderrp: *mut FILE;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        _: *mut ::core::ffi::c_char,
        __size: ::core::ffi::c_int,
        _: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn fprintf(_: *mut FILE, _: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rewind(_: *mut FILE);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strcpy(
        __dst: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(
        name: *mut ::core::ffi::c_char,
        mode: *mut ::core::ffi::c_char,
    ) -> *mut FILE;
    static mut pes: *mut PE_INFO;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut num_libs: ::core::ffi::c_int;
    static mut lib_array: *mut LIB_INFO;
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
static mut tabs: [[::core::ffi::c_char; 1024]; 2] = [[0; 1024]; 2];
#[no_mangle]
pub unsafe extern "C" fn getMaxLongReadLen(
    mut num_libs_0: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut maxLong: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut Has: boolean = 0 as boolean;
    i = 0 as ::core::ffi::c_int;
    while i < num_libs_0 {
        if !((*lib_array.offset(i as isize)).asm_flag != 4 as ::core::ffi::c_int) {
            Has = 1 as boolean;
            maxLong = if maxLong < (*lib_array.offset(i as isize)).rd_len_cutoff {
                (*lib_array.offset(i as isize)).rd_len_cutoff
            } else {
                maxLong
            };
        }
        i += 1;
    }
    if Has == 0 {
        return maxLong
    } else {
        return if maxLong > 0 as ::core::ffi::c_int { maxLong } else { maxReadLen }
    };
}
unsafe extern "C" fn splitColumn(mut line: *mut ::core::ffi::c_char) -> boolean {
    let mut len: ::core::ffi::c_int = strlen(line) as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut j: ::core::ffi::c_int = 0;
    let mut tabs_n: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < len {
        if *line.offset(i as isize) as ::core::ffi::c_int >= 32 as ::core::ffi::c_int
            && *line.offset(i as isize) as ::core::ffi::c_int
                <= 126 as ::core::ffi::c_int
            && *line.offset(i as isize) as ::core::ffi::c_int != '=' as i32
        {
            j = 0 as ::core::ffi::c_int;
            while i < len
                && *line.offset(i as isize) as ::core::ffi::c_int
                    >= 32 as ::core::ffi::c_int
                && *line.offset(i as isize) as ::core::ffi::c_int
                    <= 126 as ::core::ffi::c_int
                && *line.offset(i as isize) as ::core::ffi::c_int != '=' as i32
            {
                let fresh43 = j;
                j = j + 1;
                tabs[tabs_n as usize][fresh43 as usize] = *line.offset(i as isize);
                i += 1;
            }
            tabs[tabs_n as usize][j as usize] = '\0' as i32 as ::core::ffi::c_char;
            tabs_n += 1;
            if tabs_n == 2 as ::core::ffi::c_int {
                return 1 as boolean;
            }
        }
        i += 1;
    }
    if tabs_n == 2 as ::core::ffi::c_int {
        return 1 as boolean
    } else {
        return 0 as boolean
    };
}
unsafe extern "C" fn cmp_lib(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut A: *mut LIB_INFO = ::core::ptr::null_mut::<LIB_INFO>();
    let mut B: *mut LIB_INFO = ::core::ptr::null_mut::<LIB_INFO>();
    A = a as *mut LIB_INFO;
    B = b as *mut LIB_INFO;
    if (*A).avg_ins > (*B).avg_ins {
        return 1 as ::core::ffi::c_int
    } else if (*A).avg_ins == (*B).avg_ins {
        return 0 as ::core::ffi::c_int
    } else {
        return -(1 as ::core::ffi::c_int)
    };
}
#[no_mangle]
pub unsafe extern "C" fn scan_libInfo(mut libfile: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut ch: ::core::ffi::c_char = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut libCounter: ::core::ffi::c_int = 0;
    let mut flag: boolean = 0;
    let mut pe: *mut boolean = ::core::ptr::null_mut::<boolean>();
    fp = ckopen(
        libfile,
        b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    num_libs = 0 as ::core::ffi::c_int;
    while !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            1024 as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        ch = line[5 as ::core::ffi::c_int as usize];
        line[5 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        if strcmp(
            &raw mut line as *mut ::core::ffi::c_char,
            b"[LIB]\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            num_libs += 1;
        }
        if !(num_libs == 0) {
            continue;
        }
        line[5 as ::core::ffi::c_int as usize] = ch;
        flag = splitColumn(&raw mut line as *mut ::core::ffi::c_char);
        if flag == 0 {
            continue;
        }
        if strcmp(
            &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            b"max_rd_len\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            maxReadLen = atoi(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
            );
        }
    }
    if num_libs == 0 as ::core::ffi::c_int {
        fprintf(
            __stderrp,
            b"Config file error: no [LIB] in file\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        exit(-(1 as ::core::ffi::c_int));
    }
    lib_array = ckalloc(
        (num_libs as usize).wrapping_mul(::core::mem::size_of::<LIB_INFO>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut LIB_INFO;
    pe = ckalloc(
        (num_libs as usize).wrapping_mul(::core::mem::size_of::<boolean>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut boolean;
    i = 0 as ::core::ffi::c_int;
    while i < num_libs {
        (*lib_array.offset(i as isize)).asm_flag = 3 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).rank = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).pair_num_cut = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).rd_len_cutoff = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).map_len = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_s_a_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_s_q_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_p_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_a1_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_a2_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_q1_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_q2_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_b_file = 0 as ::core::ffi::c_int;
        *pe.offset(i as isize) = false_0 as boolean;
        i += 1;
    }
    libCounter = -(1 as ::core::ffi::c_int);
    rewind(fp);
    i = -(1 as ::core::ffi::c_int);
    while !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            1024 as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        ch = line[5 as ::core::ffi::c_int as usize];
        line[5 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        if strcmp(
            &raw mut line as *mut ::core::ffi::c_char,
            b"[LIB]\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            i += 1;
        } else {
            line[5 as ::core::ffi::c_int as usize] = ch;
            flag = splitColumn(&raw mut line as *mut ::core::ffi::c_char);
            if flag == 0 {
                continue;
            }
            if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"f1\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh0 = (*lib_array.offset(i as isize)).num_a1_file;
                *fresh0 += 1;
                *pe.offset(i as isize) = true_0 as boolean;
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"q1\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh1 = (*lib_array.offset(i as isize)).num_q1_file;
                *fresh1 += 1;
                *pe.offset(i as isize) = true_0 as boolean;
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"f2\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh2 = (*lib_array.offset(i as isize)).num_a2_file;
                *fresh2 += 1;
                *pe.offset(i as isize) = true_0 as boolean;
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"q2\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh3 = (*lib_array.offset(i as isize)).num_q2_file;
                *fresh3 += 1;
                *pe.offset(i as isize) = true_0 as boolean;
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"f\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh4 = (*lib_array.offset(i as isize)).num_s_a_file;
                *fresh4 += 1;
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"q\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh5 = (*lib_array.offset(i as isize)).num_s_q_file;
                *fresh5 += 1;
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh6 = (*lib_array.offset(i as isize)).num_p_file;
                *fresh6 += 1;
                *pe.offset(i as isize) = true_0 as boolean;
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"b\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh7 = (*lib_array.offset(i as isize)).num_b_file;
                *fresh7 += 1;
                *pe.offset(i as isize) = true_0 as boolean;
            }
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < num_libs {
        if (*lib_array.offset(i as isize)).num_a2_file
            != (*lib_array.offset(i as isize)).num_a1_file
        {
            fprintf(
                __stderrp,
                b"Config file error: the number of mark \"f1\" is not the same as \"f2\"!\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        if (*lib_array.offset(i as isize)).num_q2_file
            != (*lib_array.offset(i as isize)).num_q1_file
        {
            fprintf(
                __stderrp,
                b"Config file error: the number of mark \"q1\" is not the same as \"q2\"!\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        if (*lib_array.offset(i as isize)).num_s_a_file != 0 {
            let ref mut fresh8 = (*lib_array.offset(i as isize)).s_a_fname;
            *fresh8 = ckalloc(
                ((*lib_array.offset(i as isize)).num_s_a_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_s_a_file {
                let ref mut fresh9 = *(*lib_array.offset(i as isize))
                    .s_a_fname
                    .offset(j as isize);
                *fresh9 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        if (*lib_array.offset(i as isize)).num_s_q_file != 0 {
            let ref mut fresh10 = (*lib_array.offset(i as isize)).s_q_fname;
            *fresh10 = ckalloc(
                ((*lib_array.offset(i as isize)).num_s_q_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_s_q_file {
                let ref mut fresh11 = *(*lib_array.offset(i as isize))
                    .s_q_fname
                    .offset(j as isize);
                *fresh11 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        if (*lib_array.offset(i as isize)).num_p_file != 0 {
            let ref mut fresh12 = (*lib_array.offset(i as isize)).p_fname;
            *fresh12 = ckalloc(
                ((*lib_array.offset(i as isize)).num_p_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_p_file {
                let ref mut fresh13 = *(*lib_array.offset(i as isize))
                    .p_fname
                    .offset(j as isize);
                *fresh13 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        if (*lib_array.offset(i as isize)).num_a1_file != 0 {
            let ref mut fresh14 = (*lib_array.offset(i as isize)).a1_fname;
            *fresh14 = ckalloc(
                ((*lib_array.offset(i as isize)).num_a1_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_a1_file {
                let ref mut fresh15 = *(*lib_array.offset(i as isize))
                    .a1_fname
                    .offset(j as isize);
                *fresh15 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        if (*lib_array.offset(i as isize)).num_a2_file != 0 {
            let ref mut fresh16 = (*lib_array.offset(i as isize)).a2_fname;
            *fresh16 = ckalloc(
                ((*lib_array.offset(i as isize)).num_a2_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_a2_file {
                let ref mut fresh17 = *(*lib_array.offset(i as isize))
                    .a2_fname
                    .offset(j as isize);
                *fresh17 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        if (*lib_array.offset(i as isize)).num_q1_file != 0 {
            let ref mut fresh18 = (*lib_array.offset(i as isize)).q1_fname;
            *fresh18 = ckalloc(
                ((*lib_array.offset(i as isize)).num_q1_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_q1_file {
                let ref mut fresh19 = *(*lib_array.offset(i as isize))
                    .q1_fname
                    .offset(j as isize);
                *fresh19 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        if (*lib_array.offset(i as isize)).num_q2_file != 0 {
            let ref mut fresh20 = (*lib_array.offset(i as isize)).q2_fname;
            *fresh20 = ckalloc(
                ((*lib_array.offset(i as isize)).num_q2_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_q2_file {
                let ref mut fresh21 = *(*lib_array.offset(i as isize))
                    .q2_fname
                    .offset(j as isize);
                *fresh21 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        if (*lib_array.offset(i as isize)).num_b_file != 0 {
            let ref mut fresh22 = (*lib_array.offset(i as isize)).b_fname;
            *fresh22 = ckalloc(
                ((*lib_array.offset(i as isize)).num_b_file as usize)
                    .wrapping_mul(
                        ::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize,
                    ) as ::core::ffi::c_ulonglong,
            ) as *mut *mut ::core::ffi::c_char;
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_b_file {
                let ref mut fresh23 = *(*lib_array.offset(i as isize))
                    .b_fname
                    .offset(j as isize);
                *fresh23 = ckalloc(
                    (1024 as usize)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        ) as ::core::ffi::c_ulonglong,
                ) as *mut ::core::ffi::c_char;
                j += 1;
            }
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < num_libs {
        (*lib_array.offset(i as isize)).curr_type = 1 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).curr_index = 0 as ::core::ffi::c_int;
        let ref mut fresh24 = (*lib_array.offset(i as isize)).fp1;
        *fresh24 = ::core::ptr::null_mut::<FILE>();
        let ref mut fresh25 = (*lib_array.offset(i as isize)).fp2;
        *fresh25 = ::core::ptr::null_mut::<FILE>();
        (*lib_array.offset(i as isize)).num_s_a_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_s_q_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_p_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_a1_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_a2_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_q1_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_q2_file = 0 as ::core::ffi::c_int;
        (*lib_array.offset(i as isize)).num_b_file = 0 as ::core::ffi::c_int;
        let ref mut fresh26 = (*lib_array.offset(i as isize)).fp3;
        *fresh26 = ::core::ptr::null_mut::<samfile_t>();
        i += 1;
    }
    libCounter = -(1 as ::core::ffi::c_int);
    rewind(fp);
    i = -(1 as ::core::ffi::c_int);
    while !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            1024 as ::core::ffi::c_int,
            fp,
        )
        .is_null()
    {
        ch = line[5 as ::core::ffi::c_int as usize];
        line[5 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
        if strcmp(
            &raw mut line as *mut ::core::ffi::c_char,
            b"[LIB]\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            i += 1;
        } else {
            line[5 as ::core::ffi::c_int as usize] = ch;
            flag = splitColumn(&raw mut line as *mut ::core::ffi::c_char);
            if flag == 0 {
                continue;
            }
            if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"f1\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh27 = (*lib_array.offset(i as isize)).num_a1_file;
                let fresh28 = *fresh27;
                *fresh27 = *fresh27 + 1;
                index = fresh28;
                strcpy(
                    *(*lib_array.offset(i as isize)).a1_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"q1\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh29 = (*lib_array.offset(i as isize)).num_q1_file;
                let fresh30 = *fresh29;
                *fresh29 = *fresh29 + 1;
                index = fresh30;
                strcpy(
                    *(*lib_array.offset(i as isize)).q1_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"f2\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh31 = (*lib_array.offset(i as isize)).num_a2_file;
                let fresh32 = *fresh31;
                *fresh31 = *fresh31 + 1;
                index = fresh32;
                strcpy(
                    *(*lib_array.offset(i as isize)).a2_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
                if strcmp(
                    *(*lib_array.offset(i as isize)).a2_fname.offset(index as isize),
                    *(*lib_array.offset(i as isize)).a1_fname.offset(index as isize),
                ) == 0 as ::core::ffi::c_int
                {
                    fprintf(
                        __stderrp,
                        b"Config file error: f2 file is the same as f1 file\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        __stderrp,
                        b"f1=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*lib_array.offset(i as isize)).a1_fname.offset(index as isize),
                    );
                    fprintf(
                        __stderrp,
                        b"f2=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*lib_array.offset(i as isize)).a2_fname.offset(index as isize),
                    );
                    exit(-(1 as ::core::ffi::c_int));
                }
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"q2\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh33 = (*lib_array.offset(i as isize)).num_q2_file;
                let fresh34 = *fresh33;
                *fresh33 = *fresh33 + 1;
                index = fresh34;
                strcpy(
                    *(*lib_array.offset(i as isize)).q2_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
                if strcmp(
                    *(*lib_array.offset(i as isize)).q2_fname.offset(index as isize),
                    *(*lib_array.offset(i as isize)).q1_fname.offset(index as isize),
                ) == 0 as ::core::ffi::c_int
                {
                    fprintf(
                        __stderrp,
                        b"Config file error: q2 file is the same as q1 file\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        __stderrp,
                        b"q1=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*lib_array.offset(i as isize)).q1_fname.offset(index as isize),
                    );
                    fprintf(
                        __stderrp,
                        b"q2=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *(*lib_array.offset(i as isize)).q2_fname.offset(index as isize),
                    );
                    exit(-(1 as ::core::ffi::c_int));
                }
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"f\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh35 = (*lib_array.offset(i as isize)).num_s_a_file;
                let fresh36 = *fresh35;
                *fresh35 = *fresh35 + 1;
                index = fresh36;
                strcpy(
                    *(*lib_array.offset(i as isize)).s_a_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"q\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh37 = (*lib_array.offset(i as isize)).num_s_q_file;
                let fresh38 = *fresh37;
                *fresh37 = *fresh37 + 1;
                index = fresh38;
                strcpy(
                    *(*lib_array.offset(i as isize)).s_q_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh39 = (*lib_array.offset(i as isize)).num_p_file;
                let fresh40 = *fresh39;
                *fresh39 = *fresh39 + 1;
                index = fresh40;
                strcpy(
                    *(*lib_array.offset(i as isize)).p_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"b\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                let ref mut fresh41 = (*lib_array.offset(i as isize)).num_b_file;
                let fresh42 = *fresh41;
                *fresh41 = *fresh41 + 1;
                index = fresh42;
                strcpy(
                    *(*lib_array.offset(i as isize)).b_fname.offset(index as isize),
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"min_ins\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).min_ins = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"max_ins\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).max_ins = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"avg_ins\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).avg_ins = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"rd_len_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).rd_len_cutoff = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"reverse_seq\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).reverse = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"asm_flags\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).asm_flag = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"rank\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).rank = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"pair_num_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).pair_num_cut = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"rd_len_cutoff\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).rd_len_cutoff = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            } else if strcmp(
                &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"map_len\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                (*lib_array.offset(i as isize)).map_len = atoi(
                    &raw mut *(&raw mut tabs as *mut [::core::ffi::c_char; 1024])
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_char,
                );
            }
        }
    }
    i = 0 as ::core::ffi::c_int;
    while i < num_libs {
        if *pe.offset(i as isize) as ::core::ffi::c_int != 0
            && (*lib_array.offset(i as isize)).avg_ins == 0 as ::core::ffi::c_int
        {
            fprintf(
                __stderrp,
                b"Config file error: PE reads need avg_ins in [LIB] %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                i + 1 as ::core::ffi::c_int,
            );
            exit(-(1 as ::core::ffi::c_int));
        }
        i += 1;
    }
    fclose(fp);
    qsort(
        lib_array.offset(0 as ::core::ffi::c_int as isize) as *mut LIB_INFO
            as *mut ::core::ffi::c_void,
        num_libs as size_t,
        ::core::mem::size_of::<LIB_INFO>() as size_t,
        Some(
            cmp_lib
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn free_libs() {
    if lib_array.is_null() {
        return;
    }
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    fprintf(
        __stderrp,
        b"LIB(s) information:\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_int;
    while i < num_libs {
        fprintf(
            __stderrp,
            b" [LIB] %d, avg_ins %d, reverse %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            i,
            (*lib_array.offset(i as isize)).avg_ins,
            (*lib_array.offset(i as isize)).reverse,
        );
        if (*lib_array.offset(i as isize)).num_s_a_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_s_a_file {
                free(
                    *(*lib_array.offset(i as isize)).s_a_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).s_a_fname as *mut ::core::ffi::c_void);
        }
        if (*lib_array.offset(i as isize)).num_s_q_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_s_q_file {
                free(
                    *(*lib_array.offset(i as isize)).s_q_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).s_q_fname as *mut ::core::ffi::c_void);
        }
        if (*lib_array.offset(i as isize)).num_p_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_p_file {
                free(
                    *(*lib_array.offset(i as isize)).p_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).p_fname as *mut ::core::ffi::c_void);
        }
        if (*lib_array.offset(i as isize)).num_a1_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_a1_file {
                free(
                    *(*lib_array.offset(i as isize)).a1_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).a1_fname as *mut ::core::ffi::c_void);
        }
        if (*lib_array.offset(i as isize)).num_a2_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_a2_file {
                free(
                    *(*lib_array.offset(i as isize)).a2_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).a2_fname as *mut ::core::ffi::c_void);
        }
        if (*lib_array.offset(i as isize)).num_q1_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_q1_file {
                free(
                    *(*lib_array.offset(i as isize)).q1_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).q1_fname as *mut ::core::ffi::c_void);
        }
        if (*lib_array.offset(i as isize)).num_q2_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_q2_file {
                free(
                    *(*lib_array.offset(i as isize)).q2_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).q2_fname as *mut ::core::ffi::c_void);
        }
        if (*lib_array.offset(i as isize)).num_b_file != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < (*lib_array.offset(i as isize)).num_b_file {
                free(
                    *(*lib_array.offset(i as isize)).b_fname.offset(j as isize)
                        as *mut ::core::ffi::c_void,
                );
                j += 1;
            }
            free((*lib_array.offset(i as isize)).b_fname as *mut ::core::ffi::c_void);
        }
        i += 1;
    }
    num_libs = 0 as ::core::ffi::c_int;
    free(lib_array as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn alloc_pe_mem(mut gradsCounter: ::core::ffi::c_int) {
    if gradsCounter != 0 {
        pes = ckalloc(
            (gradsCounter as usize)
                .wrapping_mul(::core::mem::size_of::<PE_INFO>() as usize)
                as ::core::ffi::c_ulonglong,
        ) as *mut PE_INFO;
    }
}
#[no_mangle]
pub unsafe extern "C" fn free_pe_mem() {
    if !pes.is_null() {
        free(pes as *mut ::core::ffi::c_void);
        pes = ::core::ptr::null_mut::<PE_INFO>();
    }
}
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
