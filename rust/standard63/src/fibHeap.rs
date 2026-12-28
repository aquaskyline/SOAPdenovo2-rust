extern "C" {
    pub type fibheap;
    pub type fibheap_el;
    fn fh_isempty(_: *mut FibHeap) -> boolean;
    fn fh_makekeyheap() -> *mut FibHeap;
    fn fh_insertkey(_: *mut FibHeap, _: Coordinate, _: ::core::ffi::c_uint) -> *mut FibHeapNode;
    fn fh_minkey(_: *mut FibHeap) -> Coordinate;
    fn fh_replacekey(_: *mut FibHeap, _: *mut FibHeapNode, _: Coordinate) -> Coordinate;
    fn fh_extractmin(_: *mut FibHeap) -> ::core::ffi::c_uint;
    fn fh_replacedata(_: *mut FibHeapNode, _: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn fh_delete(_: *mut FibHeap, _: *mut FibHeapNode) -> ::core::ffi::c_uint;
    fn fh_deleteheap(_: *mut FibHeap);
}
pub type boolean = ::core::ffi::c_char;
pub type Coordinate = ::core::ffi::c_longlong;
pub type FibHeap = fibheap;
pub type FibHeapNode = fibheap_el;
#[no_mangle]
pub unsafe extern "C" fn newFibHeap() -> *mut FibHeap {
    return fh_makekeyheap();
}
#[no_mangle]
pub unsafe extern "C" fn insertNodeIntoHeap(
    mut heap: *mut FibHeap,
    mut key: Coordinate,
    mut node: ::core::ffi::c_uint,
) -> *mut FibHeapNode {
    return fh_insertkey(heap, key, node);
}
#[no_mangle]
pub unsafe extern "C" fn minKeyOfHeap(mut heap: *mut FibHeap) -> Coordinate {
    return fh_minkey(heap);
}
#[no_mangle]
pub unsafe extern "C" fn replaceKeyInHeap(
    mut heap: *mut FibHeap,
    mut node: *mut FibHeapNode,
    mut newKey: Coordinate,
) -> Coordinate {
    return fh_replacekey(heap, node, newKey);
}
#[no_mangle]
pub unsafe extern "C" fn removeNextNodeFromHeap(mut heap: *mut FibHeap) -> ::core::ffi::c_uint {
    return fh_extractmin(heap);
}
#[no_mangle]
pub unsafe extern "C" fn IsHeapEmpty(mut heap: *mut FibHeap) -> boolean {
    return fh_isempty(heap);
}
#[no_mangle]
pub unsafe extern "C" fn destroyHeap(mut heap: *mut FibHeap) {
    fh_deleteheap(heap);
}
#[no_mangle]
pub unsafe extern "C" fn replaceValueInHeap(
    mut node: *mut FibHeapNode,
    mut newValue: ::core::ffi::c_uint,
) {
    fh_replacedata(node, newValue);
}
#[no_mangle]
pub unsafe extern "C" fn destroyNodeInHeap(mut node: *mut FibHeapNode, mut heap: *mut FibHeap) {
    fh_delete(heap, node);
}
