extern crate standard63;
use standard63::src::kmer::{Kmer, KmerLeftBitMoveBy2, KmerPlus, KmerRightBitMove, reverseComplement};

fn main() {
    let inputs = [
        Kmer { high: 0, low: 0 },
        Kmer { high: 0, low: 1 },
        Kmer { high: 0x0123456789abcdef, low: 0xfedcba9876543210 },
        Kmer { high: 0xffffffffffffffff, low: 0xffffffffffffffff },
    ];
    for overlap in [13, 31, 32, 33, 63, 64] {
        for value in inputs {
            unsafe {
                let rc = reverseComplement(value, overlap);
                let plus = KmerPlus(value, 2);
                let left = KmerLeftBitMoveBy2(value);
                let right = KmerRightBitMove(value, 0);
                println!("{} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x} {:016x}", overlap, value.high, value.low, rc.high, rc.low, plus.high, plus.low, left.high, left.low, right.high, right.low);
            }
        }
    }
}
