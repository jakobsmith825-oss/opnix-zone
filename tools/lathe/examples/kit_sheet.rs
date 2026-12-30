//! All ready parts and whole models on one sheet, to look at them side by side:
//! `cargo run -p lathe --example kit_sheet -- sheet.ppm`.

fn main() {
    let side = 220usize;
    let all: Vec<_> = oz_lathe::kit::STARTERS.iter().map(|s| (s.0, (s.1)(), false)).chain(oz_lathe::kit::KIT.iter().flat_map(|d| d.pieces).map(|p| (p.name, (p.make)(), p.leans))).collect();
    let cols = 10;
    let rows = all.len().div_ceil(cols);
    let mut px = vec![40u8; cols * side * rows * side * 3];
    for (i, (name, m, wall)) in all.iter().enumerate() {
        let t = std::time::Instant::now();
        let p = lathe::snap::small(m, side, if *wall { lathe::snap::on_a_wall() } else { lathe::snap::best() });
        eprintln!("{name} {:?}", t.elapsed());
        for (k, c) in p.iter().enumerate() {
            let o = ((i / cols * side + k / side) * cols * side + i % cols * side + k % side) * 3;
            for j in 0..3 { px[o + j] = ((c[j] as u32 * c[3] as u32 + 46 * (255 - c[3] as u32)) / 255) as u8; }
        }
    }
    let mut out = format!("P6 {} {} 255\n", cols * side, rows * side).into_bytes();
    out.extend(px);
    std::fs::write(std::env::args().nth(1).unwrap(), out).unwrap();
}
