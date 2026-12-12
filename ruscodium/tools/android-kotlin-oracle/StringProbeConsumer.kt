import com.example.sample.strings.StringProbe as Api

fun verifyBindings(library: String) {
    System.load(library)
    val payload = "\u0000\u03bb\uD83D\uDE00"
    check(Api.DEFAULT_COUNT == 7)
    check(Api.relay_value("") == "")
    check(Api.relay_value("ASCII") == "ASCII")
    check(Api.relay_value(payload) == payload)
    check(Api.relay_value(Int.MIN_VALUE) == Int.MIN_VALUE)
    check(Api.relay_value() == "empty overload")
    check(Api.relay_value(payload, 7) == "S:$payload:7")
    check(Api.relay_value(7, payload) == "I:7:$payload")
    check(Api.modifiedUtf8Size("") == 0)
    check(Api.modifiedUtf8Size("ASCII") == 5)
    check(Api.modifiedUtf8Size("\u0000") == 2)
    check(Api.modifiedUtf8Size("\u03bb") == 2)
    check(Api.modifiedUtf8Size("\uD83D\uDE00") == 6)
    check(Api.modifiedUtf8Size(payload) == 10)
    check(Api.fromModifiedUtf8() == payload)
    check(Api.joined(payload, "tail", 17) == payload + "tail17")
    Api.setCalls(0)
    repeat(128) {
        Api.consume(payload)
        check(Api.received() == payload)
    }
    check(Api.getCalls() == 128)
}

fun main(args: Array<String>) {
    verifyBindings(args.single())
    println("Kotlin/JNI binding checks passed")
}
