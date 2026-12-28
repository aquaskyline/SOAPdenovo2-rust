#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![feature(extern_types)]
#![feature(linkage)]
#![feature(raw_ref_op)]

#[macro_use]
extern crate c2rust_bitfields;

pub mod src {
    pub mod attachPEinfo;
    pub mod bundle;
    pub mod check;
    pub mod connect;
    pub mod darray;
    pub mod fib;
    pub mod fibHeap;
    pub mod hashFunction;
    pub mod kmer;
    pub mod lib;
    pub mod loadGraph;
    pub mod localAsm;
    pub mod map;
    pub mod mem_manager;
    pub mod newhash;
    pub mod orderContig;
    pub mod output_scaffold;
    pub mod potential;
    pub mod prepare;
    pub mod prlHashCtg;
    pub mod prlRead2Ctg;
    pub mod prlReadFillGap;
    pub mod read2scaf;
    pub mod readseq1by1;
    pub mod scaffold;
    pub mod searchPath;
    pub mod seq;
    pub mod stack;
} // mod src
