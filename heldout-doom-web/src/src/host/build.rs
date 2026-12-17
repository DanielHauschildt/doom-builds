// Puts the shaders together (tools/build.py).  Without python3 the files in gen/ are used as they are.
use std::process::Command;
fn main() {
    for d in ["shaders", "data", "tools", "host"] { println!("cargo:rerun-if-changed={d}"); }
    match Command::new("python3").arg("tools/build.py").status() {
        Ok(s) if s.success() => {}
        Ok(_) => panic!("tools/build.py failed"),
        Err(_) => println!("cargo:warning=python3 not found, using gen/ as it is"),
    }
}
