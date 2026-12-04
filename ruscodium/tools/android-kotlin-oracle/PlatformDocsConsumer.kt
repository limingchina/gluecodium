import com.example.sample.platformdocs.PlatformDocs as Api

fun verifyBindings(library: String) {
    System.load(library)
    check(Api.INITIAL == 7)
    check(Api.read_value(Int.MIN_VALUE) == Int.MIN_VALUE)
    check(Api.read_value(Long.MAX_VALUE) == Long.MAX_VALUE)
    Api.kotlinOnly()
    Api.cppOnly()
    Api.ignoredOnly()
    check(!Api.isEnabled())
    Api.setEnabled(true)
    check(Api.isEnabled())
    check(Api.getFixed() == 19)
    check(Api.read_index() == 0)
    Api.write_index(-17)
    check(Api.read_index() == -17)
}

fun main(args: Array<String>) {
    verifyBindings(args.single())
    println("Kotlin/JNI binding checks passed")
}
