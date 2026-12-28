extern "C" {
    fn printf(_: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn free(_: *mut ::core::ffi::c_void);
    fn time(_: *mut time_t) -> time_t;
    fn destroyConnectMem();
    fn loadUpdatedEdges(graphfile_0: *mut ::core::ffi::c_char);
    fn scaffolding(cut_len: ::core::ffi::c_uint, outfile: *mut ::core::ffi::c_char);
    fn loadPEgrads(infile: *mut ::core::ffi::c_char);
    fn freeContig_array();
    fn deleteCntLookupTable();
    fn free_pe_mem();
    fn Links2Scaf(infile: *mut ::core::ffi::c_char);
    fn PE2Links(infile: *mut ::core::ffi::c_char);
    fn prlReadsCloseGap(graphfile_0: *mut ::core::ffi::c_char);
    static mut index_array: *mut ::core::ffi::c_uint;
    static mut graphfile: *mut ::core::ffi::c_char;
}
pub type __darwin_time_t = ::core::ffi::c_long;
pub type time_t = __darwin_time_t;
pub type boolean = ::core::ffi::c_char;
static mut SCAFF: boolean = 0;
#[no_mangle]
pub unsafe extern "C" fn call_scaffold() -> ::core::ffi::c_int {
    let mut start_t: time_t = 0;
    let mut stop_t: time_t = 0;
    let mut time_bef: time_t = 0;
    let mut time_aft: time_t = 0;
    time(&raw mut start_t);
    loadPEgrads(graphfile);
    time(&raw mut time_bef);
    loadUpdatedEdges(graphfile);
    time(&raw mut time_aft);
    if SCAFF == 0 {
        time(&raw mut time_bef);
        PE2Links(graphfile);
        time(&raw mut time_aft);
        time(&raw mut time_bef);
        Links2Scaf(graphfile);
        time(&raw mut time_aft);
        scaffolding(100 as ::core::ffi::c_uint, graphfile);
    }
    prlReadsCloseGap(graphfile);
    free_pe_mem();
    if !index_array.is_null() {
        free(index_array as *mut ::core::ffi::c_void);
    }
    freeContig_array();
    destroyConnectMem();
    deleteCntLookupTable();
    time(&raw mut stop_t);
    printf(
        b"[%s]total time on scaffolding : %d minute(s).\n\0" as *const u8
            as *const ::core::ffi::c_char,
        b"call_scaffold\0" as *const u8 as *const ::core::ffi::c_char,
        (stop_t - start_t) as ::core::ffi::c_int / 60 as ::core::ffi::c_int,
    );
    return 0 as ::core::ffi::c_int;
}
