package com.forgem.ai

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Archive
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.MoreHoriz
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Send
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.SmartToy
import androidx.compose.material.icons.filled.LightMode
import androidx.compose.material.icons.filled.DarkMode
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material3.*
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch

private data class ChatMessage(val id: Int, val text: String, val fromUser: Boolean)
private data class ChatThread(val id: Int, val title: String, val preview: String, val messages: List<ChatMessage> = emptyList())

private val darkBg = Color(0xFF000000)
private val darkPanel = Color(0xFF181818)
private val darkSurface = Color(0xFF1F1F1F)
private val darkBorder = Color(0xFF313131)
private val lightBg = Color(0xFFFFFFFF)
private val lightPanel = Color(0xFFF7F7F7)
private val lightSurface = Color(0xFFF1F1F1)
private val lightBorder = Color(0xFFE5E5E5)

@Composable
fun ForgeApp() {
    var dark by remember { mutableStateOf(true) }
    val colors = if (dark) darkColorScheme(
        background = darkBg,
        surface = darkPanel,
        surfaceVariant = darkSurface,
        primary = Color.White,
        onPrimary = Color.Black,
        onBackground = Color(0xFFF5F5F5),
        onSurface = Color(0xFFF5F5F5),
        outline = darkBorder
    ) else lightColorScheme(
        background = lightBg,
        surface = lightPanel,
        surfaceVariant = lightSurface,
        primary = Color(0xFF111111),
        onPrimary = Color.White,
        onBackground = Color(0xFF111111),
        onSurface = Color(0xFF111111),
        outline = lightBorder
    )

    MaterialTheme(colorScheme = colors) {
        ChatHome(dark = dark, onToggleTheme = { dark = !dark })
    }
}

@Composable
private fun ChatHome(dark: Boolean, onToggleTheme: () -> Unit) {
    val threads = remember {
        mutableStateListOf(
            ChatThread(1, "Ideas for a new app", "Product ideas and MVP planning", listOf(ChatMessage(1, "Help me plan a new app.", true), ChatMessage(2, "Start by defining the user problem, the smallest useful feature set, and how you will validate demand.", false))),
            ChatThread(2, "Explain neural networks", "A beginner friendly explanation", listOf(ChatMessage(1, "Explain neural networks simply.", true), ChatMessage(2, "A neural network is a model that learns patterns from examples by adjusting connected numerical weights.", false))),
            ChatThread(3, "Write a Kotlin function", "Help with a small code task", listOf(ChatMessage(1, "Can you help me with Kotlin?", true), ChatMessage(2, "Describe the function you need and the input and output types.", false)))
        )
    }
    var activeThread by remember { mutableIntStateOf(0) }
    var drawerOpen by remember { mutableStateOf(false) }
    var searchOpen by remember { mutableStateOf(false) }
    var searchText by remember { mutableStateOf("") }
    var modelMenu by remember { mutableStateOf(false) }
    var selectedModel by remember { mutableStateOf("Choose local model") }
    var threadMenu by remember { mutableIntStateOf(-1) }
    var renameTarget by remember { mutableIntStateOf(-1) }
    var renameText by remember { mutableStateOf("") }
    var showSettings by remember { mutableStateOf(false) }
    val messages = remember { mutableStateListOf<ChatMessage>() }
    var draft by remember { mutableStateOf("") }
    val listState = rememberLazyListState()
    val scope = rememberCoroutineScope()

    fun newChat() {
        activeThread = 0
        messages.clear()
        draft = ""
        drawerOpen = false
    }

    fun sendMessage() {
        val value = draft.trim()
        if (value.isNotEmpty()) {
            val userMessage = ChatMessage((messages.maxOfOrNull { it.id } ?: 0) + 1, value, true)
            val assistantMessage = ChatMessage(userMessage.id + 1, "Connect an AI model in Settings to start generating responses. Your message is saved in this conversation; no AI request has been sent yet.", false)
            messages.add(userMessage)
            messages.add(assistantMessage)
            draft = ""
            if (activeThread == 0) {
                val id = (threads.maxOfOrNull { it.id } ?: 0) + 1
                threads.add(0, ChatThread(id, value.take(34), value, messages.toList()))
                activeThread = id
            } else {
                val index = threads.indexOfFirst { it.id == activeThread }
                if (index >= 0) threads[index] = threads[index].copy(preview = value, messages = messages.toList())
            }
            scope.launch { listState.animateScrollToItem(messages.lastIndex) }
        }
    }

    BoxWithConstraints(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
        val wide = maxWidth >= 760.dp
        Row(Modifier.fillMaxSize()) {
            if (wide) {
                SidePanel(
                    dark = dark,
                    threads = threads,
                    activeThread = activeThread,
                    searchOpen = searchOpen,
                    searchText = searchText,
                    onSearchOpen = { searchOpen = !searchOpen; searchText = "" },
                    onSearchChange = { searchText = it },
                    onNewChat = ::newChat,
                    onSelectThread = { id -> activeThread = id; messages.clear(); threads.firstOrNull { it.id == id }?.messages?.let { messages.addAll(it) } },
                    onThreadMenu = { threadMenu = it },
                    onSettings = { showSettings = true }
                )
            }

            Column(Modifier.weight(1f).fillMaxHeight()) {
                TopBar(
                    wide = wide,
                    selectedModel = selectedModel,
                    modelMenu = modelMenu,
                    onMenu = { drawerOpen = true },
                    onModelMenu = { modelMenu = it },
                    onModelSelected = { selectedModel = it; modelMenu = false },
                    dark = dark,
                    onToggleTheme = onToggleTheme,
                    onNewChat = ::newChat
                )

                if (messages.isEmpty()) {
                    WelcomePanel(
                        modifier = Modifier.weight(1f).fillMaxWidth(),
                        onPrompt = { draft = it }
                    )
                } else {
                    LazyColumn(
                        state = listState,
                        modifier = Modifier.weight(1f).fillMaxWidth(),
                        contentPadding = PaddingValues(horizontal = if (wide) 28.dp else 16.dp, vertical = 24.dp),
                        verticalArrangement = Arrangement.spacedBy(24.dp)
                    ) {
                        itemsIndexed(messages, key = { _, message -> message.id }) { _, message ->
                            MessageRow(message = message, dark = dark)
                        }
                    }
                }

                Composer(
                    value = draft,
                    onValueChange = { draft = it },
                    onSend = ::sendMessage,
                    modifier = Modifier.fillMaxWidth()
                )
                Text(
                    "AI can make mistakes. Check important information.",
                    modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp, top = 3.dp),
                    color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.45f),
                    fontSize = 11.sp,
                    textAlign = TextAlign.Center
                )
            }
        }

        if (!wide && drawerOpen) {
            Row(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.45f))) {
                SidePanel(
                    dark = dark,
                    threads = threads,
                    activeThread = activeThread,
                    searchOpen = searchOpen,
                    searchText = searchText,
                    onSearchOpen = { searchOpen = !searchOpen; searchText = "" },
                    onSearchChange = { searchText = it },
                    onNewChat = ::newChat,
                    onSelectThread = { id -> activeThread = id; messages.clear(); threads.firstOrNull { it.id == id }?.messages?.let { messages.addAll(it) }; drawerOpen = false },
                    onThreadMenu = { threadMenu = it },
                    onSettings = { showSettings = true; drawerOpen = false },
                    modifier = Modifier.fillMaxHeight().width(292.dp)
                )
                Spacer(Modifier.fillMaxSize().clickable { drawerOpen = false })
            }
        }
    }

    if (threadMenu >= 0) {
        val thread = threads.firstOrNull { it.id == threadMenu }
        if (thread != null) {
            AlertDialog(
                onDismissRequest = { threadMenu = -1 },
                title = { Text(thread.title) },
                text = {
                    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Row(Modifier.fillMaxWidth().clickable { renameTarget = thread.id; renameText = thread.title; threadMenu = -1 }, verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Default.Edit, null, Modifier.size(18.dp)); Spacer(Modifier.width(12.dp)); Text("Rename chat")
                        }
                        Row(Modifier.fillMaxWidth().clickable { threads.removeAll { it.id == thread.id }; threadMenu = -1 }, verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Default.Archive, null, Modifier.size(18.dp)); Spacer(Modifier.width(12.dp)); Text("Archive chat")
                        }
                        Row(Modifier.fillMaxWidth().clickable { threads.removeAll { it.id == thread.id }; if (activeThread == thread.id) newChat(); threadMenu = -1 }, verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Default.Delete, null, Modifier.size(18.dp), tint = MaterialTheme.colorScheme.error); Spacer(Modifier.width(12.dp)); Text("Delete chat", color = MaterialTheme.colorScheme.error)
                        }
                    }
                },
                confirmButton = { TextButton(onClick = { threadMenu = -1 }) { Text("Close") } }
            )
        }
    }

    if (renameTarget >= 0) {
        AlertDialog(
            onDismissRequest = { renameTarget = -1 },
            title = { Text("Rename chat") },
            text = { OutlinedTextField(value = renameText, onValueChange = { renameText = it }, singleLine = true) },
            confirmButton = {
                TextButton(onClick = {
                    val index = threads.indexOfFirst { it.id == renameTarget }
                    if (index >= 0 && renameText.isNotBlank()) threads[index] = threads[index].copy(title = renameText.trim())
                    renameTarget = -1
                }) { Text("Save") }
            },
            dismissButton = { TextButton(onClick = { renameTarget = -1 }) { Text("Cancel") } }
        )
    }

    if (showSettings) {
        AlertDialog(
            onDismissRequest = { showSettings = false },
            title = { Text("Settings") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                    Text("Appearance", fontWeight = FontWeight.SemiBold)
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        FilterChip(selected = !dark, onClick = { if (dark) onToggleTheme() }, label = { Text("Light") })
                        FilterChip(selected = dark, onClick = { if (!dark) onToggleTheme() }, label = { Text("Dark") })
                    }
                    Text("Model", fontWeight = FontWeight.SemiBold)
                    Text("On-device model downloads and the llama.cpp inference bridge are the next implementation step.")
                    Text("Chat history is currently held in app memory. Persistent local history is still to be added.", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.65f), fontSize = 12.sp)
                }
            },
            confirmButton = { TextButton(onClick = { showSettings = false }) { Text("Done") } }
        )
    }
}

@Composable
private fun SidePanel(
    dark: Boolean,
    threads: List<ChatThread>,
    activeThread: Int,
    searchOpen: Boolean,
    searchText: String,
    onSearchOpen: () -> Unit,
    onSearchChange: (String) -> Unit,
    onNewChat: () -> Unit,
    onSelectThread: (Int) -> Unit,
    onThreadMenu: (Int) -> Unit,
    onSettings: () -> Unit,
    modifier: Modifier = Modifier.width(272.dp)
) {
    Column(
        modifier.background(if (dark) darkPanel else lightPanel).padding(14.dp)
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 8.dp)) {
            Box(Modifier.size(32.dp).clip(RoundedCornerShape(10.dp)).background(MaterialTheme.colorScheme.onSurface), contentAlignment = Alignment.Center) {
                Icon(Icons.Default.SmartToy, null, tint = MaterialTheme.colorScheme.background, modifier = Modifier.size(19.dp))
            }
            Spacer(Modifier.width(10.dp))
            Text("AURA", fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.weight(1f))
            IconButton(onClick = onSearchOpen) { Icon(Icons.Default.Search, "Search chats") }
        }
        Spacer(Modifier.height(12.dp))
        FilledTonalButton(onClick = onNewChat, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(14.dp)) {
            Icon(Icons.Default.Add, null, Modifier.size(18.dp)); Spacer(Modifier.width(8.dp)); Text("New chat")
        }
        if (searchOpen) {
            Spacer(Modifier.height(10.dp))
            OutlinedTextField(value = searchText, onValueChange = onSearchChange, modifier = Modifier.fillMaxWidth(), singleLine = true, placeholder = { Text("Search chats") })
        }
        Text("RECENTS", modifier = Modifier.padding(start = 8.dp, top = 24.dp, bottom = 8.dp), color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.45f), fontSize = 11.sp, fontWeight = FontWeight.SemiBold, letterSpacing = 1.sp)
        LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            itemsIndexed(threads.filter { it.title.contains(searchText, ignoreCase = true) || it.preview.contains(searchText, ignoreCase = true) }, key = { _, it -> it.id }) { _, thread ->
                Row(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp))
                        .background(if (thread.id == activeThread) MaterialTheme.colorScheme.surfaceVariant else Color.Transparent)
                        .clickable { onSelectThread(thread.id) }
                        .padding(start = 10.dp, end = 4.dp, top = 10.dp, bottom = 10.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(thread.title, modifier = Modifier.weight(1f), maxLines = 1, fontSize = 13.sp)
                    IconButton(onClick = { onThreadMenu(thread.id) }, modifier = Modifier.size(30.dp)) { Icon(Icons.Default.MoreHoriz, "Chat options", Modifier.size(18.dp)) }
                }
            }
        }
        HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.5f))
        TextButton(onClick = onSettings, modifier = Modifier.fillMaxWidth(), contentPadding = PaddingValues(10.dp)) {
            Icon(Icons.Default.Settings, null, Modifier.size(18.dp)); Spacer(Modifier.width(10.dp)); Text("Settings"); Spacer(Modifier.weight(1f))
        }
    }
}

@Composable
private fun TopBar(
    wide: Boolean,
    selectedModel: String,
    modelMenu: Boolean,
    onMenu: () -> Unit,
    onModelMenu: (Boolean) -> Unit,
    onModelSelected: (String) -> Unit,
    dark: Boolean,
    onToggleTheme: () -> Unit,
    onNewChat: () -> Unit
) {
    Row(
        Modifier.fillMaxWidth().height(62.dp).padding(horizontal = 12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        if (!wide) {
            IconButton(onClick = onMenu) { Icon(Icons.Default.Menu, "Open menu") }
            Text("AURA", fontWeight = FontWeight.SemiBold, fontSize = 17.sp)
        } else {
            Text("New conversation", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.65f), fontSize = 14.sp)
        }
        Spacer(Modifier.weight(1f))
        Box {
            TextButton(onClick = { onModelMenu(true) }) {
                Text(selectedModel, fontSize = 13.sp); Text("  ▾", fontSize = 12.sp)
            }
            DropdownMenu(expanded = modelMenu, onDismissRequest = { onModelMenu(false) }) {
                listOf("Qwen · local", "Download models", "Manage local models").forEach {
                    DropdownMenuItem(text = { Text(it) }, onClick = { onModelSelected(it) })
                }
            }
        }
        IconButton(onClick = onToggleTheme) {
            Icon(if (dark) Icons.Default.LightMode else Icons.Default.DarkMode, "Toggle theme")
        }
        if (wide) IconButton(onClick = onNewChat) { Icon(Icons.Default.Add, "New chat") }
    }
    HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.35f))
}

@Composable
private fun WelcomePanel(modifier: Modifier, onPrompt: (String) -> Unit) {
    Column(modifier.padding(horizontal = 20.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
        Box(Modifier.size(54.dp).clip(RoundedCornerShape(18.dp)).background(MaterialTheme.colorScheme.surfaceVariant), contentAlignment = Alignment.Center) {
            Icon(Icons.Default.SmartToy, null, Modifier.size(28.dp))
        }
        Spacer(Modifier.height(22.dp))
        Text("What can I help with?", fontSize = 27.sp, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center)
        Spacer(Modifier.height(9.dp))
        Text("Ask anything, explore an idea, or work through a problem.", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.6f), fontSize = 14.sp, textAlign = TextAlign.Center)
        Spacer(Modifier.height(28.dp))
        val prompts = listOf("Help me plan a new app", "Explain a difficult topic simply", "Write and review some code", "Summarise a long document")
        prompts.forEach { prompt ->
            Surface(
                modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp).clickable { onPrompt(prompt) },
                shape = RoundedCornerShape(14.dp),
                color = MaterialTheme.colorScheme.surface,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.45f))
            ) {
                Text(prompt, modifier = Modifier.padding(horizontal = 16.dp, vertical = 14.dp), fontSize = 14.sp)
            }
        }
    }
}

@Composable
private fun MessageRow(message: ChatMessage, dark: Boolean) {
    Column(Modifier.fillMaxWidth(), horizontalAlignment = if (message.fromUser) Alignment.End else Alignment.Start) {
        if (message.fromUser) {
            Surface(color = MaterialTheme.colorScheme.surfaceVariant, shape = RoundedCornerShape(22.dp), modifier = Modifier.widthIn(max = 620.dp)) {
                Text(message.text, Modifier.padding(horizontal = 17.dp, vertical = 13.dp), fontSize = 15.sp, lineHeight = 23.sp)
            }
        } else {
            Row(Modifier.widthIn(max = 720.dp), verticalAlignment = Alignment.Top) {
                Box(Modifier.size(28.dp).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceVariant), contentAlignment = Alignment.Center) {
                    Icon(Icons.Default.SmartToy, null, Modifier.size(16.dp))
                }
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text("AURA", fontWeight = FontWeight.SemiBold, fontSize = 13.sp)
                    Spacer(Modifier.height(7.dp))
                    Text(message.text, fontSize = 15.sp, lineHeight = 24.sp)
                    Spacer(Modifier.height(8.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        val clipboard = LocalClipboardManager.current
                        IconButton(onClick = { clipboard.setText(AnnotatedString(message.text)) }) { Icon(Icons.Default.ContentCopy, "Copy response", Modifier.size(17.dp)) }
                    }
                }
            }
        }
    }
}

@Composable
private fun Composer(value: String, onValueChange: (String) -> Unit, onSend: () -> Unit, modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier.imePadding().navigationBarsPadding().padding(horizontal = 14.dp),
        shape = RoundedCornerShape(26.dp),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.75f)),
        shadowElevation = 2.dp
    ) {
        Column(Modifier.padding(horizontal = 12.dp, vertical = 10.dp)) {
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                modifier = Modifier.fillMaxWidth().heightIn(min = 32.dp, max = 140.dp).padding(horizontal = 5.dp, vertical = 5.dp),
                textStyle = LocalTextStyle.current.copy(color = MaterialTheme.colorScheme.onSurface, fontSize = 15.sp, lineHeight = 22.sp),
                cursorBrush = androidx.compose.ui.graphics.SolidColor(MaterialTheme.colorScheme.onSurface),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                keyboardActions = KeyboardActions(onSend = { onSend() }),
                decorationBox = { inner ->
                    Box {
                        if (value.isEmpty()) Text("Message AURA", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.45f), fontSize = 15.sp)
                        inner()
                    }
                }
            )
            Spacer(Modifier.height(7.dp))
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text("Your messages stay in this chat", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.45f), fontSize = 12.sp)
                Spacer(Modifier.weight(1f))
                FilledIconButton(onClick = onSend, enabled = value.isNotBlank(), modifier = Modifier.size(36.dp), shape = CircleShape) {
                    Icon(Icons.Default.Send, "Send message", Modifier.size(17.dp))
                }
            }
        }
    }
}
