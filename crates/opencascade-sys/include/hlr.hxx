#pragma once

#include <BRepAdaptor_Curve.hxx>
#include <BRepLib.hxx>
#include <GCPnts_QuasiUniformDeflection.hxx>
#include <GeomAbs_CurveType.hxx>
#include <HLRAlgo_Projector.hxx>
#include <HLRBRep_Algo.hxx>
#include <HLRBRep_HLRToShape.hxx>
#include <TopoDS_Edge.hxx>
#include <TopoDS_Shape.hxx>
#include <gp_Ax2.hxx>
#include <gp_Circ.hxx>
#include <gp_Dir.hxx>
#include <gp_Pnt.hxx>
#include <memory>
#include <vector>

struct HlrOutput {
  TopoDS_Shape visible_sharp;
  TopoDS_Shape visible_outline;
  TopoDS_Shape visible_smooth;
  TopoDS_Shape hidden_sharp;
  TopoDS_Shape hidden_outline;
  TopoDS_Shape hidden_smooth;

  std::unique_ptr<TopoDS_Shape> clone_visible_sharp() const {
    return std::unique_ptr<TopoDS_Shape>(new TopoDS_Shape(visible_sharp));
  }

  std::unique_ptr<TopoDS_Shape> clone_visible_outline() const {
    return std::unique_ptr<TopoDS_Shape>(new TopoDS_Shape(visible_outline));
  }

  std::unique_ptr<TopoDS_Shape> clone_visible_smooth() const {
    return std::unique_ptr<TopoDS_Shape>(new TopoDS_Shape(visible_smooth));
  }

  std::unique_ptr<TopoDS_Shape> clone_hidden_sharp() const {
    return std::unique_ptr<TopoDS_Shape>(new TopoDS_Shape(hidden_sharp));
  }

  std::unique_ptr<TopoDS_Shape> clone_hidden_outline() const {
    return std::unique_ptr<TopoDS_Shape>(new TopoDS_Shape(hidden_outline));
  }

  std::unique_ptr<TopoDS_Shape> clone_hidden_smooth() const {
    return std::unique_ptr<TopoDS_Shape>(new TopoDS_Shape(hidden_smooth));
  }
};

inline void hlr_build_curves_3d(TopoDS_Shape &shape) {
  if (!shape.IsNull()) {
    BRepLib::BuildCurves3d(shape);
  }
}

inline std::unique_ptr<HlrOutput> hlr_project_shape(const TopoDS_Shape &shape,
                                                    double origin_x,
                                                    double origin_y,
                                                    double origin_z,
                                                    double view_x,
                                                    double view_y,
                                                    double view_z,
                                                    double right_x,
                                                    double right_y,
                                                    double right_z,
                                                    bool include_hidden,
                                                    bool include_smooth) {
  gp_Pnt origin(origin_x, origin_y, origin_z);
  gp_Dir view_dir(view_x, view_y, view_z);
  gp_Dir right_dir(right_x, right_y, right_z);
  gp_Ax2 axis(origin, view_dir, right_dir);
  HLRAlgo_Projector projector(axis);

  Handle(HLRBRep_Algo) algo = new HLRBRep_Algo();
  algo->Add(shape);
  algo->Projector(projector);
  algo->Update();
  algo->Hide();

  HLRBRep_HLRToShape hlr_to_shape(algo);
  std::unique_ptr<HlrOutput> out(new HlrOutput());

  out->visible_sharp = hlr_to_shape.VCompound();
  out->visible_outline = hlr_to_shape.OutLineVCompound();
  hlr_build_curves_3d(out->visible_sharp);
  hlr_build_curves_3d(out->visible_outline);

  if (include_smooth) {
    out->visible_smooth = hlr_to_shape.Rg1LineVCompound();
    hlr_build_curves_3d(out->visible_smooth);
  }

  if (include_hidden) {
    out->hidden_sharp = hlr_to_shape.HCompound();
    out->hidden_outline = hlr_to_shape.OutLineHCompound();
    hlr_build_curves_3d(out->hidden_sharp);
    hlr_build_curves_3d(out->hidden_outline);
    if (include_smooth) {
      out->hidden_smooth = hlr_to_shape.Rg1LineHCompound();
      hlr_build_curves_3d(out->hidden_smooth);
    }
  }

  return out;
}

struct HlrCircleInfo {
  bool is_circle;
  double center_x;
  double center_y;
  double radius;
  double start_x;
  double start_y;
  double mid_x;
  double mid_y;
  double end_x;
  double end_y;
  double param_span;

  bool get_is_circle() const { return is_circle; }
  double get_center_x() const { return center_x; }
  double get_center_y() const { return center_y; }
  double get_radius() const { return radius; }
  double get_start_x() const { return start_x; }
  double get_start_y() const { return start_y; }
  double get_mid_x() const { return mid_x; }
  double get_mid_y() const { return mid_y; }
  double get_end_x() const { return end_x; }
  double get_end_y() const { return end_y; }
  double get_param_span() const { return param_span; }
};

inline std::unique_ptr<HlrCircleInfo> hlr_edge_circle_2d(const TopoDS_Edge &edge) {
  std::unique_ptr<HlrCircleInfo> info(new HlrCircleInfo());
  info->is_circle = false;
  BRepAdaptor_Curve curve(edge);
  if (curve.GetType() != GeomAbs_Circle) {
    return info;
  }
  const gp_Circ circ = curve.Circle();
  const gp_Pnt center = circ.Location();
  const double first = curve.FirstParameter();
  const double last = curve.LastParameter();
  const gp_Pnt start = curve.Value(first);
  const gp_Pnt mid = curve.Value(0.5 * (first + last));
  const gp_Pnt end = curve.Value(last);

  info->is_circle = true;
  info->center_x = center.X();
  info->center_y = center.Y();
  info->radius = circ.Radius();
  info->start_x = start.X();
  info->start_y = start.Y();
  info->mid_x = mid.X();
  info->mid_y = mid.Y();
  info->end_x = end.X();
  info->end_y = end.Y();
  info->param_span = last - first;
  return info;
}

inline std::unique_ptr<std::vector<double>> hlr_sample_edge_2d(const TopoDS_Edge &edge,
                                                               double deflection) {
  std::unique_ptr<std::vector<double>> coords(new std::vector<double>());
  BRepAdaptor_Curve curve(edge);
  const double first = curve.FirstParameter();
  const double last = curve.LastParameter();

  if (curve.GetType() == GeomAbs_Line) {
    const gp_Pnt p0 = curve.Value(first);
    const gp_Pnt p1 = curve.Value(last);
    coords->reserve(4);
    coords->push_back(p0.X());
    coords->push_back(p0.Y());
    coords->push_back(p1.X());
    coords->push_back(p1.Y());
    return coords;
  }

  GCPnts_QuasiUniformDeflection sampler(curve, deflection);
  if (!sampler.IsDone() || sampler.NbPoints() < 2) {
    const int fallback_segments = 16;
    coords->reserve(static_cast<size_t>(fallback_segments + 1) * 2);
    for (int i = 0; i <= fallback_segments; ++i) {
      const double t = static_cast<double>(i) / static_cast<double>(fallback_segments);
      const gp_Pnt p = curve.Value(first + (last - first) * t);
      coords->push_back(p.X());
      coords->push_back(p.Y());
    }
    return coords;
  }

  const int count = sampler.NbPoints();
  coords->reserve(static_cast<size_t>(count) * 2);
  for (int i = 1; i <= count; ++i) {
    const gp_Pnt p = sampler.Value(i);
    coords->push_back(p.X());
    coords->push_back(p.Y());
  }
  return coords;
}
