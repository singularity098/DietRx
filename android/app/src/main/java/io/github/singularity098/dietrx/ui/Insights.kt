package io.github.singularity098.dietrx.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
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
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.ConditionGuide
import io.github.singularity098.dietrx.core.GuideFood
import io.github.singularity098.dietrx.core.Pattern
import io.github.singularity098.dietrx.core.PatternKind
import io.github.singularity098.dietrx.core.Suspect
import io.github.singularity098.dietrx.core.SymptomLog
import io.github.singularity098.dietrx.core.conditionGuide

private class InsightData(val patterns: List<Pattern>, val recent: List<Pair<SymptomLog, Suspect?>>)

@Composable
fun InsightsScreen(store: Store, onLogSymptom: () -> Unit) {
    var guide by rememberSaveable { mutableStateOf<String?>(null) }
    guide?.let {
        GuidePage(it, onClose = { guide = null })
        return
    }
    val version by store.version.collectAsStateWithLifecycle()
    val settings by store.settings.collectAsStateWithLifecycle()
    val data by produceState<InsightData?>(null, version, settings.conditions) {
        value = store.ask {
            val now = System.currentTimeMillis()
            val recent = symptomsBetween(now - 14 * 86_400_000L, now + 60_000)
                .filter { it.severity.toInt() >= 3 }
                .sortedByDescending { it.atMs }
                .take(8)
                .map { it to suspects(it.id).firstOrNull() }
            InsightData(patterns(), recent)
        }
    }

    LazyColumn(
        Modifier.fillMaxSize().statusBarsPadding(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        item { Text("Insights", Modifier.padding(top = 16.dp), style = MaterialTheme.typography.headlineMedium) }

        item { SectionTitle("Patterns", Modifier.padding(start = 0.dp)) }
        val d = data
        if (d != null && d.patterns.isEmpty()) {
            item {
                NoteCard(
                    AppIcons.Bulb,
                    "No patterns yet",
                    listOf(
                        "Patterns appear once a symptom has come up a few times and you've been logging your meals: DietRx compares how often it follows meals with each trigger or food against how often it follows the rest.",
                        "Log every meal, and log how you feel (zeros too) for a couple of weeks.",
                    ),
                    action = { TextButton(onClick = onLogSymptom, contentPadding = PaddingValues(0.dp)) { Text("Log how you feel") } },
                )
            }
        }
        d?.patterns?.forEach { p ->
            item {
                Panel(Modifier.fillMaxWidth()) {
                    Row(Modifier.padding(14.dp), verticalAlignment = Alignment.Top) {
                        PaintedIcon(if (p.kind == PatternKind.FOOD) AppIcons.Carrot else AppIcons.Pulse, Modifier.size(22.dp))
                        Column(Modifier.padding(start = 12.dp).weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text(
                                    "${p.symptomName} ← ${p.subject}",
                                    Modifier.weight(1f),
                                    style = MaterialTheme.typography.titleSmall,
                                )
                                Tag("×%.1f".format(p.lift), scoreColor((3 + p.lift * 1.5).toInt().coerceIn(4, 10)))
                            }
                            Text(p.text, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }
        }
        if (d != null && d.patterns.isNotEmpty()) {
            item {
                Hint(
                    "A pattern is a lead, not a diagnosis: test it by leaving the food out for two to three weeks, then bringing it back and watching what happens. Talk it over with your doctor or dietitian.",
                    Modifier.padding(horizontal = 0.dp),
                )
            }
        }

        if (d != null && d.recent.isNotEmpty()) {
            item { SectionTitle("Recent symptoms", Modifier.padding(start = 0.dp)) }
            d.recent.forEach { (log, top) ->
                item(key = log.id) {
                    SymptomRow(
                        log,
                        onClick = { store.showSymptom.tryEmit(log.id) },
                        showDay = true,
                        extra = top?.let { "Likely: ${it.mealName}" + if (it.mealId.isNotEmpty()) " (${hoursBefore(it.hoursBefore)})" else "" },
                    )
                }
            }
        }

        item { SectionTitle("Your guides", Modifier.padding(start = 0.dp)) }
        if (settings.conditions.isEmpty()) {
            item { Hint("Choose your conditions in Settings to get a guide for each: what to avoid, what to watch, and the label names that hide triggers.", Modifier.padding(horizontal = 0.dp)) }
        }
        settings.conditions.forEach { c ->
            val info = Catalog.condition(c.id) ?: return@forEach
            item(key = "g" + c.id) {
                Panel(Modifier.fillMaxWidth(), onClick = { guide = c.id }) {
                    Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                        PaintedIcon(AppIcons.List, Modifier.size(22.dp))
                        Text(info.name, Modifier.padding(start = 12.dp).weight(1f), style = MaterialTheme.typography.titleSmall)
                        Icon(AppIcons.ChevronRight, null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
        }
    }
}

private enum class GuideTab { Avoid, Caution, Hidden, Helpful }

/** One condition: what to avoid and watch, the helpful foods, and the label names that hide its triggers. */
@Composable
fun GuidePage(id: String, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val guide by produceState<ConditionGuide?>(null, id) { value = conditionGuide(id) }
    var tab by rememberSaveable { mutableStateOf(GuideTab.Avoid) }
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader(guide?.name ?: "Guide", onBack = onClose)
        val g = guide ?: return@Column
        LazyColumn(
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            item { Text(g.about, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant) }
            item {
                Row(Modifier.padding(vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    FilterChip(tab == GuideTab.Avoid, { tab = GuideTab.Avoid }, { Text("Avoid ${g.avoid.size}") })
                    FilterChip(tab == GuideTab.Caution, { tab = GuideTab.Caution }, { Text("Watch ${g.caution.size}") })
                    FilterChip(tab == GuideTab.Hidden, { tab = GuideTab.Hidden }, { Text("Labels ${g.hidden.size}") })
                    if (g.helpful.isNotEmpty()) FilterChip(tab == GuideTab.Helpful, { tab = GuideTab.Helpful }, { Text("Helps") })
                }
            }
            when (tab) {
                GuideTab.Avoid -> {
                    item { Hint("Scoring 7–10 in a typical serving.", Modifier.padding(horizontal = 0.dp)) }
                    g.avoid.forEach { f -> item { GuideRow(f) } }
                }
                GuideTab.Caution -> {
                    item { Hint("Scoring 4–6 in a typical serving: often fine in a smaller amount.", Modifier.padding(horizontal = 0.dp)) }
                    g.caution.forEach { f -> item { GuideRow(f) } }
                }
                GuideTab.Hidden -> {
                    item { Hint("Names on ingredient lists that hide something that matters for this condition.", Modifier.padding(horizontal = 0.dp)) }
                    if (g.hidden.isEmpty()) item { Hint("None to look out for.", Modifier.padding(horizontal = 0.dp)) }
                    g.hidden.forEach { h ->
                        item {
                            Panel(Modifier.fillMaxWidth()) {
                                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                    Text(h.name.replaceFirstChar(Char::uppercase), style = MaterialTheme.typography.titleSmall)
                                    if (h.also.isNotEmpty()) {
                                        Text("Also: " + h.also.joinToString(", "), style = MaterialTheme.typography.bodySmall, color = LocalLook.current.accent)
                                    }
                                    Text(h.why, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }
                    }
                }
                GuideTab.Helpful -> {
                    g.helpful.forEach { f -> item { GuideRow(f) } }
                }
            }
        }
    }
}

@Composable
private fun GuideRow(f: GuideFood) {
    Panel(Modifier.fillMaxWidth()) {
        Row(Modifier.padding(horizontal = 14.dp, vertical = 10.dp), verticalAlignment = Alignment.CenterVertically) {
            ScoreDot(f.score.toInt())
            Column(Modifier.padding(start = 12.dp).weight(1f)) {
                Text(f.name.replaceFirstChar(Char::uppercase), style = MaterialTheme.typography.bodyLarge)
                if (f.why.isNotEmpty()) Text(f.why, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}
