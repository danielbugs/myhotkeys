use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let files = [
        "Shutdown.png",
        "Restart.png",
        "Logoff.png",
        "Switch User.png",
        "Lock.png",
        "Sleep.png",
        "Hibernate.png",
        "cancel1.png",
        "bg1.png",
    ];
    for (index, name) in files.iter().enumerate() {
        let path = PathBuf::from("resources").join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error),
        };
        fs::write(output.join(format!("power-resource-{index}")), bytes)?;
    }
    Ok(())
}
