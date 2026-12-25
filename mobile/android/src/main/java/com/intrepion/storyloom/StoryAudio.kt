package com.intrepion.storyloom

import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import org.json.JSONObject
import java.nio.ByteBuffer
import java.nio.ByteOrder

/** The validated PCM WAV data is bounded, no temporary files or external services. */
internal class StoryAudio {
    private val tracks = mutableMapOf<String, AudioTrack>()
    private var music: String? = null
    var enabled = false
    private fun stop(channel: String) {
        tracks.remove(channel)?.let { track -> track.release() }
        if (channel == "music") music = null
    }
    fun clear() {
        for (channel in tracks.keys.toList()) stop(channel)
    }
    fun sync(value: JSONObject, engine: NativeEngine, forward: Boolean) {
        if (!enabled) return
        val cues = value.getJSONObject("audio")
        for (channel in listOf("music", "sound", "voice")) {
            val id = if ((channel == "music" || forward) && !cues.isNull(channel)) cues.getString(channel) else null
            if (channel == "music" && id == music) continue
            stop(channel)
            if (id == null) continue
            val wav = engine.asset("audio|$id|")
            val info = ByteBuffer.wrap(wav).order(ByteOrder.LITTLE_ENDIAN)
            val channels = info.getShort(22).toInt()
            val rate = info.getInt(24)
            val length = wav.size - 44
            val format = AudioFormat.Builder()
                .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                .setSampleRate(rate)
                .setChannelMask(if (channels == 1) AudioFormat.CHANNEL_OUT_MONO else AudioFormat.CHANNEL_OUT_STEREO)
                .build()
            val track = AudioTrack.Builder()
                .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                .setAudioFormat(format)
                .setBufferSizeInBytes(length)
                .setTransferMode(AudioTrack.MODE_STATIC)
                .build()
            try {
                check(track.write(wav, 44, length) == length) { "Audio sample write failed" }
                if (channel == "music") check(track.setLoopPoints(0, length / (channels * 2), -1) == AudioTrack.SUCCESS) { "Audio loop failed" }
                track.setVolume(if (channel == "voice") 1f else 0.7f)
                track.play()
                tracks[channel] = track
                if (channel == "music") music = id
            } catch (e: Exception) {
                track.release()
                throw e
            }
        }
    }
}
