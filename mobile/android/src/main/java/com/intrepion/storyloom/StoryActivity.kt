package com.intrepion.storyloom

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.os.Bundle
import android.util.AtomicFile
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.InputStream
import java.io.FileOutputStream
import java.nio.file.Files
import java.nio.file.StandardCopyOption

private const val FILE_LIMIT = 4 * 1024 * 1024
private fun boundedRead(stream: InputStream): ByteArray {
    val out = ByteArrayOutputStream()
    val buffer = ByteArray(8192)
    while (true) {
        val count = stream.read(buffer)
        if (count < 0) break
        require(out.size() + count <= FILE_LIMIT) { "File exceeds size limit" }
        out.write(buffer, 0, count)
    }
    return out.toByteArray()
}

class StoryActivity : Activity() {
    private lateinit var engine: NativeEngine
    private lateinit var saveFile: AtomicFile
    private lateinit var root: LinearLayout
    private lateinit var scroll: ScrollView
    private lateinit var stage: StageView
    private lateinit var story: LinearLayout
    private lateinit var status: TextView
    private lateinit var back: Button
    private var pendingExport: ByteArray? = null
    private val audio = StoryAudio()
    private var latest: JSONObject? = null
    private lateinit var audioStatus: TextView
    private fun updateAudio(forward: Boolean) {
        try {
            latest?.let { audio.sync(it, engine, forward) }
            audioStatus.text = ""
        } catch (e: Exception) { audioStatus.text = "Audio: ${e.message}" }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        engine = NativeEngine()
        saveFile = AtomicFile(File(filesDir, "storyloom-checkpoint.json"))
        root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(16), dp(16), dp(16), dp(16)) }
        root.addView(TextView(this).apply { text = "Storyloom"; textSize = 22f })
        stage = StageView(this).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
        root.addView(stage, LinearLayout.LayoutParams(-1, dp(220)))
        scroll = ScrollView(this)
        story = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        scroll.addView(story)
        root.addView(scroll, LinearLayout.LayoutParams(-1, 0, 1f))
        val controls = LinearLayout(this)
        back = button("Back") { act(3) }
        controls.addView(back)
        controls.addView(button("Restart") { act(6) })
        controls.addView(button("Open") {
            startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply { type = "*/*"; addCategory(Intent.CATEGORY_OPENABLE) }, 1)
        })
        controls.addView(button("Export") {
            try {
                pendingExport = engine.save()
                startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                    type = "application/json"; addCategory(Intent.CATEGORY_OPENABLE)
                    putExtra(Intent.EXTRA_TITLE, "storyloom-checkpoint.json")
                }, 2)
            } catch (e: Exception) { status.text = e.message }
        })
        root.addView(controls)
        val audioToggle=Button(this).apply { text="Enable audio"; setOnClickListener {
            audio.enabled=!audio.enabled
            text=if(audio.enabled) "Disable audio" else "Enable audio"
            if(audio.enabled) updateAudio(false) else { audio.clear(); audioStatus.text="" }
        } }
        root.addView(audioToggle)
        audioStatus=TextView(this)
        root.addView(audioStatus)
        status = TextView(this).apply { accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE }
        root.addView(status)
        setContentView(root)
        try {
            if (saveFile.baseFile.exists()) restoreSaved(saveFile.openRead().use { boundedRead(it) })
            else replace(0)
        } catch (e: Exception) {
            status.text = "Saved story could not be opened: ${e.message}"
            replace(0)
        }
    }
    private fun dp(value: Int) = (value * resources.displayMetrics.density).toInt()
    private fun button(label: String, handler: () -> Unit) = Button(this).apply {
        text = label
        minHeight = dp(48)
        setOnClickListener { handler() }
    }
    private fun replace(op: Int, input: ByteArray = byteArrayOf()) {
        showReplacement(JSONObject(engine.state(op, input = input)), op == 0 || op == 7)
    }
    private fun showReplacement(value: JSONObject, forward: Boolean) {
        stage.clear()
        audio.clear()
        render(value)
        animateStage(value, forward)
        updateAudio(forward)
    }
    private fun mediaFile(revision: String): File {
        require(revision.matches(Regex("[0-9a-f]{64}"))) { "Invalid media revision" }
        return File(filesDir, "media-$revision.slb")
    }
    private fun checkpointRevision(bytes: ByteArray): String? {
        val obj = JSONObject(bytes.toString(Charsets.UTF_8))
        return if (obj.optString("format") == "storyloom-media-checkpoint-v1") obj.getString("revision") else null
    }
    private fun restoreSaved(bytes: ByteArray) {
        val revision = checkpointRevision(bytes)
        if (revision == null) { replace(5, bytes); return }
        try {
            val actual = mediaFile(revision).inputStream().use { engine.prepareMedia(it) }
            require(actual == revision) { "Stored media revision mismatch" }
            engine.prepareRestore(bytes)
            showReplacement(JSONObject(engine.activateMedia()), false)
        } catch (e: Exception) { engine.abortMedia(); throw e }
    }
    private fun importMedia(stream: InputStream) {
        val temp = File.createTempFile("storyloom-import-", ".slb", filesDir)
        try {
            val revision = FileOutputStream(temp).use { output ->
                val id = engine.prepareMedia(stream) { output.write(it) }
                output.fd.sync()
                id
            }
            // Store by verified revision before activating; previous revisions and saves remain intact.
            Files.move(temp.toPath(), mediaFile(revision).toPath(), StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING)
            showReplacement(JSONObject(engine.activateMedia()), true)
        } catch (e: Exception) { engine.abortMedia(); throw e }
        finally { temp.delete() }
    }
    private fun importDocument(input: InputStream) {
        val stream = input.buffered()
        stream.mark(4)
        val header = ByteArray(4)
        var used = 0
        while (used < header.size) {
            val n = stream.read(header, used, header.size - used)
            if (n < 0) break
            used += n
        }
        stream.reset()
        if (used == 4 && header.contentEquals("SLB1".toByteArray(Charsets.US_ASCII))) {
            importMedia(stream)
        } else {
            val bytes = boundedRead(stream)
            if (checkpointRevision(bytes) != null) restoreSaved(bytes)
            else try { replace(5, bytes) } catch (_: Exception) { replace(7, bytes) }
        }
    }
    private fun animateStage(value: JSONObject?, forward: Boolean) {
        stage.animate().cancel()
        stage.alpha = 1f
        stage.translationX = 0f
        if (!forward || value == null || !android.animation.ValueAnimator.areAnimatorsEnabled()) return
        val duration = value.getInt("transitionDurationMs").toLong()
        val kind = value.getString("transition")
        if (duration <= 0 || kind == "cut") return
        stage.alpha = if (kind == "dissolve") .05f else .2f
        stage.translationX = if (kind == "slide") dp(32).toFloat() else 0f
        stage.animate().alpha(1f).translationX(0f).setDuration(duration).start()
    }
    private fun save() {
        val output = saveFile.startWrite()
        try {
            output.write(engine.save())
            saveFile.finishWrite(output)
        } catch (e: Exception) {
            saveFile.failWrite(output)
            throw e
        }
    }
    private fun act(op: Int, arg: Int = 0) {
        try {
            val value = JSONObject(engine.state(op, arg))
            render(value)
            animateStage(value, op == 1 || op == 2 || op == 6)
            save()
            updateAudio(op == 1 || op == 2 || op == 6)
            status.text = ""
        } catch (e: Exception) { status.text = e.message }
    }
    private fun render(value: JSONObject) {
        latest = value
        val storyFirst = value.getString("panel") == "top"
        val desiredStageIndex = if (storyFirst) 2 else 1
        if (root.indexOfChild(stage) != desiredStageIndex) {
            val params = stage.layoutParams
            root.removeView(stage)
            root.addView(stage, desiredStageIndex, params)
        }
        stage.update(value, engine)
        story.removeAllViews()
        val theme = value.getString("theme")
        story.setBackgroundColor(when(theme) {
            "midnight" -> Color.rgb(15, 25, 56)
            "rose" -> Color.rgb(59, 20, 38)
            else -> Color.TRANSPARENT
        })
        val locales = value.getJSONArray("locales")
        if (locales.length() > 1) {
            val names = Array(locales.length()) { locales.getString(it) }
            story.addView(button("Language: " + value.getString("locale")) {
                android.app.AlertDialog.Builder(this).setTitle("Story language").setItems(names) { _, index ->
                    try { render(JSONObject(engine.state(10, input = names[index].toByteArray(Charsets.UTF_8)))) }
                    catch (e: Exception) { status.text = e.message }
                }.show()
            })
        }
        fun label(content: String, size: Float) = TextView(this).apply {
            text = content; textSize = size
            if (theme != "classic") setTextColor(Color.WHITE)
        }
        when (value.getString("kind")) {
            "dialogue" -> {
                story.addView(label(value.getString("speaker"), 20f))
                story.addView(label(value.getString("text"), 18f))
                story.addView(button("Continue") { act(1) })
            }
            "choices" -> {
                val choices = value.getJSONArray("choices")
                story.addView(label(value.getString("screenTitle").ifEmpty { "Choose a path" }, 20f))
                if (value.getString("screenPrompt").isNotEmpty()) story.addView(label(value.getString("screenPrompt"), 18f))
                for (i in 0 until choices.length()) story.addView(button(choices.getString(i)) { act(2, i) })
            }
            else -> story.addView(label("The End", 24f))
        }
        back.isEnabled = value.getBoolean("canRollback")
    }
    override fun onPause() { audio.clear(); animateStage(null, false); super.onPause() }
    override fun onResume() { super.onResume(); if (::audioStatus.isInitialized) updateAudio(false) }
    override fun onDestroy() { audio.clear(); super.onDestroy() }
    @Deprecated("Uses the platform document picker without external dependencies")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        val export = pendingExport
        if (requestCode == 2) pendingExport = null
        if (resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        try {
            if (requestCode == 1) {
                contentResolver.openInputStream(uri)?.use { importDocument(it) } ?: error("Could not read file")
                save()
            } else if (requestCode == 2) {
                contentResolver.openOutputStream(uri, "wt")?.use { it.write(export ?: engine.save()) } ?: error("Could not write file")
            }
            status.text = ""
        } catch (e: Exception) { status.text = e.message }
    }
}
private class StageView(context: Context) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val visible = mutableMapOf<String, Bitmap>()
    private var scene: JSONObject? = null
    fun clear() { visible.clear() }
    fun update(value: JSONObject, engine: NativeEngine) {
        scene = value
        val keys = mutableSetOf("background|${value.getString("background")}|")
        val sprites = value.getJSONArray("sprites")
        for (i in 0 until sprites.length()) {
            val s = sprites.getJSONObject(i)
            keys.add("sprite|${s.getString("character")}|${s.getString("pose")}")
        }
        visible.keys.retainAll(keys)
        val mappings = value.getJSONArray("assetKeys")
        for (i in 0 until mappings.length()) {
            val key = mappings.getString(i)
            if (key in keys && key !in visible) {
                val png = engine.asset(key)
                BitmapFactory.decodeByteArray(png, 0, png.size)?.let { visible[key] = it }
            }
        }
        invalidate()
    }
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val value = scene ?: return
        val w = width.toFloat()
        val h = height.toFloat()
        var opacity=255
        fun rect(x: Float, y: Float, rw: Float, rh: Float, color: Int) {
            paint.color = color
            paint.alpha=opacity
            canvas.drawRect(x*w,y*h,(x+rw)*w,(y+rh)*h,paint)
        }
        fun image(bitmap: Bitmap, x: Float, y: Float, rw: Float, rh: Float) {
            paint.color = Color.WHITE
            paint.alpha=opacity
            canvas.drawBitmap(bitmap, null, android.graphics.RectF(x*w,y*h,(x+rw)*w,(y+rh)*h), paint)
        }
        val background = value.getString("background")
        val custom = visible["background|$background|"]
        if (custom != null) image(custom,0f,0f,1f,1f)
        else {
            canvas.drawColor(if (background == "morning") Color.rgb(199,135,97) else Color.rgb(48,84,105))
            rect(0f,.58f,1f,.42f,Color.rgb(43,69,82))
            rect(.76f,.12f,.12f,.53f,Color.rgb(56,56,66))
            rect(.77f,.13f,.10f,.06f,Color.rgb(247,194,87))
        }
        val sprites = value.getJSONArray("sprites")
        for (i in 0 until sprites.length()) {
            val sprite = sprites.getJSONObject(i)
            val center = when (sprite.getString("slot")) { "left" -> .22f; "right" -> .78f; else -> .5f }
            val t=sprite.getJSONObject("transform")
            val factor=t.getInt("scale")/100f
            opacity=t.getInt("opacity")*255/100
            val checkpoint=canvas.save()
            canvas.translate(t.getInt("x")*w/100f,t.getInt("y")*h/100f)
            canvas.scale(factor,factor,center*w,h)
            val art = visible["sprite|${sprite.getString("character")}|${sprite.getString("pose")}"]
            if (art != null) {
                val ratio = art.width.toFloat()/art.height
                val rw = minOf(.48f,.9f*ratio*h/w.coerceAtLeast(1f))
                image(art,center-rw/2,.1f,rw,.9f)
            } else {
                rect(center-.10f,.31f,.20f,.28f,Color.rgb(194,122,87))
                rect(center-.12f,.57f,.24f,.43f,Color.rgb(77,115,122))
                rect(center-.11f,.26f,.22f,.11f,Color.rgb(46,36,36))
                rect(center-.05f,.43f,.025f,.018f,Color.rgb(31,26,26))
                rect(center+.025f,.43f,.025f,.018f,Color.rgb(31,26,26))
            }
            canvas.restoreToCount(checkpoint)
            opacity=255
        }
    }
}
