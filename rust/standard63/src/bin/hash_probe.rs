#![allow(dead_code, non_camel_case_types, non_snake_case, non_upper_case_globals, unused_assignments, unused_mut, unused_variables)]
extern crate c2rust_bitfields;
include!("../hashFunction.rs");
fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hardware_crc_matches_native_known_answers() {
        unsafe {
            let values = [
                Kmer { high: 0, low: 0 },
                Kmer { high: 1, low: 0x0123456789abcdef },
                Kmer { high: 0xfedcba9876543210, low: 0xffffffffffffffff },
                Kmer { high: 0x27a21fcec14a31e, low: 0xffc03a956fe8a00a },
            ];
            for (index, value) in values.into_iter().enumerate() {
                let expected = if cfg!(all(target_arch = "x86_64", target_feature = "sse4.2", target_endian = "little")) {
                    [0u32, 0x1b946757, 0x45b18d91, 0x2d6a6aec][index] as ::core::ffi::c_int as ubyte8
                } else {
                    crc32cTable(0, &value as *const Kmer as *const ::core::ffi::c_char, 16) as ubyte8
                };
                assert_eq!(crc32c_hardware_kmer(value), expected, "{:x} {:x}", value.high, value.low);
            }
        }
    }
}
