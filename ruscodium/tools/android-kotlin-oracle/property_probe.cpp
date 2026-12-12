#include "probe/PropertyProbe.h"
#include <limits>
namespace probe {
namespace {
::optional<int8_t> byte_value = INT8_MIN;
::optional<uint8_t> ubyte_value = UINT8_MAX;
::optional<int16_t> short_value = INT16_MIN;
::optional<uint16_t> ushort_value = UINT16_MAX;
::optional<int32_t> int_value = INT32_MIN;
::optional<uint32_t> uint_value = UINT32_MAX;
::optional<int64_t> long_value = INT64_MIN;
::optional<uint64_t> ulong_value = UINT64_MAX;
::optional<bool> bool_value = true;
::optional<float> float_value = -0.0f;
::optional<double> double_value = -::std::numeric_limits<double>::infinity();
::std::string text = "native-start";
::optional<::std::string> optional_text = ::std::string("native-optional");
using Blob = ::std::shared_ptr<::std::vector<uint8_t>>;
Blob data = ::std::make_shared<::std::vector<uint8_t>>(1, 42);
::optional<Blob> optional_data = ::std::make_shared<::std::vector<uint8_t>>(1, 43);
::optional<int32_t> alias;
}
::optional<int8_t> PropertyProbe::get_byte_value() { return byte_value; }
void PropertyProbe::set_byte_value(const ::optional<int8_t>& value) { byte_value = value; }
::optional<int8_t> PropertyProbe::get_read_byte() { return byte_value; }
::optional<uint8_t> PropertyProbe::get_ubyte_value() { return ubyte_value; }
void PropertyProbe::set_ubyte_value(const ::optional<uint8_t>& value) { ubyte_value = value; }
::optional<uint8_t> PropertyProbe::get_read_ubyte() { return ubyte_value; }
::optional<int16_t> PropertyProbe::get_short_value() { return short_value; }
void PropertyProbe::set_short_value(const ::optional<int16_t>& value) { short_value = value; }
::optional<int16_t> PropertyProbe::get_read_short() { return short_value; }
::optional<uint16_t> PropertyProbe::get_ushort_value() { return ushort_value; }
void PropertyProbe::set_ushort_value(const ::optional<uint16_t>& value) { ushort_value = value; }
::optional<uint16_t> PropertyProbe::get_read_ushort() { return ushort_value; }
::optional<int32_t> PropertyProbe::get_int_value() { return int_value; }
void PropertyProbe::set_int_value(const ::optional<int32_t>& value) { int_value = value; }
::optional<int32_t> PropertyProbe::get_read_int() { return int_value; }
::optional<uint32_t> PropertyProbe::get_uint_value() { return uint_value; }
void PropertyProbe::set_uint_value(const ::optional<uint32_t>& value) { uint_value = value; }
::optional<uint32_t> PropertyProbe::get_read_uint() { return uint_value; }
::optional<int64_t> PropertyProbe::get_long_value() { return long_value; }
void PropertyProbe::set_long_value(const ::optional<int64_t>& value) { long_value = value; }
::optional<int64_t> PropertyProbe::get_read_long() { return long_value; }
::optional<uint64_t> PropertyProbe::get_ulong_value() { return ulong_value; }
void PropertyProbe::set_ulong_value(const ::optional<uint64_t>& value) { ulong_value = value; }
::optional<uint64_t> PropertyProbe::get_read_ulong() { return ulong_value; }
::optional<bool> PropertyProbe::is_bool_value() { return bool_value; }
void PropertyProbe::set_bool_value(const ::optional<bool>& value) { bool_value = value; }
::optional<bool> PropertyProbe::is_read_bool() { return bool_value; }
::optional<float> PropertyProbe::get_float_value() { return float_value; }
void PropertyProbe::set_float_value(const ::optional<float>& value) { float_value = value; }
::optional<float> PropertyProbe::get_read_float() { return float_value; }
::optional<double> PropertyProbe::get_double_value() { return double_value; }
void PropertyProbe::set_double_value(const ::optional<double>& value) { double_value = value; }
::optional<double> PropertyProbe::get_read_double() { return double_value; }
::std::string PropertyProbe::get_text() { return text; }
void PropertyProbe::set_text(const ::std::string& value) { text = value; }
::std::string PropertyProbe::get_read_text() { return text; }
::optional<::std::string> PropertyProbe::get_optional_text() { return optional_text; }
void PropertyProbe::set_optional_text(const ::optional<::std::string>& value) { optional_text = value; }
::optional<::std::string> PropertyProbe::get_read_optional_text() { return optional_text; }
Blob PropertyProbe::get_data() { return data; }
void PropertyProbe::set_data(const Blob& value) { data = value; }
Blob PropertyProbe::get_read_data() { return data; }
::optional<Blob> PropertyProbe::get_optional_data() { return optional_data; }
void PropertyProbe::set_optional_data(const ::optional<Blob>& value) { optional_data = value; }
::optional<Blob> PropertyProbe::get_read_optional_data() { return optional_data; }
::optional<int32_t> PropertyProbe::get_fixed_zero() { return 0; }
::optional<uint32_t> PropertyProbe::get_fixed_uint() { return UINT32_MAX; }
::optional<bool> PropertyProbe::is_fixed_false() { return false; }
::optional<float> PropertyProbe::get_fixed_float() { return ::std::numeric_limits<float>::quiet_NaN(); }
::optional<double> PropertyProbe::get_fixed_double() { return -0.0; }
::optional<::std::string> PropertyProbe::get_fixed_text() { return ::std::string("native"); }
::optional<Blob> PropertyProbe::get_native_null_blob() { return Blob{}; }
int32_t PropertyProbe::get_text_bytes() { return static_cast<int32_t>(text.size()); }
::optional<int32_t> PropertyProbe::get_alias() { return alias; }
void PropertyProbe::set_alias(const ::optional<int32_t>& value) { alias = value; }
}
