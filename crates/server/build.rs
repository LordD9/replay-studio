use std::{fs, io};

const DIST: &str = "../../ui/dist";

fn main() -> io::Result<()> {
    fs::create_dir_all(DIST)?;
    println!("cargo:rerun-if-changed={DIST}");
    Ok(())
}
