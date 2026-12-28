extern "C" {
    pub type dfibheap;
    fn dfh_makekeyheap() -> *mut DFibHeap;
    fn dfh_insertkey(_: *mut DFibHeap, _: Time, _: ::core::ffi::c_uint) -> *mut DFibHeapNode;
    fn dfh_replacekey(_: *mut DFibHeap, _: *mut DFibHeapNode, _: Time) -> Time;
    fn dfh_extractmin(_: *mut DFibHeap) -> ::core::ffi::c_uint;
    fn dfh_replacedata(_: *mut DFibHeapNode, _: ::core::ffi::c_uint) -> ::core::ffi::c_uint;
    fn dfh_delete(_: *mut DFibHeap, _: *mut DFibHeapNode) -> ::core::ffi::c_uint;
    fn dfh_deleteheap(_: *mut DFibHeap);
    fn dfibheap_getSize(_: *mut DFibHeap) -> IDnum;
    fn dfibheap_el_getKey(_: *mut DFibHeapNode) -> Time;
}
pub type boolean = ::core::ffi::c_char;
pub type IDnum = ::core::ffi::c_longlong;
pub type Time = ::core::ffi::c_double;
pub type DFibHeap = dfibheap;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dfibheap_el {
    pub dfhe_degree: ::core::ffi::c_int,
    pub dfhe_mark: boolean,
    pub dfhe_p: *mut DFibHeapNode,
    pub dfhe_child: *mut DFibHeapNode,
    pub dfhe_left: *mut DFibHeapNode,
    pub dfhe_right: *mut DFibHeapNode,
    pub dfhe_key: Time,
    pub dfhe_data: ::core::ffi::c_uint,
}
pub type DFibHeapNode = dfibheap_el;
#[no_mangle]
pub unsafe extern "C" fn getDFibHeapSize(mut heap: *mut DFibHeap) -> IDnum {
    return dfibheap_getSize(heap);
}
#[no_mangle]
pub unsafe extern "C" fn newDFibHeap() -> *mut DFibHeap {
    return dfh_makekeyheap();
}
#[no_mangle]
pub unsafe extern "C" fn insertNodeIntoDHeap(
    mut heap: *mut DFibHeap,
    mut key: Time,
    mut node: ::core::ffi::c_uint,
) -> *mut DFibHeapNode {
    let mut res: *mut DFibHeapNode = ::core::ptr::null_mut::<DFibHeapNode>();
    res = dfh_insertkey(heap, key, node);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn replaceKeyInDHeap(
    mut heap: *mut DFibHeap,
    mut node: *mut DFibHeapNode,
    mut newKey: Time,
) -> Time {
    let mut res: Time = 0.;
    res = dfh_replacekey(heap, node, newKey);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn removeNextNodeFromDHeap(mut heap: *mut DFibHeap) -> ::core::ffi::c_uint {
    let mut node: ::core::ffi::c_uint = 0;
    node = dfh_extractmin(heap);
    return node;
}
#[no_mangle]
pub unsafe extern "C" fn destroyDHeap(mut heap: *mut DFibHeap) {
    dfh_deleteheap(heap);
}
#[no_mangle]
pub unsafe extern "C" fn replaceValueInDHeap(
    mut node: *mut DFibHeapNode,
    mut newValue: ::core::ffi::c_uint,
) {
    dfh_replacedata(node, newValue);
}
#[no_mangle]
pub unsafe extern "C" fn destroyNodeInDHeap(mut node: *mut DFibHeapNode, mut heap: *mut DFibHeap) {
    dfh_delete(heap, node);
}
#[no_mangle]
pub unsafe extern "C" fn getKey(mut node: *mut DFibHeapNode) -> Time {
    return dfibheap_el_getKey(node);
}
