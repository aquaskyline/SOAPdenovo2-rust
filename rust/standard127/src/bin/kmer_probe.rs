use standard127::src::kmer::{reverseComplement, Kmer};
use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_void};
extern "C" { fn gzopen(path: *const c_char, mode: *const c_char) -> *mut c_void; fn gzclose(file: *mut c_void) -> c_int; fn print_kmer_gz(file: *mut *mut c_void, kmer: Kmer, c: c_char); }
#[no_mangle]
static mut overlaplen: i32 = 63;
#[no_mangle]
static mut WORDFILTER: Kmer = Kmer { high1: 0, low1: 0, high2: 0, low2: 0 };
fn main() {
    let input = Kmer { high1: 0, low1: 0, high2: 0x27a21fcec14a31e, low2: 0xffc03a956fe8a00a };
    let output = unsafe { reverseComplement(input, 63) };
    println!("{:x} {:x} {:x} {:x}", output.high1, output.low1, output.high2, output.low2);
    unsafe {
        let path = CString::new("verify-work/kmer127-rust.gz").unwrap();
        let mut file = gzopen(path.as_ptr(), b"w\0".as_ptr() as *const c_char);
        print_kmer_gz(&mut file, input, b'\n' as c_char);
        gzclose(file);
    }
}
