use thiserror::Error;

pub mod angle;
pub mod bounding_box;
pub mod hlr;
pub mod kicad;
pub mod mesh;
pub mod primitives;
pub mod section;
pub mod workplane;

mod law_function;
mod make_pipe_shell;

#[cfg(feature = "ordo-runtime-identity")]
#[doc(hidden)]
pub mod runtime_info {
    pub use opencascade_sys::BuildMetadata;

    pub fn linked_kernel_version() -> String {
        opencascade_sys::runtime_identity::linked_kernel_version()
    }

    pub const fn build_metadata() -> BuildMetadata {
        opencascade_sys::build_metadata()
    }

    pub const fn wrapper_identity() -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    pub const fn wrapper_version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}

#[derive(Error, Debug)]
pub enum Error {
    #[error("failed to write STL file")]
    StlWriteFailed,
    #[error("failed to read STEP file")]
    StepReadFailed,
    #[error("failed to read IGES file")]
    IgesReadFailed,
    #[error("failed to read KiCAD PCB file: {0}")]
    KicadReadFailed(#[from] opencascade_kicad_parser::Error),
    #[error("at least one shape is required to write a STEP file")]
    StepWriteNoShapes,
    #[error("failed to transfer shape to STEP writer")]
    StepWriteTransferFailed,
    #[error("failed to write STEP file")]
    StepWriteFailed,
    #[error("failed to write IGES file")]
    IgesWriteFailed,
    #[error("failed to read BREP file")]
    BrepReadFailed,
    #[error("failed to write BREP file")]
    BrepWriteFailed,
    #[error("failed to triangulate Shape")]
    TriangulationFailed,
    #[error("encountered a face with no triangulation")]
    UntriangulatedFace,
    #[error("at least 2 points are required for creating a wire")]
    NotEnoughPoints,
    #[error("OpenCascade could not construct {0}")]
    ShapeConstructionFailed(&'static str),
    #[error("OpenCascade could not complete the {0} boolean operation")]
    BooleanOperationFailed(&'static str),
    #[error("OpenCascade could not complete the shape transform")]
    TransformFailed,
    #[error("OpenCascade returned invalid geometry")]
    InvalidShape,
    #[error("OpenCascade returned an invalid measurement")]
    InvalidMeasurement,
    #[error("failed to compute hidden-line removal: {0}")]
    ProjectionFailed(String),
}
