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
import io.github.singularity098.dietrx.core.MotilityReport
import io.github.singularity098.dietrx.core.VitalsSummary
import io.github.singularity098.dietrx.core.Pattern
import io.github.singularity098.dietrx.core.PatternKind
import io.github.singularity098.dietrx.core.Suspect
import io.github.singularity098.dietrx.core.SymptomLog
import io.github.singularity098.dietrx.core.conditionGuide

private class InsightData(
    val patterns: List<Pattern>,
    val recent: List<Pair<SymptomLog, Suspect?>>,
    val vitals: VitalsSummary,
    val gut: MotilityReport,
)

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
            InsightData(patterns(), recent, vitalsSummary(now), motilityReport(now))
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
                        PaintedIcon(
                            when (p.kind) {
                                PatternKind.FOOD -> AppIcons.Carrot
                                PatternKind.MEDICATION -> AppIcons.Pill
                                PatternKind.TRIGGER -> AppIcons.Pulse
                            },
                            Modifier.size(22.dp),
                        )
                        Column(Modifier.padding(start = 12.dp).weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text(
                                    "${p.symptomName} ← ${p.subject}",
                                    Modifier.weight(1f),
                                    style = MaterialTheme.typography.titleSmall,
                                )
                                Tag("×" + decimals(p.lift, 1), scoreColor((3 + p.lift * 1.5).toInt().coerceIn(4, 10)))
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

        d?.gut?.let { gut -> gutSection(gut) }
        d?.vitals?.let { v -> vitalsSection(v) }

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

/** How fast your gut has been moving, what you've had that moves it, and what seems to move you. */
private fun androidx.compose.foundation.lazy.LazyListScope.gutSection(gut: MotilityReport) {
    item { SectionTitle("Gut motility", Modifier.padding(start = 0.dp)) }
    if (gut.summary.isEmpty() && gut.effects.isEmpty() && gut.known.isEmpty()) {
        item {
            Hint(
                "Log bowel movements (BP · ECG · gut on Today, then Bowel movement) and DietRx compares them with the foods, medications and supplements known to speed the gut up or slow it down: coffee, sugar alcohols, prunes, kiwi, fibre and magnesium one way; fatty meals, iron, calcium, opioids and GLP-1 medicines the other.",
                Modifier.padding(horizontal = 0.dp),
            )
        }
        return
    }
    if (gut.summary.isNotEmpty()) {
        item { NoteCard(AppIcons.Leaf, "Lately", gut.summary) }
    }
    gut.effects.forEach { e ->
        item {
            Panel(Modifier.fillMaxWidth()) {
                Row(Modifier.padding(14.dp), verticalAlignment = Alignment.Top) {
                    PaintedIcon(if (e.medication) AppIcons.Pill else AppIcons.Carrot, Modifier.size(22.dp))
                    Column(Modifier.padding(start = 12.dp).weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(e.subject.replaceFirstChar(Char::uppercase), Modifier.weight(1f), style = MaterialTheme.typography.titleSmall)
                            Tag(motilityWord(e.direction), motilityColor(e.direction))
                        }
                        Text(e.text, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
        }
    }
    if (gut.known.isNotEmpty()) {
        item {
            Panel(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("In the last week: known to move the gut", style = MaterialTheme.typography.titleSmall)
                    gut.known.forEach { k ->
                        Column {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                if (k.medication) PaintedIcon(AppIcons.Pill, Modifier.padding(end = 6.dp).size(16.dp))
                                Text(
                                    k.name.replaceFirstChar(Char::uppercase) + if (k.times > 0u) " ×${k.times}" else "",
                                    Modifier.weight(1f, fill = false),
                                    style = MaterialTheme.typography.bodyLarge,
                                )
                                Tag(motilityWord(k.direction), motilityColor(k.direction), Modifier.padding(start = 6.dp))
                            }
                            Text(k.why, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }
        }
    }
    item {
        Hint(
            "Bristol types 1–2 are hard (slow), 3–5 the usual range, 6–7 loose (fast). A link in your logs is a lead, not proof; never stop a medication without asking your doctor.",
            Modifier.padding(horizontal = 0.dp),
        )
    }
}

/** Blood pressure and ECGs lately, standing up, and what seems to move them. */
private fun androidx.compose.foundation.lazy.LazyListScope.vitalsSection(v: VitalsSummary) {
    if (v.bp.isEmpty() && v.ecg.isEmpty() && v.standing.isEmpty() && v.effects.isEmpty()) return
    item { SectionTitle("Heart & blood pressure", Modifier.padding(start = 0.dp)) }
    if (v.bp.isNotEmpty()) {
        item { NoteCard(AppIcons.Pulse, "Blood pressure: ${v.bpCategory.lowercase()}", listOf(v.bp), color = levelColor(v.bpLevel)) }
    }
    if (v.ecg.isNotEmpty()) item { NoteCard(AppIcons.Heart, "ECGs", listOf(v.ecg)) }
    if (v.standing.isNotEmpty()) item { NoteCard(AppIcons.Pulse, "Standing up", v.standing) }
    if (v.effects.isNotEmpty()) item { NoteCard(AppIcons.Bulb, "What seems to move your readings", v.effects) }
    item {
        Hint("Information, not a diagnosis: share your readings with your doctor.", Modifier.padding(horizontal = 0.dp))
    }
}
