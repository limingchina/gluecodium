import com.example.sample.members.ConstantsOnly
import com.example.sample.members.PropertyOnly
import com.example.sample.members.StaticMembers as Api

fun verifyStaticMembers(library: String) {
    System.load(library)
    check(Api.ENABLED_DEFAULT)
    check(Api.SMALLEST_BYTE == Byte.MIN_VALUE)
    check(Api.MAXIMUM_UNSIGNED_BYTE == 255.toShort())
    check(Api.SMALLEST_SHORT == Short.MIN_VALUE)
    check(Api.MAXIMUM_UNSIGNED_SHORT == 65535)
    check(Api.SMALLEST_INT == Int.MIN_VALUE)
    check(Api.MAXIMUM_UNSIGNED_INT == 0xffff_ffffL)
    check(Api.MINIMUM_TEST_LONG == -Long.MAX_VALUE)
    check(Api.MAXIMUM_TEST_UNSIGNED_LONG == Long.MAX_VALUE)
    check(Api.FLOAT_VALUE == -1.25f)
    check(Api.DOUBLE_VALUE == 3.5)
    check(Api.FLOAT_INFINITY == Float.POSITIVE_INFINITY)
    check(Api.FLOAT_NAN.isNaN())
    check(Api.DOUBLE_INFINITY == Double.NEGATIVE_INFINITY)
    check(ConstantsOnly.DEFAULT_COUNT == 17)
    check(PropertyOnly.getTemperature() == (-42).toByte())

    check(Api.getCount() == 0L)
    Api.setCount(0xffff_ffffL)
    check(Api.getCount() == 0xffff_ffffL)
    check(!Api.isIsReady())
    Api.setIsReady(true)
    check(Api.isIsReady())
    check(Api.getFixedOffset() == Long.MIN_VALUE)
    Api.setThreshold(-0.0f)
    check(Api.getThreshold().toBits() == (-0.0f).toBits())
    Api.setThreshold(Float.POSITIVE_INFINITY)
    check(Api.getThreshold() == Float.POSITIVE_INFINITY)
    Api.setBits(-1L)
    check(Api.getBits() == -1L)
    check(Api.isSame(Int.MIN_VALUE, Int.MIN_VALUE))
    check(!Api.isSame(0, 1))
}

fun main(args: Array<String>) {
    verifyStaticMembers(args.single())
    println("Static member JNI checks passed")
}
