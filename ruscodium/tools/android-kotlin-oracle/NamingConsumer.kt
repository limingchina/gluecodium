import com.example.sample.renames.Renamed_Api as Api

fun verifyBindings(library: String) {
    System.load(library)
    check(Api.RenamedValue == 0xffff_ffffL)
    check(Api.compute_value(public_arg = 42) == 21)
    check(Api.compute_value(1.25) == -1.25)
    check(Api.pick_unsigned(0xffff_ffffL) == 0xffff_ffffL)
    check(Api.pick_signed(Long.MIN_VALUE) == Long.MIN_VALUE)
    check(!Api.read_flag())
    Api.write_flag(true)
    check(Api.read_flag())
    check(Api.getCount() == 0L)
    Api.setCount(0xffff_ffffL)
    check(Api.getCount() == 0xffff_ffffL)
}

fun main(args: Array<String>) {
    verifyBindings(args.single())
    println("Kotlin/JNI binding checks passed")
}
