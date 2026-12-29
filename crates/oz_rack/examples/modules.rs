//! Prints every module with its settings and jacks: `cargo run -p oz_rack --example modules`.

fn main() {
    for d in oz_rack::modules::all() {
        let c = d.counts();
        let f = oz_rack::face::face(d);
        let list = |v: &[&str]| v.join(", ");
        println!("{} | {} | {} | {}x{}\n   {}\n   knobs: {}\n   in: {}\n   out: {}", d.key, d.name, d.group.name(), f.w, f.h, d.help, c.params.iter().map(|p| format!("{} {}..{}={}", p.name, p.min, p.max, p.def)).collect::<Vec<_>>().join(", "), list(&c.ins), list(&c.outs));
    }
}
