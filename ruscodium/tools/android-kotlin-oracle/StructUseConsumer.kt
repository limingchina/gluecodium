import com.example.app.records.Store
import com.example.transport.records.Maybe
import com.example.transport.records.Record
import com.example.transport.records.Tone

fun verifyBindings(library: String) {
    System.load(library)
    val value = Record(-8, 250, -123, 65000, -456, 4000000000, -123456789, 123456789,
        true, 1.25f, -2.5, "hello", byteArrayOf(1, 2, 3), 42, Tone.GREEN)
    check(value.optionalCount == null && value.optionalInt == null && value.optionalLabel == null && value.optionalBytes == null && value.optionalColor == null)
    value.optionalCount = 123
    value.optionalInt = 99
    value.optionalLabel = "optional"
    value.optionalBytes = byteArrayOf(7, 8)
    value.optionalColor = Tone.RED
    val copied = Store.echo(value)
    check(copied !== value && copied.widthValue == (-8).toByte() && copied.ubyteValue == 250.toShort())
    check(copied.shortValue == (-123).toShort() && copied.ushortValue == 65000 && copied.intValue == -456)
    check(copied.uintValue == 4000000000L && copied.longValue == -123456789L && copied.ulongValue == 123456789L)
    check(copied.enabled && copied.floatValue == 1.25f && copied.doubleValue == -2.5)
    check(copied.label == "hello" && copied.bytes.contentEquals(byteArrayOf(1, 2, 3)))
    check(copied.count == 42L && copied.color == Tone.GREEN && copied.optionalCount == 123L && copied.optionalInt == 99)
    check(copied.optionalLabel == "optional" && copied.optionalBytes!!.contentEquals(byteArrayOf(7, 8)) && copied.optionalColor == Tone.RED)
    copied.widthValue = 10
    copied.bytes[0] = 9
    check(value.widthValue == (-8).toByte() && value.bytes[0] == 1.toByte())
    check(Store.echo(0) == null && Store.echo(1)!!.label == "stored")
    value.optionalCount = null
    check(Store.optional(value)!!.optionalCount == null)
    check(Store.optional(null) == null && Store.optional(value)!!.optionalInt == 99)
    val maybe = Maybe()
    check(maybe.value == null && maybe.text == null)
    maybe.value = 7
    maybe.text = "test"
    val maybeCopy = Store.maybe(maybe)
    check(maybeCopy !== maybe && maybeCopy.value == 7 && maybeCopy.text == "test")
    Store.setCurrent(value)
    check(Store.getCurrent()!!.label == "hello")
    Store.setCurrent(null)
    check(Store.getCurrent() == null)
    Store.setRequired(value)
    value.label = "changed"
    check(Store.getRequired().label == "hello")
}
fun main(args: Array<String>) {
    verifyBindings(args[0])
    println("Kotlin/JNI binding checks passed")
}
