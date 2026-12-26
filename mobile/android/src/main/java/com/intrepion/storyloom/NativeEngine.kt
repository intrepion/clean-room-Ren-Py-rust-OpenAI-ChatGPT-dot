package com.intrepion.storyloom

import java.io.InputStream

/** One Rust session per thread; hold it only on the Android main/UI thread. */
class NativeEngine {
    companion object {
        init { System.loadLibrary("storyloom_jni") }
        private const val LIMIT = 4 * 1024 * 1024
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
    /** Verify each bounded chunk before making a replacement visible. */
    fun prepareMedia(stream: InputStream, onChunk: (ByteArray) -> Unit = {}): String {
        exchange(11)
        try {
            val buffer = ByteArray(1024 * 1024)
            while (true) {
                val count = stream.read(buffer)
                if (count < 0) break
                if (count == 0) continue
                val chunk = buffer.copyOf(count)
                exchange(12, input = chunk)
                onChunk(chunk)
            }
            return exchange(13).toString(Charsets.US_ASCII).also {
                require(it.matches(Regex("[0-9a-f]{64}"))) { "Invalid media revision" }
            }
        } catch (e: Exception) { abortMedia(); throw e }
    }
    fun preparePackaged(input: ByteArray): String = exchange(21, input=input).toString(Charsets.UTF_8)
    fun prepareRestore(input: ByteArray) { exchange(17, input = input) }
    fun activateMedia(): String = state(14)
    fun abortMedia() { exchange(15) }
    fun restoreMedia(input: ByteArray): String = state(16, input = input)
    fun rigFrame(elapsed: Int = -1): String = exchange(18, elapsed).toString(Charsets.UTF_8)
    fun videoInfo(): String = exchange(19).toString(Charsets.UTF_8)
    fun videoFrame(position: Int): ByteArray = exchange(20, position)
    fun save(): ByteArray = exchange(4)
    fun asset(key: String): ByteArray = exchange(8, input = key.toByteArray(Charsets.UTF_8))
}
