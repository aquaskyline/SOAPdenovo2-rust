use std::collections::{BTreeMap, HashMap};
use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::raw::{c_char, c_int, c_void};
use std::path::Path;

#[cfg(feature = "mer127")]
const WORDS: usize = 4;
#[cfg(not(feature = "mer127"))]
const WORDS: usize = 2;
type Kmer = [u64; WORDS];

#[derive(Clone, Debug)]
struct Link { seq: u64, cov: u8, len: u8, used: bool }
#[derive(Clone, Debug, Default)]
struct Node { kmer: Kmer, cov: u16, left: Vec<Link>, right: Vec<Link>, used: bool, linear: bool, deleted: bool, single: bool, in_edge: u8, twin: u8 }
#[derive(Default)]
struct Graph { buckets: Vec<Vec<usize>>, nodes: Vec<Node>, index: HashMap<Kmer, usize> }
#[derive(Clone)]
struct SparseEdge { from: Kmer, to: Kmer, seq: String, cvg: u16, bal: bool }
#[derive(Clone, Default)]
struct Starter { kmer: Kmer, id: u32, len: usize }
#[derive(Default)]
struct Vertex { left: Vec<Starter>, right: Vec<Starter> }
struct Options { config: String, output: String, k: usize, gap: usize, genome: u64, node_th: u16, edge_th: u8, solve: bool, mode: i32, threads: usize }

fn right_shift(a: &mut Kmer, bits: usize) {
    if bits == 0 { return; }
    let old = *a;
    for i in (0..WORDS).rev() {
        let jump = bits / 64;
        let off = bits % 64;
        a[i] = if i >= jump { old[i - jump] >> off } else { 0 };
        if off != 0 && i > jump { a[i] |= old[i - jump - 1] << (64 - off); }
    }
}
fn left_shift(a: &mut Kmer, bits: usize) {
    if bits == 0 { return; }
    let old = *a;
    for i in 0..WORDS {
        let src = i + bits / 64;
        let off = bits % 64;
        a[i] = if src < WORDS { old[src] << off } else { 0 };
        if off != 0 && src + 1 < WORDS { a[i] |= old[src + 1] >> (64 - off); }
    }
}
fn filter(n: usize) -> Kmer {
    let mut a = [0; WORDS];
    for i in 0..n { let bit = 2 * (WORDS * 32 - n + i); a[bit / 64] |= 3u64 << (bit % 64); }
    a
}
fn encode(seq: &[u8]) -> Kmer {
    let mut a = [0; WORDS];
    for b in seq {
        left_shift(&mut a, 2);
        a[WORDS - 1] |= match b { b'A' | b'a' | b'0' => 0, b'C' | b'c' | b'1' => 1, b'T' | b't' | b'3' => 3, _ => 2 };
    }
    a
}
fn decode(kmer: &Kmer, n: usize) -> String {
    (0..n).map(|i| {
        let bit = 2 * (n - 1 - i);
        b"ACGT"[((kmer[WORDS - 1 - bit / 64] >> (bit % 64)) & 3) as usize] as char
    }).collect()
}
fn reverse_seq(seq: &[u8]) -> Vec<u8> {
    seq.iter().rev().map(|b| match b { b'A' | b'a' => b'T', b'C' | b'c' => b'G', b'T' | b't' => b'A', _ => b'C' }).collect()
}
fn reverse64(x: u64, n: usize) -> u64 {
    let mut out = 0;
    for i in 0..n { out |= (3 - ((x >> (2 * i)) & 3)) << (2 * (n - 1 - i)); }
    out
}
fn reverse_kmer(kmer: &Kmer, n: usize) -> Kmer {
    let mut out = [0; WORDS];
    for i in 0..n {
        let source = 2 * i;
        let base = (kmer[WORDS - 1 - source / 64] >> (source % 64)) & 3;
        let target = 2 * (n - 1 - i);
        out[WORDS - 1 - target / 64] |= (3 - base) << (target % 64);
    }
    out
}
fn canonical(kmer: &Kmer, n: usize) -> (Kmer, bool) {
    let rc = reverse_kmer(kmer, n);
    if *kmer > rc { (rc, true) } else { (*kmer, false) }
}
fn murmur(key: &Kmer) -> u64 {
    let m = 0xc6a4a7935bd1e995u64;
    let mut h = ((WORDS * 8) as u64).wrapping_mul(m);
    for word in key {
        let mut k = word.wrapping_mul(m); k ^= k >> 47; k = k.wrapping_mul(m);
        h ^= k; h = h.wrapping_mul(m);
    }
    h ^= h >> 47; h = h.wrapping_mul(m); h ^= h >> 47; h
}
fn bucket(graph: &Graph, kmer: &Kmer) -> usize { (murmur(kmer) % graph.buckets.len() as u64) as usize }
fn neighbor(graph: &Graph, node: usize, link: &Link, left: bool, k: usize) -> Option<(usize, bool)> {
    let n = link.len as usize + 1;
    let current = decode(&graph.nodes[node].kmer, k);
    let mut packed = [0; WORDS]; packed[WORDS - 1] = link.seq;
    let connection = decode(&packed, n);
    let oriented = if left { format!("{}{}", connection, &current[..k - n]) } else { format!("{}{}", &current[n..], connection) };
    let target = encode(oriented.as_bytes());
    let (canonical, flipped) = canonical(&target, k);
    graph.index.get(&canonical).copied().map(|id| (id, !flipped))
}
fn add_link(links: &mut Vec<Link>, seq: u64, len: usize) {
    if let Some(link) = links.iter_mut().find(|x| x.seq == seq && x.len as usize + 1 == len) {
        if link.cov < 0x7f { link.cov += 1; }
    } else { links.push(Link { seq, cov: 1, len: (len - 1) as u8, used: false }); }
}
fn filter_n(read: &str) -> Option<String> {
    let seq = read.trim_end_matches(['\n', '\r']);
    if seq.is_empty() { return None; }
    let bytes = seq.as_bytes();
    let size = bytes.len();
    let mut nn = size;
    let mut isn = None;
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'-' || *b == b'N' {
            if i <= size / 2 { isn = Some(i); } else { nn = i - 1; break; }
        }
    }
    if nn == size && isn.is_none() { return Some(seq.to_string()); }
    let start = isn.map_or(0, |x| x + 1);
    if nn < start || nn - start + 1 <= size / 2 { None }
    else { Some(seq[start..=nn].to_string()) }
}
fn packed_read(read: &str) -> Vec<u64> {
    let mut out = Vec::new();
    let first = match read.len() % 32 { 0 => 32, n => n };
    for chunk in read.as_bytes().chunks(first).next().into_iter().chain(read.as_bytes()[first..].chunks(32)) {
        let mut word = 0;
        for b in chunk { word = (word << 2) | match b { b'A' | b'a' | b'0' => 0, b'C' | b'c' | b'1' => 1, b'G' | b'g' | b'2' => 2, b'T' | b't' | b'3' => 3, _ => return out }; }
        out.push(word);
    }
    out
}
fn sub_array(input: &[u64], input_len: usize, begin: usize, size: usize) -> Kmer {
    let mut out = [0; WORDS];
    if input_len < size { return out; }
    let rem = input_len % 32;
    let out_size = size / 32 + usize::from(size % 32 != 0);
    let rem2 = (32 - rem + begin) % 32;
    let mut block_begin = (32 - rem + begin) / 32;
    if rem == 0 { block_begin -= 1; }
    let mut rem3 = (32 - rem + begin + size) % 32;
    let mut block_end = (32 - rem + begin + size) / 32;
    if rem3 != 0 { rem3 = 32 - rem3; } else { block_end -= 1; }
    if rem == 0 { block_end -= 1; }
    let count = block_end - block_begin + 1;
    let mut temp = [0u64; 10];
    temp[..count].copy_from_slice(&input[block_begin..=block_end]);
    for i in 0..count { temp[i] = if rem2 == 0 { temp[i] } else { (temp[i] << (2 * rem2)) | if i + 1 < count { temp[i + 1] >> (64 - 2 * rem2) } else { 0 } }; }
    let shift = (rem2 + rem3) % 32 * 2;
    for i in (0..out_size).rev() { temp[i] = if shift == 0 { temp[i] } else { (temp[i] >> shift) | if i > 0 { temp[i - 1] << (64 - shift) } else { 0 } }; }
    out[..out_size].copy_from_slice(&temp[..out_size]);
    out
}
fn extracted(read: &str, packed: &[u64], pos: usize, k: usize) -> Kmer {
    let mut out = sub_array(packed, read.len(), pos, k);
    if WORDS == 2 && k <= 31 { out[1] = out[0]; out[0] = 0; }
    if WORDS == 4 {
        if k <= 31 { out[3] = out[0]; out[0] = 0; }
        else if k <= 63 { out[3] = out[1]; out[2] = out[0]; out[1] = 0; out[0] = 0; }
        else if k <= 95 { out[3] = out[2]; out[2] = out[1]; out[1] = out[0]; out[0] = 0; }
    }
    out
}
struct ReadWork { packed: Vec<u64>, oriented: Vec<(Kmer, bool)> }
fn prepare_read(read: &str, k: usize) -> ReadWork {
    let packed = packed_read(read);
    let raw: Vec<Kmer> = (0..=read.len() - k).map(|i| extracted(read, &packed, i, k)).collect();
    let oriented = raw.iter().map(|x| canonical(x, k)).collect();
    ReadWork { packed, oriented }
}
fn prepare_batch(reads: &[String], k: usize, threads: usize) -> Vec<ReadWork> {
    if threads <= 1 { return reads.iter().map(|read| prepare_read(read, k)).collect(); }
    std::thread::scope(|scope| {
        let size = reads.len().div_ceil(threads);
        let handles: Vec<_> = reads.chunks(size).map(|part| scope.spawn(move || part.iter().map(|read| prepare_read(read, k)).collect::<Vec<_>>())).collect();
        handles.into_iter().flat_map(|handle| handle.join().unwrap()).collect()
    })
}
fn process_reads_threaded(graph: &mut Graph, reads: &[String], k: usize, gap: usize, round: usize, threads: usize) -> (usize, usize) {
    let mut allocated = 0;
    let mut connections = 0;
    for batch in reads.chunks(1024) {
        let works = prepare_batch(batch, k, threads);
        for (read, work) in batch.iter().zip(works) {
        if read.len() < k || gap >= read.len() - k + 1 { continue; }
        let packed = work.packed;
        let oriented = work.oriented;
        if round == 1 {
            let mut found: Vec<bool> = oriented.iter().map(|(x, _)| graph.index.contains_key(x)).collect();
            let mut g = 0;
            for i in 0..gap { if found[i] { g = i; break; } }
            let mut j = g;
            while j < oriented.len() {
                let mut h = gap;
                for d in 0..gap {
                    if j + d >= oriented.len() - 1 { h = d + 1; break; }
                    if d > 0 && found[j + d] { h = d; break; }
                }
                let kmer = oriented[j].0;
                if !graph.index.contains_key(&kmer) {
                    let id = graph.nodes.len();
                    graph.nodes.push(Node { kmer, ..Node::default() });
                    graph.index.insert(kmer, id);
                    found[j] = true;
                    let b = bucket(graph, &kmer);
                    graph.buckets[b].push(id);
                    allocated += 1;
                }
                j += h;
            }
        } else {
            let found: Vec<Option<usize>> = oriented.iter().map(|(x, _)| graph.index.get(x).copied()).collect();
            let mut last = None;
            for (i, current) in found.iter().enumerate() {
                let Some(cur) = *current else { continue; };
                let cov = &mut graph.nodes[cur].cov; *cov = cov.saturating_add(1);
                if let Some(prev) = last {
                    let h = i - prev;
                    let left_seq = sub_array(&packed, read.len(), prev, h)[0];
                    let right_start = prev + k;
                    let right_seq = sub_array(&packed, read.len(), right_start, h)[0];
                    if !oriented[i].1 { add_link(&mut graph.nodes[cur].left, left_seq, h); }
                    else { add_link(&mut graph.nodes[cur].right, reverse64(left_seq, h), h); }
                    let previous = found[prev].unwrap();
                    if oriented[prev].1 { add_link(&mut graph.nodes[previous].left, reverse64(right_seq, h), h); }
                    else { add_link(&mut graph.nodes[previous].right, right_seq, h); }
                    connections += 2;
                }
                last = Some(i);
            }
        }
        }
    }
    (allocated, connections)
}
fn remove_weak(graph: &mut Graph, k: usize, node_th: u16, edge_th: u8) {
    for node in &mut graph.nodes {
        if node.cov <= node_th { node.deleted = true; }
    }
    let ids: Vec<usize> = (0..graph.nodes.len()).collect();
    for id in ids {
        for left in [false, true] {
            let links = if left { &graph.nodes[id].left } else { &graph.nodes[id].right };
            let keep: Vec<bool> = links.iter().map(|link| {
                if graph.nodes[id].deleted || link.cov <= edge_th { return false; }
                neighbor(graph, id, link, left, k).is_some_and(|(n, _)| !graph.nodes[n].deleted)
            }).collect();
            let mut iter = keep.into_iter();
            if left { graph.nodes[id].left.retain(|_| iter.next().unwrap()); }
            else { graph.nodes[id].right.retain(|_| iter.next().unwrap()); }
        }
    }
    for bucket in &mut graph.buckets { bucket.retain(|id| !graph.nodes[*id].deleted); }
}
fn mask_linear(graph: &mut Graph) {
    for node in &mut graph.nodes { node.linear = node.left.len() == 1 && node.right.len() == 1; }
}
fn remove_link(node: &mut Node, target: &Link, left: bool) {
    let links = if left { &mut node.left } else { &mut node.right };
    if let Some(i) = links.iter().position(|x| x.seq == target.seq && x.len == target.len) { links.remove(i); }
}
fn clip_tip(graph: &mut Graph, start: usize, k: usize, cutoff: usize) -> bool {
    if graph.nodes[start].linear || graph.nodes[start].deleted { return false; }
    let (ni, no) = (graph.nodes[start].left.len(), graph.nodes[start].right.len());
    let mut left = match (ni, no) { (0, 1) => false, (1, 0) => true, _ => return false };
    let mut edge = if left { graph.nodes[start].left[0].clone() } else { graph.nodes[start].right[0].clone() };
    let mut previous = start;
    let Some((mut next, mut smaller)) = neighbor(graph, start, &edge, left, k) else { return false; };
    let mut sum = 0;
    while graph.nodes[next].linear {
        if sum > cutoff { return false; }
        left = !(left ^ smaller);
        edge = if left { graph.nodes[next].left[0].clone() } else { graph.nodes[next].right[0].clone() };
        sum += edge.len as usize + 1;
        previous = next;
        let Some((n, s)) = neighbor(graph, next, &edge, left, k) else { return false; };
        next = n; smaller = s;
    }
    let previous_left = left;
    left ^= smaller;
    let links = if left { &graph.nodes[next].left } else { &graph.nodes[next].right };
    if links.len() <= 1 { return false; }
    let max = links.iter().map(|x| x.cov).max().unwrap();
    let Some(back) = links.iter().find(|x| neighbor(graph, next, x, left, k).is_some_and(|(n, _)| n == previous)).cloned() else { return false; };
    if back.cov >= max { return false; }
    let (a, b) = unsafe { let p = graph.nodes.as_mut_ptr(); (&mut *p.add(next), &mut *p.add(previous)) };
    remove_link(a, &back, left); remove_link(b, &edge, previous_left);
    graph.nodes[start].deleted = true; graph.nodes[previous].deleted = true;
    true
}
fn remove_tips(graph: &mut Graph, k: usize) {
    mask_linear(graph);
    loop {
        let mut count = 0;
        let ids: Vec<usize> = graph.buckets.iter().flatten().copied().collect();
        for id in ids { count += clip_tip(graph, id, k, 2 * k) as usize; }
        if count == 0 { break; }
        mask_linear(graph);
    }
}
#[derive(Clone)]
struct Step { node: usize, left: bool, link: Option<Link> }
fn string_beads(graph: &Graph, mut stack: Vec<Step>, k: usize) -> Vec<Step> {
    loop {
        let last = stack.last().unwrap();
        let link = last.link.as_ref().unwrap();
        let Some((next, smaller)) = neighbor(graph, last.node, link, last.left, k) else { break; };
        if !graph.nodes[next].linear {
            stack.push(Step { node: next, left: !(last.left ^ smaller), link: None }); break;
        }
        let left = !(last.left ^ smaller);
        let link = if left { graph.nodes[next].left[0].clone() } else { graph.nodes[next].right[0].clone() };
        stack.push(Step { node: next, left, link: Some(link) });
    }
    stack
}
fn edge_sequence(graph: &Graph, stack: &[Step], k: usize) -> String {
    let first = &stack[0];
    let kmer = if first.left { reverse_kmer(&graph.nodes[first.node].kmer, k) } else { graph.nodes[first.node].kmer };
    let mut seq = decode(&kmer, k);
    for step in stack {
        if let Some(link) = &step.link {
            let bits = if step.left { reverse64(link.seq, link.len as usize + 1) } else { link.seq };
            let mut part = [0; WORDS]; part[WORDS - 1] = bits;
            seq.push_str(&decode(&part, link.len as usize + 1));
        }
    }
    seq
}
fn sparse_edge(graph: &Graph, stack: &[Step], k: usize) -> SparseEdge {
    let seq = edge_sequence(graph, stack, k);
    let cvg = if stack.len() == 2 { stack[0].link.as_ref().unwrap().cov as u64 }
        else { stack.iter().filter_map(|x| x.link.as_ref()).map(|x| x.cov as u64 * (x.len as u64 + 1)).sum::<u64>() / (seq.len() - k) as u64 };
    SparseEdge { from: encode(&seq.as_bytes()[..k]), to: encode(&seq.as_bytes()[seq.len() - k..]), cvg: cvg as u16, bal: reverse_seq(seq.as_bytes()) != seq.as_bytes(), seq }
}
fn dislink(graph: &mut Graph, stack: &[Step], k: usize) {
    for pair in stack.windows(2) {
        let (from, to) = (&pair[0], &pair[1]);
        if from.node == to.node && from.left != to.left { continue; }
        let link = from.link.as_ref().unwrap();
        let reciprocal_left = !to.left;
        let links = if reciprocal_left { graph.nodes[to.node].left.clone() } else { graph.nodes[to.node].right.clone() };
        if let Some(index) = links.iter().position(|x| x.len == link.len && neighbor(graph, to.node, x, reciprocal_left, k).is_some_and(|(n, _)| n == from.node)) {
            if reciprocal_left { graph.nodes[to.node].left[index].used = true; } else { graph.nodes[to.node].right[index].used = true; }
        }
    }
}
fn make_edges(graph: &mut Graph, k: usize) -> Vec<SparseEdge> {
    let mut output = Vec::new();
    let ids: Vec<usize> = graph.buckets.iter().flatten().copied().collect();
    for id in ids {
        if graph.nodes[id].linear || graph.nodes[id].deleted || graph.nodes[id].left.is_empty() && graph.nodes[id].right.is_empty() { continue; }
        let mut loops = Vec::new();
        for left in [false, true] {
            let links = if left { graph.nodes[id].left.clone() } else { graph.nodes[id].right.clone() };
            for link in links {
                if link.used { continue; }
                if let Some(x) = if left { graph.nodes[id].left.iter_mut() } else { graph.nodes[id].right.iter_mut() }.find(|x| x.seq == link.seq && x.len == link.len) { x.used = true; }
                let stack = string_beads(graph, vec![Step { node: id, left, link: Some(link) }], k);
                for step in &stack { if let Some(link) = &step.link { if let Some(x) = if step.left { graph.nodes[step.node].left.iter_mut() } else { graph.nodes[step.node].right.iter_mut() }.find(|x| x.seq == link.seq && x.len == link.len) { x.used = true; } } }
                let edge = sparse_edge(graph, &stack, k);
                let ends = (graph.nodes[stack[0].node].left.len() + graph.nodes[stack[0].node].right.len(), graph.nodes[stack.last().unwrap().node].left.len() + graph.nodes[stack.last().unwrap().node].right.len());
                if (ends == (1, 1) && edge.seq.len() < 3 * k) || ((ends.0 == 1 || ends.1 == 1) && edge.seq.len() < 3 * k && edge.cvg < 5) { dislink(graph, &stack, k); continue; }
                if stack[0].node == stack.last().unwrap().node { loops.push(edge); } else { output.push(edge); }
                dislink(graph, &stack, k);
            }
        }
        for i in 0..loops.len() {
            let mut needed = true;
            for j in i + 1..loops.len() {
                if reverse_seq(loops[i].seq.as_bytes()) == loops[j].seq.as_bytes() { needed = false; loops[j].cvg += loops[i].cvg; break; }
            }
            if needed { output.push(loops[i].clone()); }
        }
    }
    output
}
fn convert_kmer(kmer: &mut Kmer) {
    for x in kmer { let mut out = 0; for i in 0..32 { let b = (*x >> (2 * i)) & 3; out |= match b { 2 => 3, 3 => 2, _ => b } << (2 * i); } *x = out; }
}
fn kmer_hex(kmer: &Kmer) -> String { kmer.iter().map(|x| format!("{x:x}")).collect::<Vec<_>>().join(" ") }
fn reverse_converted(kmer: &Kmer, k: usize) -> Kmer {
    let mut out = [0; WORDS];
    for i in 0..k {
        let source = 2 * i;
        let base = (kmer[WORDS - 1 - source / 64] >> (source % 64)) & 3;
        let target = 2 * (k - 1 - i);
        out[WORDS - 1 - target / 64] |= ((base + 2) & 3) << (target % 64);
    }
    out
}
extern "C" { fn gzopen(path: *const c_char, mode: *const c_char) -> *mut c_void; fn gzprintf(file: *mut c_void, fmt: *const c_char, ...) -> c_int; fn gzclose(file: *mut c_void) -> c_int; }
fn write_edges(edges: &[SparseEdge], opts: &Options, max_read: usize, min_read: usize) -> std::io::Result<()> {
    let mut sparse = File::create(format!("{}.sparse.edge", opts.output))?;
    for edge in edges { writeln!(sparse, ">length {},{},{},cvg {},{}", edge.seq.len() - opts.k, kmer_hex(&edge.from), kmer_hex(&edge.to), edge.cvg, edge.bal as u8)?; writeln!(sparse, "{}", edge.seq)?; }
    let path = CString::new(format!("{}.edge.gz", opts.output)).unwrap();
    let gz = unsafe { gzopen(path.as_ptr(), b"w\0".as_ptr() as *const c_char) };
    let mut vertices = BTreeMap::<Kmer, usize>::new();
    let mut edge_count = 0;
    for edge in edges {
        let mut from = edge.from; let mut to = edge.to; convert_kmer(&mut from); convert_kmer(&mut to);
        let cvg = if edge.seq.len() - opts.k == 1 { 0 } else { edge.cvg * 10 };
        let header = CString::new(format!(">length {},{},{},cvg {},{}\n", edge.seq.len() - opts.k, kmer_hex(&from), kmer_hex(&to), cvg, edge.bal as u8)).unwrap();
        unsafe { gzprintf(gz, b"%s\0".as_ptr() as *const c_char, header.as_ptr()); }
        for chunk in edge.seq.as_bytes()[opts.k..].chunks(100) { let text = CString::new(chunk).unwrap(); unsafe { gzprintf(gz, b"%s\n\0".as_ptr() as *const c_char, text.as_ptr()); } }
        for (mut vertex, _) in [(from, ()), (to, ())] { let rc = reverse_converted(&vertex, opts.k); if rc < vertex { vertex = rc; } *vertices.entry(vertex).or_default() += 1; }
        edge_count += 1 + edge.bal as usize;
    }
    unsafe { gzclose(gz); }
    let mut vf = File::create(format!("{}.vertex", opts.output))?;
    for (i, vertex) in vertices.keys().enumerate() { write!(vf, "{} ", kmer_hex(vertex))?; if (i + 1) % 8 == 0 { writeln!(vf)?; } }
    let mut basic = File::create(format!("{}.preGraphBasic", opts.output))?;
    writeln!(basic, "VERTEX {} K {}\nEDGEs {}\nMaxReadLen {} MinReadLen {} MaxNameLen 256", vertices.len(), opts.k, edge_count, max_read, min_read)?;
    Ok(())
}
fn read_edges(opts: &Options) -> Vec<SparseEdge> {
    let file = File::open(format!("{}.sparse.edge", opts.output)).unwrap();
    let mut result = Vec::new();
    let mut lines = BufReader::new(file).lines().map_while(Result::ok);
    while let Some(header) = lines.next() {
        if !header.starts_with('>') { continue; }
        let seq = lines.next().unwrap_or_default();
        let parse = |section: &str| { let values: Vec<u64> = section.split_whitespace().filter_map(|x| u64::from_str_radix(x, 16).ok()).collect(); let mut k = [0; WORDS]; k.copy_from_slice(&values); k };
        let after = header.split_once(',').unwrap().1;
        let (left, rest) = after.split_once(',').unwrap();
        let (right, rest) = rest.split_once(",cvg ").unwrap();
        let (cvg, bal) = rest.trim_end().split_once(',').unwrap();
        result.push(SparseEdge { from: parse(left), to: parse(right), cvg: cvg.parse().unwrap(), bal: bal == "1", seq });
    }
    result
}
fn build_vertices(edges: &[SparseEdge], opts: &Options) -> HashMap<Kmer, Vertex> {
    let mut vertices = HashMap::<Kmer, Vertex>::new();
    let mut id = 0;
    for edge in edges {
        id += 1;
        let seq = edge.seq.as_bytes(); let k = opts.k;
        for (vertex_pos, starter_pos, _) in [(0, if seq.len() <= k + opts.gap { seq.len() - k } else { opts.gap }, false), (seq.len() - k, if seq.len() <= k + opts.gap { 0 } else { seq.len() - k - opts.gap }, true)] {
            let vertex = encode(&seq[vertex_pos..vertex_pos + k]);
            let starter = encode(&seq[starter_pos..starter_pos + k]);
            let len = if seq.len() <= k + opts.gap { seq.len() - k } else { opts.gap };
            vertices.entry(vertex).or_default().right.push(Starter { kmer: starter, id, len });
            vertices.entry(reverse_kmer(&vertex, k)).or_default().left.push(Starter { kmer: reverse_kmer(&starter, k), id: id + edge.bal as u32, len });
        }
        id += edge.bal as u32;
    }
    vertices
}
fn put_arc(arcs: &mut Vec<Vec<(u32, u32)>>, left: u32, right: u32) {
    let list = &mut arcs[left as usize];
    if let Some(a) = list.iter_mut().find(|x| x.0 == right) { a.1 += 1; } else { list.push((right, 1)); }
}
fn extend_path(path: &mut Vec<u32>, left: u32, right: u32) {
    if path.len() > 100 { return; }
    if path.last() != Some(&left) { path.push(left); }
    path.push(right);
}
fn prearc_read(read: &str, vertices: &HashMap<Kmer, Vertex>, opts: &Options) -> (Vec<(u32, u32)>, Vec<u32>) {
    let seq = &read.as_bytes()[..read.len().min(256)];
    let mut found = Vec::new();
    let mut path = Vec::new();
    if seq.len() <= opts.k { return (found, path); }
    let kmers: Vec<Kmer> = (0..=seq.len() - opts.k).map(|i| encode(&seq[i..i + opts.k])).collect();
    for i in 1..kmers.len() - 1 {
        let Some(vertex) = vertices.get(&kmers[i]) else { continue; };
        let mut left = None;
        for e in &vertex.left {
            let matched = if e.len <= i { kmers[i - e.len] == e.kmer } else {
                let mut a = kmers[0]; let mut b = e.kmer;
                right_shift(&mut a, 2 * (opts.k - i)); right_shift(&mut b, 2 * (opts.k - e.len));
                let f = filter(i); (0..WORDS).all(|j| a[j] & f[j] == b[j] & f[j])
            };
            if matched { if left.is_some() { left = None; break; } left = Some(e.id); }
        }
        let Some(left_id) = left else { continue; };
        let mut right = None;
        for e in &vertex.right {
            let available = kmers.len() - 1 - i;
            let matched = if e.len <= available { kmers[i + e.len] == e.kmer } else {
                let mut b = e.kmer; right_shift(&mut b, 2 * (e.len - available));
                let f = filter(available); (0..WORDS).all(|j| kmers[kmers.len() - 1][j] & f[j] == b[j] & f[j])
            };
            if matched { if right.is_some() { right = None; break; } right = Some(e.id); }
        }
        let Some(right_id) = right else { continue; };
        found.push((left_id, right_id));
        if opts.solve { extend_path(&mut path, left_id, right_id); }
    }
    (found, path)
}
fn prearc_batch(reads: &[String], vertices: &HashMap<Kmer, Vertex>, opts: &Options) -> Vec<(Vec<(u32, u32)>, Vec<u32>)> {
    if opts.threads <= 1 { return reads.iter().map(|read| prearc_read(read, vertices, opts)).collect(); }
    std::thread::scope(|scope| {
        let size = reads.len().div_ceil(opts.threads);
        let handles: Vec<_> = reads.chunks(size).map(|part| scope.spawn(move || part.iter().map(|read| prearc_read(read, vertices, opts)).collect::<Vec<_>>())).collect();
        handles.into_iter().flat_map(|handle| handle.join().unwrap()).collect()
    })
}
fn build_prearcs(edges: &[SparseEdge], reads: &[String], opts: &Options) -> (Vec<Vec<(u32, u32)>>, Vec<u32>, Vec<Vec<u32>>) {
    let vertices = build_vertices(edges, opts);
    let mut arcs = vec![Vec::new(); 2 * edges.len() + 1];
    let mut marks = vec![0; arcs.len()];
    let mut paths = Vec::new();
    for batch in reads.chunks(1024) {
        for (found, path) in prearc_batch(batch, &vertices, opts) {
            for (left, right) in found { put_arc(&mut arcs, left, right); }
            if opts.solve && path.len() >= 3 && path.len() <= 100 {
                for id in &path { marks[*id as usize] += 1; }
                paths.push(path);
            }
        }
    }
    (arcs, marks, paths)
}
fn read_config(path: &str) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap();
    let mut selected = false;
    text.lines().filter_map(|line| {
        if line.contains("[LIB]") { selected = false; }
        if let Some(value) = line.split_once("asm_flags").and_then(|_| line.split_once('=')) { selected = matches!(value.1.trim(), "1" | "3"); return None; }
        if selected && matches!(line.as_bytes().first(), Some(b'f' | b'q' | b'p' | b'b')) && line.find('=').is_some_and(|i| i <= 2) { return Some(line.split_once('=').unwrap().1.to_string()); }
        None
    }).collect()
}
fn read_fastx(path: &str) -> Vec<String> {
    let file = File::open(path).unwrap();
    let reader: Box<dyn Read> = if path.ends_with(".gz") {
        let process = std::process::Command::new("gzip").args(["-dc", path]).stdout(std::process::Stdio::piped()).spawn().unwrap();
        Box::new(process.stdout.unwrap())
    } else { Box::new(file) };
    let mut reads = Vec::new(); let mut sequence = false;
    for line in BufReader::new(reader).lines().map_while(Result::ok) {
        match line.as_bytes().first() { Some(b'@' | b'>') => sequence = true, Some(b'+') => sequence = false, _ if sequence => reads.push(line), _ => {} }
    }
    reads
}
#[repr(C)]
struct BamCore { pos: i64, tid: i32, bin: u16, qual: u8, l_extranul: u8, flag: u16, l_qname: u16, n_cigar: u32, l_qseq: i32, mtid: i32, mpos: i64, isize: i64 }
#[repr(C)]
struct BamRecord { core: BamCore, id: u64, data: *mut u8, l_data: i32, m_data: u32, mempolicy: u32 }
extern "C" {
    fn hts_open(path: *const c_char, mode: *const c_char) -> *mut c_void;
    fn hts_close(file: *mut c_void) -> c_int;
    fn sam_hdr_read(file: *mut c_void) -> *mut c_void;
    fn sam_hdr_destroy(header: *mut c_void);
    fn bam_init1() -> *mut BamRecord;
    fn bam_destroy1(record: *mut BamRecord);
    fn sam_read1(file: *mut c_void, header: *mut c_void, record: *mut BamRecord) -> c_int;
}
fn read_bam(path: &str) -> Vec<String> {
    let mut reads = Vec::new();
    unsafe {
        let name = CString::new(path).unwrap();
        let file = hts_open(name.as_ptr(), b"r\0".as_ptr() as *const c_char);
        assert!(!file.is_null(), "cannot open BAM file {path}");
        let header = sam_hdr_read(file);
        let record = bam_init1();
        assert!(!header.is_null() && !record.is_null(), "cannot read BAM header {path}");
        let mut state = -3;
        while sam_read1(file, header, record) >= 0 {
            let b = &*record;
            let flags = b.core.flag;
            state = match (state, flags & 0x200 != 0) { (-3, true) => -2, (-2, true) => 0, (-1, true) => 2, (-3, false) => -1, (-2, false) => 1, (-1, false) => 3, _ => -3 };
            let skip = matches!(state, 0 | 1 | 2);
            if state == 3 { state = -3; } else if skip { state = -3; }
            if skip { continue; }
            let qname = b.core.l_qname as usize;
            let cigar = b.core.n_cigar as usize;
            let length = b.core.l_qseq as usize;
            let offset = qname + 4 * cigar;
            let mut seq = String::with_capacity(length);
            for i in 0..length {
                let code = (*b.data.add(offset + i / 2) >> (4 * (1 - i % 2))) & 15;
                seq.push(match code { 1 => 'A', 2 => 'C', 4 => 'G', 8 => 'T', _ => 'N' });
            }
            reads.push(seq);
        }
        bam_destroy1(record); sam_hdr_destroy(header); hts_close(file);
    }
    reads
}
fn load_reads(opts: &Options) -> (Vec<String>, usize, usize) {
    let mut raw = Vec::new();
    let mut bam = false;
    for name in read_config(&opts.config) { if name.ends_with(".bam") { bam = true; raw.extend(read_bam(&name)); } else { raw.extend(read_fastx(&name)); } }
    let max = raw.iter().map(String::len).max().unwrap_or(0);
    let min = raw.iter().map(String::len).min().unwrap_or(0);
    if bam { (raw.iter().filter_map(|x| filter_n(x)).collect(), max, 0) }
    else { (raw.iter().filter_map(|x| filter_n(x)).collect(), max + usize::from(max > 0), min + usize::from(min > 0)) }
}
fn save_graph(graph: &Graph, output: &str) -> std::io::Result<()> {
    let mut idx = File::create(format!("{output}.ht_idx"))?;
    let mut content = File::create(format!("{output}.ht_content"))?;
    writeln!(idx, "Hashtable Size: \n{}", graph.buckets.len())?;
    let mut hist = [0usize; 256];
    for bucket in &graph.buckets {
        writeln!(idx, "{}", bucket.len())?;
        for id in bucket {
            let n = &graph.nodes[*id];
            for word in n.kmer { content.write_all(&word.to_ne_bytes())?; }
            let flags = n.used as u64 | (n.linear as u64) << 1 | (n.deleted as u64) << 2 | (n.single as u64) << 3 | (n.in_edge as u64) << 4 | (n.twin as u64) << 6 | (n.cov as u64) << 8;
            content.write_all(&flags.to_ne_bytes())?;
            for side in [&n.left, &n.right] { content.write_all(&(if side.is_empty() { 0u64 } else { 1 }).to_ne_bytes())?; }
            content.write_all(&0u64.to_ne_bytes())?;
            for side in [&n.left, &n.right] { for link in side { let bits = link.seq & ((1u64 << 50) - 1) | (link.cov as u64) << 50 | (link.len as u64) << 57 | (link.used as u64) << 63; content.write_all(&bits.to_ne_bytes())?; content.write_all(&(if std::ptr::eq(link, side.last().unwrap()) { 0u64 } else { 1 }).to_ne_bytes())?; } }
            hist[n.cov.min(255) as usize] += 1;
        }
    }
    let mut freq = File::create(format!("{output}.kmerFreq"))?;
    for i in 1..256 { writeln!(freq, "{}\t{}", i, hist[i])?; }
    Ok(())
}
fn load_graph(output: &str) -> Graph {
    let index = std::fs::read_to_string(format!("{output}.ht_idx")).unwrap();
    let mut lines = index.lines(); lines.next();
    let size = lines.next().unwrap().parse().unwrap();
    let mut f = File::open(format!("{output}.ht_content")).unwrap();
    let mut bytes = Vec::new(); f.read_to_end(&mut bytes).unwrap();
    let mut at = 0;
    let mut take = || { let x = u64::from_ne_bytes(bytes[at..at + 8].try_into().unwrap()); at += 8; x };
    let mut graph = Graph { buckets: vec![Vec::new(); size], ..Graph::default() };
    for (b, count) in lines.map(|x| x.parse::<usize>().unwrap()).enumerate() {
        for _ in 0..count {
            let mut kmer = [0; WORDS]; for x in &mut kmer { *x = take(); }
            let flags = take(); let left_count = take(); let right_count = take(); let _next = take();
            let mut node = Node { kmer, cov: (flags >> 8) as u16, used: flags & 1 != 0, linear: flags & 2 != 0, deleted: flags & 4 != 0, single: flags & 8 != 0, in_edge: ((flags >> 4) & 3) as u8, twin: ((flags >> 6) & 3) as u8, ..Node::default() };
            for left in [true, false] { let count = if left { left_count } else { right_count }; for _ in 0..count { let bits = take(); let next = take(); let link = Link { seq: bits & ((1u64 << 50) - 1), cov: ((bits >> 50) & 127) as u8, len: ((bits >> 57) & 63) as u8, used: bits >> 63 != 0 }; if left { node.left.push(link); } else { node.right.push(link); } if next == 0 { break; } } }
            let id = graph.nodes.len(); graph.nodes.push(node); graph.index.insert(kmer, id); graph.buckets[b].push(id);
        }
    }
    graph
}
fn usage() -> ! { eprintln!("Usage: sparse_pregraph -s configFile -K kmer -z genomeSize -o outputGraph [-g maxKmerEdgeLength -d kmerFreqCutoff -e kmerEdgeFreqCutoff -R -r runMode -p n_cpu]"); std::process::exit(1) }
fn parse_args(args: &[String]) -> Options {
    let mut opts = Options { config: String::new(), output: String::new(), k: 23, gap: 15, genome: 0, node_th: 1, edge_th: 1, solve: false, mode: 0, threads: 8 };
    let mut i = 1;
    while i < args.len() {
        let flag = &args[i];
        if flag == "-R" { opts.solve = true; i += 1; continue; }
        if i + 1 >= args.len() { usage(); }
        let value = &args[i + 1];
        match flag.as_str() { "-s" => opts.config = value.clone(), "-o" => opts.output = value.clone(), "-K" => opts.k = value.parse().unwrap(), "-g" => opts.gap = value.parse().unwrap(), "-z" => opts.genome = value.parse().unwrap(), "-d" => opts.node_th = value.parse::<i32>().unwrap().max(0) as u16, "-e" => opts.edge_th = value.parse::<i32>().unwrap().max(0) as u8, "-r" => opts.mode = value.parse().unwrap(), "-p" => opts.threads = value.parse().unwrap(), "-m" => {}, _ => usage() }
        i += 2;
    }
    if opts.config.is_empty() || opts.output.is_empty() || opts.genome == 0 { usage(); }
    if opts.k % 2 == 0 { opts.k -= 1; }
    if opts.k > if cfg!(feature = "mer127") { 127 } else { 63 } || opts.gap > 25 || !(0..=4).contains(&opts.mode) { usage(); }
    opts
}
fn write_prearcs(opts: &Options, edges: &[SparseEdge], arcs: &[Vec<(u32, u32)>], marks: &[u32], paths: &[Vec<u32>]) {
    let mut file = File::create(format!("{}.preArc", opts.output)).unwrap();
    for (i, list) in arcs.iter().enumerate() {
        if list.is_empty() { continue; }
        for (j, (to, multi)) in list.iter().enumerate() {
            if j % 4 == 0 { write!(file, "{i}").unwrap(); }
            write!(file, " {to} {multi}").unwrap();
            if j % 4 == 3 && j + 1 < list.len() { writeln!(file).unwrap(); }
        }
        writeln!(file).unwrap();
    }
    if opts.solve {
        std::fs::write(format!("{}.markOnEdge", opts.output), marks[1..2 * edges.len() + 1].iter().map(|x| format!("{x}\n")).collect::<String>()).unwrap();
        std::fs::write(format!("{}.path", opts.output), paths.iter().map(|p| format!("{} {}\n", p.len(), p.iter().map(u32::to_string).collect::<Vec<_>>().join(" "))).collect::<String>()).unwrap();
    }
}
pub fn sparse_main(args: Vec<String>) -> i32 {
    let opts = parse_args(&args);
    let (reads, max_read, min_read) = load_reads(&opts);
    let size = (opts.genome as usize / opts.gap.saturating_sub(1).max(5)).max(1);
    let mut graph = Graph { buckets: vec![Vec::new(); size], ..Graph::default() };
    if opts.mode == 0 || opts.mode == 2 {
        process_reads_threaded(&mut graph, &reads, opts.k, opts.gap, 1, opts.threads);
        process_reads_threaded(&mut graph, &reads, opts.k, opts.gap, 2, opts.threads);
        save_graph(&graph, &opts.output).unwrap();
    } else if opts.mode == 1 || opts.mode == 3 { graph = load_graph(&opts.output); }
    if opts.mode <= 3 && opts.mode != 2 {
        remove_weak(&mut graph, opts.k, opts.node_th, opts.edge_th);
        remove_tips(&mut graph, opts.k);
        let edges = make_edges(&mut graph, opts.k);
        write_edges(&edges, &opts, max_read, min_read).unwrap();
        if opts.mode != 3 {
            let (arcs, marks, paths) = build_prearcs(&edges, &reads, &opts);
            write_prearcs(&opts, &edges, &arcs, &marks, &paths);
        }
    } else if opts.mode == 4 {
        let edges = read_edges(&opts);
        let (arcs, marks, paths) = build_prearcs(&edges, &reads, &opts);
        write_prearcs(&opts, &edges, &arcs, &marks, &paths);
    }
    let _ = Path::new(&opts.output);
    0
}
#[no_mangle]
pub unsafe extern "C" fn call_pregraph_sparse(argc: c_int, argv: *mut *mut c_char) -> c_int {
    let args = (0..argc).map(|i| CStr::from_ptr(*argv.add(i as usize)).to_string_lossy().into_owned()).collect();
    sparse_main(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_fixture_extraction() {
        let mut literal = [0; WORDS]; literal[WORDS - 1] = 0x3e42d78;
        assert_eq!(decode(&literal, 13), "TTGCAAGTCCTGA");
        let read = "ACGTTGCAAGTCCTGATCGATGCTAGCTAGGCTAACCGATGCGTACCTGATGCAGGTCA";
        let packed = packed_read(read);
        let expected = [(0, 0x6f90b5), (3, 0x34a1f90), (6, 0x10b5e36), (9, 0x13634a1), (12, 0x1e3639c), (15, 0x9c9363), (18, 0x172724d), (21, 0x272729c), (24, 0x9ca705), (27, 0xdaf25c), (30, 0x1936bc9), (33, 0x1639b1), (36, 0x12b1936), (39, 0x134ac64), (42, 0x1e4d2b1), (45, 0x178e4ad)];
        for (position, value) in expected {
            let raw = extracted(read, &packed, position, 13);
            let rc = reverse_kmer(&raw, 13);
            let (actual, _) = canonical(&raw, 13);
            let mut expected_kmer = [0; WORDS]; expected_kmer[WORDS - 1] = value;
            assert_eq!(actual, expected_kmer, "position {position}: raw {raw:x?}, rc {rc:x?}, decoded {}", decode(&raw, 13));
        }
    }
}

#[cfg(test)]
mod edge_tests {
    use super::*;
    #[test]
    fn fixture_compacts_to_one_edge() {
        let reads = read_fastx("../../benchmarks/fixtures/sparse.fa");
        let reads: Vec<String> = reads.iter().filter_map(|x| filter_n(x)).collect();
        let mut graph = Graph { buckets: vec![Vec::new(); 200], ..Graph::default() };
        process_reads_threaded(&mut graph, &reads, 13, 3, 1, 1);
        process_reads_threaded(&mut graph, &reads, 13, 3, 2, 1);
        remove_weak(&mut graph, 13, 0, 0);
        remove_tips(&mut graph, 13);
        let edges = make_edges(&mut graph, 13);
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].seq.len(), 76);
        assert_eq!(edges[0].cvg, 5);
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;
    #[test]
    fn link_coverage_stops_at_seven_bit_maximum() {
        let mut links = vec![Link { seq: 1, cov: 126, len: 2, used: false }];
        add_link(&mut links, 1, 3);
        add_link(&mut links, 1, 3);
        assert_eq!(links[0].cov, 127);
    }
    #[test]
    fn overlong_path_is_discarded_without_restarting() {
        let mut path: Vec<u32> = (1..=99).collect();
        extend_path(&mut path, 99, 100);
        extend_path(&mut path, 100, 101);
        let length = path.len();
        assert!(length > 100);
        extend_path(&mut path, 100, 101);
        assert_eq!(path.len(), length);
    }
}
