use std::collections::HashMap;
use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;
struct Item { id: u64, name: String, score: f64, tags: Vec<String> }
enum Shape { Circle { r: f64 }, Rect { w: f64, h: f64 }, Tri { a: f64, b: f64, c: f64 } }
const fn table() -> [u32; 256] { let mut t = [0; 256]; let mut i = 0; while i < 256 { let mut c = i as u32; let mut k = 0; while k < 8 { c = if c & 1 == 1 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; k += 1 } t[i] = c; i += 1 } t }
static TABLE: [u32; 256] = table();
static NAMES: [&str; 8] = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta"];
fn next(x: &mut u64) -> u64 { *x ^= *x << 13; *x ^= *x >> 7; *x ^= *x << 17; *x }
#[inline(never)] fn numbers(n: u64) -> Vec<u64> { let mut x = 88172645463325252; let mut v = Vec::new(); for _ in 0..n { v.push(next(&mut x)) } v }
#[inline(never)] fn fib(n: u64) -> u64 { if n < 2 { n } else { fib(n - 1) + fib(n - 2) } }
#[inline(never)] fn crc(d: &[u8]) -> u32 { let mut c = !0u32; for b in d { c = TABLE[((c ^ *b as u32) & 255) as usize] ^ (c >> 8) } !c }
#[inline(never)] fn sum_squares(v: &[f64]) -> f64 { let mut s = 0.0; for x in v { s += x * x } s }
#[inline(never)] fn matmul(a: &[f64], b: &[f64], c: &mut [f64], n: usize) { for i in 0..n { for k in 0..n { let x = a[i * n + k]; for j in 0..n { c[i * n + j] += x * b[k * n + j] } } } }
#[inline(never)] fn area(s: &[Shape]) -> f64 { let mut t = 0.0; for x in s { t += match x { Shape::Circle { r } => 3.14159 * r * r, Shape::Rect { w, h } => w * h, Shape::Tri { a, b, c } => (a + b + c) * 0.5 } } t }
#[inline(never)] fn build_text(n: u64) -> String { let mut s = String::new(); for i in 0..n { s += "item "; write!(s, "{i}").unwrap(); s += "\n" } s }
#[inline(never)] fn count_words(t: &str) -> usize { let mut m: HashMap<String, u64> = HashMap::new(); for w in t.split(' ') { if let Some(c) = m.get_mut(w) { *c += 1 } else { m.insert(w.to_owned(), 1); } } m.len() }
#[inline(never)] fn names(n: u64) -> usize { let mut s = 0; for i in 0..n { s += black_box(NAMES[(i & 7) as usize]).len() } s }
#[inline(never)] fn items(n: u64) -> Vec<Item> { (0..n).map(|i| Item { id: i, name: format!("name {i}"), score: i as f64 * 0.5, tags: vec!["a".into(), "b".into()] }).collect() }
#[inline(never)] fn total(v: &[Item]) -> f64 { let mut s = 0.0; for i in v { if i.tags.len() == 2 && i.name.len() > 4 { s += i.score } } s }
fn end(name: &str, t: Instant, n: u64) { eprintln!("{name} {}", t.elapsed().as_nanos() as u64 * 100 / n) }
fn main() {
    let n = 1_000_000u64;
    let t = Instant::now(); let v = numbers(n); end("push_1M_u64", t, n);
    let mut sorted = v.clone();
    let t = Instant::now(); sorted.sort(); end("sort_1M_u64", t, n); black_box(&sorted);
    let mut pairs: Vec<(u64, u64)> = v.iter().enumerate().map(|(i, x)| (*x, i as u64)).collect();
    let t = Instant::now(); pairs.sort_by(|a, b| a.0.cmp(&b.0)); end("sort_by_1M_pairs", t, n); black_box(&pairs);
    let t = Instant::now(); let mut map = HashMap::new(); for x in &v { map.insert(*x, x >> 3); } end("map_insert_1M", t, n);
    let t = Instant::now(); let mut hits = 0; for x in &v { if let Some(y) = map.get(x) { hits += y & 1 } } end("map_get_1M", t, n); black_box(hits);
    let t = Instant::now(); black_box(fib(black_box(32))); end("fib_32", t, 7_049_155);
    let bytes: Vec<u8> = v.iter().map(|x| *x as u8).collect();
    let t = Instant::now(); black_box(crc(&bytes)); end("crc_1MB", t, n);
    let floats: Vec<f64> = v.iter().map(|x| (x & 1023) as f64).collect();
    let t = Instant::now(); black_box(sum_squares(&floats)); end("sum_squares_1M", t, n);
    let side = 256usize; let mut c = vec![0.0; side * side];
    let t = Instant::now(); matmul(&floats[..side * side], &floats[side * side..2 * side * side], &mut c, side); end("matmul_256", t, (side * side * side) as u64); black_box(&c);
    let shapes: Vec<Shape> = v.iter().map(|x| { let f = (x & 255) as f64; match x % 3 { 0 => Shape::Circle { r: f }, 1 => Shape::Rect { w: f, h: 2.0 }, _ => Shape::Tri { a: f, b: 1.0, c: 2.0 } } }).collect();
    let t = Instant::now(); black_box(area(&shapes)); end("match_1M_enums", t, n);
    let t = Instant::now(); let text = build_text(300_000); end("build_text_300k", t, 300_000);
    let words = text.replace('\n', " ");
    let t = Instant::now(); black_box(count_words(&words)); end("count_words_600k", t, 600_000);
    let t = Instant::now(); black_box(names(black_box(n))); end("const_text_table_1M", t, n);
    let t = Instant::now(); let mut made = items(200_000); end("make_200k_structs", t, 200_000);
    let t = Instant::now(); black_box(total(&made)); end("walk_200k_structs", t, 200_000);
    let t = Instant::now(); made.sort_by(|a, b| a.name.cmp(&b.name)); end("sort_200k_by_text", t, 200_000); black_box(made[3].id);
}
