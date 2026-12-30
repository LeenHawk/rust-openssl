use openssl_src;
use std::path::PathBuf;

use super::env;

pub fn get_openssl(_target: &str) -> (Vec<PathBuf>, PathBuf) {
    let openssl_config_dir = env("OPENSSL_CONFIG_DIR");

    let mut openssl_src_build = openssl_src::Build::new();
    if let Some(value) = openssl_config_dir {
        openssl_src_build.openssl_dir(PathBuf::from(value));
    }

    #[cfg(feature = "vendored-compression")]
    enable_compression();

    let artifacts = openssl_src_build.build();
    println!("cargo:vendored=1");
    println!(
        "cargo:root={}",
        artifacts.lib_dir().parent().unwrap().display()
    );

    (
        vec![artifacts.lib_dir().to_path_buf()],
        artifacts.include_dir().to_path_buf(),
    )
}

/// openssl-src always configures OpenSSL without compression and has no option to change
/// that, but it does let the caller choose the perl that runs `Configure`.
#[cfg(feature = "vendored-compression")]
fn enable_compression() {
    use std::{env, fs, os::unix::fs::PermissionsExt};

    // OpenHarmony has zlib in its sysroot, so libz-sys reports no directory there.
    let include = |library: &str, option: &str| {
        let Some(paths) = env::var_os(format!("DEP_{library}_INCLUDE")) else {
            return String::new();
        };
        // zstd-sys lists several directories; the first one has zstd.h.
        let path = env::split_paths(&paths).next().unwrap();
        format!(r#""--with-{option}-include={}""#, path.display())
    };
    let script = format!(
        r#"#!/bin/sh
for arg do
  shift
  case "$arg" in
    no-comp | no-zlib-dynamic) ;;
    no-zlib) set -- "$@" zlib enable-zstd {} {} ;;
    *) set -- "$@" "$arg" ;;
  esac
done
exec "${{PERL:-perl}}" "$@"
"#,
        include("Z", "zlib"),
        include("ZSTD", "zstd"),
    );
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("configure-perl");
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    env::set_var("OPENSSL_SRC_PERL", path);
}
