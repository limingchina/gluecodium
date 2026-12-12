#include "sample/platformdocs/PlatformDocs.h"

namespace sample::platformdocs {
namespace {
bool enabled = false;
int32_t index_value = 0;
}

int32_t PlatformDocs::round_trip(int32_t value) { return value; }
int64_t PlatformDocs::round_trip(int64_t value) { return value; }
void PlatformDocs::kotlin_only() {}
void PlatformDocs::cpp_only() {}
void PlatformDocs::ignored_only() {}
bool PlatformDocs::is_enabled() { return enabled; }
void PlatformDocs::set_enabled(bool value) { enabled = value; }
int32_t PlatformDocs::get_fixed() { return 19; }
int32_t PlatformDocs::get_index() { return index_value; }
void PlatformDocs::set_index(int32_t value) { index_value = value; }
}
