#include "sample/blobs/BlobProbe.h"

namespace sample::blobs {
namespace {
using Bytes = std::shared_ptr<std::vector<uint8_t>>;
Bytes retained;
int32_t call_count = 0;
}

Bytes BlobProbe::relay(const Bytes& input) { return input; }
std::string BlobProbe::relay(const std::string& input) { return input; }
int32_t BlobProbe::relay(int32_t input) { return input; }
Bytes BlobProbe::relay() {
    return std::make_shared<std::vector<uint8_t>>(std::initializer_list<uint8_t>{0, 128, 255});
}
Bytes BlobProbe::relay(const Bytes& input, int32_t count) {
    auto output = std::make_shared<std::vector<uint8_t>>(*input);
    output->push_back(static_cast<uint8_t>(count));
    return output;
}
Bytes BlobProbe::relay(int32_t count, const Bytes& input) {
    auto output = std::make_shared<std::vector<uint8_t>>(*input);
    output->insert(output->begin(), static_cast<uint8_t>(count));
    return output;
}
Bytes BlobProbe::joined(const Bytes& left, const Bytes& right, int32_t count) {
    auto output = std::make_shared<std::vector<uint8_t>>(*left);
    output->insert(output->end(), right->begin(), right->end());
    output->push_back(static_cast<uint8_t>(count));
    return output;
}
int32_t BlobProbe::byte_count(const Bytes& input) { return static_cast<int32_t>(input->size()); }
Bytes BlobProbe::rewrite(const Bytes& input) {
    if (!input->empty()) {
        input->front() = 42;
    }
    return input;
}
void BlobProbe::consume(const Bytes& input) {
    retained = input;
    ++call_count;
}
Bytes BlobProbe::received() { return retained; }
Bytes BlobProbe::null_native() { return {}; }
int32_t BlobProbe::get_calls() { return call_count; }
void BlobProbe::set_calls(int32_t value) { call_count = value; }
}
