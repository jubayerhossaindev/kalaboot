//! Build script: embed the application manifest into the exe.
//!
//! `kalaboot.manifest` declares a dependency on
//! `Microsoft.Windows.Common-Controls` v6. Without it Windows loads
//! comctl32 v5.82, which lacks `GetWindowSubclass` / `SetWindowSubclass` /
//! `RemoveWindowSubclass` / `DefSubclassProc`, and the loader aborts the
//! exe at startup with "Entry Point Not Found". The manifest is the
//! primary fix; `src/subclass.rs` additionally resolves those four
//! functions at runtime so a stripped manifest can never break startup.
//!
//! MinGW cross-builds (the CI / Linux path) compile `kalaboot.rc` with
//! `x86_64-w64-mingw32-windres` and link the resulting object. MSVC
//! builds try `rc.exe`. Non-Windows targets do nothing.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let manifest = manifest_dir.join("kalaboot.manifest");
    let rc = manifest_dir.join("kalaboot.rc");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rerun-if-changed={}", rc.display());

    let target = env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }
    // MinGW ships no import libs for wldp.dll / dismapi.dll (WinVerifyTrust
    // / DISM APIs). Both are runtime-loaded now (crate::dism in the GUI,
    // query_lockdown_mode in kalaboot-core), so the dlltool-generated
    // libs in <workspace>/.mingw-libs/ are legacy — nothing links them
    // statically any more. The search path is kept only as a safety net
    // (see docs/tree-stabilized-report.md §3).
    if target.contains("gnu") {
        let mingw_libs = manifest_dir
            .parent()
            .and_then(|d| d.parent())
            .map(|d| d.join(".mingw-libs"));
        if let Some(dir) = mingw_libs {
            if dir.join("libwldp.a").exists() {
                println!("cargo:rustc-link-search=native={}", dir.display());
            } else {
                println!(
                    "cargo:warning=.mingw-libs/libwldp.a missing; link will fail with 'cannot find -lwldp'"
                );
            }
        }
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let obj = out_dir.join("kalaboot_manifest.o");

    if target.contains("gnu") {
        let windres =
            env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".to_string());
        let status = Command::new(&windres)
            .arg("-i")
            .arg(&rc)
            .arg("-o")
            .arg(&obj)
            .arg("--include-dir")
            .arg(&manifest_dir)
            .arg("-O")
            .arg("coff")
            .status();
        match status {
            Ok(s) if s.success() => {
                println!("cargo:rustc-link-arg={}", obj.display());
            }
            _ => {
                println!(
                    "cargo:warning=windres ({}) failed; application manifest NOT embedded — comctl32 v6 subclass APIs may fail at runtime",
                    windres
                );
            }
        }
    } else {
        // MSVC target: rc.exe produces a .res that the linker consumes.
        let res = out_dir.join("kalaboot_manifest.res");
        let status = Command::new("rc.exe")
            .arg("/fo")
            .arg(&res)
            .arg(&rc)
            .status();
        match status {
            Ok(s) if s.success() => {
                println!("cargo:rustc-link-arg={}", res.display());
            }
            _ => {
                println!(
                    "cargo:warning=rc.exe failed; application manifest NOT embedded — comctl32 v6 subclass APIs may fail at runtime"
                );
            }
        }
    }
}
