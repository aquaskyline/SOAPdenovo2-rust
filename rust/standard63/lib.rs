#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![feature(core_intrinsics)]
#![feature(extern_types)]
#![feature(raw_ref_op)]
#![feature(thread_local)]

#[macro_use]
extern crate c2rust_bitfields;

pub mod src {
    pub mod arc;
    pub mod attachPEinfo;
    pub mod bubble;
    pub mod check;
    pub mod compactEdge;
    pub mod concatenateEdge;
    pub mod connect;
    pub mod contig;
    pub mod cutTipPreGraph;
    pub mod cutTip_graph;
    pub mod cutTip_graph2;
    pub mod darray;
    pub mod dfib;
    pub mod dfibHeap;
    pub mod fib;
    pub mod fibHeap;
    pub mod hashFunction;
    pub mod iterate;
    pub mod kmer;
    pub mod kmerhash;
    pub mod legacy_bam_compat;
    pub mod lib;
    pub mod linearEdge;
    pub mod loadGraph;
    pub mod loadPath;
    pub mod loadPreGraph;
    pub mod localAsm;
    pub mod map;
    pub mod mem_manager;
    pub mod newhash;
    pub mod node2edge;
    pub mod orderContig;
    pub mod output_contig;
    pub mod output_pregraph;
    pub mod output_scaffold;
    pub mod pregraph;
    pub mod prlHashCtg;
    pub mod prlHashReads;
    pub mod prlRead2Ctg;
    pub mod prlRead2path;
    pub mod prlReadFillGap;
    pub mod read2edge;
    pub mod read2scaf;
    pub mod readInterval;
    pub mod readseq1by1;
    pub mod scaffold;
    pub mod searchPath;
    pub mod seq;
    pub mod splitReps;
    pub mod stack;
    pub mod sparse_pregraph;
} // mod src
