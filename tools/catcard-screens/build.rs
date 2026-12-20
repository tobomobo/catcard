//! Pick up independent groups of OLED previews in a stable order.
use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=src/mk");
    let mut groups = fs::read_dir("src/mk")?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    groups.sort();
    let mut modules = String::new();
    let mut scenes = String::new();
    for (i, path) in groups
        .iter()
        .filter(|p| p.extension().is_some_and(|ext| ext == "rs"))
        .enumerate()
    {
        let name = format!("group_{i}");
        modules.push_str(&format!(
            "#[path = {:?}] mod {name};\n",
            path.canonicalize()?
        ));
        scenes.push_str(&format!("{name}::SCENES,"));
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(
        out.join("groups.rs"),
        format!("{modules}const GROUPS: &[&[Scene]] = &[{scenes}];"),
    )
}
