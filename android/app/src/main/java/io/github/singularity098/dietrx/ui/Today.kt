package io.github.singularity098.dietrx.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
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
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.DayTotals
import io.github.singularity098.dietrx.core.MealSummary
import io.github.singularity098.dietrx.core.SymptomLog
import java.time.LocalDate

private class TodayData(
    val meals: List<MealSummary>,
    val symptoms: List<SymptomLog>,
    val totals: DayTotals?,
    val caffeine: String?,
)

@Composable
fun TodayScreen(store: Store, host: Host, onLogSymptom: () -> Unit) {
    val version by store.version.collectAsStateWithLifecycle()
    val settings by store.settings.collectAsStateWithLifecycle()
    val today = LocalDate.now()
    val data by produceState(TodayData(emptyList(), emptyList(), null, null), version, today, settings.conditions) {
        val from = dayStartMs(today)
        val to = dayStartMs(today.plusDays(1))
        value = store.ask {
            TodayData(mealsBetween(from, to), symptomsBetween(from, to), dayTotals(from, to), caffeineNote(from))
        } ?: value
    }

    LazyColumn(
        Modifier.fillMaxSize().statusBarsPadding(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item {
            Row(Modifier.fillMaxWidth().padding(top = 16.dp), verticalAlignment = Alignment.CenterVertically) {
                Wordmark(Modifier.weight(1f))
                Text(dateLabel(System.currentTimeMillis()), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        item {
            Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                PaintedCircle(96.dp, onClick = { store.showTab.tryEmit(Tab.Check) }, onClickLabel = "Check a food") {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Icon(AppIcons.Search, null, Modifier.size(30.dp), tint = Color.Black)
                        Text("Check", style = MaterialTheme.typography.labelLarge, color = Color.Black)
                    }
                }
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    ActionButton(AppIcons.Barcode, "Scan a barcode", Modifier.fillMaxWidth()) { host.takePhoto(PhotoFor.Barcode) }
                    ActionButton(AppIcons.Heart, "How do you feel?", Modifier.fillMaxWidth(), onLogSymptom)
                }
            }
        }
        if (settings.conditions.isEmpty()) {
            item {
                NoteCard(
                    AppIcons.Heart,
                    "What are you managing?",
                    listOf("Choose your conditions and diets (gluten free, low FODMAP, SIBO, POTS, migraines, thyroid…) and every meal gets a 1–10 score for each."),
                    action = { TextButton(onClick = { store.chooseConditions() }, contentPadding = PaddingValues(0.dp)) { Text("Choose conditions") } },
                )
            }
        }
        data.caffeine?.let { note ->
            item { NoteCard(AppIcons.Warning, "Caffeine", listOf(note), color = scoreColor(6)) }
        }
        data.totals?.takeIf { it.meals > 0u }?.let { t ->
            item {
                Panel(Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(vertical = 14.dp)) {
                        Row(Modifier.fillMaxWidth()) {
                            Stat(amount(t.totals.sugarG, "g"), "sugar", Modifier.weight(1f))
                            Stat(amount(t.totals.sodiumMg, "mg"), "sodium", Modifier.weight(1f))
                            Stat(amount(t.totals.caffeineMg, "mg"), "caffeine", Modifier.weight(1f))
                            Stat(amount(t.totals.fiberG, "g"), "fibre", Modifier.weight(1f))
                        }
                    }
                }
            }
        }
        item { SectionTitle("Today's meals", Modifier.padding(start = 0.dp)) }
        if (data.meals.isEmpty()) {
            item { Hint("Nothing logged yet today. Check a food, then tap Log it.", Modifier.padding(horizontal = 0.dp)) }
        }
        data.meals.forEach { m ->
            item(key = "m" + m.id) { MealRow(m, onClick = { store.showMeal.tryEmit(m.id) }) }
        }
        item { SectionTitle("How you've felt", Modifier.padding(start = 0.dp)) }
        if (data.symptoms.isEmpty()) {
            item { Hint("Log symptoms as they come (a headache, bloating, palpitations…) and DietRx looks back at what you ate.", Modifier.padding(horizontal = 0.dp)) }
        }
        data.symptoms.forEach { s ->
            item(key = "s" + s.id) { SymptomRow(s, onClick = { store.showSymptom.tryEmit(s.id) }) }
        }
        item { Spacer(Modifier.height(8.dp)) }
    }
}
