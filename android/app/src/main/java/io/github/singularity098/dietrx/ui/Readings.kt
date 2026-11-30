package io.github.singularity098.dietrx.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.EcgResult
import io.github.singularity098.dietrx.core.Position
import io.github.singularity098.dietrx.core.Reading
import io.github.singularity098.dietrx.core.ReadingInput
import io.github.singularity098.dietrx.core.ReadingKind
import io.github.singularity098.dietrx.core.ReadingView
import io.github.singularity098.dietrx.core.Suspect
import io.github.singularity098.dietrx.core.bristolLabel

fun readingKindLabel(k: ReadingKind): String = when (k) {
    ReadingKind.BLOOD_PRESSURE -> "Blood pressure"
    ReadingKind.ECG -> "ECG"
    ReadingKind.BOWEL -> "Bowel movement"
}

private val EcgChoices = listOf(
    EcgResult.SINUS_RHYTHM to "Sinus rhythm (normal)",
    EcgResult.A_FIB to "Atrial fibrillation",
    EcgResult.EXTRA_BEATS to "Extra beats (PVCs, PACs)",
    EcgResult.LOW_HEART_RATE to "Low heart rate",
    EcgResult.HIGH_HEART_RATE to "High heart rate",
    EcgResult.INCONCLUSIVE to "Inconclusive",
    EcgResult.OTHER to "Other",
)

private val Positions = listOf(Position.SITTING to "Sitting", Position.LYING to "Lying", Position.STANDING to "Standing")

private fun num(s: String): UInt? = s.trim().toIntOrNull()?.takeIf { it in 1..400 }?.toUInt()

/**
 * A reading to log (or, with [editing], to change): blood pressure, an ECG's
 * result, or a bowel movement on the Bristol scale.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ReadingDialog(store: Store, onDismiss: () -> Unit, editing: Reading? = null, startKind: ReadingKind = ReadingKind.BLOOD_PRESSURE) {
    var kind by remember { mutableStateOf(editing?.kind ?: startKind) }
    var at by remember { mutableLongStateOf(editing?.atMs ?: System.currentTimeMillis()) }
    var sys by remember { mutableStateOf(editing?.systolic?.toString() ?: "") }
    var dia by remember { mutableStateOf(editing?.diastolic?.toString() ?: "") }
    var hr by remember { mutableStateOf(editing?.heartRate?.toString() ?: "") }
    var position by remember { mutableStateOf(editing?.position ?: Position.SITTING) }
    var ecg by remember { mutableStateOf(editing?.ecg ?: EcgResult.UNKNOWN) }
    var bristol by remember { mutableStateOf<Int?>(editing?.bristol?.toInt()) }
    var notes by remember { mutableStateOf(editing?.notes ?: "") }
    val ok = when (kind) {
        ReadingKind.BLOOD_PRESSURE -> (num(sys) != null && num(dia) != null) || (sys.isBlank() && dia.isBlank() && num(hr) != null)
        ReadingKind.ECG -> ecg != EcgResult.UNKNOWN
        ReadingKind.BOWEL -> bristol != null
    }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(if (editing != null) readingKindLabel(kind) else "Log a reading") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                if (editing == null) {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(ReadingKind.BLOOD_PRESSURE, ReadingKind.ECG, ReadingKind.BOWEL).forEach { k ->
                            FilterChip(kind == k, { kind = k }, { Text(readingKindLabel(k)) })
                        }
                    }
                }
                when (kind) {
                    ReadingKind.BLOOD_PRESSURE -> {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            NumberField(sys, { sys = it }, "Systolic", Modifier.weight(1f))
                            Text("/", style = MaterialTheme.typography.headlineSmall)
                            NumberField(dia, { dia = it }, "Diastolic", Modifier.weight(1f))
                        }
                        NumberField(hr, { hr = it }, "Pulse (optional)", Modifier.fillMaxWidth())
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            Positions.forEach { (p, label) -> FilterChip(position == p, { position = p }, { Text(label) }) }
                        }
                        Text(
                            "For POTS: log one lying (after 5 minutes' rest), then one after standing for a few minutes, and DietRx shows the change.",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    ReadingKind.ECG -> {
                        Text("What did the ECG say? (a watch, a KardiaMobile, or a clinic's)", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            EcgChoices.forEach { (e, label) -> FilterChip(ecg == e, { ecg = e }, { Text(label) }) }
                        }
                        NumberField(hr, { hr = it }, "Heart rate (optional)", Modifier.fillMaxWidth())
                    }
                    ReadingKind.BOWEL -> {
                        Text("Which looks most like it? (the Bristol stool scale)", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        (1..7).forEach { t ->
                            BristolChoice(t, bristol == t) { bristol = t }
                        }
                    }
                }
                WhenPicker(at, { at = it })
                OutlinedTextField(notes, { notes = it }, label = { Text("Notes (optional)") }, modifier = Modifier.fillMaxWidth())
            }
        },
        confirmButton = {
            TextButton(onClick = {
                val input = ReadingInput(
                    atMs = at,
                    kind = kind,
                    systolic = if (kind == ReadingKind.BLOOD_PRESSURE) num(sys) else null,
                    diastolic = if (kind == ReadingKind.BLOOD_PRESSURE) num(dia) else null,
                    heartRate = if (kind == ReadingKind.BOWEL) null else num(hr),
                    position = if (kind == ReadingKind.BLOOD_PRESSURE) position else Position.UNKNOWN,
                    ecg = if (kind == ReadingKind.ECG) ecg else EcgResult.UNKNOWN,
                    bristol = if (kind == ReadingKind.BOWEL) bristol?.toUByte() else null,
                    notes = notes.trim(),
                )
                if (editing != null) {
                    store.updateReading(editing.id, input)
                } else {
                    // Open it, to show what it means.
                    store.logReading(input) { id -> if (kind != ReadingKind.BOWEL) store.showReading.tryEmit(id) else store.say("Logged") }
                }
                onDismiss()
            }, enabled = ok) { Text(if (editing != null) "Save" else "Log") }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}

@Composable
private fun NumberField(value: String, onChange: (String) -> Unit, label: String, modifier: Modifier = Modifier) {
    OutlinedTextField(
        value,
        { v -> onChange(v.filter(Char::isDigit).take(3)) },
        label = { Text(label) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
        modifier = modifier,
    )
}

private fun bristolColorFor(t: Int) = when (t) {
    1, 7 -> scoreColor(8)
    2, 6 -> scoreColor(5)
    else -> scoreColor(1)
}

@Composable
private fun BristolChoice(t: Int, selected: Boolean, onClick: () -> Unit) {
    val look = LocalLook.current
    Row(
        Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(if (selected) look.paintC.copy(alpha = 0.22f) else MaterialTheme.colorScheme.surfaceContainerHighest.copy(alpha = 0.5f))
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(26.dp).clip(CircleShape).background(bristolColorFor(t).copy(alpha = 0.25f)), contentAlignment = Alignment.Center) {
            Text("$t", style = MaterialTheme.typography.labelLarge, color = bristolColorFor(t))
        }
        Text(bristolLabel(t.toUByte()).substringAfter(" · "), Modifier.padding(start = 10.dp), style = MaterialTheme.typography.bodyMedium)
    }
}

@Composable
fun ReadingRow(v: ReadingView, onClick: () -> Unit, modifier: Modifier = Modifier, showDay: Boolean = false) {
    val r = v.reading
    val color = levelColor(v.level)
    Panel(modifier.fillMaxWidth(), onClick = onClick) {
        Row(Modifier.padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(30.dp).clip(CircleShape).background(color.copy(alpha = 0.18f)), contentAlignment = Alignment.Center) {
                Icon(if (r.kind == ReadingKind.BOWEL) AppIcons.Leaf else AppIcons.Pulse, null, Modifier.size(16.dp), tint = color)
            }
            Column(Modifier.padding(start = 12.dp).weight(1f)) {
                Text(v.title, style = MaterialTheme.typography.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(
                    listOf(if (showDay) whenLabel(r.atMs) else timeLabel(r.atMs), readingKindLabel(r.kind), v.category).filter { it.isNotBlank() }.distinct().joinToString(" · "),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Icon(AppIcons.ChevronRight, null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@Composable
fun ReadingDetail(store: Store, id: String, onClose: () -> Unit, onOpenMeal: (String) -> Unit, onOpenMed: (String) -> Unit) {
    BackHandler(onBack = onClose)
    val version by store.version.collectAsStateWithLifecycle()
    val data by produceState<Pair<ReadingView, List<Suspect>>?>(null, version, id) {
        value = store.ask { reading(id)?.let { it to readingSuspects(id) } }
    }
    var editing by remember { mutableStateOf(false) }
    var deleting by remember { mutableStateOf(false) }
    val pair = data
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader(pair?.first?.reading?.kind?.let { readingKindLabel(it) } ?: "Reading", onBack = onClose) {
            IconButton(onClick = { editing = true }, enabled = pair != null) { Icon(AppIcons.Edit, "Edit") }
            IconButton(onClick = { deleting = true }, enabled = pair != null) { Icon(AppIcons.Trash, "Delete") }
        }
        if (pair == null) return@Column
        val (v, suspects) = pair
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(v.title, style = MaterialTheme.typography.headlineSmall)
            Text(
                listOf(whenLabel(v.reading.atMs), v.category).filter { it.isNotBlank() }.joinToString(" · "),
                style = MaterialTheme.typography.bodyLarge,
                color = levelColor(v.level),
            )
            if (v.reading.notes.isNotBlank()) Text(v.reading.notes, style = MaterialTheme.typography.bodyMedium)
            v.advice.forEach { NoteCard(AppIcons.Info, "", listOf(it), color = levelColor(v.level)) }
            if (suspects.isNotEmpty()) {
                SuspectList(suspects, 5, onOpenMeal, onOpenMed)
            }
            Hint("DietRx gives information, not medical advice or a diagnosis: share your readings with your doctor.", Modifier.padding(horizontal = 0.dp))
            Spacer(Modifier.height(24.dp))
        }
        if (editing) ReadingDialog(store, onDismiss = { editing = false }, editing = v.reading)
        if (deleting) {
            AlertDialog(
                onDismissRequest = { deleting = false },
                title = { Text("Delete this reading?") },
                confirmButton = {
                    TextButton(onClick = {
                        store.deleteReading(v.reading.id)
                        deleting = false
                        onClose()
                    }) { Text("Delete") }
                },
                dismissButton = { TextButton(onClick = { deleting = false }) { Text("Cancel") } },
            )
        }
    }
}
