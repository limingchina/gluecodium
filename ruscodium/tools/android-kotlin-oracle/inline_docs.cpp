#include "sample/inlinedocs/InlineDocs.h"

namespace sample::inlinedocs {
namespace {
int32_t count_value = 0;
bool ready_value = false;
}

int32_t InlineDocs::compute(int32_t value) { return value; }
int64_t InlineDocs::decode(int64_t value) { return value; }
void InlineDocs::ignored_only() {}
int32_t InlineDocs::get_count() { return count_value; }
void InlineDocs::set_count(int32_t value) { count_value = value; }
bool InlineDocs::is_ready() { return ready_value; }
void InlineDocs::set_ready(bool value) { ready_value = value; }
bool InlineDocs::is_fixed() { return true; }
}
