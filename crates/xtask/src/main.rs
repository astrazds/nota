//! Packaging for Nota. Run it with `cargo run -p xtask -- package`.
//!
//! It builds the release binary and packages it for the host platform under `dist/`:
//!
//! - Windows: `Nota-windows-x64.zip`
//! - Linux: `Nota.AppDir`, and `Nota-x86_64.AppImage` when `LINUXDEPLOY` names the tool
//! - macOS: `Nota-macos-<arch>.zip`, which holds `Nota.app`

use std::error::Error;
use std::fs;
#[cfg(any(windows, target_os = "macos"))]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

/// Third-party licenses that ship with every package.
const LICENSES: [&str; 5] = [
    "assets/fonts/Gelasio-OFL.txt",
    "assets/fonts/SourceSans3-LICENSE.md",
    "assets/fonts/SourceCodePro-LICENSE.md",
    "assets/icons/lucide-LICENSE.txt",
    "assets/icons/gpui-kit-LICENSE.txt",
];

fn main() -> ExitCode {
    let task = std::env::args().nth(1);
    let outcome = match task.as_deref() {
        Some("package") => package(),
        _ => Err("usage: cargo run -p xtask -- package".into()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("xtask: {error}");
            ExitCode::FAILURE
        }
    }
}

fn package() -> Outcome {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .ok_or("the workspace root is missing")?
        .to_path_buf();
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let built = Command::new(cargo)
        .current_dir(&root)
        .args(["build", "-p", "nota-gui", "--release", "--locked"])
        .status()?;
    if !built.success() {
        return Err("the release build failed".into());
    }
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target"));
    let binary = target
        .join("release")
        .join(format!("nota{}", std::env::consts::EXE_SUFFIX));
    let version = version_of(&binary)?;
    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    let artifact = package_for_host(&root, &binary, &dist, &version)?;
    println!("{}", artifact.display());
    Ok(())
}

/// Runs the built binary to read its version. A binary that cannot start does not ship.
fn version_of(binary: &Path) -> Outcome<String> {
    let output = Command::new(binary).arg("--version").output()?;
    let printed = String::from_utf8(output.stdout)?;
    match printed.trim().strip_prefix("nota ") {
        Some(version) if output.status.success() => Ok(version.to_string()),
        _ => Err(format!("`nota --version` printed {printed:?}").into()),
    }
}

/// Runs a system tool and fails when it does.
#[cfg(target_os = "macos")]
fn run(command: &mut Command) -> Outcome {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?} failed with {status}").into())
    }
}

/// Recreates `directory` empty, so a stale file from an earlier run cannot ship.
fn fresh(directory: &Path) -> Outcome {
    if directory.exists() {
        fs::remove_dir_all(directory)?;
    }
    fs::create_dir_all(directory)?;
    Ok(())
}

fn copy_licenses(root: &Path, into: &Path) -> Outcome {
    fs::create_dir_all(into)?;
    fs::copy(root.join("LICENSE"), into.join("LICENSE"))?;
    for license in LICENSES {
        let name = Path::new(license)
            .file_name()
            .ok_or("a license path has no file name")?;
        fs::copy(root.join(license), into.join(name))?;
    }
    Ok(())
}

/// Writes every file under `directory` into a ZIP. Names in the archive start at `directory`'s
/// own name, and `executable` files keep their run permission on Unix.
#[cfg(any(windows, target_os = "macos"))]
fn zip_directory(directory: &Path, archive: &Path, executable: &[&Path]) -> Outcome {
    use zip::write::SimpleFileOptions;

    let base = directory.parent().ok_or("the directory has no parent")?;
    let mut writer = zip::ZipWriter::new(fs::File::create(archive)?);
    let mut pending = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        let mut entries = fs::read_dir(&current)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|entry| entry.path());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let name = path
                .strip_prefix(base)?
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            let mode = if executable.contains(&path.as_path()) {
                0o755
            } else {
                0o644
            };
            writer.start_file(name, SimpleFileOptions::default().unix_permissions(mode))?;
            writer.write_all(&fs::read(&path)?)?;
        }
    }
    writer.finish()?;
    Ok(())
}

#[cfg(windows)]
fn package_for_host(root: &Path, binary: &Path, dist: &Path, _: &str) -> Outcome<PathBuf> {
    let stage = dist.join("Nota-windows-x64");
    fresh(&stage)?;
    fs::copy(binary, stage.join("Nota.exe"))?;
    copy_licenses(root, &stage.join("licenses"))?;
    let archive = dist.join("Nota-windows-x64.zip");
    zip_directory(&stage, &archive, &[])?;
    Ok(archive)
}

#[cfg(target_os = "macos")]
fn package_for_host(root: &Path, binary: &Path, dist: &Path, version: &str) -> Outcome<PathBuf> {
    let bundle = dist.join("Nota.app");
    fresh(&bundle)?;
    let contents = bundle.join("Contents");
    let executable = contents.join("MacOS").join("nota");
    fs::create_dir_all(contents.join("MacOS"))?;
    fs::copy(binary, &executable)?;
    let resources = contents.join("Resources");
    copy_licenses(root, &resources.join("licenses"))?;
    bundle_icon(root, dist, &resources.join("Nota.icns"))?;
    let mut plist = fs::File::create(contents.join("Info.plist"))?;
    write!(
        plist,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key><string>Nota</string>
	<key>CFBundleDisplayName</key><string>Nota</string>
	<key>CFBundleIdentifier</key><string>net.astrazds.Nota</string>
	<key>CFBundleExecutable</key><string>nota</string>
	<key>CFBundleIconFile</key><string>Nota</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>{version}</string>
	<key>CFBundleVersion</key><string>{version}</string>
	<key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
	<key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
"#,
    )?;
    // An ad-hoc signature. It lets the bundle run locally, and it is not notarized.
    run(Command::new("codesign")
        .args(["--force", "--deep", "--sign", "-"])
        .arg(&bundle))?;
    let archive = dist.join(format!("Nota-macos-{}.zip", std::env::consts::ARCH));
    zip_directory(&bundle, &archive, &[&executable])?;
    Ok(archive)
}

/// Builds `Nota.icns` from the 1024 pixel icon with the system tools.
#[cfg(target_os = "macos")]
fn bundle_icon(root: &Path, dist: &Path, icns: &Path) -> Outcome {
    let source = root.join("assets/icons/nota-1024.png");
    let iconset = dist.join("Nota.iconset");
    fresh(&iconset)?;
    for points in [16, 32, 128, 256, 512] {
        for (scale, suffix) in [(1, ""), (2, "@2x")] {
            let pixels = (points * scale).to_string();
            run(Command::new("sips")
                .args(["-z", &pixels, &pixels])
                .arg(&source)
                .arg("--out")
                .arg(iconset.join(format!("icon_{points}x{points}{suffix}.png"))))?;
        }
    }
    run(Command::new("iconutil")
        .args(["-c", "icns"])
        .arg(&iconset)
        .arg("-o")
        .arg(icns))?;
    fs::remove_dir_all(&iconset)?;
    Ok(())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn package_for_host(root: &Path, binary: &Path, dist: &Path, _: &str) -> Outcome<PathBuf> {
    let app_dir = dist.join("Nota.AppDir");
    fresh(&app_dir)?;
    let share = app_dir.join("usr").join("share");
    let places = [
        (binary.to_path_buf(), app_dir.join("usr/bin/nota")),
        (
            root.join("data/net.astrazds.Nota.desktop"),
            share.join("applications/net.astrazds.Nota.desktop"),
        ),
        (
            root.join("data/net.astrazds.Nota.metainfo.xml"),
            share.join("metainfo/net.astrazds.Nota.metainfo.xml"),
        ),
        (
            root.join("assets/icons/nota-icon.svg"),
            share.join("icons/hicolor/scalable/apps/net.astrazds.Nota.svg"),
        ),
    ];
    for (from, to) in &places {
        fs::create_dir_all(to.parent().ok_or("a package path has no parent")?)?;
        fs::copy(from, to)?;
    }
    copy_licenses(root, &share.join("licenses/nota"))?;

    // linuxdeploy bundles the shared libraries the binary links against.
    let Some(linuxdeploy) = std::env::var_os("LINUXDEPLOY") else {
        eprintln!("xtask: LINUXDEPLOY is not set, so only the AppDir was written");
        return Ok(app_dir);
    };
    let image = dist.join("Nota-x86_64.AppImage");
    let packed = Command::new(linuxdeploy)
        .current_dir(dist)
        .env("OUTPUT", &image)
        .arg("--appdir")
        .arg(&app_dir)
        .arg("--desktop-file")
        .arg(&places[1].1)
        .arg("--icon-file")
        .arg(&places[3].1)
        .args(["--output", "appimage"])
        .status()?;
    if !packed.success() {
        return Err("linuxdeploy failed".into());
    }
    Ok(image)
}
