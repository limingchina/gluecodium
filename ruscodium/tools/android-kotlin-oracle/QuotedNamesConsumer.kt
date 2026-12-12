import com.example.sample.quoted.Class as Api

fun verifyBindings(library: String) {
    System.load(library)
    check(Api.CONST == 7)
    check(Api.do_read(Int.MIN_VALUE) == Int.MIN_VALUE)
    check(Api.do_read(Long.MAX_VALUE) == Long.MAX_VALUE)
    check(Api.throws(false))
    check(!Api.throws(true))
    check(Api.getProperty() == 0)
    Api.setProperty(19)
    check(Api.getProperty() == 19)
}

fun main(args: Array<String>) {
    verifyBindings(args.single())
    println("Kotlin/JNI binding checks passed")
}
