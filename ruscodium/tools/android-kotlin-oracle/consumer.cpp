#include ORACLE_API_HEADER

namespace {
int64_t stored_value = 0;
}

int8_t ORACLE_API_CLASS::echo_byte(int8_t value) { return value; }
int16_t ORACLE_API_CLASS::echo_short(int16_t value) { return value; }
int32_t ORACLE_API_CLASS::echo_int(int32_t value) { return value; }
int64_t ORACLE_API_CLASS::echo_long(int64_t value) { return value; }
uint8_t ORACLE_API_CLASS::echo_unsigned_byte(uint8_t value) { return value; }
uint16_t ORACLE_API_CLASS::echo_unsigned_short(uint16_t value) { return value; }
uint32_t ORACLE_API_CLASS::echo_unsigned_int(uint32_t value) { return value; }
uint64_t ORACLE_API_CLASS::echo_unsigned_long(uint64_t value) { return value; }
float ORACLE_API_CLASS::echo_float(float value) { return value; }
double ORACLE_API_CLASS::echo_double(double value) { return value; }
bool ORACLE_API_CLASS::invert(bool flag) { return !flag; }
ORACLE_PAIR_TYPE ORACLE_API_CLASS::ORACLE_PAIR_NAME(ORACLE_PAIR_TYPE left, ORACLE_PAIR_TYPE right) {
    return left * 10 + right;
}
void ORACLE_API_CLASS::store(int64_t value) { stored_value = value; }
int64_t ORACLE_API_CLASS::retrieve() { return stored_value; }
