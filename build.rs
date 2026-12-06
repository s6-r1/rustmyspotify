use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[allow(dead_code)]
mod icon_math {
    include!("src/icon_math.rs");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon_math.rs");

    let target = env::var("TARGET").unwrap_or_default();
    if target == "x86_64-pc-windows-gnullvm" {
        configure_gnullvm_self_contained();
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_icon_resource();
        if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
            copy_webview2_loader_dll();
        }
    }
}

fn embed_windows_icon_resource() {
    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    let res_path = out_dir.join("app.res");
    let res_bytes = build_icon_res_file(&[16, 24, 32, 48, 64, 128]);
    if fs::write(&res_path, res_bytes).is_ok() {
        println!("cargo:rustc-link-arg={}", res_path.display());
    }
}

fn build_icon_res_file(sizes: &[u32]) -> Vec<u8> {
    let mut out = Vec::new();
    // Standard empty 32-byte Win32 .res header
    append_res_record(&mut out, 0, 0, 0, 0, &[]);

    let mut group_payload = Vec::new();
    group_payload.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    group_payload.extend_from_slice(&1u16.to_le_bytes()); // idType (1 = icon)
    group_payload.extend_from_slice(&(sizes.len() as u16).to_le_bytes()); // idCount

    for (idx, &size) in sizes.iter().enumerate() {
        let icon_id = (idx + 1) as u16;
        let icon_data = encode_rt_icon_dib(size);
        // RT_ICON = 3
        append_res_record(&mut out, 3, icon_id, 0x1010, 0x0409, &icon_data);

        let dim = if size >= 256 { 0u8 } else { size as u8 };
        group_payload.push(dim); // bWidth
        group_payload.push(dim); // bHeight
        group_payload.push(0); // bColorCount
        group_payload.push(0); // bReserved
        group_payload.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
        group_payload.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        group_payload.extend_from_slice(&(icon_data.len() as u32).to_le_bytes()); // dwBytesInRes
        group_payload.extend_from_slice(&icon_id.to_le_bytes()); // nID
    }

    // RT_GROUP_ICON = 14, ID = 1
    append_res_record(&mut out, 14, 1, 0x1030, 0x0409, &group_payload);
    out
}

fn encode_rt_icon_dib(size: u32) -> Vec<u8> {
    let rgba = icon_math::generate_app_icon_rgba(size);
    let and_row_bytes = size.div_ceil(32) * 4;
    let xor_bytes = (size * size * 4) as usize;
    let and_bytes = (and_row_bytes * size) as usize;
    let mut dib = Vec::with_capacity(40 + xor_bytes + and_bytes);

    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
    dib.extend_from_slice(&(xor_bytes as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // Bottom-up BGRA XOR mask
    for y in (0..size).rev() {
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            dib.push(rgba[i + 2]);
            dib.push(rgba[i + 1]);
            dib.push(rgba[i]);
            dib.push(rgba[i + 3]);
        }
    }

    // Bottom-up 1-bit AND mask (row-padded to 4 bytes)
    for y in (0..size).rev() {
        let mut row = vec![0u8; and_row_bytes as usize];
        for x in 0..size {
            let i = ((y * size + x) * 4) as usize;
            if rgba[i + 3] == 0 {
                row[(x / 8) as usize] |= 1 << (7 - (x % 8));
            }
        }
        dib.extend_from_slice(&row);
    }

    dib
}

fn append_res_record(
    out: &mut Vec<u8>,
    type_id: u16,
    name_id: u16,
    memory_flags: u16,
    language_id: u16,
    data: &[u8],
) {
    out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // DataSize
    out.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&type_id.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&name_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&memory_flags.to_le_bytes()); // MemoryFlags
    out.extend_from_slice(&language_id.to_le_bytes()); // LanguageId
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

fn configure_gnullvm_self_contained() {
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let Ok(output) = Command::new(rustc).args(["--print", "sysroot"]).output() else {
        return;
    };
    if !output.status.success() {
        return;
    }

    let sysroot = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    let gnu_libs = sysroot
        .join("lib")
        .join("rustlib")
        .join("x86_64-pc-windows-gnu")
        .join("lib")
        .join("self-contained");

    if !gnu_libs.is_dir() {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let shim_dir = out_dir.join("gnullvm-shim");
    let _ = fs::create_dir_all(&shim_dir);

    let libgcc_eh = gnu_libs.join("libgcc_eh.a");
    let libunwind_shim = shim_dir.join("libunwind.a");
    if libgcc_eh.is_file() {
        let _ = fs::copy(&libgcc_eh, &libunwind_shim);
    }

    let crt2 = gnu_libs.join("crt2.o");
    if crt2.is_file() {
        println!("cargo:rustc-link-arg={}", crt2.display());
    }

    println!("cargo:rustc-link-search=native={}", gnu_libs.display());
    println!("cargo:rustc-link-search=native={}", shim_dir.display());
    println!("cargo:rustc-link-arg=-lgcc");
}

fn copy_webview2_loader_dll() {
    let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    // Locate `<profile_dir>/build` regardless of Cargo's nested vs flat build layout.
    let mut cursor = out_dir.as_path();
    let build_dir = loop {
        if cursor.file_name().and_then(|n| n.to_str()) == Some("build") {
            break cursor.to_path_buf();
        }
        let Some(parent) = cursor.parent() else {
            return;
        };
        cursor = parent;
    };
    let Some(profile_dir) = build_dir.parent() else {
        return;
    };

    let Ok(entries) = fs::read_dir(&build_dir) else {
        return;
    };

    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("x86") => "x86",
        Ok("aarch64") => "arm64",
        _ => "x64",
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if name_str == "webview2-com-sys" {
            // Cargo >= 1.9x layout: build/webview2-com-sys/<hash>/out/<arch>/WebView2Loader.dll
            if let Ok(sub_entries) = fs::read_dir(&path) {
                for sub in sub_entries.flatten() {
                    let candidate = sub.path().join("out").join(arch).join("WebView2Loader.dll");
                    if candidate.is_file() {
                        let dest = profile_dir.join("WebView2Loader.dll");
                        let _ = fs::copy(&candidate, &dest);
                        return;
                    }
                }
            }
        } else if name_str.starts_with("webview2-com-sys-") {
            // Classic Cargo layout: build/webview2-com-sys-<hash>/out/<arch>/WebView2Loader.dll
            let candidate = path.join("out").join(arch).join("WebView2Loader.dll");
            if candidate.is_file() {
                let dest = profile_dir.join("WebView2Loader.dll");
                let _ = fs::copy(&candidate, &dest);
                return;
            }
        }
    }
}
