use std::{env, fs, io, path::Path};

fn collect(root: &Path, dir: &Path, output: &mut Vec<(String, String)>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(root, &path, output)?;
        } else if kind.is_file() {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let allowed = matches!(
                relative.as_str(),
                "vise.ini" | "vise_core.dll" | "xinput1_4.dll" | "plugins/vise-luau.asi"
            ) || (relative.starts_with("profiles/") && relative.ends_with(".json"))
                || (relative.starts_with("scripts/lib/")
                    && (relative.ends_with(".luau") || relative.ends_with(".png")));
            assert!(allowed, "Unexpected VISE bundle entry {relative}");
            output.push((relative, path.to_string_lossy().into_owned()));
        } else {
            panic!("Unexpected file type in VISE bundle: {}", path.display());
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    if env::var_os("CARGO_FEATURE_LIGHT").is_some() {
        return Ok(());
    }
    println!("cargo:rerun-if-env-changed=CARBON_VISE_RUNNER");
    let mut files = Vec::new();
    if let Some(dir) = env::var_os("CARBON_VISE_RUNNER") {
        let root = Path::new(&dir);
        println!("cargo:rerun-if-changed={}", root.display());
        collect(root, root, &mut files)?;
        for required in [
            "vise.ini",
            "vise_core.dll",
            "plugins/vise-luau.asi",
            "xinput1_4.dll",
            "scripts/lib/game_ui.luau",
        ] {
            assert!(
                files.iter().any(|(name, _)| name == required),
                "Missing {required}"
            );
        }
    }
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let mut source = String::from("&[\n");
    for (name, path) in files {
        source.push_str(&format!("({name:?}, include_bytes!({path:?})),\n"));
    }
    source.push_str("]\n");
    fs::write(
        Path::new(&env::var_os("OUT_DIR").unwrap()).join("vise_bundle.rs"),
        source,
    )
}
