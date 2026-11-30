package io.github.singularity098.dietrx.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.Meal
import io.github.singularity098.dietrx.core.MealAnalysis
import io.github.singularity098.dietrx.core.MealInput
import io.github.singularity098.dietrx.core.MealSummary
import io.github.singularity098.dietrx.core.MedLog
import io.github.singularity098.dietrx.core.ReadingView
import io.github.singularity098.dietrx.core.Suspect
import io.github.singularity098.dietrx.core.SymptomInput
import io.github.singularity098.dietrx.core.SymptomLog
import java.time.LocalDate

private enum class Show { All, Meals, Symptoms, Meds, Readings }

/** What the Journal has open: a meal, a symptom, a medication dose or a reading. */
data class JournalOpen(val meal: String? = null, val symptom: String? = null, val med: String? = null, val reading: String? = null)

/** Every meal, symptom, medication and reading, newest first, a day at a time. */
@Composable
fun JournalScreen(
    store: Store,
    open: JournalOpen,
    onOpen: (JournalOpen) -> Unit,
    onLogSymptom: () -> Unit,
) {
    val toMeal: (String) -> Unit = { onOpen(JournalOpen(meal = it)) }
    val toMed: (String) -> Unit = { onOpen(JournalOpen(med = it)) }
    val close = { onOpen(JournalOpen()) }
    when {
        open.meal != null -> MealDetail(store, open.meal, onClose = close)
        open.symptom != null -> SymptomDetail(store, open.symptom, onClose = close, onOpenMeal = toMeal, onOpenMed = toMed)
        open.med != null -> MedDetailPage(store, open.med, onClose = close)
        open.reading != null -> ReadingDetail(store, open.reading, onClose = close, onOpenMeal = toMeal, onOpenMed = toMed)
        else -> JournalList(
            store,
            onOpenMeal = toMeal,
            onOpenSymptom = { onOpen(JournalOpen(symptom = it)) },
            onOpenMed = toMed,
            onOpenReading = { onOpen(JournalOpen(reading = it)) },
            onLogSymptom = onLogSymptom,
        )
    }
}

private class JournalData(val meals: List<MealSummary>, val symptoms: List<SymptomLog>, val meds: List<MedLog>, val readings: List<ReadingView>)

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun JournalList(
    store: Store,
    onOpenMeal: (String) -> Unit,
    onOpenSymptom: (String) -> Unit,
    onOpenMed: (String) -> Unit,
    onOpenReading: (String) -> Unit,
    onLogSymptom: () -> Unit,
) {
    val version by store.version.collectAsStateWithLifecycle()
    val settings by store.settings.collectAsStateWithLifecycle()
    var days by rememberSaveable { mutableIntStateOf(30) }
    var show by rememberSaveable { mutableStateOf(Show.All) }
    val today = LocalDate.now()
    val data by produceState(JournalData(emptyList(), emptyList(), emptyList(), emptyList()), version, days, settings.conditions) {
        val from = dayStartMs(today.minusDays(days.toLong() - 1))
        val to = dayStartMs(today.plusDays(1))
        value = store.ask { JournalData(mealsBetween(from, to), symptomsBetween(from, to), medsBetween(from, to), readingsBetween(from, to)) } ?: value
    }
    val meals = data.meals
    val symptoms = data.symptoms
    val meds = data.meds
    val readings = data.readings
    val byDay = (meals.map { localDate(it.eatenAtMs) } + symptoms.map { localDate(it.atMs) } + meds.map { localDate(it.atMs) } + readings.map { localDate(it.reading.atMs) })
        .distinct().sortedDescending()

    LazyColumn(
        Modifier.fillMaxSize().statusBarsPadding(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item {
            Row(Modifier.fillMaxWidth().padding(top = 16.dp)) {
                Text("Journal", Modifier.weight(1f), style = MaterialTheme.typography.headlineMedium)
                IconButton(onClick = onLogSymptom) { PaintedIcon(AppIcons.Heart, contentDescription = "How do you feel?") }
            }
        }
        item {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                FilterChip(show == Show.All, { show = Show.All }, { Text("Everything") })
                FilterChip(show == Show.Meals, { show = Show.Meals }, { Text("Meals") })
                FilterChip(show == Show.Symptoms, { show = Show.Symptoms }, { Text("Symptoms") })
                FilterChip(show == Show.Meds, { show = Show.Meds }, { Text("Medications") })
                FilterChip(show == Show.Readings, { show = Show.Readings }, { Text("Readings") })
            }
        }
        if (byDay.isEmpty()) {
            item { EmptyMessage(AppIcons.Book, "Nothing logged yet", "Meals you log from the Check tab, how you felt, your medications and readings appear here.") }
        }
        byDay.forEach { day ->
            fun on(s: Show) = show == Show.All || show == s
            val dayMeals = if (on(Show.Meals)) meals.filter { localDate(it.eatenAtMs) == day } else emptyList()
            val daySymptoms = if (on(Show.Symptoms)) symptoms.filter { localDate(it.atMs) == day } else emptyList()
            val dayMeds = if (on(Show.Meds)) meds.filter { localDate(it.atMs) == day } else emptyList()
            val dayReadings = if (on(Show.Readings)) readings.filter { localDate(it.reading.atMs) == day } else emptyList()
            if (dayMeals.isEmpty() && daySymptoms.isEmpty() && dayMeds.isEmpty() && dayReadings.isEmpty()) return@forEach
            item(key = "d$day") { SectionTitle(dayLabel(dayStartMs(day)), Modifier.padding(start = 0.dp)) }
            // Everything in time order, newest first.
            val rows = dayMeals.map { it.eatenAtMs to it as Any } + daySymptoms.map { it.atMs to it as Any } +
                dayMeds.map { it.atMs to it as Any } + dayReadings.map { it.reading.atMs to it as Any }
            rows.sortedByDescending { it.first }.forEach { (_, r) ->
                when (r) {
                    is MealSummary -> item(key = "m" + r.id) { MealRow(r, onClick = { onOpenMeal(r.id) }) }
                    is SymptomLog -> item(key = "s" + r.id) { SymptomRow(r, onClick = { onOpenSymptom(r.id) }) }
                    is MedLog -> item(key = "x" + r.id) { MedRow(r, onClick = { onOpenMed(r.id) }) }
                    is ReadingView -> item(key = "r" + r.reading.id) { ReadingRow(r, onClick = { onOpenReading(r.reading.id) }) }
                }
            }
        }
        item {
            TextButton(onClick = { days += 60 }, Modifier.fillMaxWidth()) { Text("Show earlier days") }
        }
    }
}

@Composable
private fun MealDetail(store: Store, id: String, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val version by store.version.collectAsStateWithLifecycle()
    val settings by store.settings.collectAsStateWithLifecycle()
    val data by produceState<Pair<Meal, MealAnalysis>?>(null, version, id, settings.conditions) {
        value = store.ask {
            val m = meal(id) ?: return@ask null
            val a = analyzeMeal(id) ?: return@ask null
            m to a
        }
    }
    var editing by remember { mutableStateOf(false) }
    var deleting by remember { mutableStateOf(false) }
    val pair = data
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader(pair?.second?.title ?: "Meal", onBack = onClose) {
            IconButton(onClick = { editing = true }, enabled = pair != null) { Icon(AppIcons.Edit, "Edit") }
            IconButton(onClick = { deleting = true }, enabled = pair != null) { Icon(AppIcons.Trash, "Delete") }
        }
        if (pair == null) return@Column
        val (meal, a) = pair
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(
                "${whenLabel(meal.eatenAtMs)} · ${kindLabel(meal.kind)}" + if (meal.text.isNotBlank() && meal.label == null) "\n“${meal.text}”" else "",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            if (meal.notes.isNotBlank()) Text(meal.notes, style = MaterialTheme.typography.bodyMedium)
            AnalysisView(a, noConditions = settings.conditions.isEmpty(), onChooseConditions = { store.chooseConditions() })
            OutlinedButton(onClick = { store.checkAgain(meal.text, meal.label) }, modifier = Modifier.fillMaxWidth()) { Text("Check or log it again") }
            Spacer(Modifier.height(24.dp))
        }
        if (editing) {
            EditMealDialog(store, meal, a.title, onDismiss = { editing = false })
        }
        if (deleting) {
            AlertDialog(
                onDismissRequest = { deleting = false },
                title = { Text("Delete this meal?") },
                confirmButton = {
                    TextButton(onClick = {
                        store.deleteMeal(meal.id)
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
private fun EditMealDialog(store: Store, meal: Meal, title: String, onDismiss: () -> Unit) {
    var text by remember { mutableStateOf(meal.text) }
    var step by remember { mutableIntStateOf(if (meal.label == null) 0 else 1) }
    if (step == 0) {
        AlertDialog(
            onDismissRequest = onDismiss,
            title = { Text("What was it?") },
            text = { androidx.compose.material3.OutlinedTextField(text, { text = it }, minLines = 2, modifier = Modifier.fillMaxWidth()) },
            confirmButton = { TextButton(onClick = { step = 1 }, enabled = text.isNotBlank()) { Text("Next") } },
            dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
        )
    } else {
        LogMealDialog(
            title = title,
            onDismiss = onDismiss,
            onSave = { at, kind, name, notes ->
                store.updateMeal(meal.id, MealInput(at, kind, name, if (meal.label == null) text.trim() else meal.text, meal.label, notes))
                onDismiss()
            },
            initialAt = meal.eatenAtMs,
            initialKind = meal.kind,
            initialName = meal.name,
            initialNotes = meal.notes,
            confirm = "Save",
        )
    }
}

@Composable
private fun SymptomDetail(store: Store, id: String, onClose: () -> Unit, onOpenMeal: (String) -> Unit, onOpenMed: (String) -> Unit) {
    BackHandler(onBack = onClose)
    val version by store.version.collectAsStateWithLifecycle()
    val data by produceState<Pair<SymptomLog, List<Suspect>>?>(null, version, id) {
        value = store.ask { symptom(id)?.let { it to suspects(id) } }
    }
    var editing by remember { mutableStateOf(false) }
    var deleting by remember { mutableStateOf(false) }
    val pair = data
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader(pair?.first?.let { Catalog.symptomName(it.symptom) } ?: "Symptom", onBack = onClose) {
            IconButton(onClick = { editing = true }, enabled = pair != null) { Icon(AppIcons.Edit, "Edit") }
            IconButton(onClick = { deleting = true }, enabled = pair != null) { Icon(AppIcons.Trash, "Delete") }
        }
        if (pair == null) return@Column
        val (log, suspects) = pair
        val sev = log.severity.toInt()
        Column(
            Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text(
                "${whenLabel(log.atMs)} · ${severityWord(sev)} ($sev/10)",
                style = MaterialTheme.typography.bodyLarge,
                color = severityColor(sev),
            )
            if (log.notes.isNotBlank()) Text(log.notes, style = MaterialTheme.typography.bodyMedium)
            SuspectList(suspects, sev, onOpenMeal, onOpenMed)
            Spacer(Modifier.height(24.dp))
        }
        if (editing) EditSymptomDialog(store, log, onDismiss = { editing = false })
        if (deleting) {
            AlertDialog(
                onDismissRequest = { deleting = false },
                title = { Text("Delete this entry?") },
                confirmButton = {
                    TextButton(onClick = {
                        store.deleteSymptom(log.id)
                        deleting = false
                        onClose()
                    }) { Text("Delete") }
                },
                dismissButton = { TextButton(onClick = { deleting = false }) { Text("Cancel") } },
            )
        }
    }
}

/** The meals (and medications) most likely behind a symptom, strongest first. */
@Composable
fun SuspectList(suspects: List<Suspect>, severity: Int, onOpenMeal: (String) -> Unit, onOpenMed: (String) -> Unit = {}) {
    SectionTitle("Likely triggers", Modifier.padding(start = 0.dp))
    if (severity == 0) {
        Hint("Logged as none: this helps DietRx see which meals you're fine after.", Modifier.padding(horizontal = 0.dp))
        return
    }
    if (suspects.isEmpty()) {
        Hint(
            "Nothing you logged in the hours before carries this symptom's usual triggers. Log meals as you go and patterns will show in Insights.",
            Modifier.padding(horizontal = 0.dp),
        )
        return
    }
    suspects.forEach { s ->
        val open: (() -> Unit)? = when {
            s.mealId.isNotEmpty() -> ({ onOpenMeal(s.mealId) })
            s.medId.isNotEmpty() -> ({ onOpenMed(s.medId) })
            else -> null
        }
        Panel(Modifier.fillMaxWidth(), onClick = open) {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Row {
                    if (s.medId.isNotEmpty()) PaintedIcon(AppIcons.Pill, Modifier.padding(end = 6.dp).size(18.dp))
                    Text(s.mealName, Modifier.weight(1f), style = MaterialTheme.typography.titleSmall)
                    Tag(
                        when {
                            s.strength >= 0.7 -> "strong"
                            s.strength >= 0.45 -> "likely"
                            else -> "possible"
                        },
                        scoreColor((s.strength * 10).toInt().coerceIn(3, 9)),
                    )
                }
                if (s.mealId.isNotEmpty() || s.medId.isNotEmpty()) {
                    Text(
                        "${timeLabel(s.eatenAtMs)} · ${hoursBefore(s.hoursBefore)}",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                s.triggers.forEach { Text("• $it", style = MaterialTheme.typography.bodySmall) }
            }
        }
    }
    Hint(
        if (suspects.any { it.medId.isNotEmpty() }) "These are leads, not proof. To be sure about a food, leave it out for a couple of weeks, then try it again; never stop or change a medication without asking your doctor." else "These are leads, not proof. To be sure, leave the suspect out for a couple of weeks, then try it again and see.",
        Modifier.padding(horizontal = 0.dp),
    )
}

@Composable
private fun EditSymptomDialog(store: Store, log: SymptomLog, onDismiss: () -> Unit) {
    var sev by remember { mutableIntStateOf(log.severity.toInt()) }
    var at by remember { mutableLongStateOf(log.atMs) }
    var notes by remember { mutableStateOf(log.notes) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(Catalog.symptomName(log.symptom)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                SeverityRow("How bad", sev) { sev = it }
                WhenPicker(at, { at = it })
                androidx.compose.material3.OutlinedTextField(notes, { notes = it }, label = { Text("Notes") }, modifier = Modifier.fillMaxWidth())
            }
        },
        confirmButton = {
            TextButton(onClick = {
                store.updateSymptom(log.id, SymptomInput(at, log.symptom, sev.toUByte(), notes.trim()))
                onDismiss()
            }) { Text("Save") }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}
