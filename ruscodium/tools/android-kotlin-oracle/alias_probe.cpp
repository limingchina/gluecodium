#include "probe/AliasProbe.h"
namespace probe {
static AliasByte byte_storage{};
static ::optional<AliasByte> byte_optional_storage{};
AliasByte AliasProbe::echo_byte(const AliasByte input) { return input; }
::optional<AliasByte> AliasProbe::optional_echo_byte(const ::optional<AliasByte>& input) { return input; }
AliasByte AliasProbe::get_byte_value() { return byte_storage; }
void AliasProbe::set_byte_value(const AliasByte value) { byte_storage = value; }
::optional<AliasByte> AliasProbe::get_optional_byte() { return byte_optional_storage; }
void AliasProbe::set_optional_byte(const ::optional<AliasByte>& value) { byte_optional_storage = value; }
static AliasUByte ubyte_storage{};
static ::optional<AliasUByte> ubyte_optional_storage{};
AliasUByte AliasProbe::echo_ubyte(const AliasUByte input) { return input; }
::optional<AliasUByte> AliasProbe::optional_echo_ubyte(const ::optional<AliasUByte>& input) { return input; }
AliasUByte AliasProbe::get_ubyte_value() { return ubyte_storage; }
void AliasProbe::set_ubyte_value(const AliasUByte value) { ubyte_storage = value; }
::optional<AliasUByte> AliasProbe::get_optional_ubyte() { return ubyte_optional_storage; }
void AliasProbe::set_optional_ubyte(const ::optional<AliasUByte>& value) { ubyte_optional_storage = value; }
static AliasShort short_storage{};
static ::optional<AliasShort> short_optional_storage{};
AliasShort AliasProbe::echo_short(const AliasShort input) { return input; }
::optional<AliasShort> AliasProbe::optional_echo_short(const ::optional<AliasShort>& input) { return input; }
AliasShort AliasProbe::get_short_value() { return short_storage; }
void AliasProbe::set_short_value(const AliasShort value) { short_storage = value; }
::optional<AliasShort> AliasProbe::get_optional_short() { return short_optional_storage; }
void AliasProbe::set_optional_short(const ::optional<AliasShort>& value) { short_optional_storage = value; }
static AliasUShort ushort_storage{};
static ::optional<AliasUShort> ushort_optional_storage{};
AliasUShort AliasProbe::echo_ushort(const AliasUShort input) { return input; }
::optional<AliasUShort> AliasProbe::optional_echo_ushort(const ::optional<AliasUShort>& input) { return input; }
AliasUShort AliasProbe::get_ushort_value() { return ushort_storage; }
void AliasProbe::set_ushort_value(const AliasUShort value) { ushort_storage = value; }
::optional<AliasUShort> AliasProbe::get_optional_ushort() { return ushort_optional_storage; }
void AliasProbe::set_optional_ushort(const ::optional<AliasUShort>& value) { ushort_optional_storage = value; }
static AliasInt int_storage{};
static ::optional<AliasInt> int_optional_storage{};
AliasInt AliasProbe::echo_int(const AliasInt input) { return input; }
::optional<AliasInt> AliasProbe::optional_echo_int(const ::optional<AliasInt>& input) { return input; }
AliasInt AliasProbe::get_int_value() { return int_storage; }
void AliasProbe::set_int_value(const AliasInt value) { int_storage = value; }
::optional<AliasInt> AliasProbe::get_optional_int() { return int_optional_storage; }
void AliasProbe::set_optional_int(const ::optional<AliasInt>& value) { int_optional_storage = value; }
static AliasUInt uint_storage{};
static ::optional<AliasUInt> uint_optional_storage{};
AliasUInt AliasProbe::echo_uint(const AliasUInt input) { return input; }
::optional<AliasUInt> AliasProbe::optional_echo_uint(const ::optional<AliasUInt>& input) { return input; }
AliasUInt AliasProbe::get_uint_value() { return uint_storage; }
void AliasProbe::set_uint_value(const AliasUInt value) { uint_storage = value; }
::optional<AliasUInt> AliasProbe::get_optional_uint() { return uint_optional_storage; }
void AliasProbe::set_optional_uint(const ::optional<AliasUInt>& value) { uint_optional_storage = value; }
static AliasLong long_storage{};
static ::optional<AliasLong> long_optional_storage{};
AliasLong AliasProbe::echo_long(const AliasLong input) { return input; }
::optional<AliasLong> AliasProbe::optional_echo_long(const ::optional<AliasLong>& input) { return input; }
AliasLong AliasProbe::get_long_value() { return long_storage; }
void AliasProbe::set_long_value(const AliasLong value) { long_storage = value; }
::optional<AliasLong> AliasProbe::get_optional_long() { return long_optional_storage; }
void AliasProbe::set_optional_long(const ::optional<AliasLong>& value) { long_optional_storage = value; }
static AliasULong ulong_storage{};
static ::optional<AliasULong> ulong_optional_storage{};
AliasULong AliasProbe::echo_ulong(const AliasULong input) { return input; }
::optional<AliasULong> AliasProbe::optional_echo_ulong(const ::optional<AliasULong>& input) { return input; }
AliasULong AliasProbe::get_ulong_value() { return ulong_storage; }
void AliasProbe::set_ulong_value(const AliasULong value) { ulong_storage = value; }
::optional<AliasULong> AliasProbe::get_optional_ulong() { return ulong_optional_storage; }
void AliasProbe::set_optional_ulong(const ::optional<AliasULong>& value) { ulong_optional_storage = value; }
static AliasBoolean boolean_storage{};
static ::optional<AliasBoolean> boolean_optional_storage{};
AliasBoolean AliasProbe::echo_boolean(const AliasBoolean input) { return input; }
::optional<AliasBoolean> AliasProbe::optional_echo_boolean(const ::optional<AliasBoolean>& input) { return input; }
AliasBoolean AliasProbe::is_boolean_value() { return boolean_storage; }
void AliasProbe::set_boolean_value(const AliasBoolean value) { boolean_storage = value; }
::optional<AliasBoolean> AliasProbe::is_optional_boolean() { return boolean_optional_storage; }
void AliasProbe::set_optional_boolean(const ::optional<AliasBoolean>& value) { boolean_optional_storage = value; }
static AliasFloat float_storage{};
static ::optional<AliasFloat> float_optional_storage{};
AliasFloat AliasProbe::echo_float(const AliasFloat input) { return input; }
::optional<AliasFloat> AliasProbe::optional_echo_float(const ::optional<AliasFloat>& input) { return input; }
AliasFloat AliasProbe::get_float_value() { return float_storage; }
void AliasProbe::set_float_value(const AliasFloat value) { float_storage = value; }
::optional<AliasFloat> AliasProbe::get_optional_float() { return float_optional_storage; }
void AliasProbe::set_optional_float(const ::optional<AliasFloat>& value) { float_optional_storage = value; }
static AliasDouble double_storage{};
static ::optional<AliasDouble> double_optional_storage{};
AliasDouble AliasProbe::echo_double(const AliasDouble input) { return input; }
::optional<AliasDouble> AliasProbe::optional_echo_double(const ::optional<AliasDouble>& input) { return input; }
AliasDouble AliasProbe::get_double_value() { return double_storage; }
void AliasProbe::set_double_value(const AliasDouble value) { double_storage = value; }
::optional<AliasDouble> AliasProbe::get_optional_double() { return double_optional_storage; }
void AliasProbe::set_optional_double(const ::optional<AliasDouble>& value) { double_optional_storage = value; }
static AliasString string_storage{};
static ::optional<AliasString> string_optional_storage{};
AliasString AliasProbe::echo_string(const AliasString& input) { return input; }
::optional<AliasString> AliasProbe::optional_echo_string(const ::optional<AliasString>& input) { return input; }
AliasString AliasProbe::get_string_value() { return string_storage; }
void AliasProbe::set_string_value(const AliasString& value) { string_storage = value; }
::optional<AliasString> AliasProbe::get_optional_string() { return string_optional_storage; }
void AliasProbe::set_optional_string(const ::optional<AliasString>& value) { string_optional_storage = value; }
static AliasBlob blob_storage{};
static ::optional<AliasBlob> blob_optional_storage{};
AliasBlob AliasProbe::echo_blob(const AliasBlob& input) { return input; }
::optional<AliasBlob> AliasProbe::optional_echo_blob(const ::optional<AliasBlob>& input) { return input; }
AliasBlob AliasProbe::get_blob_value() { return blob_storage; }
void AliasProbe::set_blob_value(const AliasBlob& value) { blob_storage = value; }
::optional<AliasBlob> AliasProbe::get_optional_blob() { return blob_optional_storage; }
void AliasProbe::set_optional_blob(const ::optional<AliasBlob>& value) { blob_optional_storage = value; }
static Shade shade_storage{};
static ::optional<Shade> shade_optional_storage{};
Shade AliasProbe::echo_shade(const Shade input) { return input; }
::optional<Shade> AliasProbe::optional_echo_shade(const ::optional<Shade>& input) { return input; }
Shade AliasProbe::get_shade_value() { return shade_storage; }
void AliasProbe::set_shade_value(const Shade value) { shade_storage = value; }
::optional<Shade> AliasProbe::get_optional_shade() { return shade_optional_storage; }
void AliasProbe::set_optional_shade(const ::optional<Shade>& value) { shade_optional_storage = value; }
}
