import com.example.sample.blobs.BlobProbe as Api

fun verifyBindings(library: String) {
    System.load(library)
    val allBytes = ByteArray(256) { it.toByte() }
    val large = ByteArray(100000) { (it * 37).toByte() }
    check(Api.DEFAULT_COUNT == 7)
    check(Api.relay_value(byteArrayOf()).isEmpty())
    check(Api.relay_value(allBytes).contentEquals(allBytes))
    check(Api.relay_value(large).contentEquals(large))
    check(Api.relay_value("text") == "text")
    check(Api.relay_value(Int.MIN_VALUE) == Int.MIN_VALUE)
    check(Api.relay_value().contentEquals(byteArrayOf(0, -128, -1)))
    check(Api.relay_value(allBytes, 9).contentEquals(allBytes + 9.toByte()))
    check(Api.relay_value(9, allBytes).contentEquals(byteArrayOf(9) + allBytes))
    check(Api.joined(allBytes, byteArrayOf(12), 9).contentEquals(allBytes + byteArrayOf(12, 9)))
    check(Api.byteCount(large) == 100000)
    check(Api.nullNative().isEmpty())

    val input = byteArrayOf(0, -128, -1)
    check(Api.rewrite(input).contentEquals(byteArrayOf(42, -128, -1)))
    check(input.contentEquals(byteArrayOf(0, -128, -1)))
    Api.setCalls(0)
    Api.consume(input)
    input.fill(22)
    val result = Api.received()
    check(result !== input)
    check(result.contentEquals(byteArrayOf(0, -128, -1)))
    result.fill(33)
    var previous = result
    repeat(128) {
        val next = Api.received()
        check(next !== previous)
        check(next.contentEquals(byteArrayOf(0, -128, -1)))
        previous = next
    }
    check(Api.getCalls() == 1)
}

fun main(args: Array<String>) {
    verifyBindings(args.single())
    println("Kotlin/JNI binding checks passed")
}
