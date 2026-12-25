package com.intrepion.storyloom

/** One Rust session per thread; hold it only on the Android main/UI thread. */
class NativeEngine {
    companion object {
        init { System.loadLibrary("storyloom_jni") }
        private const val LIMIT = 2 * 1024 * 1024
    }
    private val owner = Thread.currentThread()
    private external fun nativeExchange(operation: Int, argument: Int, input: ByteArray): ByteArray
    fun exchange(operation: Int, argument: Int = 0, input: ByteArray = byteArrayOf()): ByteArray {
        check(Thread.currentThread() === owner) { "Story runtime must remain on its owner thread" }
        require(input.size <= LIMIT) { "Input exceeds size limit" }
        val output = nativeExchange(operation, argument, input)
        check(output.isNotEmpty()) { "Missing native status" }
        val bytes = output.copyOfRange(1, output.size)
        check(output[0] == 0.toByte()) { bytes.toString(Charsets.UTF_8) }
        return bytes
    }
    fun state(operation: Int = 9, argument: Int = 0, input: ByteArray = byteArrayOf()): String =
        exchange(operation, argument, input).toString(Charsets.UTF_8)
    fun save(): ByteArray = exchange(4)
    fun asset(key: String): ByteArray = exchange(8, input = key.toByteArray(Charsets.UTF_8))
}
