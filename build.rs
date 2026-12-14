use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=payload.txt");
    embed_resource::compile("app.rc", embed_resource::NONE).manifest_required().unwrap();

    // payload.txt -> `const PAYLOAD: [(&str, &[u8]); N]` with every listed exe from payload\ embedded.
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let list = fs::read_to_string(Path::new(&root).join("payload.txt")).expect("payload.txt");
    let names: Vec<&str> = list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('=').next().unwrap().trim()).collect();
    let mut code = format!("pub(crate) const PAYLOAD: [(&str, &[u8]); {}] = [\n", names.len());
    // Release must embed every exe (the assert stays). Debug (`cargo check`, `cargo test`, rust-analyzer) gets an EMPTY placeholder
    // for a missing one, so no full installer build is needed; src/install and src/update refuse to install an empty payload.
    let release = env::var("PROFILE").is_ok_and(|p| p == "release");
    let mut missing = vec![];
    for n in &names {
        let p = Path::new(&root).join("payload").join(n);
        println!("cargo:rerun-if-changed={}", p.display());
        if p.is_file() {
            code += &format!("    ({n:?}, include_bytes!({:?})),\n", p.display().to_string());
        } else {
            assert!(!release, r"payload\{n} is missing: run scripts\build-all.ps1 (or scripts\build-plugins.ps1) first");
            missing.push(*n);
            code += &format!("    ({n:?}, &[]),\n");
        }
    }
    if !missing.is_empty() {
        println!("cargo:warning=debug build: payload\\ is missing {} exe(s), embedded EMPTY: this launcher cannot install anything. Run scripts\\build-plugins.ps1 for a working one.", missing.len());
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("payload.rs"), code + "];\n").unwrap();
}
