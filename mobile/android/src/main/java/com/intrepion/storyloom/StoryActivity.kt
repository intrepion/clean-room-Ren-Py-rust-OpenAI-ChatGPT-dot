package com.intrepion.storyloom

import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.AtomicFile
import android.view.View
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.ProgressBar
import android.widget.SeekBar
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

private data class AuthoredWidget(val kind:String,val id:String,val x:Int,val y:Int,val w:Int,val h:Int,
    val text:String,val arg:Int,val count:Int,val value:Int,val max:Int,val asset:String)
private data class AuthoredUI(val layout:String,val panel:Int,val ink:Int,val accent:Int,val scale:Int,val widgets:List<AuthoredWidget>){
    companion object {
        fun parse(wire:String):AuthoredUI? {
            if(wire.isEmpty())return null
            val rows=wire.lines();val h=rows.first().split('|')
            val widgets=rows.drop(1).map{line->
                val p=line.split('|')
                AuthoredWidget(p[0],p[1],p[2].toInt(),p[3].toInt(),p[4].toInt(),p[5].toInt(),p[6],p[7].toInt(),p[8].toInt(),p[9].toInt(),p[10].toInt(),p.getOrElse(11){""})
            }
            return AuthoredUI(h[0],Color.parseColor(h[1]),Color.parseColor(h[2]),Color.parseColor(h[3]),h[4].toInt(),widgets)
        }
    }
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
    private var video: StoryVideoPanel? = null
    private val reading=Handler(Looper.getMainLooper())
    private var playback="Manual"
    private var pacing="Instant"
    private var readingText:TextView?=null
    private var typing=false
    private var playbackActive=false
    private val protectedControls=mutableListOf<Button>()
    private lateinit var playbackButton:Button
    private lateinit var pacingButton:Button
    private lateinit var galleryButton:Button
    private lateinit var returnButton:Button
    private val packaged by lazy { assets.list("")?.contains("game-info.json") == true }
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
        root.addView(TextView(this).apply { text = applicationInfo.loadLabel(packageManager); textSize = 22f })
        stage = StageView(this).apply { importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
        root.addView(stage, LinearLayout.LayoutParams(-1, dp(220)))
        scroll = ScrollView(this)
        story = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        scroll.addView(story)
        root.addView(scroll, LinearLayout.LayoutParams(-1, 0, 1f))
        val controls = LinearLayout(this)
        back = button("Back") { act(3) }
        controls.addView(back)
        controls.addView(button("Restart") { act(6) }.also{protectedControls.add(it)})
        if(!packaged) controls.addView(button("Open") {
            stopReading();startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply { type = "*/*"; addCategory(Intent.CATEGORY_OPENABLE) }, 1)
        }.also{protectedControls.add(it)})
        controls.addView(button("Export") {
            stopReading();try {
                pendingExport = engine.save()
                startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                    type = "application/json"; addCategory(Intent.CATEGORY_OPENABLE)
                    putExtra(Intent.EXTRA_TITLE, "storyloom-checkpoint.json")
                }, 2)
            } catch (e: Exception) { status.text = e.message }
        }.also{protectedControls.add(it)})
        root.addView(controls)
        root.addView(button("Save slots") { stopReading();showSlots() }.also{protectedControls.add(it)})
        val readingControls=LinearLayout(this)
        playbackButton=button("Manual"){
            stopReading();AlertDialog.Builder(this).setTitle("Reading mode").setItems(arrayOf("Manual","Auto-forward","Skip-read")){_,index->
                playback=arrayOf("Manual","Auto-forward","Skip-read")[index];playbackButton.text=playback;scheduleReading(true)
            }.show()
        }
        pacingButton=button("Instant"){
            stopReading();AlertDialog.Builder(this).setTitle("Text speed").setItems(arrayOf("Instant","Readable","Slow")){_,index->
                pacing=arrayOf("Instant","Readable","Slow")[index];pacingButton.text=pacing;scheduleReading()
            }.show()
        }
        readingControls.addView(playbackButton);readingControls.addView(pacingButton)
        galleryButton=button("Gallery"){stopReading();showGallery()}
        readingControls.addView(galleryButton);root.addView(readingControls)
        returnButton=button("Return to story"){act(26)}
        returnButton.visibility=View.GONE
        root.addView(returnButton)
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
            else {freshGame();if(packaged)save()}
        } catch (e: Exception) {
            status.text = "Story could not be opened: ${e.message}"
            if(!packaged)replace(0)
        }
    }
    private fun freshGame(){
        if(!packaged){replace(0);return}
        val name=assets.open("game-info.json").use{engine.preparePackaged(boundedRead(it))}
        try{
            assets.open(name).use{if(name=="game.slb")importMedia(it) else replace(22,boundedRead(it))}
        }catch(e:Exception){engine.abortMedia();throw e}
    }
    private fun dp(value: Int) = (value * resources.displayMetrics.density).toInt()
    private fun button(label: String, handler: () -> Unit) = Button(this).apply {
        text = label
        minHeight = dp(48)
        setOnClickListener { handler() }
    }
    private fun replace(op: Int, input: ByteArray = byteArrayOf()) {
        showReplacement(JSONObject(engine.state(op, input = input)), op == 0 || op == 7 || op == 22)
    }
    private fun profileFile(scope:String):AtomicFile{
        require(scope.matches(Regex("[0-9a-f]{64}"))){"Invalid profile scope"}
        return AtomicFile(File(filesDir,"storyloom-profile-$scope.json"))
    }
    private fun restoreProgress(state:JSONObject):JSONObject{
        return try {
            val file=profileFile(state.getString("profileScope"))
            if(file.baseFile.exists())JSONObject(engine.state(24,input=file.openRead().use{boundedRead(it)})) else state
        }catch(e:Exception){status.text="Progress could not be restored: ${e.message}";state}
    }
    private fun persistProgress(state:JSONObject){
        val file=profileFile(state.getString("profileScope"))
        val out=file.startWrite()
        try{out.write(engine.exchange(23));file.finishWrite(out)}catch(e:Exception){file.failWrite(out);throw e}
    }
    private fun stopReading(){
        reading.removeCallbacksAndMessages(null);typing=false;playback="Manual"
        if(::playbackButton.isInitialized)playbackButton.text=playback
        latest?.let{readingText?.text=it.getString("text")}
    }
    private fun scheduleReading(immediate:Boolean=false){
        reading.removeCallbacksAndMessages(null);typing=false
        val state=latest?:return
        if(!playbackActive || state.getString("kind")!="dialogue"){stopReading();return}
        val full=state.getString("text")
        if(state.getString("videoWire").isNotEmpty()){playback="Manual";playbackButton.text=playback}
        if(playback=="Skip-read"){
            if(!state.getBoolean("read") || state.getBoolean("replaying")){stopReading();return}
            readingText?.text=full
            reading.postDelayed({act(1,fromTimer=true)},130);return
        }
        val interval=if(!android.animation.ValueAnimator.areAnimatorsEnabled() || immediate)0L else when(pacing){"Readable"->28L;"Slow"->65L;else->0L}
        fun afterText(){
            typing=false
            if(playback=="Auto-forward" && !state.getBoolean("replaying"))
                reading.postDelayed({act(1,fromTimer=true)},(900L+full.codePointCount(0,full.length)*55L).coerceIn(1200L,20000L))
        }
        if(interval==0L){readingText?.text=full;afterText();return}
        typing=true
        var offset=0
        readingText?.text=""
        val reveal=object:Runnable{
            override fun run(){
                if(offset>=full.length){afterText();return}
                offset=full.offsetByCodePoints(offset,1)
                readingText?.text=full.substring(0,offset)
                reading.postDelayed(this,interval)
            }
        }
        reading.postDelayed(reveal,interval)
    }
    private fun showGallery(){
        val entries=latest?.getJSONArray("gallery")?:return
        val labels=(0 until entries.length()).map{i->
            val row=entries.getJSONObject(i)
            if(row.getBoolean("unlocked"))row.getString("title") else "Locked memory ${i+1}"
        }.toTypedArray()
        AlertDialog.Builder(this).setTitle("Gallery").setItems(labels){_,index->
            val item=entries.getJSONObject(index)
            if(!item.getBoolean("unlocked")){status.text="Explore other routes to discover this memory.";return@setItems}
            val content=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(dp(16),dp(12),dp(16),dp(12))}
            try{
                val bytes=engine.asset("background|${item.getString("background")}|")
                val bitmap=BitmapFactory.decodeByteArray(bytes,0,bytes.size)
                if(bitmap!=null)content.addView(ImageView(this).apply{setImageBitmap(bitmap);scaleType=ImageView.ScaleType.FIT_CENTER;contentDescription=item.getString("title")},LinearLayout.LayoutParams(-1,dp(180)))
            }catch(_:Exception){}
            content.addView(TextView(this).apply{text=item.getString("description");textSize=16f})
            AlertDialog.Builder(this).setTitle(labels[index]).setView(content).setPositiveButton("Replay memory"){_,_->act(25,index)}.setNegativeButton("Cancel",null).show()
        }.setNegativeButton("Close",null).show()
    }
    private fun showReplacement(value: JSONObject, forward: Boolean) {
        stopReading();stage.clear()
        audio.clear()
        render(restoreProgress(value))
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
        stage.animateRig(forward && value != null && android.animation.ValueAnimator.areAnimatorsEnabled())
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
    private fun slotFile(slot: Int): AtomicFile {
        val label = if (slot == 0) "quick" else "slot-$slot"
        return AtomicFile(File(filesDir, "storyloom-$label.json"))
    }
    private fun showSlots() {
        AlertDialog.Builder(this).setTitle("Save slots")
            .setItems(arrayOf("Save", "Load")) { _, action ->
                val labels = (0..6).map { slot ->
                    val label = if (slot == 0) "Quick save" else "Slot $slot"
                    if (slotFile(slot).baseFile.exists()) label else "$label (empty)"
                }.toTypedArray()
                AlertDialog.Builder(this).setTitle(if (action == 0) "Save to" else "Load")
                    .setItems(labels) { _, slot ->
                        try {
                            val file = slotFile(slot)
                            if (action == 0) {
                                saveTo(file)
                                status.text = "Saved: ${labels[slot]}"
                            } else {
                                require(file.baseFile.exists()) { "Save slot is empty." }
                                restoreSaved(file.openRead().use { boundedRead(it) })
                                save()
                                status.text = "Restored: ${labels[slot]}"
                            }
                        } catch (e: Exception) { status.text = e.message }
                    }.setNegativeButton("Cancel", null).show()
            }.setNegativeButton("Cancel", null).show()
    }
    private fun save() = saveTo(saveFile)
    private fun saveTo(file: AtomicFile) {
        val output = file.startWrite()
        try {
            output.write(engine.save())
            file.finishWrite(output)
        } catch (e: Exception) {
            file.failWrite(output)
            throw e
        }
    }
    private fun act(op: Int, arg: Int = 0,fromTimer:Boolean=false) {
        if(op==1 && typing && !fromTimer){stopReading();return}
        val wasReplay=latest?.optBoolean("replaying")==true
        reading.removeCallbacksAndMessages(null);typing=false
        try {
            val value = JSONObject(engine.state(op, arg))
            render(value)
            val replay=value.getBoolean("replaying")
            val forward=(op==1||op==2||op==6) && !(wasReplay && !replay)
            animateStage(value,forward)
            if(!wasReplay && !replay){save();if(op==1||op==2)persistProgress(value)}
            if(value.getString("kind")!="dialogue" || op==3 || op==6 || op==25 || op==26 || (wasReplay && !replay))stopReading()
            else scheduleReading()
            updateAudio(forward)
            status.text = ""
        } catch (e: Exception) { status.text = e.message }
    }
    private fun render(value: JSONObject) {
        latest = value
        readingText=null
        val replay=value.getBoolean("replaying")
        protectedControls.forEach{it.isEnabled=!replay}
        playbackButton.isEnabled=!replay && value.getString("kind")=="dialogue"
        galleryButton.isEnabled=!replay && value.getJSONArray("gallery").length()>0
        returnButton.visibility=if(replay)View.VISIBLE else View.GONE
        val storyFirst = value.getString("panel") == "top"
        val desiredStageIndex = if (storyFirst) 2 else 1
        if (root.indexOfChild(stage) != desiredStageIndex) {
            val params = stage.layoutParams
            root.removeView(stage)
            root.addView(stage, desiredStageIndex, params)
        }
        stage.update(value, engine)
        video?.stop();video=null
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
                    try { stopReading();render(JSONObject(engine.state(10, input = names[index].toByteArray(Charsets.UTF_8)))) }
                    catch (e: Exception) { status.text = e.message }
                }.show()
            })
        }
        fun label(content: String, size: Float) = TextView(this).apply {
            text = content; textSize = size
            if (theme != "classic") setTextColor(Color.WHITE)
        }
        val cue=value.optString("videoWire")
        if(cue.isNotEmpty()){
            video=StoryVideoPanel(this,engine,cue,value.getJSONArray("assetKeys"))
            story.addView(video)
        }
        fun narrative(content:String):TextView=label(content,18f).apply{
            val typography=value.optString("typographyWire","classic|auto|100").split('|')
            val scale=typography.getOrNull(2)?.toFloatOrNull()?:100f
            textSize=18f*scale/100f
            textDirection=View.TEXT_DIRECTION_FIRST_STRONG
            typeface=when(typography.firstOrNull()){"serif"->android.graphics.Typeface.SERIF;"mono"->android.graphics.Typeface.MONOSPACE;else->android.graphics.Typeface.SANS_SERIF}
            textAlignment=when(typography.getOrNull(1)){"center"->View.TEXT_ALIGNMENT_CENTER;"end"->View.TEXT_ALIGNMENT_TEXT_END;else->View.TEXT_ALIGNMENT_TEXT_START}
        }
        val custom=AuthoredUI.parse(value.optString("uiWire"))
        if(custom!=null){
            if(value.getString("kind")=="dialogue"){
                story.addView(label(value.getString("speaker"),20f));story.addView(narrative(value.getString("text")).also{readingText=it})
            }else{
                if(value.getString("screenTitle").isNotEmpty())story.addView(label(value.getString("screenTitle"),20f))
                if(value.getString("screenPrompt").isNotEmpty())story.addView(narrative(value.getString("screenPrompt")))
            }
            story.addView(authoredControls(custom,value))
        }else when (value.getString("kind")) {
            "dialogue" -> {
                story.addView(label(value.getString("speaker"), 20f))
                story.addView(narrative(value.getString("text")).also{readingText=it})
                story.addView(button("Continue") { act(1) })
            }
            "choices" -> {
                val choices = value.getJSONArray("choices")
                story.addView(label(value.getString("screenTitle").ifEmpty { "Choose a path" }, 20f))
                if (value.getString("screenPrompt").isNotEmpty()) story.addView(narrative(value.getString("screenPrompt")))
                for (i in 0 until choices.length()) story.addView(button(choices.getString(i)) { act(2, i) })
            }
            else -> story.addView(label("The End", 24f))
        }
        back.isEnabled = value.getBoolean("canRollback")
    }
    private fun authoredControls(ui:AuthoredUI,value:JSONObject):View {
        val choices=value.getJSONArray("choices")
        val typography=value.optString("typographyWire","classic|auto|100").split('|')
        val typeScale=typography.getOrNull(2)?.toFloatOrNull()?:100f
        val family=when(typography.firstOrNull()){"serif"->android.graphics.Typeface.SERIF;"mono"->android.graphics.Typeface.MONOSPACE;else->android.graphics.Typeface.SANS_SERIF}
        fun title(text:String)=TextView(this).apply{textSize=16f*ui.scale*typeScale/10000f;this.text=text;setTextColor(ui.ink);typeface=family;textDirection=View.TEXT_DIRECTION_FIRST_STRONG}
        fun styled(text:String,onClick:()->Unit)=button(text,onClick).apply{
            setTextColor(ui.ink);textSize=16f*ui.scale*typeScale/10000f;typeface=family;textDirection=View.TEXT_DIRECTION_FIRST_STRONG
            backgroundTintList=android.content.res.ColorStateList.valueOf(Color.rgb(
                (Color.red(ui.panel)*4+Color.red(ui.accent))/5,
                (Color.green(ui.panel)*4+Color.green(ui.accent))/5,
                (Color.blue(ui.panel)*4+Color.blue(ui.accent))/5))
        }
        fun cell(w:AuthoredWidget):View {
            val container=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(dp(4),dp(4),dp(4),dp(4))}
            when(w.kind){
                "choice"->container.addView(styled(w.text){act(2,w.arg)})
                "advance"->container.addView(styled(w.text){act(1)})
                "progress"->{
                    container.addView(title("${w.text} · ${w.value}/${w.max}"))
                    container.addView(ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal).apply{
                        max=w.max;progress=w.value;contentDescription=w.text
                        progressTintList=android.content.res.ColorStateList.valueOf(ui.accent)
                    })
                }
                "image"->{
                    val key="background|${w.asset}|"
                    val keys=value.getJSONArray("assetKeys")
                    if((0 until keys.length()).any{keys.getString(it)==key}){
                        val bytes=engine.asset(key)
                        val image=BitmapFactory.decodeByteArray(bytes,0,bytes.size)
                        if(image!=null)container.addView(ImageView(this).apply{
                            setImageBitmap(image);scaleType=ImageView.ScaleType.FIT_CENTER;contentDescription=w.text
                        },LinearLayout.LayoutParams(-1,dp(120)))
                    }
                    container.addView(title(w.text))
                }
                "slider"->{
                    container.addView(title(w.text))
                    val slider=SeekBar(this).apply{max=w.count-1;progress=0;contentDescription=w.text}
                    val submit=styled("Submit: "+choices.getString(w.arg)){act(2,w.arg+slider.progress)}
                    slider.setOnSeekBarChangeListener(object:SeekBar.OnSeekBarChangeListener{
                        override fun onProgressChanged(bar:SeekBar,progress:Int,fromUser:Boolean){
                            val selected=choices.getString(w.arg+progress);submit.text="Submit: "+selected;bar.contentDescription=w.text+": "+selected
                        }
                        override fun onStartTrackingTouch(bar:SeekBar){}
                        override fun onStopTrackingTouch(bar:SeekBar){}
                    })
                    container.addView(slider);container.addView(submit)
                }
                else->container.addView(title(w.text))
            }
            return container
        }
        val wide=resources.configuration.screenWidthDp>=600
        if(wide&&ui.layout=="anchor"){
            val frame=FrameLayout(this).apply{setBackgroundColor(ui.panel)}
            val width=resources.displayMetrics.widthPixels-dp(32);val height=dp(360)
            frame.layoutParams=LinearLayout.LayoutParams(-1,height)
            for(w in ui.widgets){
                frame.addView(cell(w),FrameLayout.LayoutParams(width*w.w/1000,height*w.h/1000).apply{
                    leftMargin=width*w.x/1000;topMargin=height*w.y/1000
                })
            }
            return frame
        }
        return LinearLayout(this).apply{
            orientation=LinearLayout.VERTICAL;setBackgroundColor(ui.panel);setPadding(dp(4),dp(4),dp(4),dp(4))
            if(wide&&(ui.layout=="row"||ui.layout=="grid")){
                for(group in ui.widgets.groupBy{it.y}.values){
                    addView(LinearLayout(this@StoryActivity).apply{
                        orientation=LinearLayout.HORIZONTAL
                        for(w in group)addView(cell(w),LinearLayout.LayoutParams(0,-2,w.w.toFloat()))
                    })
                }
            }else for(w in ui.widgets)addView(cell(w),LinearLayout.LayoutParams(-1,-2))
        }
    }
    override fun onPause() { playbackActive=false;stopReading();video?.pause(); audio.clear(); animateStage(null, false); super.onPause() }
    override fun onResume() { super.onResume();playbackActive=true; if (::audioStatus.isInitialized) updateAudio(false) }
    override fun onDestroy() { stopReading();video?.stop(); audio.clear(); super.onDestroy() }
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
private data class RigLayerFrame(val rig:String,val layer:String,val character:String,val pose:String,val cols:Int,val rows:Int,val opacity:Int,val points:FloatArray){
    val key:String get()="sprite|$character|$pose"
}
private data class RigFrame(val duration:Int,val meshes:List<RigLayerFrame>){
    companion object{
        fun parse(wire:String):RigFrame{
            val rows=wire.lines()
            val meshes=rows.drop(1).filter{it.isNotEmpty()}.map{line->
                val p=line.split('|');val points=p.drop(8).flatMap{it.split(',').map(String::toFloat)}.toFloatArray()
                RigLayerFrame(p[1],p[2],p[3],p[4],p[5].toInt(),p[6].toInt(),p[7].toInt(),points)
            }
            return RigFrame(rows.firstOrNull()?.toIntOrNull()?:0,meshes)
        }
    }
}
private class StageView(context: Context) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val visible = mutableMapOf<String, Bitmap>()
    private var scene: JSONObject? = null
    private var engine:NativeEngine?=null
    private var rig=RigFrame(0,emptyList())
    private var rigStart:Long?=null
    fun clear() { visible.clear();rigStart=null }
    fun animateRig(forward:Boolean){
        rigStart=if(forward && rig.duration>0)android.os.SystemClock.uptimeMillis() else null
        invalidate()
    }
    fun update(value: JSONObject, engine: NativeEngine) {
        scene = value
        this.engine=engine
        rig=RigFrame.parse(value.optString("rigWire"))
        rigStart=null
        val keys = mutableSetOf("background|${value.getString("background")}|")
        val sprites = value.getJSONArray("sprites")
        for (i in 0 until sprites.length()) {
            val s = sprites.getJSONObject(i)
            keys.add("sprite|${s.getString("character")}|${s.getString("pose")}")
        }
        for(mesh in rig.meshes)keys.add(mesh.key)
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
        val start=rigStart
        val frame=if(start!=null){
            val elapsed=(android.os.SystemClock.uptimeMillis()-start).coerceAtLeast(0)
            if(elapsed>=rig.duration.toLong()){rigStart=null;rig}
            else {postInvalidateOnAnimation();engine?.let{RigFrame.parse(it.rigFrame(elapsed.toInt()))}?:rig}
        }else rig
        for(mesh in frame.meshes){
            val vertices=FloatArray(mesh.points.size){i->mesh.points[i]*(if(i%2==0)w else h)/1000f}
            val bitmap=visible[mesh.key]
            paint.alpha=mesh.opacity*255/1000
            if(bitmap!=null){
                canvas.drawBitmapMesh(bitmap,mesh.cols,mesh.rows,vertices,0,null,0,paint)
            }else{
                paint.color=if(mesh.layer=="face")Color.rgb(230,184,115) else Color.rgb(112,154,157)
                paint.alpha=mesh.opacity*255/1000
                for(y in 0 until mesh.rows)for(x in 0 until mesh.cols){
                    val i=y*(mesh.cols+1)+x;val j=i+mesh.cols+1
                    val path=android.graphics.Path().apply{
                        moveTo(vertices[i*2],vertices[i*2+1]);lineTo(vertices[(i+1)*2],vertices[(i+1)*2+1]);lineTo(vertices[(j+1)*2],vertices[(j+1)*2+1]);lineTo(vertices[j*2],vertices[j*2+1]);close()
                    }
                    canvas.drawPath(path,paint)
                }
            }
        }
        paint.alpha=255
    }
}


// Standalone, event-driven native frame presenter. Story state is never mutated.
private class StoryVideoPanel(context:Context,private val engine:NativeEngine,wire:String,keys:org.json.JSONArray):LinearLayout(context){
    private val fields=wire.split('|')
    private val metadata=runCatching{JSONObject(engine.videoInfo())}.getOrNull()
    private val duration=metadata?.optInt("duration")?:0
    private val frames=metadata?.optInt("frames")?:0
    private val picture=ImageView(context)
    private val play=Button(context)
    private val skip=Button(context)
    private val seek=SeekBar(context)
    private val status=TextView(context)
    private val handler=android.os.Handler(android.os.Looper.getMainLooper())
    private var playing=false
    private var skipped=false
    private var origin=0L
    private var position=0
    private var lastFrame=-1
    private val reduced get()=!android.animation.ValueAnimator.areAnimatorsEnabled()
    private var poster:Bitmap?=null
    private val tick=object:Runnable{
        override fun run(){
            if(!playing)return
            if(reduced || !isShown){pause();if(reduced)picture.setImageBitmap(poster);return}
            val now=android.os.SystemClock.uptimeMillis()
            position=(now-origin).coerceIn(0,duration.toLong()).toInt()
            if(position>=duration && fields.lastOrNull()=="loop"){position=0;origin=now}
            seek.progress=position;drawFrame()
            if(position>=duration)pause() else if(playing)handler.postDelayed(this,33)
        }
    }
    init{
        orientation=VERTICAL
        val posterKey="background|${fields.getOrNull(1)}|"
        if((0 until keys.length()).any{keys.getString(it)==posterKey}){
            poster=runCatching{val b=engine.asset(posterKey);BitmapFactory.decodeByteArray(b,0,b.size)}.getOrNull()
        }
        picture.scaleType=ImageView.ScaleType.FIT_CENTER;picture.contentDescription="Archive footage"
        picture.setImageBitmap(poster)
        addView(picture,LayoutParams(-1,(160*resources.displayMetrics.density).toInt()))
        addView(TextView(context).apply{text=fields.getOrNull(2).orEmpty()})
        play.text="Play video";skip.text="Skip video"
        val controls=LinearLayout(context);controls.addView(play);controls.addView(skip);addView(controls)
        seek.max=duration;seek.contentDescription="Video position";addView(seek)
        addView(status)
        play.setOnClickListener{
            if(playing)pause() else if(duration>0&&!skipped&&!reduced){
                if(position==duration)position=0
                playing=true;origin=android.os.SystemClock.uptimeMillis()-position
                play.text="Pause video";status.text="Playing video.";handler.post(tick)
            }
        }
        skip.setOnClickListener{pause();skipped=true;picture.setImageBitmap(poster);refresh()}
        seek.setOnSeekBarChangeListener(object:SeekBar.OnSeekBarChangeListener{
            override fun onProgressChanged(bar:SeekBar,progress:Int,fromUser:Boolean){if(fromUser){position=progress;drawFrame()}}
            override fun onStartTrackingTouch(bar:SeekBar){pause()}
            override fun onStopTrackingTouch(bar:SeekBar){}
        })
        refresh()
    }
    private fun refresh(){
        play.isEnabled=duration>0&&!reduced&&!skipped
        seek.isEnabled=play.isEnabled;skip.isEnabled=duration>0&&!skipped
        status.text=when{skipped->"Skipped; written description remains available.";reduced->"Reduced motion: still image and written description.";duration==0->"Clip unavailable; read the caption.";else->"Video paused."}
    }
    private fun drawFrame(){
        if(duration<=0||skipped||reduced)return
        val index=minOf(frames-1,(position.toLong()*frames/duration).toInt())
        if(index==lastFrame)return
        try{
            val bytes=engine.videoFrame(position)
            val bitmap=BitmapFactory.decodeByteArray(bytes,0,bytes.size)?:error("Invalid JPEG frame")
            require(bitmap.width==metadata?.optInt("width")&&bitmap.height==metadata?.optInt("height"))
            picture.setImageBitmap(bitmap);lastFrame=index
        }catch(e:Exception){pause();skipped=true;picture.setImageBitmap(poster);refresh();status.text="Clip could not be decoded; read the caption."}
    }
    fun pause(){playing=false;handler.removeCallbacks(tick);play.text="Play video";refresh()}
    fun stop(){pause();picture.setImageDrawable(null)}
    override fun onDetachedFromWindow(){stop();super.onDetachedFromWindow()}
}
