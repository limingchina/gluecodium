#include "sample/renames/NamingProbe.h"

namespace sample::renames {
namespace {
bool flag = false;
uint32_t count = 0;
}

int32_t NamingProbe::old_int(int32_t input_arg) { return input_arg / 2; }
double NamingProbe::old_double(double input) { return -input; }
uint32_t NamingProbe::pick(uint32_t input) { return input; }
int64_t NamingProbe::pick(int64_t input) { return input; }
bool NamingProbe::is_flag() { return flag; }
void NamingProbe::set_flag(bool value) { flag = value; }
uint32_t NamingProbe::get_count() { return count; }
void NamingProbe::set_count(uint32_t value) { count = value; }
}
