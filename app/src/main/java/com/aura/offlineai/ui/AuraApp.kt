package com.aura.offlineai.ui

import android.content.Context
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Send
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowDownward
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Memory
import androidx.compose.material.icons.filled.MoreHoriz
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.SmartToy
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import com.aura.offlineai.data.LocalModel
import com.aura.offlineai.data.ModelCatalog
import com.aura.offlineai.data.ModelDownloader
import com.arm.aichat.AiChat
import com.arm.aichat.InferenceEngine
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import java.io.File
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

private val Ink = Color(0xFF090B10)
private val Panel = Color(0xFF121722)
private val Panel2 = Color(0xFF1A2230)
private val Stroke = Color(0xFF283244)
private val White = Color(0xFFF4F6FB)
private val Muted = Color(0xFF929BAD)
private val Blue = Color(0xFF719BFF)
private val Violet = Color(0xFF9A83FF)
private val Pink = Color(0xFFE78BB9)

private data class ChatLine(val id:String=UUID.randomUUID().toString(), val user:Boolean, val text:String)

private enum class Page(val title:String) { Chat("Chat"), Models("Models"), History("History"), Settings("Settings") }

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AuraApp() {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val prefs = remember { context.getSharedPreferences("aura_native", Context.MODE_PRIVATE) }
    var page by remember { mutableStateOf(Page.Chat) }
    var prompt by remember { mutableStateOf("") }
    var selected by remember { mutableStateOf(prefs.getString("selected_model","qwen25-05b") ?: "qwen25-05b") }
    var lines by remember { mutableStateOf(listOf<ChatLine>()) }
    var savedChats by remember { mutableStateOf(listOf<List<ChatLine>>()) }
    var engine by remember { mutableStateOf<InferenceEngine?>(null) }
    var engineReady by remember { mutableStateOf(false) }
    var loadingModel by remember { mutableStateOf(false) }
    var generating by remember { mutableStateOf(false) }
    var modelError by remember { mutableStateOf<String?>(null) }
    var downloadModel by remember { mutableStateOf<String?>(null) }
    var downloadProgress by remember { mutableStateOf(0f) }
    var downloadLabel by remember { mutableStateOf("") }
    var downloaded by remember { mutableIntStateOf(0) }
    var showModelPicker by remember { mutableStateOf(false) }

    fun modelFile(model:LocalModel) = File(File(context.filesDir,"models"),model.fileName)
    fun isInstalled(model:LocalModel) = modelFile(model).let { it.exists() && it.length()>1_000_000L }

    LaunchedEffect(Unit) {
        downloaded = ModelCatalog.models.count { isInstalled(it) }
        val saved = runCatching { JSONArray(prefs.getString("chat_history", "[]")) }.getOrNull()
        if (saved != null) lines = (0 until saved.length()).mapNotNull { index ->
            saved.optJSONObject(index)?.let { ChatLine(user = it.optBoolean("user"), text = it.optString("text")) }
        }
        runCatching { engine = AiChat.getInferenceEngine(context.applicationContext) }
            .onFailure { modelError = it.message ?: "Could not start local engine." }
    }
    LaunchedEffect(lines) {
        val saved = JSONArray()
        lines.forEach { saved.put(JSONObject().put("user", it.user).put("text", it.text)) }
        prefs.edit().putString("chat_history", saved.toString()).apply()
    }

    fun loadModel(model:LocalModel) {
        val localEngine = engine ?: run { modelError="AI engine is still starting. Try again in a moment."; return }
        if (!isInstalled(model)) { modelError="Download this model first."; return }
        loadingModel = true; engineReady=false; modelError=null
        scope.launch {
            try {
                localEngine.state.first { it is InferenceEngine.State.Initialized || it is InferenceEngine.State.ModelReady || it is InferenceEngine.State.Error }
                when (localEngine.state.value) {
                    is InferenceEngine.State.ModelReady, is InferenceEngine.State.Error -> localEngine.cleanUp()
                    else -> Unit
                }
                localEngine.loadModel(modelFile(model).absolutePath)
                localEngine.setSystemPrompt("You are AURA, a helpful, clear and thoughtful AI assistant. Answer accurately. If unsure, say so.")
                selected=model.id
                prefs.edit().putString("selected_model",model.id).apply()
                engineReady=true
            } catch (e:Exception) {
                modelError=e.message ?: "Model could not be loaded."
            } finally { loadingModel=false }
        }
    }

    fun sendMessage() {
        val text=prompt.trim()
        if (text.isEmpty() || !engineReady || generating) return
        prompt=""
        lines=lines+ChatLine(user=true,text=text)+ChatLine(user=false,text="")
        generating=true
        scope.launch {
            val response=StringBuilder()
            try {
                engine!!.sendUserPrompt(text,512).collect { token ->
                    response.append(token)
                    lines=lines.dropLast(1)+ChatLine(user=false,text=response.toString())
                }
            } catch(e:Exception) {
                lines=lines.dropLast(1)+ChatLine(user=false,text="I couldn't finish that response: ${e.message ?: "engine error"}")
            } finally { generating=false }
        }
    }

    val imeVisible = WindowInsets.ime.getBottom(LocalDensity.current) > 0
    Scaffold(
        containerColor=Ink,
        contentWindowInsets=WindowInsets(0,0,0,0),
        topBar={
            Row(Modifier.fillMaxWidth().statusBarsPadding().padding(horizontal=18.dp, vertical=12.dp), verticalAlignment=Alignment.CenterVertically) {
                Box(Modifier.size(38.dp).clip(RoundedCornerShape(13.dp)).background(Brush.linearGradient(listOf(Blue,Violet,Pink))), contentAlignment=Alignment.Center) {
                    Text("✦",fontSize=22.sp,color=Color.White,fontWeight=FontWeight.Bold)
                }
                Spacer(Modifier.width(11.dp))
                Column(Modifier.weight(1f)) {
                    Text("AURA",fontSize=18.sp,fontWeight=FontWeight.ExtraBold,color=White,letterSpacing=1.4.sp)
                    Text("PRIVATE AI · ON DEVICE",fontSize=9.sp,fontWeight=FontWeight.SemiBold,color=Muted,letterSpacing=1.1.sp)
                }
                Surface(color=Panel,shape=RoundedCornerShape(50),border=BorderStroke(1.dp,Stroke),modifier=Modifier.clickable { showModelPicker=true }) {
                    Row(Modifier.padding(horizontal=12.dp,vertical=9.dp),verticalAlignment=Alignment.CenterVertically) {
                        Box(Modifier.size(7.dp).clip(CircleShape).background(if(engineReady) Color(0xFF69D6A1) else Muted))
                        Spacer(Modifier.width(7.dp))
                        Text(if(engineReady) ModelCatalog.models.firstOrNull{it.id==selected}?.family ?: "Local" else "Choose model",fontSize=11.sp,color=White,fontWeight=FontWeight.SemiBold)
                        Spacer(Modifier.width(5.dp)); Icon(Icons.Default.Tune,null,tint=Muted,modifier=Modifier.size(14.dp))
                    }
                }
                Spacer(Modifier.width(7.dp))
                IconButton(onClick={ lines=emptyList(); page=Page.Chat }) { Icon(Icons.Default.Add,"New chat",tint=White) }
            }
        },
        bottomBar={
            if (!imeVisible) NavigationBar(containerColor=Ink,contentColor=White,windowInsets=WindowInsets.navigationBars) {
                listOf(Page.Chat,Page.Models,Page.History,Page.Settings).forEach { p ->
                    val icon=when(p){Page.Chat->Icons.Default.SmartToy;Page.Models->Icons.Default.Memory;Page.History->Icons.Default.History;Page.Settings->Icons.Default.Settings}
                    NavigationBarItem(selected=page==p,onClick={page=p},icon={Icon(icon,null)},label={Text(p.title,fontSize=10.sp)},colors=NavigationBarItemDefaults.colors(selectedIconColor=Blue,selectedTextColor=Blue,indicatorColor=Panel2,unselectedIconColor=Muted,unselectedTextColor=Muted))
                }
            }
        }
    ) { padding ->
        Box(Modifier.fillMaxSize().padding(padding).imePadding()) {
            when(page) {
                Page.Chat -> ChatPage(lines,prompt,{prompt=it},engineReady,generating,{sendMessage()}, { showModelPicker=true },modelError)
                Page.Models -> ModelsPage(selected,::isInstalled,downloadModel,downloadProgress,downloadLabel,loadingModel,engineReady,
                    onDownload={ model ->
                        if(model.url==null || !model.mobileReady) { modelError=model.description; return@ModelsPage }
                        downloadModel=model.id; downloadProgress=0f; downloadLabel="Starting download…"; modelError=null
                        scope.launch {
                            try {
                                val file=ModelDownloader.download(model,File(context.filesDir,"models")) { got,total ->
                                    downloadProgress=if(total>0) got.toFloat()/total else 0f
                                    downloadLabel=if(total>0) "${got/1_000_000} / ${total/1_000_000} MB" else "${got/1_000_000} MB downloaded"
                                }
                                downloaded=ModelCatalog.models.count{isInstalled(it)}
                                downloadLabel="Saved · ${file.length()/1_000_000} MB"
                            } catch(e:Exception) { modelError=e.message ?: "Download failed"; downloadLabel="Download failed" }
                            finally { downloadModel=null }
                        }
                    },
                    onLoad={ model->loadModel(model) },error=modelError)
                Page.History -> HistoryPage(lines,onOpen={lines=it;page=Page.Chat},onClear={savedChats=emptyList()})
                Page.Settings -> SettingsPage(downloaded,engineReady,selected)
            }
        }
    }
    if(showModelPicker) {
        ModalBottomSheet(onDismissRequest={showModelPicker=false},containerColor=Panel,contentColor=White) {
            Text("Choose your local model",fontSize=20.sp,fontWeight=FontWeight.Bold,modifier=Modifier.padding(horizontal=20.dp))
            Text("Models stay on this phone after download.",fontSize=12.sp,color=Muted,modifier=Modifier.padding(horizontal=20.dp,vertical=6.dp))
            ModelCatalog.models.filter{isInstalled(it)}.forEach { model ->
                Row(Modifier.fillMaxWidth().clickable { showModelPicker=false;loadModel(model) }.padding(16.dp),verticalAlignment=Alignment.CenterVertically) {
                    ModelLogo(model,38); Spacer(Modifier.width(12.dp)); Column(Modifier.weight(1f)){Text(model.name,fontWeight=FontWeight.SemiBold);Text(model.size+" · "+model.quant,color=Muted,fontSize=11.sp)}
                    if(model.id==selected) Icon(Icons.Default.Check,null,tint=Blue)
                }
            }
            Spacer(Modifier.height(28.dp))
        }
    }
}

@Composable
private fun ChatPage(lines:List<ChatLine>,prompt:String,onPrompt:(String)->Unit,ready:Boolean,generating:Boolean,onSend:()->Unit,onModels:()->Unit,error:String?) {
    Column(Modifier.fillMaxSize()) {
        if(lines.isEmpty()) {
            Column(Modifier.weight(1f).fillMaxWidth().padding(horizontal=22.dp),verticalArrangement=Arrangement.Center) {
                Box(Modifier.size(54.dp).clip(RoundedCornerShape(18.dp)).background(Brush.linearGradient(listOf(Blue.copy(.24f),Violet.copy(.25f)))),contentAlignment=Alignment.Center) {
                    Text("✦",fontSize=30.sp,color=Blue)
                }
                Spacer(Modifier.height(22.dp))
                Text("Your ideas,\nwithout limits.",fontSize=32.sp,lineHeight=37.sp,fontWeight=FontWeight.Bold,color=White)
                Spacer(Modifier.height(9.dp))
                Text("A private AI that runs right on your phone.",fontSize=14.sp,color=Muted)
                Spacer(Modifier.height(26.dp))
                listOf("Explain something difficult simply","Help me write a better prompt","Brainstorm a new app idea").forEach { suggestion ->
                    Surface(color=Panel,shape=RoundedCornerShape(16.dp),border=BorderStroke(1.dp,Stroke),modifier=Modifier.fillMaxWidth().padding(bottom=9.dp).clickable { onPrompt(suggestion) }) {
                        Row(Modifier.padding(horizontal=15.dp,vertical=14.dp),verticalAlignment=Alignment.CenterVertically) {
                            Text(suggestion,Modifier.weight(1f),fontSize=13.sp,color=White); Icon(Icons.Default.ArrowDownward,null,tint=Muted,modifier=Modifier.size(15.dp))
                        }
                    }
                }
                if(!ready) {
                    Spacer(Modifier.height(10.dp))
                    Surface(color=Color(0xFF1B2638),shape=RoundedCornerShape(14.dp),modifier=Modifier.fillMaxWidth().clickable(onClick=onModels)) {
                        Row(Modifier.padding(14.dp),verticalAlignment=Alignment.CenterVertically) { Icon(Icons.Default.Memory,null,tint=Blue); Spacer(Modifier.width(10.dp)); Column {Text("Choose your first model",fontWeight=FontWeight.SemiBold,color=White);Text("Download once · use offline",fontSize=11.sp,color=Muted)} }
                    }
                }
            }
        } else {
            LazyColumn(Modifier.weight(1f).fillMaxWidth(),contentPadding=PaddingValues(horizontal=16.dp,vertical=16.dp),verticalArrangement=Arrangement.spacedBy(16.dp)) {
                itemsIndexed(lines,key={_,m->m.id}) { _,line -> MessageBubble(line) }
                if(generating) item { Row(verticalAlignment=Alignment.CenterVertically){AuraOrb(24);Spacer(Modifier.width(8.dp));Text("AURA is thinking…",color=Muted,fontSize=12.sp)} }
            }
        }
        if(!error.isNullOrBlank()) Text(error,Modifier.fillMaxWidth().padding(horizontal=18.dp,vertical=5.dp),color=Color(0xFFFF9B9B),fontSize=11.sp)
        Surface(color=Panel,shape=RoundedCornerShape(26.dp),border=BorderStroke(1.dp,Stroke),modifier=Modifier.fillMaxWidth().padding(horizontal=12.dp,vertical=10.dp)) {
            Column(Modifier.padding(9.dp)) {
                BasicTextField(value=prompt,onValueChange=onPrompt,modifier=Modifier.fillMaxWidth().padding(horizontal=9.dp,vertical=8.dp),textStyle=TextStyle(color=White,fontSize=15.sp,lineHeight=21.sp),cursorBrush=Brush.verticalGradient(listOf(Blue,Violet)),keyboardOptions=KeyboardOptions(imeAction=ImeAction.Send),keyboardActions=KeyboardActions(onSend={if(ready)onSend()}),maxLines=5,decorationBox={inner->Box {if(prompt.isEmpty())Text(if(ready)"Message AURA…" else "Select a model to start",color=Muted,fontSize=14.sp);inner()}})
                Row(verticalAlignment=Alignment.CenterVertically) {
                    Text("＋",Modifier.clip(CircleShape).clickable(onClick=onModels).padding(9.dp),fontSize=20.sp,color=Muted)
                    Text(if(ready)"On-device · Private" else "No model loaded",Modifier.weight(1f),fontSize=10.sp,color=Muted)
                    Surface(color=if(ready&&prompt.isNotBlank()&&!generating)Blue else Panel2,shape=CircleShape,modifier=Modifier.size(42.dp).clickable(enabled=ready&&prompt.isNotBlank()&&!generating,onClick=onSend)) {
                        Box(contentAlignment=Alignment.Center) { Icon(if(generating)Icons.Default.Stop else Icons.AutoMirrored.Filled.Send,null,tint=if(ready&&prompt.isNotBlank())Ink else Muted,modifier=Modifier.size(19.dp)) }
                    }
                }
            }
        }
    }
}

@Composable
private fun MessageBubble(line:ChatLine) {
    val clipboard= LocalClipboardManager.current
    if(line.user) {
        Row(Modifier.fillMaxWidth(),horizontalArrangement=Arrangement.End) {
            Box(Modifier.widthIn(max=320.dp).clip(RoundedCornerShape(20.dp,20.dp,5.dp,20.dp)).background(Brush.linearGradient(listOf(Color(0xFF345EAA),Color(0xFF4B4B9D)))).padding(horizontal=15.dp,vertical=12.dp)) {
                Text(line.text,color=Color.White,fontSize=14.sp,lineHeight=21.sp)
            }
        }
    } else {
        Row(Modifier.fillMaxWidth(),horizontalArrangement=Arrangement.Start,verticalAlignment=Alignment.Top) {
            AuraOrb(28); Spacer(Modifier.width(9.dp))
            Column(Modifier.weight(1f)) {
                Text("AURA",fontSize=10.sp,fontWeight=FontWeight.Bold,color=Muted,letterSpacing=1.sp,modifier=Modifier.padding(start=3.dp,bottom=5.dp))
                Surface(color=Panel,shape=RoundedCornerShape(5.dp,19.dp,19.dp,19.dp),border=BorderStroke(1.dp,Stroke)) {
                    Text(line.text.ifBlank{" "},Modifier.fillMaxWidth().padding(14.dp),color=White,fontSize=14.sp,lineHeight=22.sp)
                }
                if(line.text.isNotBlank()) TextButton(onClick={clipboard.setText(AnnotatedString(line.text))},contentPadding=PaddingValues(horizontal=4.dp,vertical=0.dp)) {
                    Icon(Icons.Default.ContentCopy,null,tint=Muted,modifier=Modifier.size(13.dp));Spacer(Modifier.width(5.dp));Text("Copy",fontSize=11.sp,color=Muted)
                }
            }
        }
    }
}

@Composable
private fun ModelsPage(selected:String,isInstalled:(LocalModel)->Boolean,downloading:String?,progress:Float,progressLabel:String,loading:Boolean,ready:Boolean,onDownload:(LocalModel)->Unit,onLoad:(LocalModel)->Unit,error:String?) {
    Column(Modifier.fillMaxSize()) {
        Column(Modifier.padding(horizontal=18.dp,vertical=14.dp)) {
            Text("Model library",fontSize=27.sp,fontWeight=FontWeight.Bold,color=White)
            Text("Pick the brain. Keep it on your device.",fontSize=13.sp,color=Muted)
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement=Arrangement.spacedBy(8.dp)) {
                InfoPill("GGUF models"); InfoPill("One-time download"); InfoPill("Offline chat")
            }
        }
        LazyColumn(contentPadding=PaddingValues(horizontal=14.dp,vertical=6.dp),verticalArrangement=Arrangement.spacedBy(10.dp)) {
            itemsIndexed(ModelCatalog.models,key={_,m->m.id}) { _,model ->
                val installed=isInstalled(model)
                Surface(color=Panel,shape=RoundedCornerShape(19.dp),border=BorderStroke(1.dp,if(model.id==selected)Blue.copy(.65f) else Stroke),modifier=Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(13.dp)) {
                        Row(verticalAlignment=Alignment.CenterVertically) {
                            ModelLogo(model,48); Spacer(Modifier.width(12.dp))
                            Column(Modifier.weight(1f)) {
                                Text(model.name,fontSize=14.sp,fontWeight=FontWeight.SemiBold,color=White,maxLines=2,overflow=TextOverflow.Ellipsis)
                                Text(model.publisher+" · "+model.quant,fontSize=10.sp,color=Muted)
                            }
                            if(installed) Surface(color=Color(0xFF18372E),shape=RoundedCornerShape(50)){Text("DOWNLOADED",Modifier.padding(horizontal=8.dp,vertical=5.dp),fontSize=8.sp,color=Color(0xFF85E0B4),fontWeight=FontWeight.Bold)}
                        }
                        Spacer(Modifier.height(9.dp))
                        Text(model.description,fontSize=11.sp,color=Muted,lineHeight=16.sp)
                        Spacer(Modifier.height(10.dp))
                        Row(verticalAlignment=Alignment.CenterVertically) {
                            Text(model.size+"  ·  "+model.family,fontSize=10.sp,color=Muted,modifier=Modifier.weight(1f))
                            when {
                                downloading==model.id -> Text(progressLabel,fontSize=10.sp,color=Blue)
                                installed -> OutlinedButton(onClick={onLoad(model)},enabled=!loading,contentPadding=PaddingValues(horizontal=12.dp,vertical=0.dp),modifier=Modifier.height(36.dp)) { Text(if(model.id==selected&&ready)"Loaded" else "Use model",fontSize=11.sp) }
                                model.url!=null && model.mobileReady -> Button(onClick={onDownload(model)},enabled=downloading==null,contentPadding=PaddingValues(horizontal=12.dp,vertical=0.dp),modifier=Modifier.height(36.dp)) { Icon(Icons.Default.Download,null,modifier=Modifier.size(14.dp));Spacer(Modifier.width(5.dp));Text("Download",fontSize=11.sp) }
                                else -> Text("Not phone-ready",fontSize=10.sp,color=Muted)
                            }
                        }
                        if(downloading==model.id) { Spacer(Modifier.height(8.dp));LinearProgressIndicator(progress=progress.coerceIn(0f,1f),modifier=Modifier.fillMaxWidth().height(4.dp).clip(CircleShape),color=Blue,trackColor=Panel2) }
                    }
                }
            }
        }
        if(!error.isNullOrBlank()) Text(error,Modifier.padding(14.dp),color=Color(0xFFFF9B9B),fontSize=11.sp)
    }
}

@Composable private fun ModelLogo(model:LocalModel,size:Int) {
    Surface(color=Panel2,shape=RoundedCornerShape(14.dp),border=BorderStroke(1.dp,Stroke),modifier=Modifier.size(size.dp)) {
        Box(contentAlignment=Alignment.Center) {
            Text(model.family.take(1),fontSize=11.sp,color=White,fontWeight=FontWeight.Bold)
            AsyncImage(model=model.logoUrl,contentDescription="${model.family} logo",modifier=Modifier.fillMaxSize().padding(7.dp))
        }
    }
}
@Composable private fun AuraOrb(size:Int) {
    Box(Modifier.size(size.dp).clip(CircleShape).background(Brush.linearGradient(listOf(Blue,Violet,Pink))),contentAlignment=Alignment.Center) {
        Text("✦",fontSize=(size*.48f).sp,color=Color.White,fontWeight=FontWeight.Bold)
    }
}
@Composable private fun InfoPill(label:String) { Surface(color=Panel,shape=RoundedCornerShape(50),border=BorderStroke(1.dp,Stroke)){Text(label,Modifier.padding(horizontal=9.dp,vertical=6.dp),fontSize=9.sp,color=Muted)} }
@Composable private fun HistoryPage(lines:List<ChatLine>,onOpen:(List<ChatLine>)->Unit,onClear:()->Unit) {
    Column(Modifier.fillMaxSize().padding(18.dp)) {
        Text("Your chats",fontSize=26.sp,fontWeight=FontWeight.Bold,color=White)
        Text("Conversation history stays on this phone.",fontSize=12.sp,color=Muted)
        Spacer(Modifier.height(20.dp))
        if(lines.isEmpty()) Text("Your recent conversations will appear here.",color=Muted,fontSize=13.sp)
        else Surface(color=Panel,shape=RoundedCornerShape(16.dp),modifier=Modifier.fillMaxWidth().clickable{onOpen(lines)}) {
            Column(Modifier.padding(14.dp)){Text(lines.firstOrNull{it.user}?.text ?: "New chat",color=White,fontWeight=FontWeight.SemiBold);Text("${lines.size} messages",color=Muted,fontSize=11.sp)}
        }
    }
}
@Composable private fun SettingsPage(downloaded:Int,ready:Boolean,selected:String) {
    Column(Modifier.fillMaxSize().padding(18.dp)) {
        Text("Settings",fontSize=27.sp,fontWeight=FontWeight.Bold,color=White)
        Spacer(Modifier.height(16.dp))
        SettingRow("Inference","On this device")
        SettingRow("Model storage","Private app storage")
        SettingRow("Downloaded models",downloaded.toString())
        SettingRow("Active model",ModelCatalog.models.firstOrNull{it.id==selected}?.name ?: "None")
        SettingRow("Engine",if(ready)"Ready" else "Not loaded")
        Spacer(Modifier.height(14.dp))
        Text("AURA does not send your prompts to a cloud AI service. Internet is used to download model files; after that, compatible models run locally.",fontSize=12.sp,color=Muted,lineHeight=18.sp)
    }
}
@Composable private fun SettingRow(label:String,value:String) {
    Surface(color=Panel,shape=RoundedCornerShape(14.dp),border=BorderStroke(1.dp,Stroke),modifier=Modifier.fillMaxWidth().padding(bottom=8.dp)) {
        Row(Modifier.padding(14.dp),verticalAlignment=Alignment.CenterVertically){Text(label,color=Muted,fontSize=12.sp,modifier=Modifier.weight(1f));Text(value,color=White,fontSize=12.sp,fontWeight=FontWeight.SemiBold)}
    }
}
