pub mod b_rep;
pub mod b_rep_adaptor;
pub mod b_rep_algo_api;
pub mod b_rep_bnd_lib;
pub mod b_rep_builder_api;
pub mod b_rep_check;
pub mod b_rep_feat;
pub mod b_rep_fillet_api;
pub mod b_rep_g_prop;
pub mod b_rep_int_curve_surface;
pub mod b_rep_lib;
pub mod b_rep_mesh;
pub mod b_rep_offset_api;
pub mod b_rep_prim_api;
pub mod b_rep_tools;
pub mod bin_tools;
pub mod bnd;
pub mod bop_algo;
pub mod g_prop;
pub mod gc;
pub mod gc_pnts;
pub mod geom;
pub mod geom2d;
pub mod geom_abs;
pub mod geom_api;
pub mod gp;
pub mod hlr;
pub mod if_select;
pub mod iges_control;
pub mod law;
pub mod message;
pub mod poly;
pub mod runtime_identity;
pub mod shape_analysis;
pub mod shape_upgrade;
pub mod standard;
pub mod step_control;
pub mod stl_api;
pub mod t_col_gp;
pub mod top_abs;
pub mod top_exp;
pub mod top_loc;
pub mod top_tools;
pub mod topo_ds;

#[cfg(feature = "ordo-runtime-identity")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BuildMetadata {
    pub kernel_version: &'static str,
    pub source_tree_sha256: &'static str,
    pub target_triple: &'static str,
    pub cmake_options_sha256: &'static str,
    pub toolchain_identity_sha256: &'static str,
    pub build_fingerprint: &'static str,
}

#[cfg(feature = "ordo-runtime-identity")]
pub const fn build_metadata() -> BuildMetadata {
    BuildMetadata {
        kernel_version: env!("ORDO_OCCT_KERNEL_VERSION"),
        source_tree_sha256: env!("ORDO_OCCT_SOURCE_TREE_SHA256"),
        target_triple: env!("ORDO_OCCT_TARGET_TRIPLE"),
        cmake_options_sha256: env!("ORDO_OCCT_CMAKE_OPTIONS_SHA256"),
        toolchain_identity_sha256: env!("ORDO_OCCT_TOOLCHAIN_IDENTITY_SHA256"),
        build_fingerprint: env!("ORDO_OCCT_BUILD_FINGERPRINT"),
    }
}
