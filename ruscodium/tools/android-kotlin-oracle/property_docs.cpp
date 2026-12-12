#include "sample/propdocs/PropertyDocs.h"

namespace sample::propdocs {
namespace {
int32_t count_value = 0;
bool enabled_value = false;
int32_t index_value = 0;
}

int32_t PropertyDocs::get_count() { return count_value; }
void PropertyDocs::set_count(int32_t value) { count_value = value; }
bool PropertyDocs::is_enabled() { return enabled_value; }
void PropertyDocs::set_enabled(bool value) { enabled_value = value; }
int64_t PropertyDocs::get_fixed_offset() { return INT64_MIN; }
int32_t PropertyDocs::get_index() { return index_value; }
void PropertyDocs::set_index(int32_t value) { index_value = value; }
}
