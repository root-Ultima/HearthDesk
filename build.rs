fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=hearth.rc");
    println!("cargo:rerun-if-changed=house.ico");
    let dir = std::env::var("OUT_DIR").unwrap();
    let path = format!("{dir}/hearth.res");
    let rc = std::env::var("RC").unwrap_or("rc.exe".into());
    if std::process::Command::new(rc)
        .args(["/nologo", "/fo", &path, "hearth.rc"])
        .status()
        .is_ok_and(|s| s.success())
    {
        println!("cargo:rustc-link-arg={path}");
    } else {
        println!(
            "cargo:warning=Windows resource compiler unavailable. Building without Explorer icon."
        )
    }
}
