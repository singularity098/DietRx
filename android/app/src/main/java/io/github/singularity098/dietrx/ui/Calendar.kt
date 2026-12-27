package io.github.singularity098.dietrx.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.MealSummary
import io.github.singularity098.dietrx.core.Suspect
import io.github.singularity098.dietrx.core.SymptomLog
import java.time.LocalDate
import java.time.YearMonth
import java.time.format.DateTimeFormatter
import java.time.format.TextStyle
import java.util.Locale

private class MonthData(
    val meals: List<MealSummary>,
    val symptoms: List<SymptomLog>,
    val meds: List<io.github.singularity098.dietrx.core.MedLog> = emptyList(),
    val readings: List<io.github.singularity098.dietrx.core.ReadingView> = emptyList(),
)

/**
 * The month: each day tinted by its worst meal's score, with a dot for its
 * worst symptom. Tap a day for its meals and symptoms, and the likely
 * triggers of each symptom.
 */
@Composable
fun CalendarScreen(store: Store) {
    val version by store.version.collectAsStateWithLifecycle()
    val settings by store.settings.collectAsStateWithLifecycle()
    var monthText by rememberSaveable { mutableStateOf(YearMonth.now().toString()) }
    val month = YearMonth.parse(monthText)
    var selected by rememberSaveable { mutableStateOf<String?>(LocalDate.now().toString()) }
    val look = LocalLook.current
    val today = LocalDate.now()
    val first = month.atDay(1)
    val data by produceState(MonthData(emptyList(), emptyList()), version, monthText, settings.conditions) {
        val from = dayStartMs(first)
        val to = dayStartMs(month.plusMonths(1).atDay(1))
        value = store.ask { MonthData(mealsBetween(from, to), symptomsBetween(from, to), medsBetween(from, to), readingsBetween(from, to)) } ?: value
    }
    val mealsByDay = data.meals.groupBy { localDate(it.eatenAtMs) }
    val symptomsByDay = data.symptoms.groupBy { localDate(it.atMs) }
    val lead = (first.dayOfWeek.value - WeekStart.value + 7) % 7
    val rows = (lead + month.lengthOfMonth() + 6) / 7

    Column(Modifier.fillMaxSize().statusBarsPadding().verticalScroll(rememberScrollState())) {
        Text("Calendar", Modifier.padding(start = 16.dp, top = 16.dp), style = MaterialTheme.typography.headlineMedium)
        Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = { monthText = month.minusMonths(1).toString(); selected = null }) { Icon(AppIcons.ChevronLeft, "Previous month") }
            Text(DateTimeFormatter.ofPattern("MMMM yyyy").format(month), Modifier.weight(1f), style = MaterialTheme.typography.titleLarge, textAlign = TextAlign.Center)
            IconButton(onClick = { monthText = month.plusMonths(1).toString(); selected = null }) { Icon(AppIcons.ChevronRight, "Next month") }
        }
        if (month != YearMonth.now()) {
            TextButton(onClick = { monthText = YearMonth.now().toString(); selected = today.toString() }, Modifier.align(Alignment.CenterHorizontally)) { Text("Back to today") }
        }
        Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp)) {
            (0L until 7L).map { WeekStart.plus(it) }.forEach { d ->
                Text(
                    d.getDisplayName(TextStyle.SHORT, Locale.getDefault()),
                    Modifier.weight(1f),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    textAlign = TextAlign.Center,
                )
            }
        }
        for (r in 0 until rows) {
            Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp)) {
                for (c in 0 until 7) {
                    val n = r * 7 + c - lead + 1
                    Box(Modifier.weight(1f).aspectRatio(0.85f).padding(3.dp), contentAlignment = Alignment.Center) {
                        if (n in 1..month.lengthOfMonth()) {
                            val day = month.atDay(n)
                            val meals = mealsByDay[day].orEmpty()
                            val symptoms = symptomsByDay[day].orEmpty()
                            val worst = meals.maxOfOrNull { it.overall.toInt() }
                            val worstSymptom = symptoms.maxOfOrNull { it.severity.toInt() }
                            val isSel = selected == day.toString()
                            val shape = RoundedCornerShape(12.dp)
                            Column(
                                Modifier
                                    .fillMaxSize()
                                    .clip(shape)
                                    .background(if (worst != null) scoreColor(worst).copy(alpha = 0.22f) else Color.Transparent)
                                    .border(
                                        if (isSel || day == today) 2.dp else 0.dp,
                                        if (isSel) look.paintA else if (day == today) look.paintB.copy(alpha = 0.6f) else Color.Transparent,
                                        shape,
                                    )
                                    .clickable { selected = day.toString() },
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.Center,
                            ) {
                                Text(
                                    "$n",
                                    style = MaterialTheme.typography.bodyLarge,
                                    fontWeight = if (day == today) FontWeight.Medium else FontWeight.Normal,
                                    color = if (day.isAfter(today)) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface,
                                )
                                Row(horizontalArrangement = Arrangement.spacedBy(3.dp), verticalAlignment = Alignment.CenterVertically) {
                                    if (meals.isNotEmpty()) Text("${meals.size}", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                    if (worstSymptom != null) {
                                        Box(Modifier.size(7.dp).clip(CircleShape).background(severityColor(worstSymptom)))
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Legend()

        selected?.let { LocalDate.parse(it) }?.let { day ->
            val meals = mealsByDay[day].orEmpty()
            val symptoms = symptomsByDay[day].orEmpty()
            SectionTitle(dateYearLabel(dayStartMs(day)))
            Column(Modifier.padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                val dayMeds = data.meds.filter { localDate(it.atMs) == day }
                val dayReadings = data.readings.filter { localDate(it.reading.atMs) == day }
                if (meals.isEmpty() && symptoms.isEmpty() && dayMeds.isEmpty() && dayReadings.isEmpty()) {
                    Hint(if (day.isAfter(today)) "Still to come." else "Nothing logged.", Modifier.padding(horizontal = 0.dp))
                }
                meals.forEach { m -> MealRow(m, onClick = { store.showMeal.tryEmit(m.id) }) }
                symptoms.forEach { s -> DaySymptom(store, s) }
                dayReadings.forEach { r -> ReadingRow(r, onClick = { store.showReading.tryEmit(r.reading.id) }) }
                dayMeds.forEach { m -> MedRow(m, onClick = { store.showMed.tryEmit(m.id) }) }
            }
        }
        Spacer(Modifier.height(32.dp))
    }
}

/** A symptom with its likeliest trigger. */
@Composable
private fun DaySymptom(store: Store, s: SymptomLog) {
    val version by store.version.collectAsStateWithLifecycle()
    val top by produceState<Suspect?>(null, s.id, version) { value = store.ask { suspects(s.id).firstOrNull() } }
    SymptomRow(
        s,
        onClick = { store.showSymptom.tryEmit(s.id) },
        extra = top?.let { "Likely: ${it.mealName}" + if (it.mealId.isNotEmpty()) " (${hoursBefore(it.hoursBefore)})" else "" },
    )
}

@Composable
private fun Legend() {
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
        LegendSwatch(scoreColor(2), "fine")
        LegendSwatch(scoreColor(5), "caution")
        LegendSwatch(scoreColor(8), "avoid")
        Box(Modifier.size(8.dp).clip(CircleShape).background(severityColor(5)))
        Text("symptom", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun LegendSwatch(color: Color, label: String) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(12.dp).clip(RoundedCornerShape(3.dp)).background(color.copy(alpha = 0.35f)))
        Text(label, Modifier.padding(start = 4.dp), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}
