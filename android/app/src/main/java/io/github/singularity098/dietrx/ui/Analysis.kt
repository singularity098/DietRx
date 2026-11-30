package io.github.singularity098.dietrx.ui

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import io.github.singularity098.dietrx.core.ConditionScore
import io.github.singularity098.dietrx.core.Coverage
import io.github.singularity098.dietrx.core.MealAnalysis
import io.github.singularity098.dietrx.core.MotilityNote
import io.github.singularity098.dietrx.core.Totals

private val Benefit = Color(0xFF5FD39A)

/**
 * What a meal means for each chosen condition: the overall score, then each
 * condition with its reasons, hidden triggers, trade-offs and amounts.
 */
@Composable
fun AnalysisView(a: MealAnalysis, noConditions: Boolean, onChooseConditions: () -> Unit, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        if (a.items.isEmpty()) {
            if (a.unrecognized.isNotEmpty()) {
                NoteCard(AppIcons.Info, "Nothing DietRx knows yet", listOf("Didn't recognise: ${a.unrecognized.joinToString(", ")}. Try simpler names (\"chicken soup\", \"rye bread\"), or scan the label."))
            }
            return@Column
        }
        // The verdict.
        Panel(Modifier.fillMaxWidth()) {
            Row(Modifier.padding(16.dp), verticalAlignment = Alignment.CenterVertically) {
                if (noConditions) {
                    PaintedIcon(AppIcons.Carrot, Modifier.size(56.dp))
                } else {
                    ScoreRing(a.overall.toInt(), 68.dp)
                }
                Column(Modifier.padding(start = 16.dp).weight(1f)) {
                    Text(a.title, style = MaterialTheme.typography.titleMedium)
                    if (!noConditions) {
                        val worst = a.scores.firstOrNull()
                        Text(scoreWord(a.overall.toInt()), style = MaterialTheme.typography.bodyLarge, color = scoreColor(a.overall.toInt()))
                        if (worst != null && worst.score.toInt() >= 4) {
                            Text("Worst for ${worst.name}", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        if (a.coverage == Coverage.PARTIAL) {
                            Text(
                                "Only part of this was recognised: the score leaves out ${a.unrecognized.joinToString(", ")}",
                                Modifier.padding(top = 4.dp),
                                style = MaterialTheme.typography.bodySmall,
                                color = scoreColor(5),
                            )
                        }
                    }
                }
            }
        }
        ItemsFound(a)
        if (noConditions) {
            NoteCard(AppIcons.Heart, "Choose your conditions", listOf("Tell DietRx what you're managing (gluten free, low FODMAP, SIBO, POTS, migraines…) to get a score for each."), action = {
                TextButton(onClick = onChooseConditions, contentPadding = androidx.compose.foundation.layout.PaddingValues(0.dp)) { Text("Choose conditions") }
            })
        }
        a.scores.forEach { ConditionCard(it) }
        if (a.hidden.isNotEmpty()) {
            NoteCard(AppIcons.Hidden, "Hidden triggers", a.hidden.map { "${it.ingredient.replaceFirstChar(Char::uppercase)}: ${it.explanation}" }, color = scoreColor(7))
        }
        if (a.tradeoffs.isNotEmpty()) {
            NoteCard(AppIcons.Scale, "Trade-offs", a.tradeoffs)
        }
        if (a.medNotes.isNotEmpty()) {
            NoteCard(AppIcons.Pill, "With your medications", a.medNotes + "Information, not medical advice: ask your pharmacist what applies to you.", color = scoreColor(6))
        }
        if (a.motility.isNotEmpty()) MotilityCard(a.motility)
        TotalsCard(a.totals, a.doseNotes)
        if (a.notes.isNotEmpty()) {
            NoteCard(AppIcons.Info, "Good to know", a.notes)
        }
    }
}

/** What in a meal speeds the gut up or slows it down. */
@Composable
fun MotilityCard(notes: List<MotilityNote>) {
    Panel(Modifier.fillMaxWidth()) {
        Row(Modifier.padding(14.dp)) {
            PaintedIcon(AppIcons.Pulse, Modifier.size(22.dp))
            Column(Modifier.padding(start = 12.dp).weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("Gut movement", style = MaterialTheme.typography.titleSmall)
                notes.forEach { m ->
                    Column {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(m.label.replaceFirstChar(Char::uppercase), Modifier.weight(1f, fill = false), style = MaterialTheme.typography.bodyLarge)
                            Tag(motilityWord(m.direction), motilityColor(m.direction), Modifier.padding(start = 6.dp))
                        }
                        if (m.detail.isNotBlank() && m.detail != m.label) {
                            Text(m.detail, style = MaterialTheme.typography.bodySmall, color = LocalLook.current.accent)
                        }
                        Text(m.why, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ItemsFound(a: MealAnalysis) {
    Panel(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text("WHAT DIETRX FOUND", style = MaterialTheme.typography.labelMedium, color = LocalLook.current.accent)
            a.items.forEach { it ->
                Row(verticalAlignment = Alignment.Top) {
                    Text(it.food.replaceFirstChar(Char::uppercase), Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
                    Text(it.amount, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                if (it.parts.isNotEmpty()) {
                    Text(
                        "Counted as: " + it.parts.joinToString(", "),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            if (a.unrecognized.isNotEmpty()) {
                Text(
                    "Not recognised: " + a.unrecognized.joinToString(", "),
                    style = MaterialTheme.typography.bodySmall,
                    color = scoreColor(5),
                )
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ConditionCard(s: ConditionScore, startOpen: Boolean = false) {
    val score = s.score.toInt()
    var open by rememberSaveable(s.id) { mutableStateOf(startOpen || score >= 7) }
    Panel(Modifier.fillMaxWidth().animateContentSize(), onClick = { open = !open }) {
        Column(Modifier.padding(14.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(s.name, style = MaterialTheme.typography.titleSmall)
                    ScoreBar(score, Modifier.fillMaxWidth().padding(top = 6.dp, end = 12.dp))
                }
                ScoreDot(score)
                Icon(if (open) AppIcons.ChevronUp else AppIcons.ChevronDown, null, Modifier.padding(start = 6.dp).size(20.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (open) {
                Column(Modifier.padding(top = 10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (s.reasons.isEmpty()) {
                        Text("Nothing in this that matters for ${s.name}.", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    s.reasons.forEach { r ->
                        Row(verticalAlignment = Alignment.Top) {
                            val c = if (r.benefit) Benefit else scoreColor((3 + r.points).toInt().coerceIn(4, 10))
                            Text(
                                if (r.benefit) "−%.1f".format(r.points) else "+%.1f".format(r.points),
                                Modifier.width(44.dp),
                                style = MaterialTheme.typography.labelLarge,
                                color = c,
                            )
                            Column(Modifier.weight(1f)) {
                                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.Center) {
                                    Text(r.text.replaceFirstChar(Char::uppercase), style = MaterialTheme.typography.bodyMedium)
                                    if (r.hidden) Tag("hidden", scoreColor(7), Modifier.align(Alignment.CenterVertically))
                                }
                                if (r.detail.isNotEmpty()) {
                                    Text(r.detail, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }
                    }
                    s.swaps.forEach { sw ->
                        Row(verticalAlignment = Alignment.Top) {
                            Icon(AppIcons.Swap, null, Modifier.padding(top = 2.dp).size(16.dp), tint = Benefit)
                            Text(sw, Modifier.padding(start = 8.dp), style = MaterialTheme.typography.bodySmall, color = Benefit)
                        }
                    }
                    s.notes.forEach { n ->
                        Row(verticalAlignment = Alignment.Top) {
                            Icon(AppIcons.Info, null, Modifier.padding(top = 2.dp).size(16.dp), tint = LocalLook.current.accent)
                            Text(n, Modifier.padding(start = 8.dp), style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun TotalsCard(t: Totals, notes: List<String>) {
    Panel(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text("IN THIS", style = MaterialTheme.typography.labelMedium, color = LocalLook.current.accent)
            Row(Modifier.fillMaxWidth()) {
                Stat(amount(t.sugarG, "g"), "sugar", Modifier.weight(1f))
                Stat(amount(t.sodiumMg, "mg"), "sodium", Modifier.weight(1f))
                Stat(amount(t.caffeineMg, "mg"), "caffeine", Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth()) {
                Stat(amount(t.carbsG, "g"), "carbs", Modifier.weight(1f))
                Stat(amount(t.fiberG, "g"), "fibre", Modifier.weight(1f))
                Stat("%.0f".format(t.kcal), "kcal", Modifier.weight(1f))
            }
            notes.forEach {
                Text("• $it", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}
