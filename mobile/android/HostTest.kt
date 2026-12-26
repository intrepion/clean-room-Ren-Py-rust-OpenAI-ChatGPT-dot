package com.intrepion.storyloom

import java.io.File

fun main(args: Array<String>) {
    val engine = NativeEngine()
    val initial = engine.state(0)
    check(initial.contains("\"kind\":\"dialogue\""))
    check(engine.state(1).contains("\"character\":\"mira\""))
    val choices = engine.state(1)
    check(choices.contains("Give Mira the letter"))
    val saved = engine.save()
    check(engine.state(2, 0).contains("seal"))
    check(engine.state(3) == choices)
    check(runCatching { engine.state(2, 99) }.isFailure)
    check(engine.state() == choices)
    check(engine.state(5, input = saved) == choices)
    check(engine.state(6) == initial)
    File(args[0]).writeBytes(saved)
    val library = File(args[1])
    val rev = library.inputStream().use { engine.prepareMedia(it) }
    check(rev.length == 64 && engine.state() == initial)
    check(engine.activateMedia().contains("Media library"))
    check(engine.state(1).contains("Second"))
    val compact = engine.save()
    check(compact.size < 256)
    check(engine.state(6).contains("Media library"))
    check(engine.restoreMedia(compact).contains("Second"))
    File(args[0] + ".media").writeBytes(compact)
    println("Kotlin JNI host: replay, rollback, rejected choice and checkpoint passed")
}
