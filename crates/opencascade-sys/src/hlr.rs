pub use inner::*;

#[cxx::bridge]
mod inner {
    unsafe extern "C++" {
        include!("opencascade-sys/include/hlr.hxx");

        type TopoDS_Edge = crate::topo_ds::TopoDS_Edge;
        type TopoDS_Shape = crate::topo_ds::TopoDS_Shape;

        type HlrCircleInfo;
        pub fn get_is_circle(self: &HlrCircleInfo) -> bool;
        pub fn get_center_x(self: &HlrCircleInfo) -> f64;
        pub fn get_center_y(self: &HlrCircleInfo) -> f64;
        pub fn get_radius(self: &HlrCircleInfo) -> f64;
        pub fn get_start_x(self: &HlrCircleInfo) -> f64;
        pub fn get_start_y(self: &HlrCircleInfo) -> f64;
        pub fn get_mid_x(self: &HlrCircleInfo) -> f64;
        pub fn get_mid_y(self: &HlrCircleInfo) -> f64;
        pub fn get_end_x(self: &HlrCircleInfo) -> f64;
        pub fn get_end_y(self: &HlrCircleInfo) -> f64;
        pub fn get_param_span(self: &HlrCircleInfo) -> f64;

        type HlrOutput;
        pub fn clone_visible_sharp(self: &HlrOutput) -> UniquePtr<TopoDS_Shape>;
        pub fn clone_visible_outline(self: &HlrOutput) -> UniquePtr<TopoDS_Shape>;
        pub fn clone_visible_smooth(self: &HlrOutput) -> UniquePtr<TopoDS_Shape>;
        pub fn clone_hidden_sharp(self: &HlrOutput) -> UniquePtr<TopoDS_Shape>;
        pub fn clone_hidden_outline(self: &HlrOutput) -> UniquePtr<TopoDS_Shape>;
        pub fn clone_hidden_smooth(self: &HlrOutput) -> UniquePtr<TopoDS_Shape>;

        #[allow(clippy::too_many_arguments)]
        pub fn hlr_project_shape(
            shape: &TopoDS_Shape,
            origin_x: f64,
            origin_y: f64,
            origin_z: f64,
            view_x: f64,
            view_y: f64,
            view_z: f64,
            right_x: f64,
            right_y: f64,
            right_z: f64,
            include_hidden: bool,
            include_smooth: bool,
        ) -> Result<UniquePtr<HlrOutput>>;

        pub fn hlr_edge_circle_2d(edge: &TopoDS_Edge) -> Result<UniquePtr<HlrCircleInfo>>;
        pub fn hlr_sample_edge_2d(
            edge: &TopoDS_Edge,
            deflection: f64,
        ) -> Result<UniquePtr<CxxVector<f64>>>;
    }
}
