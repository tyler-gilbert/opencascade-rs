#include <Standard_Version.hxx>
#include <rust/cxx.h>

inline rust::String linked_kernel_version() {
  return rust::String(Standard_Version());
}
