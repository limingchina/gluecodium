import com.example.app.view.Widget
import com.example.transport.types.Hue

fun verifyBindings(library: String) {
    System.load(library)
    check(Hue.RED.value == -2 && Hue.VERDANT.value == -1 && Hue.BLUE.value == 9)
    check(Widget.setTone(Hue.VERDANT, byteArrayOf(1, 2)) == -1)
    check(Widget.setTone(9, null) == Hue.BLUE)
    Widget.setPrimary(Hue.VERDANT)
    check(Widget.getPrimary() == Hue.VERDANT)
    Widget.setPrimary(null)
    check(Widget.getPrimary() == null)
    Widget.setPending(true)
    check(Widget.isPending() == true)
    Widget.setPending(null)
    check(Widget.isPending() == null)
}
fun main(args: Array<String>) {
    verifyBindings(args[0])
    println("Kotlin/JNI binding checks passed")
}
