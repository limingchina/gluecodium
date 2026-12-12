#include "probe/NullableProbe.h"
namespace probe {
static int observed_value = 0;
::optional< int8_t > NullableProbe::byte_value(const ::optional< int8_t >& input) { return input; }
::optional< uint8_t > NullableProbe::ubyte_value(const ::optional< uint8_t >& input) { return input; }
::optional< int16_t > NullableProbe::short_value(const ::optional< int16_t >& input) { return input; }
::optional< uint16_t > NullableProbe::ushort_value(const ::optional< uint16_t >& input) { return input; }
::optional< int32_t > NullableProbe::int_value(const ::optional< int32_t >& input) { return input; }
::optional< uint32_t > NullableProbe::uint_value(const ::optional< uint32_t >& input) { return input; }
::optional< int64_t > NullableProbe::long_value(const ::optional< int64_t >& input) { return input; }
::optional< uint64_t > NullableProbe::ulong_value(const ::optional< uint64_t >& input) { return input; }
::optional< bool > NullableProbe::bool_value(const ::optional< bool >& input) { return input; }
::optional< float > NullableProbe::float_value(const ::optional< float >& input) { return input; }
::optional< double > NullableProbe::double_value(const ::optional< double >& input) { return input; }
::optional< ::std::string > NullableProbe::string_value(const ::optional< ::std::string >& input) { return input; }
::optional< ::std::shared_ptr< ::std::vector<uint8_t> > > NullableProbe::blob_value(const ::optional< ::std::shared_ptr< ::std::vector<uint8_t> > >& input) { return input; }
int32_t NullableProbe::pick() { return 7; }
int32_t NullableProbe::pick(int32_t input) { return input + 1; }
::optional<int32_t> NullableProbe::pick(const ::optional<int32_t>& input) { return input ? ::optional<int32_t>(*input + 2) : ::optional<int32_t>{}; }
::optional<int64_t> NullableProbe::empty() { return {}; }
::optional<double> NullableProbe::pair(const ::optional<int32_t>& first, const ::optional<double>& second) { return first && second ? ::optional<double>(*first + *second) : ::optional<double>{}; }
::optional<int32_t> NullableProbe::present() { return 0; }
::optional< ::std::shared_ptr< ::std::vector<uint8_t> > > NullableProbe::native_null_blob() {
    return ::std::shared_ptr< ::std::vector<uint8_t> >{};
}
void NullableProbe::observe(const ::optional<int32_t>& input, const ::optional<::std::string>& text,
                            const ::optional<::std::shared_ptr<::std::vector<uint8_t>>>& bytes) {
    observed_value = (input ? 1 : 0) + (text ? 2 : 0) + (bytes ? 4 : 0);
}
int32_t NullableProbe::observed() { return observed_value; }
int32_t NullableProbe::text_bytes(const ::optional<::std::string>& input) { return input ? input->size() : -1; }
int32_t NullableProbe::blob_state(const ::optional<::std::shared_ptr<::std::vector<uint8_t>>>& input) {
    return input ? static_cast<int32_t>((*input)->size()) : -1;
}
int32_t NullableProbe::ordered(const ::optional<::std::string>& data, int32_t string,
    const ::optional<::std::shared_ptr<::std::vector<uint8_t>>>& bytes, int32_t byte_array) {
    return (data ? 1 : 0) + string + (bytes ? 2 : 0) + byte_array;
}
}
