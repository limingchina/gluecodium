#include "app/view/Widget.h"
namespace app { namespace view {
using namespace ::transport::ty_pes;
static ::optional<Switch> pending;
static ::optional<Color> primary;
Metric Widget::set_tone(Color color, const ::optional<Buffer>& buffer) {
    return buffer && *buffer && (*buffer)->size() == 2 ? static_cast<Metric>(color) : 0;
}
Color Widget::set_tone(Metric code, const ::optional<Buffer>&) {
    return code == 9 ? Color::BLUE : Color::RED;
}
::optional<Switch> Widget::is_pending() { return pending; }
void Widget::set_pending(const ::optional<Switch>& value) { pending = value; }
::optional<Color> Widget::get_primary() { return primary; }
void Widget::set_primary(const ::optional<Color>& value) { primary = value; }
} }
