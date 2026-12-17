use std::env;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::process;

fn main() {
    println!("cargo::rerun-if-changed=packaging/windows/app.rc.in");
    println!("cargo::rerun-if-changed=packaging/windows/app.manifest");
    println!("cargo::rerun-if-changed=../../assets/icon.ico");

    if let Err(error) = run() {
        println!("cargo::error=failed to prepare application resources: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    match env::var("CARGO_CFG_TARGET_OS")?.as_str() {
        "windows" => compile_windows_resources().map_err(|source| {
            Box::new(PlatformResourceError {
                platform: "Windows",
                source,
            }) as Box<dyn Error>
        }),
        _ => Ok(()),
    }
}

#[derive(Debug)]
struct PlatformResourceError {
    platform: &'static str,
    source: Box<dyn Error>,
}

impl fmt::Display for PlatformResourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "failed to prepare {} resources: {}",
            self.platform, self.source
        )
    }
}

impl Error for PlatformResourceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

fn compile_windows_resources() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR")
            .ok_or("Cargo did not provide CARGO_MANIFEST_DIR to the build script")?,
    );
    let output_dir = PathBuf::from(
        env::var_os("OUT_DIR").ok_or("Cargo did not provide OUT_DIR to the build script")?,
    );
    let version = env::var("CARGO_PKG_VERSION")?;
    let numeric_version = windows_numeric_version(&version)?;

    let template_path = manifest_dir.join("packaging/windows/app.rc.in");
    let icon_path = manifest_dir.join("../../assets/icon.ico");
    let application_manifest_path = manifest_dir.join("packaging/windows/app.manifest");
    let resource_path = output_dir.join("pokeparkrando.rc");

    let resource = fs::read_to_string(template_path)?
        .replace(
            "@ICON_PATH@",
            &icon_path.to_string_lossy().replace('\\', "/"),
        )
        .replace(
            "@MANIFEST_PATH@",
            &application_manifest_path
                .to_string_lossy()
                .replace('\\', "/"),
        )
        .replace("@NUMERIC_VERSION@", &numeric_version)
        .replace("@VERSION@", &version);
    fs::write(&resource_path, resource)?;

    let _result = embed_resource::compile(resource_path, embed_resource::NONE);
    Ok(())
}

fn windows_numeric_version(version: &str) -> Result<String, Box<dyn Error>> {
    let core = version.split(['-', '+']).next().unwrap_or(version);
    let mut components = core.split('.');
    let major = components
        .next()
        .ok_or("package version has no major component")?;
    let minor = components.next().unwrap_or("0");
    let patch = components.next().unwrap_or("0");

    for component in [major, minor, patch] {
        let _number = component.parse::<u16>()?;
    }

    Ok(format!("{major},{minor},{patch},0"))
}
