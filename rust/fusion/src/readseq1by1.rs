extern "C" {
    pub type __sFILEX;
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fclose(_: *mut FILE) -> ::core::ffi::c_int;
    fn feof(_: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        _: *mut ::core::ffi::c_char,
        __size: ::core::ffi::c_int,
        _: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn rewind(_: *mut FILE);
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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn free(_: *mut ::core::ffi::c_void);
    fn ckalloc(amount: ::core::ffi::c_ulonglong) -> *mut ::core::ffi::c_void;
    fn ckopen(name: *mut ::core::ffi::c_char, mode: *mut ::core::ffi::c_char) -> *mut FILE;
    fn reverseComplementSeq(
        seq: *mut ::core::ffi::c_char,
        len: ::core::ffi::c_int,
        bal_seq: *mut ::core::ffi::c_char,
    );
    static mut n_solexa: ::core::ffi::c_longlong;
    static mut pes: *mut PE_INFO;
    static mut maxReadLen: ::core::ffi::c_int;
    static mut maxReadLen4all: ::core::ffi::c_int;
    static mut num_libs: ::core::ffi::c_int;
    static mut lib_array: *mut LIB_INFO;
    static mut readNumBack: ::core::ffi::c_longlong;
    static mut gradsCounter: ::core::ffi::c_int;
    static mut single_count: ::core::ffi::c_longlong;
    static mut single_map: ::core::ffi::c_longlong;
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
static mut src_rc_seq: [::core::ffi::c_char; 1024] = [0; 1024];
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
    let mut str: [::core::ffi::c_char; 5000] = [0; 5000];
    n = 0 as ::core::ffi::c_int;
    k = num_seq as ::core::ffi::c_int;
    while !fgets(
        &raw mut str as *mut ::core::ffi::c_char,
        4950 as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if str[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '#' as i32 {
            continue;
        }
        if str[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '>' as i32 {
            *len_seq = n;
            n = 0 as ::core::ffi::c_int;
            sscanf(
                (&raw mut str as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                src_name,
            );
            return;
        } else {
            strL = strlen(&raw mut str as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
            if strL + n > maxReadLen {
                strL = maxReadLen - n;
            }
            i = 0 as ::core::ffi::c_int;
            while i < strL {
                if str[i as usize] as ::core::ffi::c_int >= 'a' as i32
                    && str[i as usize] as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((str[i as usize] as ::core::ffi::c_int - 'a' as i32 + 'A' as i32
                        & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh0 = n;
                    n = n + 1;
                    *src_seq.offset(fresh0 as isize) = c;
                } else if str[i as usize] as ::core::ffi::c_int >= 'A' as i32
                    && str[i as usize] as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((str[i as usize] as ::core::ffi::c_int & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh1 = n;
                    n = n + 1;
                    *src_seq.offset(fresh1 as isize) = c;
                } else if str[i as usize] as ::core::ffi::c_int == '.' as i32 {
                    c = (('A' as i32 & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_char;
                    let fresh2 = n;
                    n = n + 1;
                    *src_seq.offset(fresh2 as isize) = c;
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
pub unsafe extern "C" fn read_one_sequence(
    mut fp: *mut FILE,
    mut T: *mut ::core::ffi::c_longlong,
    mut X: *mut *mut ::core::ffi::c_char,
) {
    let mut fasta: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut src_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut num_seq: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    let mut name_len: ::core::ffi::c_int = 0;
    let mut min_len: ::core::ffi::c_int = 0;
    num_seq =
        readseqpar(&raw mut len, &raw mut min_len, &raw mut name_len, fp) as ::core::ffi::c_int;
    if num_seq < 1 as ::core::ffi::c_int {
        printf(b"no fasta sequence in file\n\0" as *const u8 as *const ::core::ffi::c_char);
        *T = 0 as ::core::ffi::c_longlong;
        return;
    }
    fasta = ckalloc(
        (len as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    src_name = ckalloc(
        ((name_len + 1 as ::core::ffi::c_int) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as usize)
            as ::core::ffi::c_ulonglong,
    ) as *mut ::core::ffi::c_char;
    rewind(fp);
    readseq1by1(
        fasta,
        src_name,
        &raw mut len,
        fp,
        -(1 as ::core::ffi::c_int) as ::core::ffi::c_longlong,
    );
    readseq1by1(
        fasta,
        src_name,
        &raw mut len,
        fp,
        0 as ::core::ffi::c_longlong,
    );
    *X = fasta;
    *T = len as ::core::ffi::c_longlong;
    free(src_name as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn multiFileParse(
    mut max_leg: *mut ::core::ffi::c_int,
    mut min_leg: *mut ::core::ffi::c_int,
    mut max_name_leg: *mut ::core::ffi::c_int,
    mut fp: *mut FILE,
) -> ::core::ffi::c_longlong {
    let mut str: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut freads: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut slen: ::core::ffi::c_int = 0;
    let mut counter: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    *max_leg = 1 as ::core::ffi::c_int;
    *max_name_leg = *max_leg;
    *min_leg = 1000 as ::core::ffi::c_int;
    while !fgets(
        &raw mut str as *mut ::core::ffi::c_char,
        4950 as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        slen = strlen(&raw mut str as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
        str[(slen - 1 as ::core::ffi::c_int) as usize] = str[slen as usize];
        freads = ckopen(
            &raw mut str as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        counter += readseqpar(max_leg, min_leg, max_name_leg, freads);
        fclose(freads);
    }
    return counter;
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
                (&raw mut str as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut src_name as *mut ::core::ffi::c_char,
            );
            l = strlen(&raw mut src_name as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
            if l > *max_name_leg {
                *max_name_leg = l;
            }
        } else {
            n = (n as size_t).wrapping_add(
                strlen(&raw mut str as *mut ::core::ffi::c_char).wrapping_sub(1 as size_t),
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
    let mut str: [::core::ffi::c_char; 5000] = [0; 5000];
    let mut flag: boolean = 0 as boolean;
    while !fgets(
        &raw mut str as *mut ::core::ffi::c_char,
        4950 as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if !(str[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '@' as i32) {
            continue;
        }
        flag = 1 as boolean;
        sscanf(
            (&raw mut str as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_char,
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
    while !fgets(
        &raw mut str as *mut ::core::ffi::c_char,
        4950 as ::core::ffi::c_int,
        fp,
    )
    .is_null()
    {
        if str[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '+' as i32 {
            fgets(
                &raw mut str as *mut ::core::ffi::c_char,
                4950 as ::core::ffi::c_int,
                fp,
            );
            *len_seq = n;
            return;
        } else {
            strL = strlen(&raw mut str as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
            if strL + n > maxReadLen {
                strL = maxReadLen - n;
            }
            i = 0 as ::core::ffi::c_int;
            while i < strL {
                if str[i as usize] as ::core::ffi::c_int >= 'a' as i32
                    && str[i as usize] as ::core::ffi::c_int <= 'z' as i32
                {
                    c = ((str[i as usize] as ::core::ffi::c_int - 'a' as i32 + 'A' as i32
                        & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh4 = n;
                    n = n + 1;
                    *src_seq.offset(fresh4 as isize) = c;
                } else if str[i as usize] as ::core::ffi::c_int >= 'A' as i32
                    && str[i as usize] as ::core::ffi::c_int <= 'Z' as i32
                {
                    c = ((str[i as usize] as ::core::ffi::c_int & 0x6 as ::core::ffi::c_int)
                        >> 1 as ::core::ffi::c_int) as ::core::ffi::c_char;
                    let fresh5 = n;
                    n = n + 1;
                    *src_seq.offset(fresh5 as isize) = c;
                } else if str[i as usize] as ::core::ffi::c_int == '.' as i32 {
                    c = (('A' as i32 & 0x6 as ::core::ffi::c_int) >> 1 as ::core::ffi::c_int)
                        as ::core::ffi::c_char;
                    let fresh6 = n;
                    n = n + 1;
                    *src_seq.offset(fresh6 as isize) = c;
                }
                i += 1;
            }
        }
    }
    *len_seq = n;
}
unsafe extern "C" fn nextValidIndex(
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
            if pair != 0 {
                if (*lib_array.offset(i as isize)).curr_type < 3 as ::core::ffi::c_int {
                    let ref mut fresh19 = (*lib_array.offset(i as isize)).curr_type;
                    *fresh19 += 1;
                    (*lib_array.offset(i as isize)).curr_index = 0 as ::core::ffi::c_int;
                } else {
                    i += 1;
                }
            } else {
                if (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int
                    && (*lib_array.offset(i as isize)).curr_index
                        < (*lib_array.offset(i as isize)).num_s_a_file
                {
                    return i;
                }
                if (*lib_array.offset(i as isize)).curr_type == 5 as ::core::ffi::c_int
                    && (*lib_array.offset(i as isize)).curr_index
                        < (*lib_array.offset(i as isize)).num_s_q_file
                {
                    return i;
                }
                if (*lib_array.offset(i as isize)).curr_type < 5 as ::core::ffi::c_int {
                    let ref mut fresh20 = (*lib_array.offset(i as isize)).curr_type;
                    *fresh20 += 1;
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
    if strlen(fname) > 3 as size_t
        && strcmp(
            fname
                .offset(strlen(fname) as isize)
                .offset(-(3 as ::core::ffi::c_int as isize)),
            b".gz\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        let mut cmd: *mut ::core::ffi::c_char = ckalloc(
            strlen(fname)
                .wrapping_add(20 as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                as ::core::ffi::c_ulonglong,
        ) as *mut ::core::ffi::c_char;
        sprintf(
            cmd,
            b"gzip -dc %s\0" as *const u8 as *const ::core::ffi::c_char,
            fname,
        );
        fp = popen(cmd, b"r\0" as *const u8 as *const ::core::ffi::c_char);
        free(cmd as *mut ::core::ffi::c_void);
        return fp;
    } else {
        return ckopen(
            fname,
            b"r\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn openFileInLib(mut libNo: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = libNo;
    if (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int {
        printf(
            b"[%s]opened file:\n %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"openFileInLib\0" as *const u8 as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .a1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        printf(
            b"[%s]opened file:\n %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"openFileInLib\0" as *const u8 as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .a2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh7 = (*lib_array.offset(i as isize)).fp1;
        *fresh7 = openFile4read(
            *(*lib_array.offset(i as isize))
                .a1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh8 = (*lib_array.offset(i as isize)).fp2;
        *fresh8 = openFile4read(
            *(*lib_array.offset(i as isize))
                .a2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh9 = (*lib_array.offset(i as isize)).curr_index;
        *fresh9 += 1;
        (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 2 as ::core::ffi::c_int {
        printf(
            b"[%s]opened file:\n %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"openFileInLib\0" as *const u8 as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .q1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        printf(
            b"[%s]opened file:\n %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"openFileInLib\0" as *const u8 as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .q2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh10 = (*lib_array.offset(i as isize)).fp1;
        *fresh10 = openFile4read(
            *(*lib_array.offset(i as isize))
                .q1_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh11 = (*lib_array.offset(i as isize)).fp2;
        *fresh11 = openFile4read(
            *(*lib_array.offset(i as isize))
                .q2_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh12 = (*lib_array.offset(i as isize)).curr_index;
        *fresh12 += 1;
        (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 3 as ::core::ffi::c_int {
        printf(
            b"[%s]opened file:\n %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .p_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh13 = (*lib_array.offset(i as isize)).fp1;
        *fresh13 = openFile4read(
            *(*lib_array.offset(i as isize))
                .p_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh14 = (*lib_array.offset(i as isize)).curr_index;
        *fresh14 += 1;
        (*lib_array.offset(i as isize)).paired = 0 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int {
        printf(
            b"[%s]opened file:\n %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"openFileInLib\0" as *const u8 as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .s_a_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh15 = (*lib_array.offset(i as isize)).fp1;
        *fresh15 = openFile4read(
            *(*lib_array.offset(i as isize))
                .s_a_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh16 = (*lib_array.offset(i as isize)).curr_index;
        *fresh16 += 1;
        (*lib_array.offset(i as isize)).paired = 0 as ::core::ffi::c_int;
    } else if (*lib_array.offset(i as isize)).curr_type == 5 as ::core::ffi::c_int {
        printf(
            b"[%s]opened file:\n %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            b"openFileInLib\0" as *const u8 as *const ::core::ffi::c_char,
            *(*lib_array.offset(i as isize))
                .s_q_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh17 = (*lib_array.offset(i as isize)).fp1;
        *fresh17 = openFile4read(
            *(*lib_array.offset(i as isize))
                .s_q_fname
                .offset((*lib_array.offset(i as isize)).curr_index as isize),
        );
        let ref mut fresh18 = (*lib_array.offset(i as isize)).curr_index;
        *fresh18 += 1;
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
unsafe extern "C" fn closeFp1InLab(mut libNo: ::core::ffi::c_int) {
    let mut ftype: ::core::ffi::c_int = (*lib_array.offset(libNo as isize)).curr_type;
    let mut index: ::core::ffi::c_int =
        (*lib_array.offset(libNo as isize)).curr_index - 1 as ::core::ffi::c_int;
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if ftype == 1 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize))
            .a1_fname
            .offset(index as isize);
    } else if ftype == 2 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize))
            .q1_fname
            .offset(index as isize);
    } else if ftype == 3 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize))
            .p_fname
            .offset(index as isize);
    } else if ftype == 4 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize))
            .s_a_fname
            .offset(index as isize);
    } else if ftype == 5 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize))
            .s_q_fname
            .offset(index as isize);
    } else {
        return;
    }
    if strlen(fname) > 3 as size_t
        && strcmp(
            fname
                .offset(strlen(fname) as isize)
                .offset(-(3 as ::core::ffi::c_int as isize)),
            b".gz\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        pclose((*lib_array.offset(libNo as isize)).fp1);
    } else {
        fclose((*lib_array.offset(libNo as isize)).fp1);
    };
}
unsafe extern "C" fn closeFp2InLab(mut libNo: ::core::ffi::c_int) {
    let mut ftype: ::core::ffi::c_int = (*lib_array.offset(libNo as isize)).curr_type;
    let mut index: ::core::ffi::c_int =
        (*lib_array.offset(libNo as isize)).curr_index - 1 as ::core::ffi::c_int;
    let mut fname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if ftype == 1 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize))
            .a2_fname
            .offset(index as isize);
    } else if ftype == 2 as ::core::ffi::c_int {
        fname = *(*lib_array.offset(libNo as isize))
            .q2_fname
            .offset(index as isize);
    } else {
        return;
    }
    if strlen(fname) > 3 as size_t
        && strcmp(
            fname
                .offset(strlen(fname) as isize)
                .offset(-(3 as ::core::ffi::c_int as isize)),
            b".gz\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        pclose((*lib_array.offset(libNo as isize)).fp2);
    } else {
        fclose((*lib_array.offset(libNo as isize)).fp2);
    };
}
#[no_mangle]
pub unsafe extern "C" fn read1seqInLib(
    mut src_seq: *mut ::core::ffi::c_char,
    mut src_name: *mut ::core::ffi::c_char,
    mut len_seq: *mut ::core::ffi::c_int,
    mut libNo: *mut ::core::ffi::c_int,
    mut pair: boolean,
    mut asm_ctg: ::core::ffi::c_uchar,
) -> boolean {
    let mut i: ::core::ffi::c_int = *libNo;
    let mut prevLib: ::core::ffi::c_int = i;
    if (*lib_array.offset(i as isize)).fp1.is_null()
        || (*lib_array.offset(i as isize)).curr_type != 1 as ::core::ffi::c_int
            && feof((*lib_array.offset(i as isize)).fp1) != 0
        || (*lib_array.offset(i as isize)).curr_type == 1 as ::core::ffi::c_int
            && feof((*lib_array.offset(i as isize)).fp1) != 0
            && feof((*lib_array.offset(i as isize)).fp2) != 0
    {
        if !(*lib_array.offset(i as isize)).fp1.is_null()
            && feof((*lib_array.offset(i as isize)).fp1) != 0
        {
            closeFp1InLab(i);
            single_map = 0 as ::core::ffi::c_longlong;
            single_count = single_map;
        }
        if !(*lib_array.offset(i as isize)).fp2.is_null()
            && feof((*lib_array.offset(i as isize)).fp2) != 0
        {
            closeFp2InLab(i);
            single_map = 0 as ::core::ffi::c_longlong;
            single_count = single_map;
        }
        *libNo = nextValidIndex(i, pair, asm_ctg);
        i = *libNo;
        if (*lib_array.offset(i as isize)).rd_len_cutoff > 0 as ::core::ffi::c_int {
            maxReadLen = if (*lib_array.offset(i as isize)).rd_len_cutoff < maxReadLen4all {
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
                (*pes.offset(gradsCounter as isize)).rank =
                    (*lib_array.offset(prevLib as isize)).rank;
                (*pes.offset(gradsCounter as isize)).pair_num_cut =
                    (*lib_array.offset(prevLib as isize)).pair_num_cut;
                let fresh3 = gradsCounter;
                gradsCounter = gradsCounter + 1;
                (*pes.offset(fresh3 as isize)).insertS =
                    (*lib_array.offset(prevLib as isize)).avg_ins;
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
            || (*lib_array.offset(i as isize)).curr_type == 4 as ::core::ffi::c_int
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
            if *len_seq > 0 as ::core::ffi::c_int || feof((*lib_array.offset(i as isize)).fp1) == 0
            {
                n_solexa += 1;
                return 1 as boolean;
            } else {
                return read1seqInLib(src_seq, src_name, len_seq, libNo, pair, asm_ctg);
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
            read1seqfq(
                src_seq,
                src_name,
                len_seq,
                (*lib_array.offset(i as isize)).fp1,
            );
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 2 as ::core::ffi::c_int;
            if *len_seq > 0 as ::core::ffi::c_int || feof((*lib_array.offset(i as isize)).fp1) == 0
            {
                n_solexa += 1;
                return 1 as boolean;
            } else {
                return read1seqInLib(src_seq, src_name, len_seq, libNo, pair, asm_ctg);
            }
        } else {
            read1seqfq(
                src_seq,
                src_name,
                len_seq,
                (*lib_array.offset(i as isize)).fp2,
            );
            if (*lib_array.offset(i as isize)).reverse != 0 {
                reverse2k(src_seq, *len_seq);
            }
            (*lib_array.offset(i as isize)).paired = 1 as ::core::ffi::c_int;
            n_solexa += 1;
            return 1 as boolean;
        }
    }
    if (*lib_array.offset(i as isize)).curr_type == 5 as ::core::ffi::c_int {
        read1seqfq(
            src_seq,
            src_name,
            len_seq,
            (*lib_array.offset(i as isize)).fp1,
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
    if *len_seq > 0 as ::core::ffi::c_int || feof((*lib_array.offset(i as isize)).fp1) == 0 {
        n_solexa += 1;
        return 1 as boolean;
    } else {
        return read1seqInLib(src_seq, src_name, len_seq, libNo, pair, asm_ctg);
    };
}
