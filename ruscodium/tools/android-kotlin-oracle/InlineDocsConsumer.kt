import com.example.sample.inlinedocs.InlineDocs as Api

fun verifyBindings(library: String) {
    System.load(library)
    check(Api.DEFAULT_COUNT == 7)
    check(Api.evaluate(Int.MIN_VALUE) == Int.MIN_VALUE)
    check(Api.decode(Long.MAX_VALUE) == Long.MAX_VALUE)
    Api.ignoredOnly()
    check(Api.getCount() == 0)
    Api.setCount(-17)
    check(Api.getCount() == -17)
    check(!Api.isReady())
    Api.setReady(true)
    check(Api.isReady())
    check(Api.read_fixed())
}

fun main(args: Array<String>) {
    verifyBindings(args.single())
    println("Kotlin/JNI binding checks passed")
}
