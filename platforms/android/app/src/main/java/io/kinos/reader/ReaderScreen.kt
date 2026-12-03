package io.kinos.reader

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.text.TextStyle
import androidx.compose.material3.Slider
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.displayCutout
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsIgnoringVisibility
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.statusBarsIgnoringVisibility
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.ArrowBack
import androidx.compose.material.icons.automirrored.outlined.List
import androidx.compose.material.icons.filled.Bookmark
import androidx.compose.material.icons.outlined.BookmarkBorder
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.EditNote
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material.icons.outlined.TextFields
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.pointer.util.VelocityTracker
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import uniffi.engine_ffi.PageStyle
import uniffi.engine_ffi.SearchResult
import uniffi.engine_ffi.TapResult
import uniffi.engine_ffi.TocItem
import uniffi.engine_ffi.WordHit
import kotlin.math.abs
import kotlin.math.roundToInt

private enum class Sheet { None, Contents, Bookmarks, Notes, Settings, Search }

@OptIn(ExperimentalLayoutApi::class, ExperimentalMaterial3Api::class)
@Composable
fun ReaderScreen(
    settings: SettingsStore,
    source: ReadingSource,
    key: String,
    volumeTurns: SharedFlow<Int>,
    onClose: () -> Unit,
) {
    val controller = remember(key) { ReaderController(source) }
    DisposableEffect(controller) { onDispose { controller.close() } }
    val prefs by settings.settings.collectAsState()
    val systemDark = androidx.compose.foundation.isSystemInDarkTheme()
    val theme = prefs.effectiveTheme(systemDark)
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val density = LocalDensity.current

    var controls by remember { mutableStateOf(false) }
    var sheet by remember { mutableStateOf(Sheet.None) }
    var note by remember { mutableStateOf<TapResult.Note?>(null) }
    var external by remember { mutableStateOf<String?>(null) }
    var word by remember { mutableStateOf<WordHit?>(null) }
    // a picture opened full screen (long-press on it)
    var picture by remember { mutableStateOf<androidx.compose.ui.graphics.ImageBitmap?>(null) }
    // pinching the page: the text size it would become
    var pinch by remember { mutableStateOf<Float?>(null) }
    // writing a note: on a new highlight at this place, or on an existing highlight
    var noteAt by remember { mutableStateOf<uniffi.engine_ffi.Position?>(null) }
    var noteFor by remember { mutableStateOf<Highlight?>(null) }
    var searchQuery by remember { mutableStateOf("") }
    var offset by remember { mutableFloatStateOf(0f) }
    val turnLock = remember { Mutex() }
    val pages = controller.pages

    SystemBars(visible = controls || sheet != Sheet.None, lightBars = !theme.dark, keepOn = prefs.keepScreenOn)

    // insets that don't change when the bars hide, so pages keep their layout
    val topInset = WindowInsets.statusBarsIgnoringVisibility.getTop(density)
        .coerceAtLeast(WindowInsets.displayCutout.getTop(density))
    val bottomInset = WindowInsets.navigationBarsIgnoringVisibility.getBottom(density)

    BoxWithConstraints(Modifier.fillMaxSize().background(theme.paperColor)) {
        val w = constraints.maxWidth
        val h = constraints.maxHeight
        val fontScale = LocalConfiguration.current.fontScale
        val spec = with(density) {
            PageSpec(
                width = w, height = h, theme = theme, typeface = prefs.typeface,
                style = PageStyle(
                    fontSize = (prefs.fontSizeSp * fontScale * this.density).roundToInt().toUShort(),
                    margin = prefs.margins.dp.dp.roundToPx(),
                    top = topInset + 30.dp.roundToPx(),
                    bottom = bottomInset + 40.dp.roundToPx(),
                    lineSpacing = prefs.spacing.percent,
                    hyphenate = prefs.hyphenate,
                    justify = prefs.justify,
                    weight = prefs.boldness.ordinal.toUByte(),
                ),
            )
        }
        LaunchedEffect(spec) { controller.configure(spec) }

        val width = w.toFloat()
        suspend fun slide(dir: Int) {
            val target = -dir * width
            animate(offset, target, animationSpec = tween(durationMillis = 210, easing = FastOutSlowInEasing)) { v, _ -> offset = v }
            controller.turn(dir) { offset = 0f }
        }
        fun turn(dir: Int) {
            scope.launch {
                turnLock.withLock {
                    val p = controller.pages
                    val neighbour = if (dir > 0) p.next else p.prev
                    if (neighbour != null) slide(dir) else controller.turn(dir)
                }
            }
        }
        LaunchedEffect(Unit) { volumeTurns.collect { if (sheet == Sheet.None) turn(it) } }

        // --- the page, following the finger during a swipe ---
        Canvas(
            Modifier.fillMaxSize()
                .graphicsLayer { pinch?.let { z -> scaleX = z; scaleY = z } }
                // two fingers: pinch to change the text size (applied when the fingers lift)
                .pointerInput(Unit) {
                    awaitEachGesture {
                        awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
                        var zoom = 1f
                        var pinching = false
                        do {
                            val event = awaitPointerEvent(PointerEventPass.Initial)
                            if (event.changes.count { it.pressed } >= 2) {
                                pinching = true
                                zoom = (zoom * event.calculateZoom()).coerceIn(0.5f, 2.5f)
                                pinch = zoom
                                event.changes.forEach { it.consume() }
                            }
                        } while (event.changes.any { it.pressed })
                        if (pinching) {
                            val size = (settings.settings.value.fontSizeSp * zoom).roundToInt()
                                .coerceIn(ReaderSettings.MIN_FONT, ReaderSettings.MAX_FONT)
                            settings.update { it.copy(fontSizeSp = size) }
                        }
                        pinch = null
                    }
                }
                .pointerInput(Unit) {
                    val tracker = VelocityTracker()
                    detectHorizontalDragGestures(
                        onDragStart = { tracker.resetTracking(); controls = false; word = null },
                        onDragEnd = {
                            val v = tracker.calculateVelocity().x
                            scope.launch {
                                turnLock.withLock {
                                    val p = controller.pages
                                    val dir = when {
                                        (offset < -width * 0.18f || v < -900f) && offset < 0 && p.next != null -> 1
                                        (offset > width * 0.18f || v > 900f) && offset > 0 && p.prev != null -> -1
                                        else -> 0
                                    }
                                    if (dir != 0) slide(dir)
                                    else animate(offset, 0f, animationSpec = tween(180)) { x, _ -> offset = x }
                                }
                            }
                        },
                        onDragCancel = { scope.launch { animate(offset, 0f) { x, _ -> offset = x } } },
                    ) { change, dx ->
                        change.consume()
                        tracker.addPosition(change.uptimeMillis, change.position)
                        val p = controller.pages
                        val blocked = (offset + dx < 0 && p.next == null) || (offset + dx > 0 && p.prev == null)
                        offset = (offset + if (blocked) dx * 0.2f else dx).coerceIn(-width, width)
                    }
                }
                .pointerInput(Unit) {
                    detectTapGestures(
                        onTap = { pos ->
                            if (word != null) { word = null; return@detectTapGestures }
                            if (controls) { controls = false; return@detectTapGestures }
                            scope.launch {
                                when (val t = controller.tap(pos.x.toInt(), pos.y.toInt())) {
                                    is TapResult.Jump -> controller.goto(t.position)
                                    is TapResult.Note -> note = t
                                    is TapResult.External -> external = t.url
                                    TapResult.Nothing -> when {
                                        pos.x < width * 0.3f -> turn(-1)
                                        pos.x > width * 0.7f -> turn(1)
                                        else -> controls = true
                                    }
                                }
                            }
                        },
                        onLongPress = { pos ->
                            scope.launch {
                                // a picture opens full screen; a word shows its definition and actions
                                val img = controller.imageAt(pos.x.toInt(), pos.y.toInt())
                                    ?.let { android.graphics.BitmapFactory.decodeByteArray(it, 0, it.size) }
                                if (img != null) picture = img.asImageBitmap()
                                else word = controller.wordAt(pos.x.toInt(), pos.y.toInt())
                            }
                        },
                    )
                },
        ) {
            val cur = pages.current
            if (cur != null) {
                if (offset < 0) pages.next?.let { drawImage(it, Offset(offset + width, 0f)) }
                if (offset > 0) pages.prev?.let { drawImage(it, Offset(offset - width, 0f)) }
                drawImage(cur, Offset(offset, 0f))
                // a soft shadow on the edge of the moving page
                if (offset != 0f) {
                    val edge = if (offset < 0) offset + width else offset
                    val shade = Color.Black.copy(alpha = if (theme.dark) 0.5f else 0.12f)
                    drawRect(
                        Brush.horizontalGradient(listOf(shade, Color.Transparent), startX = edge, endX = edge + 24.dp.toPx()),
                        topLeft = Offset(edge, 0f), size = Size(24.dp.toPx(), size.height),
                    )
                }
            }
            word?.let { wd ->
                drawRoundRect(
                    color = Color(0xFFE0A27E).copy(alpha = 0.35f),
                    topLeft = Offset(wd.left.toFloat() + offset, wd.top.toFloat()),
                    size = Size((wd.right - wd.left).toFloat(), (wd.bottom - wd.top).toFloat()),
                    cornerRadius = CornerRadius(4.dp.toPx()),
                )
            }
        }

        // --- footer: where you are (in the page's colours, the theme's type) ---
        if (pages.current != null) {
            val faded = theme.inkColor.copy(alpha = 0.55f)
            val footer = TextStyle(fontFamily = look.theme.ui, fontSize = 11.sp, letterSpacing = if (look.theme.caps) 0.6.sp else 0.sp)
            Row(
                Modifier.align(Alignment.BottomCenter).fillMaxWidth()
                    .padding(bottom = with(density) { bottomInset.toDp() } + 12.dp)
                    .padding(horizontal = (prefs.margins.dp + 2).dp)
                    .offset { IntOffset(offset.roundToInt(), 0) },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(look.caps(pages.chapterTitle), style = footer, color = faded, maxLines = 1, overflow = TextOverflow.Ellipsis,
                     modifier = Modifier.weight(1f))
                Spacer(Modifier.width(12.dp))
                Text(look.caps("${footerPlace(pages)}  ·  ${(pages.progress * 100).roundToInt()}%"), style = footer, color = faded, maxLines = 1)
            }
        }
        if (pages.bookmarked) {
            Icon(
                Icons.Filled.Bookmark, contentDescription = "Bookmarked",
                tint = if (theme.dark) theme.inkColor else look.p.accent,
                modifier = Modifier.align(Alignment.TopEnd).padding(top = with(density) { topInset.toDp() }, end = 14.dp)
                    .size(26.dp).offset { IntOffset(offset.roundToInt(), 0) },
            )
        }
        if (pages.current == null && controller.error == null) {
            Text(look.caps("Opening…"), style = Type.button, color = theme.inkColor.copy(alpha = 0.6f), modifier = Modifier.align(Alignment.Center))
        }
        controller.error?.let { msg ->
            Column(Modifier.align(Alignment.Center).padding(32.dp)) {
                Text(look.caps("This couldn't be opened"), style = Type.heading, color = theme.inkColor)
                Spacer(Modifier.height(8.dp))
                Text(msg, style = Type.body, color = theme.inkColor.copy(alpha = 0.7f))
                Spacer(Modifier.height(16.dp))
                Text(look.caps("‹ Back"), style = Type.button, color = theme.inkColor, modifier = Modifier.clickable(onClick = onClose).padding(vertical = 8.dp))
            }
        }

        // pinching: the text size the page will get
        pinch?.let { z ->
            val size = (prefs.fontSizeSp * z).roundToInt().coerceIn(ReaderSettings.MIN_FONT, ReaderSettings.MAX_FONT)
            Text(look.caps("Text size $size"), style = Type.button, color = theme.paperColor,
                 modifier = Modifier.align(Alignment.Center).background(theme.inkColor.copy(alpha = 0.85f), look.smallShape)
                     .padding(horizontal = 18.dp, vertical = 10.dp))
        }

        // --- first time: show where to tap ---
        if (!prefs.seenTapGuide && pages.current != null && controller.error == null) {
            TapGuide(theme) { settings.update { it.copy(seenTapGuide = true) } }
        }

        // --- controls ---
        AnimatedVisibility(
            visible = controls, enter = fadeIn() + slideInVertically { -it }, exit = fadeOut() + slideOutVertically { -it },
            modifier = Modifier.align(Alignment.TopCenter),
        ) {
            val l = look
            Column(Modifier.fillMaxWidth().background(l.p.paper).windowInsetsPadding(WindowInsets.statusBars)) {
                Row(Modifier.fillMaxWidth().height(60.dp).padding(end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("‹", style = Type.display, color = l.p.ink,
                         modifier = Modifier.clickable(onClick = onClose).padding(horizontal = 16.dp, vertical = 6.dp))
                    Column(Modifier.weight(1f).padding(end = 8.dp)) {
                        Text(source.title, style = Type.title.copy(fontSize = 16.sp), color = l.p.ink, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        if (source.author.isNotBlank()) {
                            Text(l.caps(source.author), style = Type.label, color = l.p.muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                    // Aa: typeface, size and the rest of the page's look, where e-readers put it
                    InkButton("Aa", { sheet = Sheet.Settings }, topButton, compact = true, keepCase = true)
                    Spacer(Modifier.width(6.dp))
                    InkButton("Find in book", { sheet = Sheet.Search }, topButton, compact = true, icon = Icons.Outlined.Search)
                    if (source.state.supportsBookmarks) {
                        Spacer(Modifier.width(6.dp))
                        InkButton(if (pages.bookmarked) "Remove bookmark" else "Bookmark this page",
                                  { scope.launch { controller.toggleBookmark() } }, topButton, compact = true, filled = pages.bookmarked,
                                  icon = if (pages.bookmarked) Icons.Filled.Bookmark else Icons.Outlined.BookmarkBorder)
                    }
                }
                Rule(thickness = if (l.theme.id == "eink") 2.dp else 1.dp, color = if (l.theme.id == "eink") l.p.ink else l.p.faint)
            }
        }
        AnimatedVisibility(
            visible = controls, enter = fadeIn() + slideInVertically { it }, exit = fadeOut() + slideOutVertically { it },
            modifier = Modifier.align(Alignment.BottomCenter),
        ) {
            BottomControls(
                pages = pages,
                onSeek = { f -> scope.launch { controller.gotoProgress(f) } },
                onContents = { sheet = Sheet.Contents },
                onBookmarks = { sheet = Sheet.Bookmarks },
                onNotes = { sheet = Sheet.Notes },
            )
        }
    }

    // --- sheets and dialogs ---
    word?.let { wd ->
        WordSheet(
            wd,
            canHighlight = source.state.supportsBookmarks,
            onDismiss = { word = null },
            onHighlight = { scope.launch { controller.highlight(wd.position) }; word = null },
            onNote = { noteAt = wd.position; word = null },
            onSearch = { searchQuery = wd.text; sheet = Sheet.Search; word = null },
            onCopy = {
                (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager)
                    .setPrimaryClip(ClipData.newPlainText(wd.text, wd.text))
                word = null
            },
            onShare = {
                context.startActivity(Intent.createChooser(
                    Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, wd.text), null))
                word = null
            },
            onWeb = { webSearch(context, "define ${wd.text}"); word = null },
        )
    }
    if (noteAt != null || noteFor != null) {
        NoteDialog(initial = noteFor?.note ?: "", onDismiss = { noteAt = null; noteFor = null }) { text ->
            val at = noteAt
            val h = noteFor
            noteAt = null; noteFor = null
            scope.launch { if (h != null) controller.setNote(h, text) else if (at != null) controller.highlight(at, text) }
        }
    }
    picture?.let { img -> PictureViewer(img, theme.dark) { picture = null } }
    when (sheet) {
        Sheet.Contents, Sheet.Bookmarks, Sheet.Notes -> ContentsSheet(controller,
                                                     tab = when (sheet) { Sheet.Bookmarks -> 1; Sheet.Notes -> 2; else -> 0 },
                                                     onDismiss = { sheet = Sheet.None }, onEditNote = { noteFor = it }) { p ->
            sheet = Sheet.None; controls = false
            scope.launch { controller.goto(p) }
        }
        Sheet.Settings -> SettingsSheet(prefs, systemDark, settings::update) { sheet = Sheet.None }
        Sheet.Search -> SearchSheet(controller, searchQuery, { searchQuery = it }, onDismiss = { sheet = Sheet.None }) { r ->
            sheet = Sheet.None; controls = false
            scope.launch { controller.gotoResult(r) }
        }
        Sheet.None -> {}
    }
    note?.let { n ->
        InkDialog(
            title = "Note", confirm = "Go there", dismiss = "Close",
            onConfirm = { note = null; scope.launch { controller.goto(n.target) } }, onDismiss = { note = null },
            body = {
                Text(n.text, style = Type.body.copy(fontSize = 15.sp, lineHeight = 22.sp), color = look.p.ink,
                     modifier = Modifier.heightIn(max = 360.dp).verticalScroll(rememberScrollState()))
            },
        )
    }
    external?.let { url ->
        InkDialog(
            title = "Open link", text = url, confirm = "Open", onDismiss = { external = null },
            onConfirm = {
                external = null
                try {
                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
                } catch (e: Exception) {
                    Toast.makeText(context, "No app can open this link.", Toast.LENGTH_SHORT).show()
                }
            },
        )
    }
}

/** The three tap zones, shown over the first page once; any tap dismisses it. */
@Composable
private fun TapGuide(theme: PageTheme, onDone: () -> Unit) {
    val l = look
    val veil = if (theme.dark) Color.Black.copy(alpha = 0.92f) else Color(0xFF141414).copy(alpha = 0.93f)
    val fg = Color(0xFFF3F1EC)
    val label = TextStyle(fontFamily = l.theme.label, fontWeight = FontWeight.SemiBold, fontSize = 13.sp,
                          letterSpacing = if (l.theme.caps) 1.3.sp else 0.sp)
    Row(Modifier.fillMaxSize().background(veil).clickable(onClick = onDone)) {
        listOf("‹" to "Back", "☰" to "Menu", "›" to "Next").forEachIndexed { i, (mark, text) ->
            if (i > 0) Box(Modifier.width(1.dp).fillMaxHeight().background(fg.copy(alpha = 0.35f)))
            Column(Modifier.weight(if (i == 1) 0.4f else 0.3f).fillMaxHeight(), verticalArrangement = Arrangement.Center,
                   horizontalAlignment = Alignment.CenterHorizontally) {
                Text(if (mark == "☰") "···" else mark, style = label.copy(fontSize = 34.sp), color = fg)
                Spacer(Modifier.height(10.dp))
                Text(l.caps(text), style = label, color = fg, textAlign = androidx.compose.ui.text.style.TextAlign.Center)
                if (i != 1) {
                    Spacer(Modifier.height(6.dp))
                    Text(l.caps("tap or swipe"), style = label.copy(fontSize = 10.sp, fontWeight = FontWeight.Normal), color = fg.copy(alpha = 0.7f))
                }
            }
        }
    }
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.BottomCenter) {
        Text(l.caps("Tap anywhere to start reading"), style = label.copy(fontSize = 11.sp), color = fg.copy(alpha = 0.8f),
             modifier = Modifier.padding(bottom = 72.dp))
    }
}

private fun webSearch(context: Context, q: String) {
    try {
        context.startActivity(Intent(Intent.ACTION_WEB_SEARCH).putExtra("query", q))
    } catch (e: Exception) {
        context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://duckduckgo.com/?q=" + Uri.encode(q))))
    }
}

/** Full-screen reading: bars hidden while reading, shown with the controls. */
@Composable
private fun SystemBars(visible: Boolean, lightBars: Boolean, keepOn: Boolean) {
    val view = LocalView.current
    val window = (view.context as? Activity)?.window ?: return
    DisposableEffect(visible, lightBars, keepOn) {
        val c = WindowCompat.getInsetsController(window, view)
        c.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        if (visible) c.show(WindowInsetsCompat.Type.systemBars()) else c.hide(WindowInsetsCompat.Type.systemBars())
        c.isAppearanceLightStatusBars = lightBars
        c.isAppearanceLightNavigationBars = lightBars
        view.keepScreenOn = keepOn
        onDispose {}
    }
    DisposableEffect(Unit) {
        onDispose {
            val c = WindowCompat.getInsetsController(window, view)
            c.show(WindowInsetsCompat.Type.systemBars())
            view.keepScreenOn = false
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun BottomControls(pages: Pages, onSeek: (Float) -> Unit, onContents: () -> Unit, onBookmarks: () -> Unit, onNotes: () -> Unit) {
    val l = look
    var dragging by remember { mutableStateOf<Float?>(null) }
    Column(Modifier.fillMaxWidth().background(l.p.paper)) {
        Rule(thickness = if (l.theme.id == "eink") 2.dp else 1.dp, color = if (l.theme.id == "eink") l.p.ink else l.p.faint)
        Column(Modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.navigationBars).padding(horizontal = 16.dp, vertical = 10.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(l.caps(pages.chapterTitle), style = Type.label, color = l.p.ink, maxLines = 1,
                     overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                val pct = ((dragging ?: pages.progress) * 100).roundToInt()
                Text("$pct%", style = Type.meta, color = l.p.ink)
            }
            Slider(
                value = dragging ?: pages.progress,
                onValueChange = { dragging = it },
                onValueChangeFinished = { dragging?.let(onSeek); dragging = null },
                thumb = {
                    Box(Modifier.size(width = if (l.theme.corner > 0.dp) 20.dp else 8.dp, height = 22.dp)
                        .background(l.p.accent, if (l.theme.corner > 0.dp) CircleShape else RectangleShape))
                },
                track = { state ->
                    val f = ((state.value - state.valueRange.start) / (state.valueRange.endInclusive - state.valueRange.start)).coerceIn(0f, 1f)
                    Box(Modifier.fillMaxWidth().height(if (l.theme.id == "eink") 4.dp else 3.dp).background(l.p.faint, l.smallShape)) {
                        Box(Modifier.fillMaxWidth(f).fillMaxHeight().background(l.p.accent, l.smallShape))
                    }
                },
            )
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                // (text and page options are under Aa in the top bar)
                // the three lists, each one tap away
                InkButton("Contents", onContents, Modifier.weight(1f), icon = Icons.AutoMirrored.Outlined.List, iconAndLabel = true, compact = true)
                InkButton("Bookmarks", onBookmarks, Modifier.weight(1f), icon = Icons.Outlined.BookmarkBorder, iconAndLabel = true, compact = true)
                InkButton("Notes", onNotes, Modifier.weight(1f), icon = Icons.Outlined.EditNote, iconAndLabel = true, compact = true)
            }
        }
    }
}

/** The reader's top-bar buttons (Aa, Find, Bookmark): all the same size. */
private val topButton = Modifier.size(width = 46.dp, height = 40.dp)

/** The footer's "where am I": pages left in the chapter, what comes next, or the end of the book. */
private fun footerPlace(p: Pages): String = when {
    p.atEnd -> "End of book"
    p.pagesLeft > 0 -> "${p.pagesLeft} ${if (p.pagesLeft == 1) "page" else "pages"} left${if (p.chaptered) " in chapter" else ""}"
    p.nextTitle.isNotBlank() -> "Next: ${p.nextTitle}"
    else -> "Last page of chapter"
}

@Composable
private fun ContentsSheet(controller: ReaderController, tab: Int, onDismiss: () -> Unit, onEditNote: (Highlight) -> Unit,
                          onPick: (uniffi.engine_ffi.Position) -> Unit) {
    val l = look
    var toc by remember { mutableStateOf<List<TocItem>>(emptyList()) }
    var here by remember { mutableStateOf<uniffi.engine_ffi.Position?>(null) }
    var bookmarks by remember { mutableStateOf(controller.bookmarks()) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(Unit) {
        toc = controller.toc()
        here = controller.position()
    }
    val notes = controller.highlights
    // one list per sheet (the bottom bar picks it): no tabs inside
    InkSheet(listOf("Contents", "Bookmarks", "Notes")[tab], onDismiss) {
        if (tab == 0) {
            // the entry covering the current page: the last one starting at or before it
            val current = here?.let { h ->
                toc.indexOfLast { it.position.chapter < h.chapter || (it.position.chapter == h.chapter && it.position.offset <= h.offset) }
            } ?: -1
            val state = rememberLazyListState(initialFirstVisibleItemIndex = (current - 3).coerceAtLeast(0))
            LazyColumn(state = state, modifier = Modifier.fillMaxWidth().heightIn(max = 560.dp)) {
                itemsIndexed(toc) { i, item ->
                    val on = i == current
                    Row(Modifier.fillMaxWidth().clickable { onPick(item.position) }
                        .background(if (on && l.theme.id == "eink") l.p.ink else Color.Transparent)
                        .padding(horizontal = 16.dp, vertical = 13.dp), verticalAlignment = Alignment.CenterVertically) {
                        if (l.theme.id == "eink") {
                            Text("${i + 1}", style = Type.meta, color = if (on) l.p.paper else l.p.muted, modifier = Modifier.width(32.dp))
                        }
                        Text(item.title, style = Type.title.copy(fontSize = 16.sp, fontWeight = if (on) FontWeight.Bold else FontWeight.Normal),
                             color = when { on && l.theme.id == "eink" -> l.p.paper; on -> l.p.accent; else -> l.p.ink })
                    }
                    Rule(Modifier.padding(horizontal = 16.dp), color = l.p.faint)
                }
            }
        } else if (tab == 2) {
            if (notes.isEmpty()) {
                Text("No highlights yet. Press and hold a word, then Highlight or Note.", style = Type.body, color = l.p.muted,
                     modifier = Modifier.padding(16.dp))
            }
            LazyColumn(Modifier.fillMaxWidth().heightIn(max = 560.dp)) {
                items(notes) { h ->
                    Row(Modifier.fillMaxWidth().clickable { onPick(h.position) }.padding(start = 16.dp, end = 8.dp, top = 10.dp, bottom = 10.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text("“${h.text}”", style = Type.body.copy(fontSize = 15.sp), color = l.p.ink, maxLines = 3, overflow = TextOverflow.Ellipsis)
                            if (h.note.isNotBlank()) {
                                Text(h.note, style = Type.body.copy(fontSize = 14.sp, fontWeight = FontWeight.SemiBold), color = l.p.accent,
                                     maxLines = 3, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 4.dp))
                            }
                            val where = listOfNotNull(h.chapter.ifBlank { null }, java.text.DateFormat.getDateInstance().format(java.util.Date(h.created)))
                            Text(l.caps(where.joinToString("  ·  ")), style = Type.label, color = l.p.muted, maxLines = 1,
                                 overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 4.dp))
                        }
                        InkButton("Note", { onEditNote(h) }, compact = true)
                        Spacer(Modifier.width(6.dp))
                        InkButton("×", { scope.launch { controller.removeHighlight(h) } }, compact = true)
                    }
                    Rule(Modifier.padding(horizontal = 16.dp), color = l.p.faint)
                }
            }
        } else if (bookmarks.isEmpty()) {
            Text("No bookmarks yet. Tap the middle of a page, then the bookmark button at the top.", style = Type.body, color = l.p.muted, modifier = Modifier.padding(16.dp))
        } else {
            LazyColumn(Modifier.fillMaxWidth().heightIn(max = 560.dp)) {
                items(bookmarks) { b ->
                    Row(Modifier.fillMaxWidth().clickable { onPick(b.position) }.padding(start = 16.dp, end = 8.dp, top = 10.dp, bottom = 10.dp),
                        verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(b.label.ifBlank { "Bookmark" }, style = Type.body.copy(fontSize = 15.sp), color = l.p.ink, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            val where = listOfNotNull(b.chapter.ifBlank { null }, if (b.percent >= 0) "${b.percent}%" else null,
                                                      java.text.DateFormat.getDateInstance().format(java.util.Date(b.created)))
                            Text(l.caps(where.joinToString("  ·  ")), style = Type.label, color = l.p.muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                        InkButton("×", { scope.launch { controller.removeBookmark(b); bookmarks = controller.bookmarks() } }, compact = true)
                    }
                    Rule(Modifier.padding(horizontal = 16.dp), color = l.p.faint)
                }
            }
        }
        Spacer(Modifier.height(24.dp))
    }
}

@Composable
private fun SearchSheet(
    controller: ReaderController,
    query: String,
    onQuery: (String) -> Unit,
    onDismiss: () -> Unit,
    onPick: (SearchResult) -> Unit,
) {
    val l = look
    var results by remember { mutableStateOf<List<SearchResult>?>(null) }
    var busy by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    fun run() {
        if (query.isBlank()) return
        busy = true
        scope.launch { results = controller.search(query.trim()); busy = false }
    }
    LaunchedEffect(Unit) { if (query.isNotBlank()) run() }
    InkSheet("Find in book", onDismiss) {
        InkField(
            value = query, onChange = onQuery, placeholder = "Words to find", prompt = if (l.theme.id == "eink") "›" else "",
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            onSubmit = { run() },
            modifier = Modifier.padding(16.dp),
        )
        val r = results
        when {
            busy -> Box(Modifier.padding(16.dp)) { Working("Searching") }
            r == null -> {}
            r.isEmpty() -> Text("Nothing found for “$query”.", style = Type.body, color = l.p.muted, modifier = Modifier.padding(16.dp))
            else -> {
                SectionLabel("Results", trailing = "${r.size}${if (r.size >= 500) "+" else ""}")
                LazyColumn(Modifier.fillMaxWidth().heightIn(max = 520.dp)) {
                    items(r) { hit ->
                        Column(Modifier.fillMaxWidth().clickable { onPick(hit) }.padding(horizontal = 16.dp, vertical = 12.dp)) {
                            Text(l.caps(hit.chapterTitle), style = Type.label, color = l.p.muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Spacer(Modifier.height(3.dp))
                            Text(highlight(hit.snippet, query.trim()), style = Type.body.copy(fontSize = 15.sp), color = l.p.ink, maxLines = 3)
                        }
                        Rule(Modifier.padding(horizontal = 16.dp), color = l.p.faint)
                    }
                }
            }
        }
        Spacer(Modifier.height(24.dp))
    }
}

/** Letters and digits only, lowercased, other runs as one space (as the engine's search folds
 *  text); with each folded character's index in the original. */
private fun fold(t: String): Pair<String, IntArray> {
    val out = StringBuilder()
    val idx = ArrayList<Int>()
    var space = true
    t.forEachIndexed { i, c ->
        when {
            c.isLetterOrDigit() -> { c.lowercase().forEach { out.append(it); idx.add(i) }; space = false }
            c == '\'' || c == '’' || c == '‘' || c == 'ʼ' || c == '`' -> {}
            !space -> { out.append(' '); idx.add(i); space = true }
        }
    }
    return out.toString() to idx.toIntArray()
}

/** The snippet with each match of the query in bold, matched the way the search matched it. */
private fun highlight(text: String, q: String) = buildAnnotatedString {
    val (ft, idx) = fold(text)
    val fq = fold(q).first.trim()
    var i = 0
    var from = 0
    while (fq.isNotEmpty()) {
        val j = ft.indexOf(fq, from)
        if (j < 0) break
        val a = idx[j]
        val z = idx[j + fq.length - 1] + 1
        append(text.substring(i, a))
        withStyle(SpanStyle(fontWeight = FontWeight.Bold, textDecoration = androidx.compose.ui.text.style.TextDecoration.Underline)) {
            append(text.substring(a, z))
        }
        i = z
        from = j + fq.length
    }
    append(text.substring(i))
}

/** How the page looks: size, typeface, colours, margins, spacing. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SettingsSheet(s: ReaderSettings, systemDark: Boolean, update: ((ReaderSettings) -> ReaderSettings) -> Unit, onDismiss: () -> Unit) {
    val l = look
    InkSheet("Text & page", onDismiss) {
        Column(Modifier.padding(horizontal = 16.dp).padding(bottom = 32.dp).verticalScroll(rememberScrollState())) {
            // calm and plain: text size, font and page colour up front; the rest under "More options"
            SheetLabel("Text size")
            var size by remember(s.fontSizeSp) { mutableFloatStateOf(s.fontSizeSp.toFloat()) }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("A", fontFamily = previewFont(s.typeface), fontSize = 15.sp, color = l.p.ink)
                Slider(
                    value = size,
                    onValueChange = { size = it },
                    // the page re-flows when the finger lifts, not at every step
                    onValueChangeFinished = { val v = size.roundToInt(); update { it.copy(fontSizeSp = v) } },
                    valueRange = ReaderSettings.MIN_FONT.toFloat()..ReaderSettings.MAX_FONT.toFloat(),
                    modifier = Modifier.weight(1f).padding(horizontal = 12.dp)
                        .semantics { contentDescription = "Text size" },
                    thumb = {
                        Box(Modifier.size(width = if (l.theme.corner > 0.dp) 22.dp else 10.dp, height = 24.dp)
                            .background(l.p.accent, if (l.theme.corner > 0.dp) CircleShape else RectangleShape))
                    },
                    track = { st ->
                        val f = ((st.value - st.valueRange.start) / (st.valueRange.endInclusive - st.valueRange.start)).coerceIn(0f, 1f)
                        Box(Modifier.fillMaxWidth().height(4.dp).background(l.p.faint, l.smallShape)) {
                            Box(Modifier.fillMaxWidth(f).fillMaxHeight().background(l.p.accent, l.smallShape))
                        }
                    },
                )
                Text("A", fontFamily = previewFont(s.typeface), fontSize = 30.sp, color = l.p.ink)
            }
            SheetLabel("Font")
            ChoiceCards(Typeface.entries, s.typeface, { it.label }, height = 76.dp, onPick = { t -> update { it.copy(typeface = t) } }) { t ->
                Text("Aa", fontFamily = previewFont(t), fontSize = 26.sp, color = l.p.ink)
            }
            SheetLabel("Page colour")
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                val shown = s.effectiveTheme(systemDark)
                PageTheme.entries.forEach { t ->
                    val on = t == shown
                    Column(Modifier.weight(1f).clickable { update { it.copy(theme = t, autoNight = if (t.dark) false else it.autoNight) } },
                           horizontalAlignment = Alignment.CenterHorizontally) {
                        Box(
                            Modifier.fillMaxWidth().height(56.dp).background(t.paperColor, l.smallShape)
                                .border(if (on) 3.dp else 1.dp, if (on) l.p.accent else l.p.faint, l.smallShape),
                            contentAlignment = Alignment.Center,
                        ) { Text("Aa", color = t.inkColor, fontFamily = FontFamily.Serif, fontSize = 18.sp) }
                        Spacer(Modifier.height(5.dp))
                        Text(l.caps(t.label), style = Type.label, color = if (on) l.p.ink else l.p.muted)
                    }
                }
            }
            // everything else, only when asked for
            var more by remember { mutableStateOf(false) }
            Spacer(Modifier.height(16.dp))
            Rule(color = l.p.faint)
            Row(Modifier.fillMaxWidth().clickable { more = !more }.padding(vertical = 14.dp), verticalAlignment = Alignment.CenterVertically) {
                Text("More options", style = Type.ui, color = l.p.ink, modifier = Modifier.weight(1f))
                Text(if (more) "▲" else "▼", style = Type.meta, color = l.p.ink)
            }
            if (more) {
                SheetLabel("Boldness")
                Segmented(Boldness.entries, s.boldness, { it.label }) { b -> update { it.copy(boldness = b) } }
                SheetLabel("Line spacing")
                Segmented(Spacing.entries, s.spacing, { it.label }) { m -> update { it.copy(spacing = m) } }
                SheetLabel("Margins")
                Segmented(Margins.entries, s.margins, { it.label }) { m -> update { it.copy(margins = m) } }
                SheetLabel("Line edges")
                Segmented(listOf(true, false), s.justify, { if (it) "Straight" else "Natural" }) { j -> update { it.copy(justify = j) } }
                Spacer(Modifier.height(8.dp))
                CheckRow("Break long words at line ends", null, s.hyphenate) { v -> update { it.copy(hyphenate = v) } }
                CheckRow("Night colours when the phone is in dark mode", null, s.autoNight) { v -> update { it.copy(autoNight = v) } }
                CheckRow("Turn pages with volume keys", null, s.volumeKeys) { v -> update { it.copy(volumeKeys = v) } }
                CheckRow("Keep the screen on while reading", null, s.keepScreenOn) { v -> update { it.copy(keepScreenOn = v) } }
            }
        }
    }
}

/** Press and hold on a word: its definition, and what to do with it. */
@Composable
private fun WordSheet(
    wd: WordHit,
    canHighlight: Boolean,
    onDismiss: () -> Unit,
    onHighlight: () -> Unit,
    onNote: () -> Unit,
    onSearch: () -> Unit,
    onCopy: () -> Unit,
    onShare: () -> Unit,
    onWeb: () -> Unit,
) {
    val l = look
    var entry by remember(wd) { mutableStateOf<uniffi.engine_ffi.DictEntry?>(null) }
    var problem by remember(wd) { mutableStateOf<String?>(null) }
    LaunchedEffect(wd) {
        val url = uniffi.engine_ffi.dictionaryUrl(wd.text)
        if (url == null) { problem = "Nothing to look up here."; return@LaunchedEffect }
        try {
            entry = uniffi.engine_ffi.parseDefinition(wd.text, Http.get(url).text)
        } catch (e: uniffi.engine_ffi.EngineException) {
            problem = e.message
        } catch (e: Exception) {
            problem = if (e.message?.contains("404") == true) "No definition found for “${wd.text}”."
                      else "Couldn't reach the dictionary. ${e.friendly()}"
        }
    }
    InkSheet(wd.text.trim { !it.isLetterOrDigit() }, onDismiss) {
        Column(Modifier.padding(horizontal = 16.dp).padding(bottom = 24.dp)) {
            val e = entry
            when {
                e != null -> {
                    if (e.phonetic.isNotBlank()) Text(e.phonetic, style = Type.meta, color = l.p.muted)
                    Column(Modifier.heightIn(max = 300.dp).verticalScroll(rememberScrollState())) {
                        e.senses.forEachIndexed { i, sense ->
                            Text(buildAnnotatedString {
                                withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append("${i + 1}. ") }
                                if (sense.partOfSpeech.isNotBlank()) withStyle(SpanStyle(color = l.p.muted)) { append("${sense.partOfSpeech}  ") }
                                append(sense.definition)
                            }, style = Type.body.copy(fontSize = 15.sp), color = l.p.ink, modifier = Modifier.padding(top = 8.dp))
                            if (sense.example.isNotBlank()) {
                                Text("“${sense.example}”", style = Type.body.copy(fontSize = 14.sp), color = l.p.muted,
                                     modifier = Modifier.padding(start = 18.dp, top = 2.dp))
                            }
                        }
                    }
                    Text(l.caps("Free Dictionary API · Wiktionary"), style = Type.label, color = l.p.muted, modifier = Modifier.padding(top = 10.dp))
                }
                problem != null -> Text(problem!!, style = Type.body, color = l.p.muted)
                else -> Working("Looking up")
            }
            Spacer(Modifier.height(16.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (canHighlight) {
                    InkButton("Highlight", onHighlight, Modifier.weight(1f), filled = true)
                    InkButton("Note", onNote, Modifier.weight(1f))
                }
                InkButton("Search", onSearch, Modifier.weight(1f))
            }
            Spacer(Modifier.height(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                InkButton("Copy", onCopy, Modifier.weight(1f))
                InkButton("Share", onShare, Modifier.weight(1f))
                InkButton("Web", onWeb, Modifier.weight(1f))
            }
        }
    }
}

/** Write or edit the note on a highlight. */
@Composable
private fun NoteDialog(initial: String, onDismiss: () -> Unit, onSave: (String) -> Unit) {
    var text by remember { mutableStateOf(initial) }
    InkDialog(title = "Note", confirm = "Save", onConfirm = { onSave(text.trim()) }, onDismiss = onDismiss, body = {
        InkField(value = text, onChange = { text = it }, placeholder = "Your note", prompt = "")
    })
}

/** A picture from the book, full screen: pinch or double-tap to zoom, drag to look around. */
@Composable
private fun PictureViewer(img: androidx.compose.ui.graphics.ImageBitmap, dark: Boolean, onClose: () -> Unit) {
    var scale by remember { mutableFloatStateOf(1f) }
    var pan by remember { mutableStateOf(Offset.Zero) }
    androidx.activity.compose.BackHandler(onBack = onClose)
    androidx.compose.ui.window.Dialog(onDismissRequest = onClose,
        properties = androidx.compose.ui.window.DialogProperties(usePlatformDefaultWidth = false)) {
        Box(Modifier.fillMaxSize().background(if (dark) Color.Black else Color(0xFF111111))) {
            androidx.compose.foundation.Image(
                img, contentDescription = "Picture from the book",
                modifier = Modifier.fillMaxSize()
                    .pointerInput(Unit) {
                        detectTapGestures(onDoubleTap = { if (scale > 1.05f) { scale = 1f; pan = Offset.Zero } else scale = 2.5f })
                    }
                    .pointerInput(Unit) {
                        detectTransformGestures { _, p, zoom, _ ->
                            scale = (scale * zoom).coerceIn(1f, 6f)
                            pan = if (scale <= 1f) Offset.Zero else pan + p
                        }
                    }
                    .graphicsLayer { scaleX = scale; scaleY = scale; translationX = pan.x; translationY = pan.y },
                contentScale = androidx.compose.ui.layout.ContentScale.Fit,
            )
            Text("✕", style = Type.display, color = Color.White,
                 modifier = Modifier.align(Alignment.TopEnd).windowInsetsPadding(WindowInsets.statusBars).padding(12.dp)
                     .background(Color.Black.copy(alpha = 0.6f), CircleShape).clickable(onClick = onClose)
                     .padding(horizontal = 16.dp, vertical = 8.dp))
        }
    }
}

/** The font a reading face is drawn in, for previews in the settings. */
@Composable
private fun previewFont(t: Typeface): FontFamily {
    val assets = LocalContext.current.assets
    return remember(t) {
        fun asset(r: String, b: String, i: String) = FontFamily(
            androidx.compose.ui.text.font.Font("fonts/$r", assets),
            androidx.compose.ui.text.font.Font("fonts/$b", assets, FontWeight.Bold),
            androidx.compose.ui.text.font.Font("fonts/$i", assets, style = androidx.compose.ui.text.font.FontStyle.Italic))
        when (t) {
            Typeface.Book -> asset("CharisSIL-Regular.ttf", "CharisSIL-Bold.ttf", "CharisSIL-Italic.ttf")
            Typeface.Classic -> FontFamily.Serif
            Typeface.Modern -> asset("DejaVuSans.ttf", "DejaVuSans-Bold.ttf", "DejaVuSans-Oblique.ttf")
            Typeface.Clear -> asset("Andika-Regular.ttf", "Andika-Bold.ttf", "Andika-Italic.ttf")
        }
    }
}

/** A row of equal cards, each a picture of an option with its name below; the chosen one framed. */
@Composable
private fun <T> ChoiceCards(options: List<T>, selected: T, name: (T) -> String, height: androidx.compose.ui.unit.Dp,
                            onPick: (T) -> Unit, picture: @Composable (T) -> Unit) {
    val l = look
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        options.forEach { o ->
            val on = o == selected
            Column(
                Modifier.weight(1f).height(height + 22.dp).clip(l.smallShape)
                    .background(if (on) l.p.well else Color.Transparent, l.smallShape)
                    .border(if (on) 3.dp else 1.dp, if (on) l.p.accent else l.p.faint, l.smallShape)
                    .clickable { onPick(o) }
                    .semantics { contentDescription = name(o); this.selected = on },
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Box(Modifier.fillMaxWidth().height(height), contentAlignment = Alignment.Center) { picture(o) }
                // four across: slightly smaller names so "Extra clear" fits
                val small = options.size >= 4
                Text(name(o), style = if (small) Type.label.copy(fontSize = 10.sp, letterSpacing = 0.sp) else Type.label,
                     color = if (on) l.p.ink else l.p.muted, maxLines = 1, softWrap = false)
            }
        }
    }
}



@Composable
private fun SheetLabel(text: String) {
    Text(look.caps(text), style = Type.label, color = look.p.muted, modifier = Modifier.padding(top = 18.dp, bottom = 8.dp))
}
