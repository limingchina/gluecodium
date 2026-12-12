#include "probe/constructors/Store.h"
namespace probe { namespace constructors {
Defaults Store::defaults(const Defaults& value) { return value; }
Empty Store::empty(const Empty& value) { return value; }
Mutable Store::echo_mutable(const Mutable& value) { return value; }
Implicit Store::implicit(const Implicit& value) { return value; }
Partial Store::partial(const Partial& value) { return value; }
Reordered Store::reordered(const Reordered& value) { return value; }
} }
