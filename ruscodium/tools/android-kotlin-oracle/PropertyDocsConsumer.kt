import com.example.sample.propdocs.PropertyDocs as Api

fun verifyBindings(library: String) {
    System.load(library)
    check(Api.getCount() == 0)
    Api.setCount(Int.MIN_VALUE)
    check(Api.getCount() == Int.MIN_VALUE)
    check(!Api.read_enabled())
    Api.write_enabled(true)
    check(Api.read_enabled())
    check(Api.getFixedOffset() == Long.MIN_VALUE)
    check(Api.getIndex() == 0)
    Api.setIndex(Int.MAX_VALUE)
    check(Api.getIndex() == Int.MAX_VALUE)
}

fun main(args: Array<String>) {
    verifyBindings(args.single())
    println("Kotlin/JNI binding checks passed")
}
