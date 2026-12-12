#include "sample/members/StaticMembers.h"
#include "sample/members/PropertyOnly.h"

namespace sample::members {
namespace {
uint32_t count = 0;
bool ready = false;
float threshold = 0.0f;
uint64_t bits = 0;
}

uint32_t StaticMembers::get_count() { return count; }
void StaticMembers::set_count(uint32_t value) { count = value; }
bool StaticMembers::is_is_ready() { return ready; }
void StaticMembers::set_is_ready(bool value) { ready = value; }
int64_t StaticMembers::get_fixed_offset() { return INT64_MIN; }
float StaticMembers::get_threshold() { return threshold; }
void StaticMembers::set_threshold(float value) { threshold = value; }
uint64_t StaticMembers::get_bits() { return bits; }
void StaticMembers::set_bits(uint64_t value) { bits = value; }
bool StaticMembers::is_same(int32_t left, int32_t right) { return left == right; }
int8_t PropertyOnly::get_temperature() { return -42; }
}
