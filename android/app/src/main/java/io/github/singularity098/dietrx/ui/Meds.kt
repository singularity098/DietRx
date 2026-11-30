package io.github.singularity098.dietrx.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.PopupProperties
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.MedDetail
import io.github.singularity098.dietrx.core.MedInput
import io.github.singularity098.dietrx.core.MedLog
import io.github.singularity098.dietrx.core.Motility
import io.github.singularity098.dietrx.core.MyMed
import io.github.singularity098.dietrx.core.medDetail

private class Picked(val name: String, dose: String) {
    var dose by mutableStateOf(dose)
}

private fun motilityOf(m: Double): Motility? = when {
    m >= 0.4 -> Motility.SPEEDS
    m <= -0.4 -> Motility.SLOWS
    else -> null
}

/** "speeds up the gut" / "slows the gut", as a small coloured tag. */
@Composable
fun MotilityTag(m: Double, modifier: Modifier = Modifier) {
    val dir = motilityOf(m) ?: return
    Tag(if (dir == Motility.SPEEDS) "speeds gut" else "slows gut", motilityColor(dir), modifier)
}

/**
 * A name from the list, or anything typed: the field suggests as you type,
 * and its arrow pulls down the whole list, by group.
 */
@Composable
fun MedField(onPick: (String) -> Unit, modifier: Modifier = Modifier, label: String = "Add a medication or supplement") {
    var text by remember { mutableStateOf("") }
    var open by remember { mutableStateOf(false) }
    var browse by remember { mutableStateOf(false) }
    val matches = remember(text) { Catalog.searchMeds(text, 12) }
    fun pick(name: String) {
        onPick(name)
        text = ""
        open = false
        browse = false
    }
    Box(modifier.fillMaxWidth()) {
        OutlinedTextField(
            value = text,
            onValueChange = {
                text = it
                open = it.isNotBlank()
                browse = false
            },
            label = { Text(label) },
            singleLine = true,
            modifier = Modifier.fillMaxWidth(),
            trailingIcon = {
                Row {
                    if (text.isNotBlank()) {
                        IconButton(onClick = { pick(text.trim()) }) { Icon(AppIcons.Plus, "Add “${text.trim()}”") }
                    }
                    IconButton(onClick = {
                        browse = !browse
                        open = browse
                    }) { Icon(if (browse) AppIcons.ChevronUp else AppIcons.ChevronDown, "Browse the list") }
                }
            },
        )
        DropdownMenu(
            expanded = open && (browse || text.isNotBlank()),
            onDismissRequest = { open = false; browse = false },
            properties = PopupProperties(focusable = false),
            modifier = Modifier.heightIn(max = 340.dp),
        ) {
            if (browse && text.isBlank()) {
                var lastGroup = ""
                Catalog.meds.forEach { m ->
                    if (m.group != lastGroup) {
                        lastGroup = m.group
                        Text(
                            m.group,
                            Modifier.padding(start = 16.dp, top = 10.dp, bottom = 2.dp),
                            style = MaterialTheme.typography.labelMedium,
                            color = LocalLook.current.accent,
                        )
                    }
                    MedMenuItem(m.name, m.classLabel, m.motility) { pick(m.name) }
                }
            } else {
                matches.forEach { m ->
                    val alias = Catalog.matchedAlias(m, text)
                    MedMenuItem(if (alias != null) "${m.name} ($alias)" else m.name, m.classLabel, m.motility) { pick(m.name) }
                }
                if (text.isNotBlank() && matches.none { it.name.equals(text.trim(), ignoreCase = true) }) {
                    HorizontalDivider()
                    DropdownMenuItem(
                        text = { Text("Add “${text.trim()}” as typed", style = MaterialTheme.typography.bodyMedium) },
                        leadingIcon = { Icon(AppIcons.Plus, null) },
                        onClick = { pick(text.trim()) },
                    )
                }
            }
        }
    }
}

@Composable
private fun MedMenuItem(name: String, detail: String, motility: Double, onClick: () -> Unit) {
    DropdownMenuItem(
        text = {
            Column {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(name, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.bodyLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    MotilityTag(motility, Modifier.padding(start = 6.dp))
                }
                Text(detail, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        },
        onClick = onClick,
    )
}

/** Logging doses: your usual medications in a tap, plus anything else (from the list or typed). */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MedDialog(store: Store, onDismiss: () -> Unit) {
    val settings by store.settings.collectAsStateWithLifecycle()
    var at by remember { mutableLongStateOf(System.currentTimeMillis()) }
    val usual = remember { mutableStateListOf<String>() }
    val extra = remember { mutableStateListOf<Picked>() }
    var keep by remember { mutableStateOf(false) }
    var notes by remember { mutableStateOf("") }
    val recent by produceState(emptyList<String>()) { value = store.ask { recentMedNames(8u) } ?: emptyList() }
    val mine = settings.myMeds
    val recentOthers = recent.filter { r -> mine.none { it.name.equals(r, ignoreCase = true) } && extra.none { it.name.equals(r, ignoreCase = true) } }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Medications & supplements") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                if (mine.isNotEmpty()) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("Your usual", Modifier.weight(1f), style = MaterialTheme.typography.titleSmall)
                        TextButton(onClick = {
                            if (usual.size == mine.size) usual.clear() else { usual.clear(); usual.addAll(mine.map { it.name }) }
                        }) { Text(if (usual.size == mine.size) "None" else "All") }
                    }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        mine.forEach { m ->
                            FilterChip(
                                selected = m.name in usual,
                                onClick = { if (m.name in usual) usual.remove(m.name) else usual.add(m.name) },
                                label = { Text(if (m.dose.isBlank()) m.name else "${m.name} · ${m.dose}") },
                            )
                        }
                    }
                } else {
                    Text(
                        "Pick from the list (brand names work too) or type anything: a one-off, a supplement, something not listed. Add the ones you take every day to your usual medications to log them in a tap.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                MedField(onPick = { name -> if (extra.none { it.name.equals(name, ignoreCase = true) }) extra.add(Picked(name, "")) })
                if (recentOthers.isNotEmpty() && extra.isEmpty()) {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        recentOthers.take(6).forEach { r -> FilterChip(false, { extra.add(Picked(r, "")) }, { Text(r) }) }
                    }
                }
                extra.forEach { p ->
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f)) {
                            Text(p.name, style = MaterialTheme.typography.bodyLarge)
                            OutlinedTextField(p.dose, { p.dose = it }, label = { Text("Dose (optional)") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                        }
                        IconButton(onClick = { extra.remove(p) }) { Icon(AppIcons.Close, "Remove ${p.name}") }
                    }
                }
                if (extra.isNotEmpty()) {
                    Row(Modifier.fillMaxWidth().clickable { keep = !keep }, verticalAlignment = Alignment.CenterVertically) {
                        Checkbox(keep, { keep = it })
                        Text("Add to my usual medications", style = MaterialTheme.typography.bodyMedium)
                    }
                }
                WhenPicker(at, { at = it })
                OutlinedTextField(notes, { notes = it }, label = { Text("Notes (optional)") }, modifier = Modifier.fillMaxWidth())
            }
        },
        confirmButton = {
            TextButton(
                onClick = {
                    val inputs = mine.filter { it.name in usual }.map { MedInput(at, it.name, it.dose, notes.trim()) } +
                        extra.map { MedInput(at, it.name, it.dose.trim(), notes.trim()) }
                    if (keep) {
                        store.updateSettings { s ->
                            s.copy(myMeds = s.myMeds + extra.filter { e -> s.myMeds.none { it.name.equals(e.name, ignoreCase = true) } }.map { MyMed(it.name, it.dose.trim()) })
                        }
                    }
                    store.logMeds(inputs)
                    onDismiss()
                },
                enabled = usual.isNotEmpty() || extra.isNotEmpty(),
            ) { Text("Log") }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}

@Composable
fun MedRow(m: MedLog, onClick: () -> Unit, modifier: Modifier = Modifier, showDay: Boolean = false) {
    val info = remember(m.name) { medDetail(m.name) }
    Panel(modifier.fillMaxWidth(), onClick = onClick) {
        Row(Modifier.padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(30.dp).clip(CircleShape), contentAlignment = Alignment.Center) {
                PaintedIcon(AppIcons.Pill, Modifier.size(20.dp))
            }
            Column(Modifier.padding(start = 12.dp).weight(1f)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(m.name, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    MotilityTag(info.motility, Modifier.padding(start = 6.dp))
                }
                Text(
                    listOfNotNull(if (showDay) whenLabel(m.atMs) else timeLabel(m.atMs), m.dose.takeIf { it.isNotBlank() }, info.classLabel.takeIf { it.isNotBlank() }).joinToString(" · "),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Icon(AppIcons.ChevronRight, null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

/** What's known about a medication: its effect on the gut, the foods that matter with it, common side effects. */
@Composable
fun MedInfoCards(d: MedDetail) {
    if (!d.known) {
        NoteCard(
            AppIcons.Info,
            "Not on DietRx's list",
            listOf("DietRx doesn't know this one, so it says nothing about how it acts. It's kept as typed, and Insights can still find patterns with it as you log."),
        )
        return
    }
    NoteCard(
        AppIcons.Pill,
        d.classLabel,
        listOfNotNull(
            d.listedAs.takeIf { it.isNotBlank() }?.let { "Listed as $it." },
            d.about.takeIf { it.isNotBlank() },
        ),
    )
    motilityOf(d.motility)?.let { dir ->
        NoteCard(AppIcons.Pulse, "Gut movement: ${d.motilityWord.lowercase()}", listOf(d.motilityWhy).filter { it.isNotBlank() }, color = motilityColor(dir))
    }
    if (d.foods.isNotEmpty()) NoteCard(AppIcons.Carrot, "With food and drink", d.foods, color = scoreColor(6))
    if (d.sideEffects.isNotEmpty()) {
        NoteCard(AppIcons.Heart, "Common side effects", listOf(d.sideEffects.joinToString(", ") + ". Log them as symptoms and DietRx counts the medication among the suspects."))
    }
}

@Composable
fun MedDetailPage(store: Store, id: String, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val version by store.version.collectAsStateWithLifecycle()
    val data by produceState<Pair<MedLog, MedDetail>?>(null, version, id) {
        value = store.ask { med(id)?.let { it to medDetail(it.name) } }
    }
    var editing by remember { mutableStateOf(false) }
    var deleting by remember { mutableStateOf(false) }
    val pair = data
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader(pair?.first?.name ?: "Medication", onBack = onClose) {
            IconButton(onClick = { editing = true }, enabled = pair != null) { Icon(AppIcons.Edit, "Edit") }
            IconButton(onClick = { deleting = true }, enabled = pair != null) { Icon(AppIcons.Trash, "Delete") }
        }
        if (pair == null) return@Column
        val (log, d) = pair
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(
                listOfNotNull(whenLabel(log.atMs), log.dose.takeIf { it.isNotBlank() }).joinToString(" · "),
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            if (log.notes.isNotBlank()) Text(log.notes, style = MaterialTheme.typography.bodyMedium)
            MedInfoCards(d)
            Hint("Information, not medical advice: ask your doctor or pharmacist before changing how you take a medicine.", Modifier.padding(horizontal = 0.dp))
            Spacer(Modifier.height(24.dp))
        }
        if (editing) EditMedDialog(store, log, onDismiss = { editing = false })
        if (deleting) {
            AlertDialog(
                onDismissRequest = { deleting = false },
                title = { Text("Delete this entry?") },
                confirmButton = {
                    TextButton(onClick = {
                        store.deleteMed(log.id)
                        deleting = false
                        onClose()
                    }) { Text("Delete") }
                },
                dismissButton = { TextButton(onClick = { deleting = false }) { Text("Cancel") } },
            )
        }
    }
}

@Composable
private fun EditMedDialog(store: Store, log: MedLog, onDismiss: () -> Unit) {
    var name by remember { mutableStateOf(log.name) }
    var dose by remember { mutableStateOf(log.dose) }
    var at by remember { mutableLongStateOf(log.atMs) }
    var notes by remember { mutableStateOf(log.notes) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Edit") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(name, { name = it }, label = { Text("Name") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                OutlinedTextField(dose, { dose = it }, label = { Text("Dose") }, singleLine = true, modifier = Modifier.fillMaxWidth())
                WhenPicker(at, { at = it })
                OutlinedTextField(notes, { notes = it }, label = { Text("Notes") }, modifier = Modifier.fillMaxWidth())
            }
        },
        confirmButton = {
            TextButton(onClick = {
                store.updateMed(log.id, MedInput(at, name.trim(), dose.trim(), notes.trim()))
                onDismiss()
            }, enabled = name.isNotBlank()) { Text("Save") }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}

/** The medications and supplements taken routinely: logged in a tap, and checked against meals. */
@Composable
fun MyMedsPage(store: Store, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val s by store.settings.collectAsStateWithLifecycle()
    var showing by remember { mutableStateOf<String?>(null) }
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader("Your medications", onBack = onClose)
        LazyColumn(contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            item {
                Hint(
                    "The medications and supplements you take routinely. They're one tap to log, every meal is checked against them (coffee with levothyroxine, grapefruit with some statins, tyramine with an MAOI…), and their effect on your gut shows in Insights.",
                    Modifier.padding(horizontal = 0.dp),
                )
            }
            item {
                MedField(onPick = { name ->
                    store.updateSettings { st -> if (st.myMeds.any { it.name.equals(name, ignoreCase = true) }) st else st.copy(myMeds = st.myMeds + MyMed(name, "")) }
                })
            }
            if (s.myMeds.isEmpty()) {
                item { Hint("None yet.", Modifier.padding(horizontal = 0.dp)) }
            }
            s.myMeds.forEach { m ->
                item(key = "mm" + m.name) { MyMedRow(store, m, onInfo = { showing = m.name }) }
            }
            item { Hint("Information, not medical advice: ask your doctor or pharmacist before changing how you take a medicine.", Modifier.padding(horizontal = 0.dp)) }
        }
    }
    showing?.let { name ->
        val d = remember(name) { medDetail(name) }
        AlertDialog(
            onDismissRequest = { showing = null },
            title = { Text(name) },
            text = { Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) { MedInfoCards(d) } },
            confirmButton = { TextButton(onClick = { showing = null }) { Text("Close") } },
        )
    }
}

@Composable
private fun MyMedRow(store: Store, m: MyMed, onInfo: () -> Unit) {
    val info = remember(m.name) { medDetail(m.name) }
    var dose by remember(m.name) { mutableStateOf(m.dose) }
    Panel(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(start = 14.dp, end = 4.dp, top = 8.dp, bottom = 10.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f).clickable(onClick = onInfo)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(m.name, Modifier.weight(1f, fill = false), style = MaterialTheme.typography.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        MotilityTag(info.motility, Modifier.padding(start = 6.dp))
                    }
                    Text(
                        if (info.known) info.classLabel else "Not on the list: kept as typed",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                IconButton(onClick = onInfo) { Icon(AppIcons.Info, "About ${m.name}", tint = MaterialTheme.colorScheme.onSurfaceVariant) }
                IconButton(onClick = { store.updateSettings { st -> st.copy(myMeds = st.myMeds.filter { it.name != m.name }) } }) {
                    Icon(AppIcons.Trash, "Remove ${m.name}", tint = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            OutlinedTextField(
                dose,
                { v ->
                    dose = v
                    store.updateSettings { st -> st.copy(myMeds = st.myMeds.map { if (it.name == m.name) it.copy(dose = v) else it }) }
                },
                label = { Text("Usual dose (optional)") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth().padding(end = 10.dp),
            )
        }
    }
}
