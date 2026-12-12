#include "sample/strings/StringProbe.h"

namespace sample::strings {
namespace {
std::string captured_value;
int32_t call_count = 0;
}

std::string StringProbe::relay(const std::string& value) { return value; }
int32_t StringProbe::relay(int32_t value) { return value; }
std::string StringProbe::relay() { return "empty overload"; }
std::string StringProbe::relay(const std::string& text, int32_t count) {
    return "S:" + text + ":" + std::to_string(count);
}
std::string StringProbe::relay(int32_t count, const std::string& text) {
    return "I:" + std::to_string(count) + ":" + text;
}
int32_t StringProbe::modified_utf8_size(const std::string& value) {
    return static_cast<int32_t>(value.size());
}
std::string StringProbe::from_modified_utf8() {
    return "\xc0\x80\xce\xbb\xed\xa0\xbd\xed\xb8\x80";
}
void StringProbe::consume(const std::string& value) {
    captured_value = value;
    ++call_count;
}
std::string StringProbe::received() { return captured_value; }
std::string StringProbe::joined(const std::string& left, const std::string& right, int32_t count) {
    return left + right + std::to_string(count);
}
int32_t StringProbe::get_calls() { return call_count; }
void StringProbe::set_calls(int32_t value) { call_count = value; }
}
