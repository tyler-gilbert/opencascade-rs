use crate::{
    primitives::{Edge, Shape},
    Error,
};
use cxx::UniquePtr;
use glam::{dvec2, DVec2, DVec3};
use opencascade_sys as ffi;

/// Projected 2D edge compounds produced by OpenCascade's exact hidden-line removal (`HLRBRep_Algo`).
pub struct HlrResult {
    pub visible_sharp: Option<Shape>,
    pub visible_outline: Option<Shape>,
    pub visible_smooth: Option<Shape>,
    pub hidden_sharp: Option<Shape>,
    pub hidden_outline: Option<Shape>,
    pub hidden_smooth: Option<Shape>,
}

/// Options controlling which edge categories are extracted from `HLRBRep_HLRToShape`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct HlrOptions {
    pub include_hidden: bool,
    pub include_smooth: bool,
}

fn non_null_shape(shape: UniquePtr<ffi::topo_ds::TopoDS_Shape>) -> Option<Shape> {
    if shape.is_null() || shape.IsNull() {
        None
    } else {
        Some(Shape { inner: shape })
    }
}

/// Project `shape` onto the plane defined by `(origin, view_direction, right_direction)`
/// using OCCT's `HLRBRep_Algo` and `HLRBRep_HLRToShape`.
///
/// The resulting compounds contain 2D-projected edges in the projection plane's XY frame
/// with 3D curves built via `BRepLib::BuildCurves3d`.
pub fn project(
    shape: &Shape,
    origin: DVec3,
    view_direction: DVec3,
    right_direction: DVec3,
    options: HlrOptions,
) -> Result<HlrResult, Error> {
    let output = ffi::hlr::hlr_project_shape(
        shape.inner.as_ref().ok_or(Error::InvalidShape)?,
        origin.x,
        origin.y,
        origin.z,
        view_direction.x,
        view_direction.y,
        view_direction.z,
        right_direction.x,
        right_direction.y,
        right_direction.z,
        options.include_hidden,
        options.include_smooth,
    )
    .map_err(|err| Error::ProjectionFailed(err.what().to_string()))?;

    let output = output.as_ref().ok_or_else(|| {
        Error::ProjectionFailed("OpenCascade returned a null HLR output".to_string())
    })?;

    Ok(HlrResult {
        visible_sharp: non_null_shape(output.clone_visible_sharp()),
        visible_outline: non_null_shape(output.clone_visible_outline()),
        visible_smooth: non_null_shape(output.clone_visible_smooth()),
        hidden_sharp: non_null_shape(output.clone_hidden_sharp()),
        hidden_outline: non_null_shape(output.clone_hidden_outline()),
        hidden_smooth: non_null_shape(output.clone_hidden_smooth()),
    })
}

/// Analytic circle/arc metadata extracted from a projected 2D edge.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Circle2D {
    pub center: DVec2,
    pub radius: f64,
    pub start: DVec2,
    pub mid: DVec2,
    pub end: DVec2,
    pub param_span: f64,
}

/// Extract analytic circle/arc metadata from a projected 2D edge, if it is circular.
pub fn edge_circle_2d(edge: &Edge) -> Result<Option<Circle2D>, Error> {
    let info = ffi::hlr::hlr_edge_circle_2d(edge.inner.as_ref().ok_or(Error::InvalidShape)?)
        .map_err(|err| Error::ProjectionFailed(err.what().to_string()))?;
    let info = info.as_ref().ok_or_else(|| {
        Error::ProjectionFailed("OpenCascade returned a null circle info".to_string())
    })?;
    if !info.get_is_circle() {
        return Ok(None);
    }
    Ok(Some(Circle2D {
        center: dvec2(info.get_center_x(), info.get_center_y()),
        radius: info.get_radius(),
        start: dvec2(info.get_start_x(), info.get_start_y()),
        mid: dvec2(info.get_mid_x(), info.get_mid_y()),
        end: dvec2(info.get_end_x(), info.get_end_y()),
        param_span: info.get_param_span(),
    }))
}

/// Sample a projected 2D edge into polyline points respecting `deflection`.
pub fn sample_edge_2d(edge: &Edge, deflection: f64) -> Result<Vec<DVec2>, Error> {
    let coords =
        ffi::hlr::hlr_sample_edge_2d(edge.inner.as_ref().ok_or(Error::InvalidShape)?, deflection)
            .map_err(|err| Error::ProjectionFailed(err.what().to_string()))?;
    let coords = coords.as_slice();
    let mut points = Vec::with_capacity(coords.len() / 2);
    for pair in coords.chunks_exact(2) {
        points.push(dvec2(pair[0], pair[1]));
    }
    Ok(points)
}

#[cfg(test)]
mod test {
    use super::*;
    use glam::dvec3;

    fn edge_count(shape: &Option<Shape>) -> usize {
        shape.as_ref().map_or(0, |s| s.edges().count())
    }

    #[test]
    fn box_isometric_extracts_visible_and_hidden_edges() {
        let shape = Shape::box_centered(10.0, 20.0, 30.0);
        let view_dir = dvec3(1.0, 1.0, 1.0).normalize();
        let right_dir = dvec3(1.0, -1.0, 0.0).normalize();

        let result = project(
            &shape,
            DVec3::ZERO,
            view_dir,
            right_dir,
            HlrOptions { include_hidden: true, include_smooth: false },
        )
        .expect("HLR projection should succeed on box");

        assert!(edge_count(&result.visible_sharp) > 0, "expected visible sharp edges for box");
        assert!(edge_count(&result.hidden_sharp) > 0, "expected hidden sharp edges for box");
    }

    #[test]
    fn box_without_hidden_omits_hidden_compounds() {
        let shape = Shape::box_centered(10.0, 20.0, 30.0);
        let view_dir = dvec3(1.0, 1.0, 1.0).normalize();
        let right_dir = dvec3(1.0, -1.0, 0.0).normalize();

        let result = project(&shape, DVec3::ZERO, view_dir, right_dir, HlrOptions::default())
            .expect("HLR projection should succeed on box");

        assert!(edge_count(&result.visible_sharp) > 0);
        assert!(result.hidden_sharp.is_none());
        assert!(result.hidden_outline.is_none());
        assert!(result.hidden_smooth.is_none());
    }

    #[test]
    fn cylinder_side_and_top_extract_visible_edges() {
        let cylinder = Shape::cylinder_radius_height(5.0, 20.0);

        let side = project(
            &cylinder,
            DVec3::ZERO,
            DVec3::Y,
            DVec3::X,
            HlrOptions { include_hidden: true, include_smooth: false },
        )
        .expect("HLR side projection should succeed on cylinder");

        let side_visible = edge_count(&side.visible_sharp) + edge_count(&side.visible_outline);
        assert!(side_visible > 0, "expected visible edges on cylinder side view");
        assert!(
            edge_count(&side.hidden_sharp) + edge_count(&side.hidden_outline) > 0,
            "expected hidden edges on cylinder side view"
        );

        let top = project(
            &cylinder,
            DVec3::ZERO,
            DVec3::Z,
            DVec3::X,
            HlrOptions { include_hidden: true, include_smooth: false },
        )
        .expect("HLR top projection should succeed on cylinder");

        let top_visible = edge_count(&top.visible_sharp) + edge_count(&top.visible_outline);
        assert!(top_visible > 0, "expected visible edges on cylinder top view");
    }

    #[test]
    fn invalid_projection_vectors_return_error() {
        let shape = Shape::cube_centered(10.0);
        let result = project(&shape, DVec3::ZERO, DVec3::Z, DVec3::Z, HlrOptions::default());
        assert!(matches!(result, Err(Error::ProjectionFailed(_))));
    }
}
