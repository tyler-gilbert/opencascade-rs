use std::path::Path;

/// Minimum compatible version of OpenCASCADE library (major, minor)
///
/// Pre-installed OpenCASCADE library will be checked for compatibility using semver rules.
const OCCT_VERSION: (u8, u8) = (7, 8);

/// The list of used OpenCASCADE libraries which needs to be linked with.
const OCCT_LIBS: &[&str] = &[
    "TKMath",
    "TKernel",
    "TKDE",
    "TKFeat",
    "TKGeomBase",
    "TKG2d",
    "TKG3d",
    "TKTopAlgo",
    "TKGeomAlgo",
    "TKHLR",
    "TKBRep",
    "TKPrim",
    "TKDESTEP",
    "TKBinXCAF",
    "TKDEIGES",
    "TKDESTL",
    "TKMesh",
    "TKShHealing",
    "TKFillet",
    "TKBool",
    "TKBO",
    "TKOffset",
    "TKXSBase",
    "TKCAF",
    "TKLCAF",
    "TKXCAF",
];

fn main() {
    let target = std::env::var("TARGET").expect("No TARGET environment variable defined");
    let is_windows = target.to_lowercase().contains("windows");
    let is_windows_gnu = target.to_lowercase().contains("windows-gnu");

    let occt_config = OcctConfig::detect();
    #[cfg(feature = "ordo-runtime-identity")]
    {
        println!(
            "cargo:rustc-env=ORDO_OCCT_KERNEL_VERSION={}",
            occt_config.metadata.kernel_version
        );
        println!(
            "cargo:rustc-env=ORDO_OCCT_SOURCE_TREE_SHA256={}",
            occt_config.metadata.source_tree_sha256
        );
        println!("cargo:rustc-env=ORDO_OCCT_TARGET_TRIPLE={}", occt_config.metadata.target_triple);
        println!(
            "cargo:rustc-env=ORDO_OCCT_CMAKE_OPTIONS_SHA256={}",
            occt_config.metadata.cmake_options_sha256
        );
        println!(
            "cargo:rustc-env=ORDO_OCCT_TOOLCHAIN_IDENTITY_SHA256={}",
            occt_config.metadata.toolchain_identity_sha256
        );
        println!(
            "cargo:rustc-env=ORDO_OCCT_BUILD_FINGERPRINT={}",
            occt_config.metadata.build_fingerprint
        );
    }

    println!("cargo:rustc-link-search=native={}", occt_config.library_dir.to_str().unwrap());

    let lib_type = if occt_config.is_dynamic { "dylib" } else { "static" };
    for lib in OCCT_LIBS {
        println!("cargo:rustc-link-lib={lib_type}={lib}");
    }

    if is_windows {
        println!("cargo:rustc-link-lib=dylib=user32");
        // MSVC only: TKernel's
        // OSD_* (file protection, process user name, registry-based debug
        // flags) needs the Win32 security/registry API, which isn't pulled in
        // by anything else here. Without it, linking any binary against
        // opencascade-sys fails with ~23 unresolved externals (SetFileSecurityW,
        // OpenProcessToken, GetTokenInformation, RegOpenKeyExW, ...).
        println!("cargo:rustc-link-lib=dylib=advapi32");
    }

    // TODO(bschwind) - Iterate over the src/ directory to populate this.
    let rust_bridges = [
        "src/b_rep.rs",
        "src/b_rep_adaptor.rs",
        "src/b_rep_algo_api.rs",
        "src/b_rep_bnd_lib.rs",
        "src/b_rep_builder_api.rs",
        "src/b_rep_check.rs",
        "src/b_rep_feat.rs",
        "src/b_rep_fillet_api.rs",
        "src/b_rep_g_prop.rs",
        "src/b_rep_int_curve_surface.rs",
        "src/b_rep_lib.rs",
        "src/b_rep_mesh.rs",
        "src/b_rep_offset_api.rs",
        "src/b_rep_prim_api.rs",
        "src/b_rep_tools.rs",
        "src/bin_tools.rs",
        "src/bnd.rs",
        "src/bop_algo.rs",
        "src/geom.rs",
        "src/geom2d.rs",
        "src/geom_abs.rs",
        "src/geom_api.rs",
        "src/g_prop.rs",
        "src/gc.rs",
        "src/gc_pnts.rs",
        "src/gp.rs",
        "src/hlr.rs",
        "src/if_select.rs",
        "src/iges_control.rs",
        "src/law.rs",
        "src/message.rs",
        "src/poly.rs",
        "src/runtime_identity.rs",
        "src/shape_analysis.rs",
        "src/shape_upgrade.rs",
        "src/standard.rs",
        "src/step_control.rs",
        "src/stl_api.rs",
        "src/t_col_gp.rs",
        "src/top_abs.rs",
        "src/top_exp.rs",
        "src/top_loc.rs",
        "src/top_tools.rs",
        "src/topo_ds.rs",
    ];

    let mut build = cxx_build::bridges(rust_bridges);

    if is_windows_gnu {
        build.define("OCC_CONVERT_SIGNALS", "TRUE");
    }

    if let "windows" = std::env::consts::OS {
        let current = std::env::current_dir().unwrap();
        build.include(current.parent().unwrap());
    }

    build
        .cpp(true)
        .flag_if_supported("-std=c++11")
        .define("_USE_MATH_DEFINES", "TRUE")
        .include(occt_config.include_dir)
        .include("include")
        .compile("rust-occt");

    println!("cargo:rustc-link-lib=static=rust-occt");

    for bridge in rust_bridges {
        println!("cargo:rerun-if-changed={bridge}");
    }
    println!("cargo:rerun-if-changed=include/hlr.hxx");
    println!("cargo:rerun-if-changed=include/step_control.hxx");
    println!("cargo:rerun-if-changed=include/runtime_identity.hxx");
}

struct OcctConfig {
    include_dir: std::path::PathBuf,
    library_dir: std::path::PathBuf,
    is_dynamic: bool,
    #[cfg(feature = "ordo-runtime-identity")]
    metadata: OcctBuildMetadata,
}

#[cfg(feature = "ordo-runtime-identity")]
struct OcctBuildMetadata {
    kernel_version: String,
    source_tree_sha256: String,
    target_triple: String,
    cmake_options_sha256: String,
    toolchain_identity_sha256: String,
    build_fingerprint: String,
}

#[cfg(feature = "ordo-runtime-identity")]
impl OcctBuildMetadata {
    fn read(path: &Path) -> Result<Self, String> {
        let source = std::fs::read_to_string(path)
            .map_err(|error| format!("could not read metadata: {error}"))?;
        let mut values = std::collections::BTreeMap::new();
        for (line_number, line) in source.lines().enumerate() {
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("line {} is not a key=value entry", line_number + 1))?;
            if key.is_empty() || value.is_empty() {
                return Err(format!("line {} has an empty key or value", line_number + 1));
            }
            if values.insert(key, value).is_some() {
                return Err(format!("duplicate metadata key '{key}'"));
            }
        }

        let mut take = |key: &str| {
            values
                .remove(key)
                .map(str::to_owned)
                .ok_or_else(|| format!("required metadata key '{key}' is missing"))
        };
        let format_version = take("format_version")?;
        if format_version != "1" {
            return Err(format!("unsupported metadata format version '{format_version}'"));
        }
        let kernel_version = take("kernel_version")?;
        let source_tree_sha256 = take("source_tree_sha256")?;
        let target_triple = take("target_triple")?;
        let cmake_options_sha256 = take("cmake_options_sha256")?;
        let toolchain_identity_sha256 = take("toolchain_identity_sha256")?;
        let build_fingerprint = take("build_fingerprint")?;
        if !values.is_empty() {
            return Err(format!(
                "unknown metadata key(s): {}",
                values.keys().copied().collect::<Vec<_>>().join(", ")
            ));
        }
        for (name, value) in [
            ("source_tree_sha256", source_tree_sha256.as_str()),
            ("cmake_options_sha256", cmake_options_sha256.as_str()),
            ("toolchain_identity_sha256", toolchain_identity_sha256.as_str()),
            ("build_fingerprint", build_fingerprint.as_str()),
        ] {
            if !is_sha256(value) {
                return Err(format!("metadata field '{name}' is not a SHA-256 digest"));
            }
        }
        if kernel_version.trim().is_empty() || target_triple.trim().is_empty() {
            return Err("kernel version and target triple must be non-empty".to_string());
        }

        Ok(Self {
            kernel_version,
            source_tree_sha256,
            target_triple,
            cmake_options_sha256,
            toolchain_identity_sha256,
            build_fingerprint,
        })
    }
}

#[cfg(feature = "ordo-runtime-identity")]
fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl OcctConfig {
    /// Read the OpenCASCADE installation selected by the Spaces environment.
    fn detect() -> Self {
        println!("cargo:rerun-if-env-changed=DEP_OCCT_ROOT");
        println!("cargo:rerun-if-env-changed=DEP_OCCT_BUILD_LIBRARY_TYPE");
        println!("cargo:rerun-if-env-changed=TARGET");

        let occt_root = std::env::var_os("DEP_OCCT_ROOT")
            .map(std::path::PathBuf::from)
            .expect("DEP_OCCT_ROOT must point to an installed OpenCASCADE prefix");
        if !occt_root.is_dir() {
            panic!("DEP_OCCT_ROOT does not exist or is not a directory: {}", occt_root.display());
        }

        let include_dir = occt_root.join("include").join("opencascade");
        let library_dir = occt_root.join("lib");
        for path in [&include_dir, &library_dir] {
            if !path.is_dir() {
                panic!("OpenCASCADE installation path does not exist: {}", path.display());
            }
        }

        let version_header = include_dir.join("Standard_Version.hxx");
        println!("cargo:rerun-if-changed={}", version_header.display());
        let version_major = read_version_component(&version_header, "OCC_VERSION_MAJOR");
        let version_minor = read_version_component(&version_header, "OCC_VERSION_MINOR");
        if version_major != OCCT_VERSION.0 || version_minor < OCCT_VERSION.1 {
            panic!(
                "OpenCASCADE version is not supported (found {}.{} but {}.{} required).",
                version_major, version_minor, OCCT_VERSION.0, OCCT_VERSION.1
            );
        }

        let is_dynamic = match std::env::var("DEP_OCCT_BUILD_LIBRARY_TYPE").as_deref() {
            Ok("Static") => false,
            Ok("Shared") => true,
            Ok(value) => panic!(
                "unsupported DEP_OCCT_BUILD_LIBRARY_TYPE '{value}'; expected 'Static' or 'Shared'"
            ),
            Err(_) => panic!("DEP_OCCT_BUILD_LIBRARY_TYPE must be set by Spaces"),
        };

        #[cfg(feature = "ordo-runtime-identity")]
        let metadata = {
            let metadata_path = occt_root.join("share").join("ordo_occt_build_identity.txt");
            println!("cargo:rerun-if-changed={}", metadata_path.display());
            let metadata = OcctBuildMetadata::read(&metadata_path).unwrap_or_else(|error| {
                panic!(
                    "could not load required OCCT runtime identity metadata from '{}': {error}",
                    metadata_path.display()
                )
            });
            let cargo_target = std::env::var("TARGET").expect("Cargo did not provide TARGET");
            if metadata.target_triple != cargo_target {
                panic!(
                    "OCCT target triple '{}' does not match Rust target '{cargo_target}'",
                    metadata.target_triple
                );
            }
            metadata
        };

        Self {
            include_dir,
            library_dir,
            is_dynamic,
            #[cfg(feature = "ordo-runtime-identity")]
            metadata,
        }
    }
}

fn read_version_component(path: &Path, name: &str) -> u8 {
    let source = std::fs::read_to_string(path).unwrap_or_else(|error| {
        panic!("could not read OCCT version header '{}': {error}", path.display())
    });
    let value = source
        .lines()
        .find_map(|line| {
            let mut fields = line.split_whitespace();
            if fields.next() == Some("#define") && fields.next() == Some(name) {
                fields.next()
            } else {
                None
            }
        })
        .unwrap_or_else(|| {
            panic!("OCCT version header '{}' does not define {name}", path.display())
        });
    value.parse().unwrap_or_else(|error| {
        panic!("OCCT version macro {name} has invalid value '{value}': {error}")
    })
}
