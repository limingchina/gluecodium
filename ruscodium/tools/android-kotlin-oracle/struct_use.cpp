#include "app/records/Store.h"
namespace app { namespace records {
using ::transport::records::Packet;
using ::transport::records::Maybe;
static ::optional<Packet> current;
static Packet required;
Packet Store::echo(const Packet& value) { return value; }
::optional<Packet> Store::echo(const int32_t value) {
    if (!value) return {};
    Packet result;
    result.label = "stored";
    result.bytes = std::make_shared<std::vector<uint8_t>>();
    result.color = ::transport::records::Color::RED;
    return result;
}
::optional<Packet> Store::optional(const ::optional<Packet>& value) { return value; }
Maybe Store::maybe(const Maybe& value) { return value; }
::optional<Packet> Store::get_current() { return current; }
void Store::set_current(const ::optional<Packet>& value) { current = value; }
Packet Store::get_required() { return required; }
void Store::set_required(const Packet& value) { required = value; }
} }
