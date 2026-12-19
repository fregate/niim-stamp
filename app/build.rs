use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=src/mac.m");
    println!("cargo:rerun-if-changed=src/usb.h");
    println!("cargo:rustc-link-lib=framework=IOKit");
    println!("cargo:rerun-if-changed=Info.plist");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let object = out.join("mac.o");
    assert!(Command::new("clang")
        .args([
            "-fobjc-arc",
            "-fmodules-cache-path=target/clang",
            "-c",
            "src/mac.m",
            "-o"
        ])
        .arg(&object)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg-bin=labeldesk={}", object.display());
    println!("cargo:rustc-link-lib=framework=CoreBluetooth");
    println!("cargo:rustc-link-lib=framework=AppKit");
    println!(
        "cargo:rustc-link-arg-bin=labeldesk=-Wl,-sectcreate,__TEXT,__info_plist,{}/Info.plist",
        env::var("CARGO_MANIFEST_DIR").unwrap()
    );
}
