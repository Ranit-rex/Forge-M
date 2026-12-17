package com.forgem.ai.shared

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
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
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.SmartToy
import androidx.compose.material.icons.filled.LightMode
import androidx.compose.material.icons.filled.DarkMode
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material.icons.filled.AttachFile
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material.icons.filled.ChatBubbleOutline
import androidx.compose.material.icons.filled.Public
import androidx.compose.material.icons.filled.Psychology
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
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.launch

private data class ChatMessage(val id: Int, val text: String, val fromUser: Boolean)
private data class ChatThread(
    val id: Int,
    val title: String,
    val preview: String,
    val messages: List<ChatMessage> = emptyList(),
    val archived: Boolean = false,
    val group: String = "Today"
)

private val darkBg = Color(0xFF000000)
private val darkPanel = Color(0xFF080808)
private val darkSurface = Color(0xFF111111)
private val darkHover = Color(0xFF1B1B1B)
private val darkBorder = Color(0x1FFFFFFF)
private val lightBg = Color(0xFFFFFFFF)
private val lightPanel = Color(0xFFFFFFFF)
private val lightSurface = Color(0xFFF5F5F5)
private val lightHover = Color(0xFFEDEDED)
private val lightBorder = Color(0x19000000)

@Composable
fun ForgeApp() {
    var dark by remember { mutableStateOf(true) }
    ApplySystemBars(dark)
    val colors = if (dark) darkColorScheme(
        background = darkBg,
        surface = darkPanel,
        surfaceVariant = darkSurface,
        primary = Color.White,
        onPrimary = Color(0xFF0D0D0D),
        onBackground = Color(0xFFECECEC),
        onSurface = Color(0xFFECECEC),
        outline = Color(0xFF454545),
        secondary = Color(0xFFB4B4B4)
    ) else lightColorScheme(
        background = lightBg,
        surface = lightPanel,
        surfaceVariant = lightSurface,
        primary = Color(0xFF0D0D0D),
        onPrimary = Color.White,
        onBackground = Color(0xFF0D0D0D),
        onSurface = Color(0xFF0D0D0D),
        outline = Color(0xFFE0E0E0),
        secondary = Color(0xFF676767)
    )

    MaterialTheme(colorScheme = colors) {
        ChatHome(dark = dark, onToggleTheme = { dark = !dark })
    }
}

@Composable
private fun ChatHome(dark: Boolean, onToggleTheme: () -> Unit) {
    val threads = remember { mutableStateListOf<ChatThread>() }
    val messages = remember { mutableStateListOf<ChatMessage>() }
    var activeThread by remember { mutableIntStateOf(0) }
    var drawerOpen by remember { mutableStateOf(false) }
    var sidebarVisible by remember { mutableStateOf(true) }
    var searchOpen by remember { mutableStateOf(false) }
    var searchText by remember { mutableStateOf("") }
    var showArchived by remember { mutableStateOf(false) }
    var settingsSection by remember { mutableStateOf("General") }
    var threadMenu by remember { mutableIntStateOf(-1) }
    var renameTarget by remember { mutableIntStateOf(-1) }
    var renameText by remember { mutableStateOf("") }
    var showSettings by remember { mutableStateOf(false) }
    var temporaryChat by remember { mutableStateOf(false) }
    var selectedModel by remember { mutableStateOf("Assistant Auto") }
    var searchMode by remember { mutableStateOf(false) }
    var reasonMode by remember { mutableStateOf(false) }
    var draft by remember { mutableStateOf("") }
    val listState = rememberLazyListState()
    val scope = rememberCoroutineScope()
    val clipboard = LocalClipboardManager.current

    fun newChat() {
        activeThread = 0
        messages.clear()
        draft = ""
        drawerOpen = false
    }

    fun sendMessage() {
        val value = draft.trim()
        if (value.isNotEmpty()) {
            val nextId = (messages.maxOfOrNull { it.id } ?: 0) + 1
            messages.add(ChatMessage(nextId, value, true))
            draft = ""
            if (!temporaryChat) {
                if (activeThread == 0) {
                    val id = (threads.maxOfOrNull { it.id } ?: 0) + 1
                    threads.add(0, ChatThread(id, value.take(34), value, messages.toList()))
                    activeThread = id
                } else {
                    val index = threads.indexOfFirst { it.id == activeThread }
                    if (index >= 0) {
                        threads[index] = threads[index].copy(
                            preview = value,
                            messages = messages.toList(),
                            group = "Today"
                        )
                    }
                }
            }
            scope.launch {
                if (messages.isNotEmpty()) listState.animateScrollToItem(messages.lastIndex)
            }
        }
    }

    BoxWithConstraints(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).statusBarsPadding()) {
        val wide = maxWidth >= 760.dp
        Row(Modifier.fillMaxSize()) {
            if (wide && sidebarVisible) {
                SidePanel(
                    dark = dark,
                    threads = threads,
                    activeThread = activeThread,
                    searchOpen = searchOpen,
                    searchText = searchText,
                    onSearchOpen = { searchOpen = !searchOpen; searchText = "" },
                    onSearchChange = { searchText = it },
                    onNewChat = ::newChat,
                    onSelectThread = { id ->
                        activeThread = id
                        messages.clear()
                        threads.firstOrNull { it.id == id }?.messages?.let { messages.addAll(it) }
                    },
                    onThreadMenu = { threadMenu = it },
                    onSettings = { settingsSection = "General"; showSettings = true },
                    showArchived = showArchived,
                    onToggleArchived = { showArchived = !showArchived }
                )
            }

            Column(Modifier.weight(1f).fillMaxHeight().navigationBarsPadding()) {
                TopBar(
                    wide = wide,
                    dark = dark,
                    temporaryChat = temporaryChat,
                    selectedModel = selectedModel,
                    onMenu = { if (wide) sidebarVisible = !sidebarVisible else drawerOpen = true },
                    onModelChange = { selectedModel = it },
                    onToggleTemporary = { temporaryChat = !temporaryChat },
                    onCopyChat = {
                        val transcript = messages.joinToString("\n\n") {
                            (if (it.fromUser) "You: " else "AURA: ") + it.text
                        }
                        if (transcript.isNotBlank()) clipboard.setText(AnnotatedString(transcript))
                    }
                )

                if (messages.isEmpty()) {
                    Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                        WelcomePanel(
                            modifier = Modifier.widthIn(max = 540.dp).fillMaxWidth().padding(horizontal = 16.dp),
                            onPrompt = { draft = it }
                        )
                    }
                } else {
                    Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.TopCenter) {
                        LazyColumn(
                            state = listState,
                            modifier = Modifier.widthIn(max = 768.dp).fillMaxWidth(),
                            contentPadding = PaddingValues(horizontal = if (wide) 24.dp else 16.dp, vertical = 24.dp),
                            verticalArrangement = Arrangement.spacedBy(22.dp)
                        ) {
                            itemsIndexed(messages, key = { _, message -> message.id }) { _, message ->
                                MessageRow(message = message)
                            }
                        }
                    }
                }

                Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                    Composer(
                        value = draft,
                        onValueChange = { draft = it },
                        onSend = ::sendMessage,
                        searchMode = searchMode,
                        reasonMode = reasonMode,
                        onToggleSearch = { searchMode = !searchMode },
                        onToggleReason = { reasonMode = !reasonMode },
                        modifier = Modifier.widthIn(max = 768.dp).fillMaxWidth()
                    )
                }
                Text(
                    if (temporaryChat) "Temporary chat · This conversation will not appear in history" else "AURA can make mistakes. Check important information.",
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                    color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.48f),
                    fontSize = 11.sp,
                    textAlign = TextAlign.Center
                )
            }
        }

        if (!wide && drawerOpen) {
            Row(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.5f))) {
                SidePanel(
                    dark = dark,
                    threads = threads,
                    activeThread = activeThread,
                    searchOpen = searchOpen,
                    searchText = searchText,
                    onSearchOpen = { searchOpen = !searchOpen; searchText = "" },
                    onSearchChange = { searchText = it },
                    onNewChat = ::newChat,
                    onSelectThread = { id ->
                        activeThread = id
                        messages.clear()
                        threads.firstOrNull { it.id == id }?.messages?.let { messages.addAll(it) }
                        drawerOpen = false
                    },
                    onThreadMenu = { threadMenu = it },
                    onSettings = { settingsSection = "General"; showSettings = true; drawerOpen = false },
                    showArchived = showArchived,
                    onToggleArchived = { showArchived = !showArchived },
                    modifier = Modifier.fillMaxHeight().width(280.dp)
                )
                Spacer(Modifier.weight(1f).fillMaxHeight().clickable { drawerOpen = false })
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
                    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                        Row(Modifier.fillMaxWidth().clickable {
                            renameTarget = thread.id
                            renameText = thread.title
                            threadMenu = -1
                        }, verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Default.Edit, null, Modifier.size(18.dp))
                            Spacer(Modifier.width(12.dp))
                            Text("Rename")
                        }
                        Row(Modifier.fillMaxWidth().clickable {
                            val index = threads.indexOfFirst { it.id == thread.id }
                            if (index >= 0) threads[index] = threads[index].copy(archived = !thread.archived)
                            if (activeThread == thread.id) newChat()
                            threadMenu = -1
                        }, verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Default.Archive, null, Modifier.size(18.dp))
                            Spacer(Modifier.width(12.dp))
                            Text(if (thread.archived) "Unarchive" else "Archive")
                        }
                        Row(Modifier.fillMaxWidth().clickable {
                            threads.removeAll { it.id == thread.id }
                            if (activeThread == thread.id) newChat()
                            threadMenu = -1
                        }, verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Default.Delete, null, Modifier.size(18.dp), tint = MaterialTheme.colorScheme.error)
                            Spacer(Modifier.width(12.dp))
                            Text("Delete", color = MaterialTheme.colorScheme.error)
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
            text = {
                OutlinedTextField(
                    value = renameText,
                    onValueChange = { renameText = it },
                    singleLine = true,
                    placeholder = { Text("Chat name") }
                )
            },
            confirmButton = {
                TextButton(onClick = {
                    val index = threads.indexOfFirst { it.id == renameTarget }
                    if (index >= 0 && renameText.isNotBlank()) {
                        threads[index] = threads[index].copy(title = renameText.trim())
                    }
                    renameTarget = -1
                }) { Text("Save") }
            },
            dismissButton = { TextButton(onClick = { renameTarget = -1 }) { Text("Cancel") } }
        )
    }

    if (showSettings) {
        SettingsDialog(
            dark = dark,
            selectedSection = settingsSection,
            onSectionChange = { settingsSection = it },
            onToggleTheme = onToggleTheme,
            onDismiss = { showSettings = false }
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
    showArchived: Boolean,
    onToggleArchived: () -> Unit,
    modifier: Modifier = Modifier.width(260.dp)
) {
    var profileMenuOpen by remember { mutableStateOf(false) }
    val filtered = threads.filter {
        it.archived == showArchived &&
            (it.title.contains(searchText, ignoreCase = true) || it.preview.contains(searchText, ignoreCase = true))
    }
    Column(modifier.background(if (dark) darkPanel else lightPanel).padding(12.dp)) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 4.dp, vertical = 8.dp)
        ) {
            Text("AURA", fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
            Spacer(Modifier.weight(1f))
            IconButton(onClick = onSearchOpen, modifier = Modifier.size(38.dp)) {
                Icon(Icons.Default.Search, "Search chats")
            }
            IconButton(onClick = onNewChat, modifier = Modifier.size(38.dp)) {
                Icon(Icons.Default.Add, "New chat")
            }
        }
        OutlinedButton(
            onClick = onNewChat,
            modifier = Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(10.dp),
            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp)
        ) {
            Icon(Icons.Default.Edit, null, Modifier.size(17.dp))
            Spacer(Modifier.width(9.dp))
            Text("New chat", modifier = Modifier.weight(1f), textAlign = TextAlign.Start, fontSize = 13.sp)
        }
        if (searchOpen) {
            Spacer(Modifier.height(10.dp))
            OutlinedTextField(
                value = searchText,
                onValueChange = onSearchChange,
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                placeholder = { Text("Search chats", fontSize = 13.sp) },
                leadingIcon = { Icon(Icons.Default.Search, null, Modifier.size(17.dp)) }
            )
        }
        Row(
            Modifier.fillMaxWidth().padding(start = 8.dp, top = 20.dp, bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                if (showArchived) "ARCHIVED" else "YOUR CHATS",
                color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.5f),
                fontSize = 11.sp,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 0.8.sp
            )
            Spacer(Modifier.weight(1f))
            TextButton(onClick = onToggleArchived, contentPadding = PaddingValues(horizontal = 5.dp, vertical = 2.dp)) {
                Text(if (showArchived) "Recent" else "Archived", fontSize = 11.sp)
            }
        }
        LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            val groups = filtered.groupBy { it.group }
            groups.forEach { (group, groupThreads) ->
                item(key = "group_$group") {
                    Text(
                        group.uppercase(),
                        modifier = Modifier.padding(start = 9.dp, top = 10.dp, bottom = 5.dp),
                        color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.45f),
                        fontSize = 10.sp,
                        fontWeight = FontWeight.SemiBold,
                        letterSpacing = 0.8.sp
                    )
                }
                items(groupThreads, key = { it.id }) { thread ->
                    Row(
                        Modifier.fillMaxWidth().clip(RoundedCornerShape(8.dp))
                            .background(if (thread.id == activeThread) MaterialTheme.colorScheme.surfaceVariant else Color.Transparent)
                            .clickable { onSelectThread(thread.id) }
                            .padding(start = 10.dp, end = 3.dp, top = 4.dp, bottom = 4.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(thread.title, modifier = Modifier.weight(1f).padding(vertical = 7.dp), maxLines = 1, fontSize = 13.sp)
                        IconButton(onClick = { onThreadMenu(thread.id) }, modifier = Modifier.size(34.dp)) {
                            Icon(Icons.Default.MoreHoriz, "Chat options", Modifier.size(18.dp))
                        }
                    }
                }
            }
            if (filtered.isEmpty()) {
                item {
                    Text(
                        if (searchText.isNotBlank()) "No matching chats" else "Your conversations will appear here",
                        modifier = Modifier.fillMaxWidth().padding(12.dp),
                        color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.5f),
                        fontSize = 12.sp
                    )
                }
            }
        }
        HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.45f))
        Box {
            Row(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(10.dp)).clickable { profileMenuOpen = true }
                    .padding(horizontal = 8.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Box(Modifier.size(32.dp).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceVariant), contentAlignment = Alignment.Center) {
                    Icon(Icons.Default.Person, "Profile", Modifier.size(18.dp))
                }
                Spacer(Modifier.width(10.dp))
                Column(Modifier.weight(1f)) {
                    Text("AURA", fontSize = 13.sp, fontWeight = FontWeight.Medium)
                    Text("Preview", fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.55f))
                }
                Icon(Icons.Default.MoreHoriz, "Profile menu")
            }
            DropdownMenu(expanded = profileMenuOpen, onDismissRequest = { profileMenuOpen = false }) {
                DropdownMenuItem(
                    text = { Text("Settings") },
                    leadingIcon = { Icon(Icons.Default.Settings, null) },
                    onClick = { profileMenuOpen = false; onSettings() }
                )
            }
        }
    }
}

@Composable
private fun TopBar(
    wide: Boolean,
    dark: Boolean,
    temporaryChat: Boolean,
    selectedModel: String,
    onMenu: () -> Unit,
    onModelChange: (String) -> Unit,
    onToggleTemporary: () -> Unit,
    onCopyChat: () -> Unit
) {
    var modelMenuOpen by remember { mutableStateOf(false) }
    Row(
        Modifier.fillMaxWidth().height(58.dp).padding(horizontal = 12.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        IconButton(onClick = onMenu, modifier = Modifier.size(40.dp)) {
            Icon(Icons.Default.Menu, "Toggle sidebar")
        }
        Box {
            TextButton(onClick = { modelMenuOpen = true }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 6.dp)) {
                Text(selectedModel, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                Icon(Icons.Default.KeyboardArrowDown, null, Modifier.size(18.dp))
            }
            DropdownMenu(expanded = modelMenuOpen, onDismissRequest = { modelMenuOpen = false }) {
                listOf("Assistant Auto", "Assistant Fast", "Assistant Thinking").forEach { model ->
                    DropdownMenuItem(
                        text = { Text(model) },
                        onClick = { onModelChange(model); modelMenuOpen = false }
                    )
                }
            }
        }
        if (temporaryChat) {
            Spacer(Modifier.width(5.dp))
            Surface(shape = CircleShape, color = MaterialTheme.colorScheme.surfaceVariant) {
                Text("Temporary", modifier = Modifier.padding(horizontal = 9.dp, vertical = 5.dp), fontSize = 11.sp)
            }
        }
        Spacer(Modifier.weight(1f))
        IconButton(onClick = onToggleTemporary, modifier = Modifier.size(40.dp)) {
            Icon(
                if (temporaryChat) Icons.Default.ChatBubbleOutline else Icons.Default.ChatBubbleOutline,
                if (temporaryChat) "Turn off temporary chat" else "Start temporary chat"
            )
        }
        IconButton(onClick = onCopyChat, modifier = Modifier.size(40.dp)) {
            Icon(Icons.Default.ContentCopy, "Copy conversation")
        }
    }
    HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.35f))
}

@Composable
private fun WelcomePanel(modifier: Modifier, onPrompt: (String) -> Unit) {
    Column(modifier, horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
        Text("What can I help with?", fontSize = 26.sp, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center)
        Spacer(Modifier.height(18.dp))
        val prompts = listOf(
            "Help me plan a new app",
            "Explain a difficult topic simply",
            "Write and review some code",
            "Summarise a long document"
        )
        prompts.forEach { prompt ->
            Surface(
                modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp).clickable { onPrompt(prompt) },
                shape = RoundedCornerShape(12.dp),
                color = MaterialTheme.colorScheme.surfaceVariant,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.35f))
            ) {
                Text(prompt, modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp), fontSize = 13.sp, color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.8f))
            }
        }
    }
}

@Composable
private fun MessageRow(message: ChatMessage) {
    Column(Modifier.fillMaxWidth(), horizontalAlignment = if (message.fromUser) Alignment.End else Alignment.Start) {
        if (message.fromUser) {
            Surface(
                color = MaterialTheme.colorScheme.surfaceVariant,
                shape = RoundedCornerShape(18.dp),
                modifier = Modifier.widthIn(max = 620.dp)
            ) {
                Text(message.text, Modifier.padding(horizontal = 16.dp, vertical = 11.dp), fontSize = 15.sp, lineHeight = 23.sp)
            }
        } else {
            val clipboard = LocalClipboardManager.current
            Column(Modifier.fillMaxWidth().widthIn(max = 720.dp)) {
                Text(message.text.substringBefore("```"), fontSize = 15.sp, lineHeight = 24.sp)
                val codeParts = Regex("```([\\w+-]*)\\n([\\s\\S]*?)```").findAll(message.text)
                codeParts.forEach { match ->
                    val language = match.groupValues[1].ifBlank { "code" }
                    val code = match.groupValues[2].trimEnd()
                    Spacer(Modifier.height(10.dp))
                    Surface(
                        color = if (MaterialTheme.colorScheme.background == darkBg) Color(0xFF0D0D0D) else Color(0xFF111827),
                        shape = RoundedCornerShape(12.dp),
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.5f))
                    ) {
                        Column {
                            Row(
                                Modifier.fillMaxWidth().background(Color.White.copy(alpha = 0.06f)).padding(horizontal = 12.dp, vertical = 7.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(language, modifier = Modifier.weight(1f), color = Color(0xFFD1D5DB), fontSize = 11.sp)
                                TextButton(onClick = { clipboard.setText(AnnotatedString(code)) }, contentPadding = PaddingValues(horizontal = 6.dp, vertical = 2.dp)) {
                                    Icon(Icons.Default.ContentCopy, null, Modifier.size(14.dp), tint = Color(0xFFD1D5DB))
                                    Spacer(Modifier.width(4.dp))
                                    Text("Copy", color = Color(0xFFD1D5DB), fontSize = 11.sp)
                                }
                            }
                            Text(code, modifier = Modifier.fillMaxWidth().padding(14.dp), color = Color(0xFFF3F4F6), fontSize = 12.sp, lineHeight = 18.sp)
                        }
                    }
                }
                val trailing = message.text.substringAfterLast("```", "")
                if (codeParts.any() && trailing.isNotBlank()) {
                    Spacer(Modifier.height(8.dp))
                    Text(trailing, fontSize = 15.sp, lineHeight = 24.sp)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    IconButton(onClick = { clipboard.setText(AnnotatedString(message.text)) }, modifier = Modifier.size(34.dp)) {
                        Icon(Icons.Default.ContentCopy, "Copy message", Modifier.size(16.dp))
                    }
                }
            }
        }
    }
}

@Composable
private fun Composer(
    value: String,
    onValueChange: (String) -> Unit,
    onSend: () -> Unit,
    searchMode: Boolean,
    reasonMode: Boolean,
    onToggleSearch: () -> Unit,
    onToggleReason: () -> Unit,
    modifier: Modifier = Modifier
) {
    Surface(
        modifier = modifier.imePadding().padding(horizontal = 14.dp),
        shape = RoundedCornerShape(24.dp),
        color = MaterialTheme.colorScheme.surfaceVariant,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.7f))
    ) {
        Column(Modifier.padding(horizontal = 12.dp, vertical = 10.dp)) {
            BasicTextField(
                value = value,
                onValueChange = onValueChange,
                modifier = Modifier.fillMaxWidth().heightIn(min = 30.dp, max = 180.dp).padding(horizontal = 4.dp, vertical = 4.dp),
                textStyle = LocalTextStyle.current.copy(color = MaterialTheme.colorScheme.onSurface, fontSize = 15.sp, lineHeight = 22.sp),
                cursorBrush = androidx.compose.ui.graphics.SolidColor(MaterialTheme.colorScheme.onSurface),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                keyboardActions = KeyboardActions(onSend = { onSend() }),
                decorationBox = { inner ->
                    Box {
                        if (value.isEmpty()) Text("Ask anything", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.48f), fontSize = 15.sp)
                        inner()
                    }
                }
            )
            Spacer(Modifier.height(8.dp))
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                IconButton(onClick = {}, enabled = false, modifier = Modifier.size(36.dp)) {
                    Icon(Icons.Default.AttachFile, "Attachments unavailable in this preview", Modifier.size(19.dp))
                }
                ToolChip("Search", searchMode, onToggleSearch, Icons.Default.Public)
                Spacer(Modifier.width(6.dp))
                ToolChip("Reason", reasonMode, onToggleReason, Icons.Default.Psychology)
                Spacer(Modifier.weight(1f))
                IconButton(onClick = {}, enabled = false, modifier = Modifier.size(36.dp)) {
                    Icon(Icons.Default.Mic, "Voice unavailable in this preview", Modifier.size(19.dp))
                }
                FilledIconButton(
                    onClick = onSend,
                    enabled = value.isNotBlank(),
                    modifier = Modifier.size(36.dp),
                    shape = CircleShape
                ) {
                    Icon(Icons.Default.Send, "Send message", Modifier.size(17.dp))
                }
            }
        }
    }
}

@Composable
private fun ToolChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    icon: androidx.compose.ui.graphics.vector.ImageVector
) {
    Surface(
        modifier = Modifier.clip(CircleShape).clickable { onClick() },
        shape = CircleShape,
        color = if (selected) MaterialTheme.colorScheme.surface else Color.Transparent,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.6f))
    ) {
        Row(Modifier.padding(horizontal = 9.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Icon(icon, null, Modifier.size(14.dp), tint = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.75f))
            Spacer(Modifier.width(5.dp))
            Text(label, fontSize = 11.sp, color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.8f))
        }
    }
}

@Composable
private fun SettingsDialog(
    dark: Boolean,
    selectedSection: String,
    onSectionChange: (String) -> Unit,
    onToggleTheme: () -> Unit,
    onDismiss: () -> Unit
) {
    val sections = listOf("General", "Personalization", "Data Controls")
    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false)
    ) {
        Surface(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 24.dp)
                .widthIn(max = 680.dp).heightIn(max = 520.dp),
            shape = RoundedCornerShape(16.dp),
            color = MaterialTheme.colorScheme.background,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.5f)),
            shadowElevation = 12.dp
        ) {
            Column(Modifier.fillMaxWidth().heightIn(max = 520.dp)) {
                Row(
                    Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text("Settings", fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
                    Spacer(Modifier.weight(1f))
                    IconButton(onClick = onDismiss, modifier = Modifier.size(36.dp)) {
                        Icon(Icons.Default.Close, "Close settings")
                    }
                }
                HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.45f))
                Row(Modifier.weight(1f).fillMaxWidth()) {
                    Column(
                        Modifier.width(150.dp).fillMaxHeight()
                            .background(MaterialTheme.colorScheme.surface)
                            .padding(8.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp)
                    ) {
                        sections.forEach { section ->
                            Row(
                                Modifier.fillMaxWidth().clip(RoundedCornerShape(8.dp))
                                    .background(if (selectedSection == section) MaterialTheme.colorScheme.surfaceVariant else Color.Transparent)
                                    .clickable { onSectionChange(section) }
                                    .padding(horizontal = 10.dp, vertical = 10.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(section, fontSize = 12.sp, fontWeight = if (selectedSection == section) FontWeight.SemiBold else FontWeight.Normal)
                            }
                        }
                    }
                    VerticalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.4f))
                    Column(Modifier.weight(1f).fillMaxHeight().padding(horizontal = 18.dp, vertical = 18.dp)) {
                        Text(selectedSection, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
                        Spacer(Modifier.height(16.dp))
                        when (selectedSection) {
                            "General" -> {
                                Text("Appearance", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                                Spacer(Modifier.height(10.dp))
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    FilterChip(selected = !dark, onClick = { if (dark) onToggleTheme() }, label = { Text("Light") })
                                    FilterChip(selected = dark, onClick = { if (!dark) onToggleTheme() }, label = { Text("Dark") })
                                }
                                Spacer(Modifier.height(18.dp))
                                HorizontalDivider(color = MaterialTheme.colorScheme.outline.copy(alpha = 0.35f))
                                Spacer(Modifier.height(16.dp))
                                Text("Language", fontWeight = FontWeight.Medium, fontSize = 14.sp)
                                Text("AURA follows the app and device language defaults.", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.62f), fontSize = 13.sp)
                            }
                            "Personalization" -> {
                                Text("Personalization controls are not connected in this preview.", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.65f), fontSize = 13.sp, lineHeight = 20.sp)
                            }
                            else -> {
                                Text("Chat export and account deletion will appear when authenticated data management is available.", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.65f), fontSize = 13.sp, lineHeight = 20.sp)
                            }
                        }
                        Spacer(Modifier.weight(1f))
                        Text("AURA · Preview", color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.42f), fontSize = 11.sp)
                    }
                }
            }
        }
    }
}
