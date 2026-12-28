use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let compiler = fs::read_dir(sdk)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max();
    let Some(rc) = compiler else {
        println!("cargo:warning=Windows SDK not found, skipping icon");
        return;
    };
    let mut icon = vec![0u8, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for n in [
        40i32 + 64 * 64 * 4 + 8 * 64,
        22,
        40,
        64,
        128,
        0x00200001,
        0,
        0,
        0,
        0,
        0,
        0,
    ] {
        icon.extend(n.to_le_bytes());
    }
    for y in (0..64i32).rev() {
        for x in 0..64i32 {
            let inside =
                ((x - 32).abs() - 19).max(0).pow(2) + ((y - 32).abs() - 19).max(0).pow(2) < 169;
            let bar = (0..5).any(|j| {
                (x - 16 - 8 * j).abs() <= 2 && (y - 32).abs() < [7, 13, 18, 12, 6][j as usize]
            });
            icon.extend(if !inside {
                [0, 0, 0, 0]
            } else if bar {
                [249, 255, 222, 255]
            } else {
                [111, 118, 0, 255]
            });
        }
    }
    icon.extend([0; 512]);
    fs::write(out.join("studio.ico"), icon).unwrap();
    fs::write(
        out.join("studio.rc"),
        r#"#pragma code_page(65001)
1 ICON "studio.ico"
1 VERSIONINFO
 FILEVERSION 0,2,0,0
 PRODUCTVERSION 0,2,0,0
 FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "080404B0"
  BEGIN
   VALUE "FileDescription", "净影 · 视频去水印"
   VALUE "ProductName", "净影"
   VALUE "FileVersion", "0.2.0"
   VALUE "ProductVersion", "0.2.0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x0804, 1200
 END
END
"#,
    )
    .unwrap();
    let status = Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "/fo", "studio.res", "studio.rc"])
        .status()
        .unwrap();
    assert!(status.success(), "resource compiler failed");
    println!(
        "cargo:rustc-link-arg-bin=watermark-studio={}",
        out.join("studio.res").display()
    );
}
