pub type __darwin_size_t = usize;
pub type size_t = __darwin_size_t;
pub type uint32_t = u32;
pub type ubyte8 = ::core::ffi::c_ulonglong;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kmer {
    pub high: ::core::ffi::c_ulonglong,
    pub low: ::core::ffi::c_ulonglong,
}
pub type Kmer = kmer;
pub type CRC32CFunctionPtr = Option<
    unsafe extern "C" fn(uint32_t, *const ::core::ffi::c_char, size_t) -> ::core::ffi::c_int,
>;
static mut crc_table: [::core::ffi::c_int; 256] = [
    0 as ::core::ffi::c_int,
    0x77073096 as ::core::ffi::c_int,
    0xee0e612c as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x990951ba as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x76dc419 as ::core::ffi::c_int,
    0x706af48f as ::core::ffi::c_int,
    0xe963a535 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x9e6495a3 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xedb8832 as ::core::ffi::c_int,
    0x79dcb8a4 as ::core::ffi::c_int,
    0xe0d5e91e as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x97d2d988 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x9b64c2b as ::core::ffi::c_int,
    0x7eb17cbd as ::core::ffi::c_int,
    0xe7b82d07 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x90bf1d91 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x1db71064 as ::core::ffi::c_int,
    0x6ab020f2 as ::core::ffi::c_int,
    0xf3b97148 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x84be41de as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x1adad47d as ::core::ffi::c_int,
    0x6ddde4eb as ::core::ffi::c_int,
    0xf4d4b551 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x83d385c7 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x136c9856 as ::core::ffi::c_int,
    0x646ba8c0 as ::core::ffi::c_int,
    0xfd62f97a as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x8a65c9ec as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x14015c4f as ::core::ffi::c_int,
    0x63066cd9 as ::core::ffi::c_int,
    0xfa0f3d63 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x8d080df5 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x3b6e20c8 as ::core::ffi::c_int,
    0x4c69105e as ::core::ffi::c_int,
    0xd56041e4 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xa2677172 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x3c03e4d1 as ::core::ffi::c_int,
    0x4b04d447 as ::core::ffi::c_int,
    0xd20d85fd as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xa50ab56b as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x35b5a8fa as ::core::ffi::c_int,
    0x42b2986c as ::core::ffi::c_int,
    0xdbbbc9d6 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xacbcf940 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x32d86ce3 as ::core::ffi::c_int,
    0x45df5c75 as ::core::ffi::c_int,
    0xdcd60dcf as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xabd13d59 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x26d930ac as ::core::ffi::c_int,
    0x51de003a as ::core::ffi::c_int,
    0xc8d75180 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xbfd06116 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x21b4f4b5 as ::core::ffi::c_int,
    0x56b3c423 as ::core::ffi::c_int,
    0xcfba9599 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xb8bda50f as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x2802b89e as ::core::ffi::c_int,
    0x5f058808 as ::core::ffi::c_int,
    0xc60cd9b2 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xb10be924 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x2f6f7c87 as ::core::ffi::c_int,
    0x58684c11 as ::core::ffi::c_int,
    0xc1611dab as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xb6662d3d as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x76dc4190 as ::core::ffi::c_int,
    0x1db7106 as ::core::ffi::c_int,
    0x98d220bc as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xefd5102a as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x71b18589 as ::core::ffi::c_int,
    0x6b6b51f as ::core::ffi::c_int,
    0x9fbfe4a5 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xe8b8d433 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x7807c9a2 as ::core::ffi::c_int,
    0xf00f934 as ::core::ffi::c_int,
    0x9609a88e as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xe10e9818 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x7f6a0dbb as ::core::ffi::c_int,
    0x86d3d2d as ::core::ffi::c_int,
    0x91646c97 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xe6635c01 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x6b6b51f4 as ::core::ffi::c_int,
    0x1c6c6162 as ::core::ffi::c_int,
    0x856530d8 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xf262004e as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x6c0695ed as ::core::ffi::c_int,
    0x1b01a57b as ::core::ffi::c_int,
    0x8208f4c1 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xf50fc457 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x65b0d9c6 as ::core::ffi::c_int,
    0x12b7e950 as ::core::ffi::c_int,
    0x8bbeb8ea as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xfcb9887c as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x62dd1ddf as ::core::ffi::c_int,
    0x15da2d49 as ::core::ffi::c_int,
    0x8cd37cf3 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xfbd44c65 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x4db26158 as ::core::ffi::c_int,
    0x3ab551ce as ::core::ffi::c_int,
    0xa3bc0074 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xd4bb30e2 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x4adfa541 as ::core::ffi::c_int,
    0x3dd895d7 as ::core::ffi::c_int,
    0xa4d1c46d as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xd3d6f4fb as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x4369e96a as ::core::ffi::c_int,
    0x346ed9fc as ::core::ffi::c_int,
    0xad678846 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xda60b8d0 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x44042d73 as ::core::ffi::c_int,
    0x33031de5 as ::core::ffi::c_int,
    0xaa0a4c5f as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xdd0d7cc9 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x5005713c as ::core::ffi::c_int,
    0x270241aa as ::core::ffi::c_int,
    0xbe0b1010 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xc90c2086 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x5768b525 as ::core::ffi::c_int,
    0x206f85b3 as ::core::ffi::c_int,
    0xb966d409 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xce61e49f as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x5edef90e as ::core::ffi::c_int,
    0x29d9c998 as ::core::ffi::c_int,
    0xb0d09822 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xc7d7a8b4 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x59b33d17 as ::core::ffi::c_int,
    0x2eb40d81 as ::core::ffi::c_int,
    0xb7bd5c3b as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xc0ba6cad as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xedb88320 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x9abfb3b6 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x3b6e20c as ::core::ffi::c_int,
    0x74b1d29a as ::core::ffi::c_int,
    0xead54739 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x9dd277af as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x4db2615 as ::core::ffi::c_int,
    0x73dc1683 as ::core::ffi::c_int,
    0xe3630b12 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x94643b84 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xd6d6a3e as ::core::ffi::c_int,
    0x7a6a5aa8 as ::core::ffi::c_int,
    0xe40ecf0b as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x9309ff9d as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xa00ae27 as ::core::ffi::c_int,
    0x7d079eb1 as ::core::ffi::c_int,
    0xf00f9344 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x8708a3d2 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x1e01f268 as ::core::ffi::c_int,
    0x6906c2fe as ::core::ffi::c_int,
    0xf762575d as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x806567cb as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x196c3671 as ::core::ffi::c_int,
    0x6e6b06e7 as ::core::ffi::c_int,
    0xfed41b76 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x89d32be0 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x10da7a5a as ::core::ffi::c_int,
    0x67dd4acc as ::core::ffi::c_int,
    0xf9b9df6f as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x8ebeeff9 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x17b7be43 as ::core::ffi::c_int,
    0x60b08ed5 as ::core::ffi::c_int,
    0xd6d6a3e8 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xa1d1937e as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x38d8c2c4 as ::core::ffi::c_int,
    0x4fdff252 as ::core::ffi::c_int,
    0xd1bb67f1 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xa6bc5767 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x3fb506dd as ::core::ffi::c_int,
    0x48b2364b as ::core::ffi::c_int,
    0xd80d2bda as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xaf0a1b4c as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x36034af6 as ::core::ffi::c_int,
    0x41047a60 as ::core::ffi::c_int,
    0xdf60efc3 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xa867df55 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x316e8eef as ::core::ffi::c_int,
    0x4669be79 as ::core::ffi::c_int,
    0xcb61b38c as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xbc66831a as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x256fd2a0 as ::core::ffi::c_int,
    0x5268e236 as ::core::ffi::c_int,
    0xcc0c7795 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xbb0b4703 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x220216b9 as ::core::ffi::c_int,
    0x5505262f as ::core::ffi::c_int,
    0xc5ba3bbe as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xb2bd0b28 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x2bb45a92 as ::core::ffi::c_int,
    0x5cb36a04 as ::core::ffi::c_int,
    0xc2d7ffa7 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xb5d0cf31 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x2cd99e8b as ::core::ffi::c_int,
    0x5bdeae1d as ::core::ffi::c_int,
    0x9b64c2b0 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xec63f226 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x756aa39c as ::core::ffi::c_int,
    0x26d930a as ::core::ffi::c_int,
    0x9c0906a9 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xeb0e363f as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x72076785 as ::core::ffi::c_int,
    0x5005713 as ::core::ffi::c_int,
    0x95bf4a82 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xe2b87a14 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x7bb12bae as ::core::ffi::c_int,
    0xcb61b38 as ::core::ffi::c_int,
    0x92d28e9b as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xe5d5be0d as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x7cdcefb7 as ::core::ffi::c_int,
    0xbdbdf21 as ::core::ffi::c_int,
    0x86d3d2d4 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xf1d4e242 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x68ddb3f8 as ::core::ffi::c_int,
    0x1fda836e as ::core::ffi::c_int,
    0x81be16cd as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xf6b9265b as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x6fb077e1 as ::core::ffi::c_int,
    0x18b74777 as ::core::ffi::c_int,
    0x88085ae6 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xff0f6a70 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x66063bca as ::core::ffi::c_int,
    0x11010b5c as ::core::ffi::c_int,
    0x8f659eff as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xf862ae69 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x616bffd3 as ::core::ffi::c_int,
    0x166ccf45 as ::core::ffi::c_int,
    0xa00ae278 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xd70dd2ee as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x4e048354 as ::core::ffi::c_int,
    0x3903b3c2 as ::core::ffi::c_int,
    0xa7672661 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xd06016f7 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x4969474d as ::core::ffi::c_int,
    0x3e6e77db as ::core::ffi::c_int,
    0xaed16a4a as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xd9d65adc as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x40df0b66 as ::core::ffi::c_int,
    0x37d83bf0 as ::core::ffi::c_int,
    0xa9bcae53 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xdebb9ec5 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x47b2cf7f as ::core::ffi::c_int,
    0x30b5ffe9 as ::core::ffi::c_int,
    0xbdbdf21c as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xcabac28a as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x53b39330 as ::core::ffi::c_int,
    0x24b4a3a6 as ::core::ffi::c_int,
    0xbad03605 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xcdd70693 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x54de5729 as ::core::ffi::c_int,
    0x23d967bf as ::core::ffi::c_int,
    0xb3667a2e as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xc4614ab8 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x5d681b02 as ::core::ffi::c_int,
    0x2a6f2b94 as ::core::ffi::c_int,
    0xb40bbe37 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0xc30c8ea1 as ::core::ffi::c_uint as ::core::ffi::c_int,
    0x5a05df1b as ::core::ffi::c_int,
    0x2d02ef8d as ::core::ffi::c_int,
];
static mut crc32: CRC32CFunctionPtr = None;
unsafe extern "C" fn cpuid(mut functionInput: uint32_t) -> uint32_t {
    let mut eax: uint32_t = 0;
    let mut ebx: uint32_t = 0;
    let mut ecx: uint32_t = 0;
    let mut edx: uint32_t = 0;
    ecx = 0 as uint32_t;
    return ecx;
}
#[inline]
unsafe extern "C" fn crc32cTable(
    mut crc: uint32_t,
    mut buf: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    loop {
        let fresh0 = len;
        len = len.wrapping_sub(1);
        if !(fresh0 != 0) {
            break;
        }
        let fresh1 = buf;
        buf = buf.offset(1);
        crc = crc_table[((crc as ::core::ffi::c_int ^ *fresh1 as ::core::ffi::c_int)
            & 0xff as ::core::ffi::c_int) as usize] as uint32_t
            ^ crc >> 8 as ::core::ffi::c_int;
    }
    return (crc ^ 0xffffffff as uint32_t) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn detectBestCRC32C() -> CRC32CFunctionPtr {
    static mut SSE42_BIT: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
    let mut ecx: uint32_t = cpuid(1 as uint32_t);
    let mut hasSSE42: bool = ecx & ((1 as ::core::ffi::c_int) << SSE42_BIT) as uint32_t != 0;
    if hasSSE42 {
        return Some(
            crc32cTable
                as unsafe extern "C" fn(
                    uint32_t,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ::core::ffi::c_int,
        );
    } else {
        return Some(
            crc32cTable
                as unsafe extern "C" fn(
                    uint32_t,
                    *const ::core::ffi::c_char,
                    size_t,
                ) -> ::core::ffi::c_int,
        );
    };
}
#[inline(always)]
pub unsafe fn crc32c_hardware_kmer(kmer: Kmer) -> ubyte8 {
    #[cfg(all(target_arch = "aarch64", target_feature = "crc", target_endian = "little"))]
    {
        let mut crc = 0u32;
        core::arch::asm!(
            "crc32x {crc:w}, {crc:w}, {word}",
            crc = inout(reg) crc,
            word = in(reg) kmer.high,
        );
        core::arch::asm!(
            "crc32x {crc:w}, {crc:w}, {word}",
            crc = inout(reg) crc,
            word = in(reg) kmer.low,
        );
        return ((crc ^ 0xffffffff) as ::core::ffi::c_int) as ubyte8;
    }
    #[cfg(all(target_arch = "x86_64", target_feature = "sse4.2", target_endian = "little"))]
    {
        let crc = core::arch::x86_64::_mm_crc32_u64(0, kmer.high);
        let crc = core::arch::x86_64::_mm_crc32_u64(crc, kmer.low);
        return ((crc as u32) as ::core::ffi::c_int) as ubyte8;
    }
    #[cfg(not(any(
        all(target_arch = "aarch64", target_feature = "crc", target_endian = "little"),
        all(target_arch = "x86_64", target_feature = "sse4.2", target_endian = "little")
    )))]
    {
        let mut value = kmer;
        return crc32cTable(0, &raw mut value as *mut ::core::ffi::c_char, ::core::mem::size_of::<Kmer>() as size_t) as ubyte8;
    }
}
#[no_mangle]
pub unsafe extern "C" fn hash_kmer(kmer: Kmer) -> ubyte8 {
    crc32c_hardware_kmer(kmer)
}
#[no_mangle]
pub unsafe extern "C" fn crc32c_Init() {
    crc32 = detectBestCRC32C();
}
