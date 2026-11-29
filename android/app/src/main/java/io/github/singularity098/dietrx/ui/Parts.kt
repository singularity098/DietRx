package io.github.singularity098.dietrx.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.singularity098.dietrx.core.Coverage
import io.github.singularity098.dietrx.core.MealKind
import io.github.singularity098.dietrx.core.MealSummary
import io.github.singularity098.dietrx.core.SymptomLog

// DietRx's own pieces, drawn in Evolve's style.

/** "DietRx", as in the logo: the carrot for the i, "Rx" in the leaves' cyan. */
@Composable
fun Wordmark(modifier: Modifier = Modifier, big: Boolean = false) {
    val look = LocalLook.current
    Row(modifier, verticalAlignment = Alignment.CenterVertically) {
        PaintedIcon(AppIcons.Carrot, Modifier.size(if (big) 34.dp else 26.dp))
        Spacer(Modifier.width(6.dp))
        Text(
            buildAnnotatedString {
                append("Diet")
                withStyle(SpanStyle(color = look.paintA)) { append("Rx") }
            },
            style = if (big) MaterialTheme.typography.displaySmall else MaterialTheme.typography.headlineMedium,
        )
    }
}

/** A score as a ring around its number, in its colour. */
@Composable
fun ScoreRing(score: Int, size: Dp = 44.dp, modifier: Modifier = Modifier) {
    val color = scoreColor(score)
    Box(modifier.size(size).semantics { contentDescription = "Score $score out of 10" }, contentAlignment = Alignment.Center) {
        Canvas(Modifier.size(size)) {
            val w = size.toPx() * 0.09f
            val d = this.size.minDimension - w
            val tl = Offset(w / 2, w / 2)
            drawArc(color.copy(alpha = 0.18f), 0f, 360f, false, tl, Size(d, d), style = Stroke(w))
            drawArc(color, -90f, 360f * score / 10f, false, tl, Size(d, d), style = Stroke(w, cap = StrokeCap.Round))
        }
        Text(
            "$score",
            style = if (size >= 64.dp) MaterialTheme.typography.headlineMedium else MaterialTheme.typography.titleMedium,
            color = color,
        )
    }
}

/** A small filled score, for lists. */
@Composable
fun ScoreDot(score: Int, modifier: Modifier = Modifier) {
    val color = scoreColor(score)
    Box(
        modifier
            .size(30.dp)
            .clip(CircleShape)
            .background(color.copy(alpha = 0.18f))
            .border(1.5.dp, color, CircleShape)
            .semantics { contentDescription = "Score $score" },
        contentAlignment = Alignment.Center,
    ) {
        Text("$score", style = MaterialTheme.typography.labelLarge, color = color)
    }
}

/** Ten segments, the first [score] lit in its colour. */
@Composable
fun ScoreBar(score: Int, modifier: Modifier = Modifier) {
    val color = scoreColor(score)
    Row(modifier.height(6.dp), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
        for (i in 1..10) {
            Box(
                Modifier
                    .weight(1f)
                    .height(6.dp)
                    .clip(RoundedCornerShape(3.dp))
                    .background(if (i <= score) color else color.copy(alpha = 0.12f))
            )
        }
    }
}

/** A short label in a tinted pill. */
@Composable
fun Tag(text: String, color: Color, modifier: Modifier = Modifier) {
    Text(
        text,
        modifier
            .clip(RoundedCornerShape(8.dp))
            .background(color.copy(alpha = 0.16f))
            .padding(horizontal = 7.dp, vertical = 2.dp),
        style = MaterialTheme.typography.labelMedium,
        color = color,
        maxLines = 1,
    )
}

/** A panel with an icon and a few lines: a hint, a warning, a tip. */
@Composable
fun NoteCard(icon: ImageVector, title: String, lines: List<String>, color: Color? = null, modifier: Modifier = Modifier, action: (@Composable () -> Unit)? = null) {
    Panel(modifier.fillMaxWidth()) {
        Row(Modifier.padding(14.dp)) {
            if (color != null) Icon(icon, null, Modifier.size(22.dp), tint = color) else PaintedIcon(icon, Modifier.size(22.dp))
            Column(Modifier.padding(start = 12.dp).weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                if (title.isNotEmpty()) Text(title, style = MaterialTheme.typography.titleSmall)
                lines.forEach {
                    Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                action?.invoke()
            }
        }
    }
}

/** In place of a score: nothing was recognised. */
@Composable
fun UnknownDot() {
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

@Composable
fun MealRow(m: MealSummary, onClick: () -> Unit, modifier: Modifier = Modifier, showDay: Boolean = false) {
    Panel(modifier.fillMaxWidth(), onClick = onClick) {
        Row(Modifier.padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            if (m.coverage == Coverage.NONE) UnknownDot() else ScoreDot(m.overall.toInt())
            Column(Modifier.padding(start = 12.dp).weight(1f)) {
                Text(m.name, style = MaterialTheme.typography.titleSmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                Text(
                    (if (showDay) whenLabel(m.eatenAtMs) else timeLabel(m.eatenAtMs)) + " · " + kindLabel(m.kind),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (m.flagged.isNotEmpty()) {
                    FlagRow(m.flagged.map { it.name to it.score.toInt() }, Modifier.padding(top = 4.dp))
                }
                if (m.coverage == Coverage.PARTIAL) {
                    Text("Partly recognised: the score may miss something", style = MaterialTheme.typography.bodySmall, color = scoreColor(5))
                }
            }
            Icon(AppIcons.ChevronRight, null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun FlagRow(flags: List<Pair<String, Int>>, modifier: Modifier = Modifier) {
    FlowRow(modifier, horizontalArrangement = Arrangement.spacedBy(4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        flags.take(4).forEach { (name, s) -> Tag("${shortName(name)} $s", scoreColor(s)) }
        if (flags.size > 4) Tag("+${flags.size - 4}", MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

/** A condition's name, short enough for a tag: "Low FODMAP / IBS" → "Low FODMAP". */
fun shortName(name: String): String = name.substringBefore(" / ").substringBefore(" (")

@Composable
fun SymptomRow(s: SymptomLog, onClick: () -> Unit, modifier: Modifier = Modifier, showDay: Boolean = false, extra: String? = null) {
    val sev = s.severity.toInt()
    Panel(modifier.fillMaxWidth(), onClick = onClick) {
        Row(Modifier.padding(horizontal = 14.dp, vertical = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(
                Modifier.size(30.dp).clip(CircleShape).background(severityColor(sev).copy(alpha = 0.18f)),
                contentAlignment = Alignment.Center,
            ) {
                Icon(AppIcons.Heart, null, Modifier.size(16.dp), tint = severityColor(sev))
            }
            Column(Modifier.padding(start = 12.dp).weight(1f)) {
                Text(Catalog.symptomName(s.symptom), style = MaterialTheme.typography.titleSmall)
                Text(
                    (if (showDay) whenLabel(s.atMs) else timeLabel(s.atMs)) + " · " + severityWord(sev) + " ($sev/10)",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (extra != null) {
                    Text(extra, style = MaterialTheme.typography.bodySmall, color = LocalLook.current.accent, maxLines = 2, overflow = TextOverflow.Ellipsis)
                }
            }
            Icon(AppIcons.ChevronRight, null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun KindPicker(kind: MealKind, onPick: (MealKind) -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        MealKinds.forEach { k -> FilterChip(kind == k, { onPick(k) }, { Text(kindLabel(k)) }) }
    }
}

/**
 * A time, moved with buttons: a day, an hour or a quarter of an hour at a time
 * (never into the future).
 */
@Composable
fun WhenPicker(ms: Long, onChange: (Long) -> Unit, modifier: Modifier = Modifier) {
    val now = System.currentTimeMillis()
    val minute = 60_000L
    fun move(d: Long) = onChange((ms + d).coerceAtMost(now))
    Column(modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
        Text(whenLabel(ms), style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
        Row(Modifier.padding(top = 6.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            SmallStep("−1 day") { move(-24 * 60 * minute) }
            SmallStep("−1 h") { move(-60 * minute) }
            SmallStep("−15 m") { move(-15 * minute) }
            SmallStep("+15 m", enabled = ms < now - minute) { move(15 * minute) }
            SmallStep("+1 h", enabled = ms < now - minute) { move(60 * minute) }
        }
        if (ms < now - 2 * minute) {
            Text(
                "Now",
                Modifier.padding(top = 6.dp).clip(RoundedCornerShape(8.dp)).clickable { onChange(now) }.padding(horizontal = 10.dp, vertical = 4.dp),
                color = LocalLook.current.accent,
                style = MaterialTheme.typography.labelLarge,
            )
        }
    }
}

@Composable
private fun SmallStep(label: String, enabled: Boolean = true, onClick: () -> Unit) {
    Text(
        label,
        Modifier
            .clip(RoundedCornerShape(10.dp))
            .background(MaterialTheme.colorScheme.surfaceContainerHighest.copy(alpha = if (enabled) 1f else 0.4f))
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 9.dp, vertical = 7.dp),
        style = MaterialTheme.typography.labelMedium,
        fontSize = 12.sp,
        color = if (enabled) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.5f),
    )
}

/** A wide button with an icon in the theme's paint. */
@Composable
fun ActionButton(icon: ImageVector, label: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    FilledTonalButton(onClick = onClick, modifier = modifier, contentPadding = ActionPadding) {
        PaintedIcon(icon, Modifier.size(18.dp))
        Spacer(Modifier.width(8.dp))
        Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

/**
 * A narrow action for a row of three or more: the icon sits above the label, so the
 * whole width goes to the words instead of cutting them off.
 */
@Composable
fun StackedAction(icon: ImageVector, label: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    FilledTonalButton(onClick = onClick, modifier = modifier, shape = RoundedCornerShape(16.dp), contentPadding = PaddingValues(horizontal = 4.dp, vertical = 10.dp)) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            PaintedIcon(icon, Modifier.size(22.dp))
            Spacer(Modifier.height(4.dp))
            Text(label, maxLines = 1, softWrap = false, textAlign = TextAlign.Center)
        }
    }
}

private val ActionPadding = PaddingValues(horizontal = 12.dp, vertical = 8.dp)

@Composable
fun OutlineAction(icon: ImageVector, label: String, modifier: Modifier = Modifier, onClick: () -> Unit) {
    OutlinedButton(onClick = onClick, modifier = modifier, contentPadding = ActionPadding) {
        Icon(icon, null, Modifier.size(18.dp))
        Spacer(Modifier.width(8.dp))
        Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis, fontWeight = FontWeight.Normal)
    }
}

/** A page's title row, with a way back. */
@Composable
fun PageHeader(title: String, onBack: () -> Unit, trailing: @Composable () -> Unit = {}) {
    Row(Modifier.fillMaxWidth().padding(start = 4.dp, end = 8.dp, top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        androidx.compose.material3.IconButton(onClick = onBack) { Icon(AppIcons.Back, "Back") }
        Text(title, Modifier.weight(1f), style = MaterialTheme.typography.headlineSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
        trailing()
    }
}
