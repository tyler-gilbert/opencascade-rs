#include <STEPControl_Reader.hxx>
#include <STEPControl_Writer.hxx>
#include <StepData_ConfParameters.hxx>
#include <StepData_StepModel.hxx>
#include <bindings_common.hxx>

inline IFSelect_ReturnStatus read_step(STEPControl_Reader &reader, rust::String theFileName) {
  return reader.ReadFile(theFileName.c_str());
}

inline std::unique_ptr<TopoDS_Shape> one_shape_step(const STEPControl_Reader &reader) {
  return std::unique_ptr<TopoDS_Shape>(new TopoDS_Shape(reader.OneShape()));
}

inline IFSelect_ReturnStatus transfer_shape_mm(STEPControl_Writer &writer, const TopoDS_Shape &theShape) {
  StepData_ConfParameters parameters;
  parameters.WriteUnit = UnitsMethods_LengthUnit_Millimeter;
  // Ordo geometry is expressed in millimeters; the writer's scale must match
  // the per-transfer STEP unit rather than its process-global default.
  writer.Model()->SetWriteLengthUnit(1.0);
  return writer.Transfer(theShape, STEPControl_AsIs, parameters);
}

inline IFSelect_ReturnStatus write_step(STEPControl_Writer &writer, rust::String theFileName) {
  return writer.Write(theFileName.c_str());
}
