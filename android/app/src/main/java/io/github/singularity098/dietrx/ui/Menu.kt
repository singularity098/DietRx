package io.github.singularity098.dietrx.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.Coverage
import io.github.singularity098.dietrx.core.MealInput
import io.github.singularity098.dietrx.core.MenuAnalysis
import io.github.singularity098.dietrx.core.MenuItem

/**
 * A restaurant menu: photograph its pages (or choose the photos), and every
 * dish on it is listed from least to most concern for your conditions.
 */
@Composable
fun MenuScreen(store: Store, host: Host) {
    val close = { store.menuOpen.value = false }
    BackHandler(onBack = close)
    val pages by store.menuPages.collectAsStateWithLifecycle()
    val settings by store.settings.collectAsStateWithLifecycle()
    val busy by store.busy.collectAsStateWithLifecycle()
    val analysis by produceState<MenuAnalysis?>(null, pages, settings.conditions) {
        value = if (pages.isEmpty()) null else store.ask { analyzeMenu(pages) }
    }
    // The open dish, by its place on the menu.
    var open by rememberSaveable { mutableStateOf<Int?>(null) }
    var editing by remember { mutableStateOf<Int?>(null) }
    var logging by remember { mutableStateOf<MenuItem?>(null) }
    var clearing by remember { mutableStateOf(false) }
    val noConditions = settings.conditions.isEmpty()

    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader("Menu", onBack = close) {
            if (pages.isNotEmpty()) IconButton(onClick = { clearing = true }) { Icon(AppIcons.Trash, "Start a new menu") }
        }
        LazyColumn(
            Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            item {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (pages.isEmpty() && busy == null) {
                        EmptyMessage(
                            AppIcons.Menu,
                            "Scan a restaurant menu",
                            "Photograph each page of the menu, or choose photos you've taken. DietRx reads them on the phone and lists every dish from least to most concern for your conditions.",
                        )
                    }
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        ActionButton(AppIcons.Camera, if (pages.isEmpty()) "Photograph" else "Add a page", Modifier.weight(1f)) {
                            host.takePhoto(PhotoFor.MenuPage)
                        }
                        OutlineAction(AppIcons.List, "Choose photos", Modifier.weight(1f)) { host.chooseMenuPhotos() }
                    }
                    if (pages.isNotEmpty()) {
                        Row(
                            Modifier.horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            pages.forEachIndexed { i, _ ->
                                AssistChip(
                                    onClick = { editing = i },
                                    label = { Text("Page ${i + 1}") },
                                    trailingIcon = { Icon(AppIcons.Edit, "Fix the text of page ${i + 1}", Modifier.size(16.dp)) },
                                )
                            }
                        }
                    }
                }
            }
            val a = analysis
            if (a != null) {
                if (a.items.isEmpty()) {
                    item {
                        NoteCard(AppIcons.Info, "No dishes found", listOf("DietRx couldn't find any dishes in the text it read. Try again closer, flat and in good light, or tap a page to fix its text."))
                    }
                } else {
                    item {
                        Text(
                            "Restaurants' recipes vary and menus leave things out (butter, stock, MSG, a dusting of flour), so treat this as a guide to what to ask about, not a guarantee. Always tell your server about an allergy.",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    if (noConditions) {
                        item {
                            NoteCard(AppIcons.Heart, "Choose your conditions", listOf("Tell DietRx what you're managing to sort the menu for you."), action = {
                                TextButton(onClick = { store.chooseConditions() }, contentPadding = PaddingValues(0.dp)) { Text("Choose conditions") }
                            })
                        }
                    }
                    val groups = listOf(
                        "Least concern" to a.items.filter { it.coverage != Coverage.NONE && it.overall.toInt() <= 3 },
                        "Some concern" to a.items.filter { it.coverage != Coverage.NONE && it.overall.toInt() in 4..6 },
                        "Most concern" to a.items.filter { it.coverage != Coverage.NONE && it.overall.toInt() >= 7 },
                        "Couldn't tell" to a.items.filter { it.coverage == Coverage.NONE },
                    )
                    groups.forEach { (title, list) ->
                        if (list.isEmpty()) return@forEach
                        item(key = "h-$title") { SectionTitle("$title · ${list.size}", Modifier.padding(start = 0.dp)) }
                        items(list, key = { "d-${it.position}" }) { m ->
                            MenuDish(
                                m,
                                expanded = open == m.position.toInt(),
                                noConditions = noConditions,
                                onToggle = { open = if (open == m.position.toInt()) null else m.position.toInt() },
                                onLog = { logging = m },
                                onCheck = {
                                    close()
                                    store.checkAgain(m.mealText, null)
                                },
                                onChooseConditions = { store.chooseConditions() },
                            )
                        }
                    }
                }
            }
        }
    }

    editing?.let { i ->
        PageTextDialog(
            page = i,
            text = pages.getOrNull(i) ?: "",
            onDismiss = { editing = null },
            onSave = { t ->
                store.menuPages.value = pages.toMutableList().also { it[i] = t }
                editing = null
            },
            onRemove = {
                store.menuPages.value = pages.filterIndexed { k, _ -> k != i }
                editing = null
            },
        )
    }
    if (clearing) {
        AlertDialog(
            onDismissRequest = { clearing = false },
            title = { Text("Start a new menu?") },
            text = { Text("The pages read so far are cleared.") },
            confirmButton = {
                TextButton(onClick = {
                    store.menuPages.value = emptyList()
                    open = null
                    clearing = false
                }) { Text("Clear") }
            },
            dismissButton = { TextButton(onClick = { clearing = false }) { Text("Cancel") } },
        )
    }
    logging?.let { m ->
        LogMealDialog(
            title = m.name,
            initialNotes = m.description,
            onDismiss = { logging = null },
            onSave = { at, kind, name, notes ->
                store.logMeal(MealInput(at, kind, name.ifBlank { m.name }, m.mealText, null, notes)) { store.say("Logged") }
                logging = null
            },
        )
    }
}

/** A dish: its score, name, price and what's of concern; tapped, the whole analysis. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun MenuDish(
    m: MenuItem,
    expanded: Boolean,
    noConditions: Boolean,
    onToggle: () -> Unit,
    onLog: () -> Unit,
    onCheck: () -> Unit,
    onChooseConditions: () -> Unit,
) {
    Column(Modifier.fillMaxWidth().animateContentSize(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Panel(Modifier.fillMaxWidth(), onClick = onToggle) {
            Row(Modifier.padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.Top) {
                if (m.coverage == Coverage.NONE) UnknownDot() else ScoreDot(m.overall.toInt())
                Column(Modifier.padding(start = 12.dp).weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Row(verticalAlignment = Alignment.Top) {
                        Text(m.name, Modifier.weight(1f), style = MaterialTheme.typography.titleSmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                        if (m.price.isNotEmpty()) {
                            Text(m.price, Modifier.padding(start = 8.dp), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                    if (m.description.isNotEmpty()) {
                        Text(
                            m.description,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = if (expanded) 8 else 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    if (m.flagged.isNotEmpty() || m.marks.isNotEmpty()) {
                        FlowRow(Modifier.padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            m.flagged.take(4).forEach { Tag("${shortName(it.name)} ${it.score}", scoreColor(it.score.toInt())) }
                            if (m.flagged.size > 4) Tag("+${m.flagged.size - 4}", MaterialTheme.colorScheme.onSurfaceVariant)
                            m.marks.forEach { Tag("Menu: $it", LocalLook.current.accent) }
                        }
                    }
                    when (m.coverage) {
                        Coverage.PARTIAL -> Text(
                            "Not recognised: ${m.unrecognized.joinToString(", ")}: it may hold something the score misses",
                            style = MaterialTheme.typography.bodySmall,
                            color = scoreColor(5),
                        )
                        Coverage.NONE -> Text(
                            "Nothing DietRx knows yet: ask what's in it",
                            style = MaterialTheme.typography.bodySmall,
                            color = scoreColor(5),
                        )
                        else -> {}
                    }
                }
                Icon(if (expanded) AppIcons.ChevronUp else AppIcons.ChevronDown, null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        if (expanded && m.coverage != Coverage.NONE) {
            if (m.context.isNotEmpty()) {
                NoteCard(AppIcons.Info, "", listOf("Counted with the whole section: \"${m.context}\""))
            }
            AnalysisView(m.analysis, noConditions = noConditions, onChooseConditions = onChooseConditions)
            Row(Modifier.fillMaxWidth().padding(bottom = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = onLog, modifier = Modifier.weight(1f)) {
                    Icon(AppIcons.Plus, null, Modifier.size(18.dp))
                    Spacer(Modifier.size(6.dp))
                    Text("Log it")
                }
                TextButton(onClick = onCheck) { Text("Change it in Check") }
            }
        }
    }
}

/** In place of a score: nothing was recognised. */
@Composable
private fun UnknownDot() {
    val color = MaterialTheme.colorScheme.onSurfaceVariant
    Box(
        Modifier
            .size(30.dp)
            .clip(CircleShape)
            .background(color.copy(alpha = 0.12f))
            .border(1.5.dp, color.copy(alpha = 0.6f), CircleShape)
            .semantics { contentDescription = "No score" },
        contentAlignment = Alignment.Center,
    ) {
        Text("?", style = MaterialTheme.typography.labelLarge, color = color)
    }
}

/** A page's text as read from its photo, to fix what the camera got wrong. */
@Composable
private fun PageTextDialog(page: Int, text: String, onDismiss: () -> Unit, onSave: (String) -> Unit, onRemove: () -> Unit) {
    var t by remember(page) { mutableStateOf(text) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Page ${page + 1}") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(
                    "As read from the photo. Fix anything the camera got wrong; keep each dish's name on a line of its own.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                OutlinedTextField(t, { t = it }, Modifier.fillMaxWidth(), minLines = 6, maxLines = 14)
                TextButton(onClick = onRemove, contentPadding = PaddingValues(0.dp)) { Text("Remove this page", color = scoreColor(8)) }
            }
        },
        confirmButton = { TextButton(onClick = { onSave(t) }, enabled = t.isNotBlank()) { Text("Save") } },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}
