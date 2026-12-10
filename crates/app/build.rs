use std::path::Path;

fn main() {
    generate_flag_colors();

    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/fxcalc.ico");
        // File properties shown by Explorer and Task Manager.
        resource.set("ProductName", "FXCalc");
        resource.set("FileDescription", "FXCalc - offline calculator and currency converter");
        resource.set("CompanyName", "FXCalc");
        resource.set("LegalCopyright", "MIT licensed");
        resource
            .compile()
            .expect("failed to compile Windows resources (icon)");
    }
    println!("cargo:rerun-if-changed=assets/fxcalc.ico");
    println!("cargo:rerun-if-changed=assets/flags");
}

/// For each flag PNG in assets/flags, compute its dominant saturated color
/// (average of pixels with saturation > 0.35 and mid luminance; falls back
/// to the plain average) and emit a match function into OUT_DIR.
fn generate_flag_colors() {
    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR not set");
    let flags_dir = Path::new("assets/flags");

    let mut entries: Vec<(String, std::path::PathBuf)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(flags_dir) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("png") {
                if let Some(code) = path.file_stem().and_then(|s| s.to_str()) {
                    entries.push((code.to_uppercase(), path));
                }
            }
        }
    }
    entries.sort();

    let mut arms = String::new();
    for (code, path) in &entries {
        let Ok(img) = image::open(path) else { continue };
        let rgba = img.to_rgba8();
        let (mut sr, mut sg, mut sb, mut sn) = (0u64, 0u64, 0u64, 0u64);
        let (mut ar, mut ag, mut ab, mut an) = (0u64, 0u64, 0u64, 0u64);
        for p in rgba.pixels() {
            let [r, g, b, a] = p.0;
            if a < 16 {
                continue;
            }
            ar += r as u64;
            ag += g as u64;
            ab += b as u64;
            an += 1;
            let max = r.max(g).max(b) as f32;
            let min = r.min(g).min(b) as f32;
            let sat = if max == 0.0 { 0.0 } else { (max - min) / max };
            let lum = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
            if sat > 0.35 && lum > 0.12 && lum < 0.9 {
                sr += r as u64;
                sg += g as u64;
                sb += b as u64;
                sn += 1;
            }
        }
        let (r, g, b) = if sn > 0 {
            ((sr / sn) as u8, (sg / sn) as u8, (sb / sn) as u8)
        } else if an > 0 {
            ((ar / an) as u8, (ag / an) as u8, (ab / an) as u8)
        } else {
            (0, 0, 0)
        };
        arms.push_str(&format!("        \"{code}\" => ({r}, {g}, {b}),\n"));
    }

    let content = format!(
        "pub fn flag_color(code: &str) -> (u8, u8, u8) {{\n    match code {{\n{arms}        _ => (0, 0, 0),\n    }}\n}}\n"
    );
    std::fs::write(Path::new(&out_dir).join("flag_colors.rs"), content)
        .expect("failed to write flag_colors.rs");
}
