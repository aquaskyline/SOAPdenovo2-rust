extern crate standard63;
use standard63::src::fibHeap::{destroyHeap, insertNodeIntoHeap, newFibHeap, removeNextNodeFromHeap};

fn main() {
    let keys = [0, 206, 646, 0, 596, 1004, 0, 330, 338, 0, 495, 6658, 31, 232, 1282, 51, 162, 247, 2030];
    for _ in 0..2 {
        let heap = unsafe { newFibHeap() };
        for (index, key) in keys.iter().enumerate() {
            unsafe { insertNodeIntoHeap(heap, *key, (index + 1) as u32) };
        }
        loop {
            let value = unsafe { removeNextNodeFromHeap(heap) };
            if value == 0 {
                break;
            }
            println!("{}", value);
        }
        unsafe { destroyHeap(heap) };
    }
}
