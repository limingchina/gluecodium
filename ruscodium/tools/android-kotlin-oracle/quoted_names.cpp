#include "sample/quoted/Class.h"

namespace sample::quoted {
namespace {
int32_t property_value = 0;
}

int32_t Class::fun(int32_t value) { return value; }
int64_t Class::fun(int64_t value) { return value; }
bool Class::throws(bool value) { return !value; }
int32_t Class::get_property() { return property_value; }
void Class::set_property(int32_t value) { property_value = value; }
}
