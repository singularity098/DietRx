package io.github.singularity098.dietrx.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import io.github.singularity098.dietrx.core.ConditionInfo
import io.github.singularity098.dietrx.core.MealKind
import io.github.singularity098.dietrx.core.SymptomInfo
import io.github.singularity098.dietrx.core.conditionCatalog
import io.github.singularity098.dietrx.core.conditionGroups
import io.github.singularity098.dietrx.core.symptomCatalog
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import kotlin.math.roundToInt

private val zone: ZoneId get() = ZoneId.systemDefault()

fun localDate(ms: Long): LocalDate = Instant.ofEpochMilli(ms).atZone(zone).toLocalDate()

/** Weeks start on Sunday. */
val WeekStart: java.time.DayOfWeek = java.time.DayOfWeek.SUNDAY

fun dayStartMs(d: LocalDate): Long = d.atStartOfDay(zone).toInstant().toEpochMilli()

fun dateLabel(ms: Long): String = DateTimeFormatter.ofPattern("EEE, MMM d").format(Instant.ofEpochMilli(ms).atZone(zone))

fun dateYearLabel(ms: Long): String = DateTimeFormatter.ofPattern("EEE, MMM d, yyyy").format(Instant.ofEpochMilli(ms).atZone(zone))

fun timeLabel(ms: Long): String = DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT).format(Instant.ofEpochMilli(ms).atZone(zone))

/** "Today", "Yesterday" or "Thu, Nov 26". */
fun dayLabel(ms: Long): String {
    val d = localDate(ms)
    val today = LocalDate.now()
    return when (d) {
        today -> "Today"
        today.minusDays(1) -> "Yesterday"
        else -> if (d.year == today.year) dateLabel(ms) else dateYearLabel(ms)
    }
}

/** "Today, 12:30". */
fun whenLabel(ms: Long): String = "${dayLabel(ms)}, ${timeLabel(ms)}"

/** "3 h before", "40 min before". */
fun hoursBefore(h: Double): String = when {
    h < 1.0 -> "${(h * 60).roundToInt().coerceAtLeast(1)} min before"
    h < 10 -> "${"%.1f".format(h).removeSuffix(".0")} h before"
    else -> "${h.roundToInt()} h before"
}

// ------------------------------------------------------------------ scores

private val Green = Color(0xFF5FD39A)
private val Yellow = Color(0xFFD8E06B)
private val Amber = Color(0xFFF2C14E)
private val Orange = Color(0xFFFF9A4D)
private val Red = Color(0xFFFF5468)

/** 1 (fine) is green, through amber, to 10 (best avoided) red. */
fun scoreColor(score: Int): Color = when {
    score <= 2 -> Green
    score == 3 -> lerp(Green, Yellow, 0.6f)
    score == 4 -> Amber
    score <= 6 -> lerp(Amber, Orange, (score - 4) / 2f)
    score <= 8 -> lerp(Orange, Red, (score - 6) / 2f)
    else -> Red
}

fun scoreWord(score: Int): String = when {
    score <= 3 -> "Fine for you"
    score <= 6 -> "Go carefully"
    else -> "Best avoided"
}

/** A symptom's severity: 0 none, mild, moderate, severe. */
fun severityColor(sev: Int): Color = when {
    sev <= 0 -> Color(0xFF8A94A8)
    sev <= 3 -> Yellow
    sev <= 6 -> Orange
    else -> Red
}

fun severityWord(sev: Int): String = when {
    sev <= 0 -> "None"
    sev <= 3 -> "Mild"
    sev <= 6 -> "Moderate"
    else -> "Severe"
}

// ------------------------------------------------------------------ meals

val MealKinds = listOf(MealKind.BREAKFAST, MealKind.LUNCH, MealKind.DINNER, MealKind.SNACK, MealKind.DRINK)

fun kindLabel(k: MealKind): String = when (k) {
    MealKind.BREAKFAST -> "Breakfast"
    MealKind.LUNCH -> "Lunch"
    MealKind.DINNER -> "Dinner"
    MealKind.SNACK -> "Snack"
    MealKind.DRINK -> "Drink"
}

/** The likely meal for a time of day. */
fun kindFor(ms: Long): MealKind {
    val h = Instant.ofEpochMilli(ms).atZone(zone).hour
    return when (h) {
        in 5..10 -> MealKind.BREAKFAST
        in 11..14 -> MealKind.LUNCH
        in 17..21 -> MealKind.DINNER
        else -> MealKind.SNACK
    }
}

// ------------------------------------------------------------------ catalogs

/** The engine's lists of conditions and symptoms (fixed while the app runs). */
object Catalog {
    val conditions: List<ConditionInfo> by lazy { conditionCatalog() }
    val groups: List<String> by lazy { conditionGroups() }
    val symptoms: List<SymptomInfo> by lazy { symptomCatalog() }

    fun condition(id: String): ConditionInfo? = conditions.firstOrNull { it.id == id }
    fun symptomName(id: String): String = symptoms.firstOrNull { it.id == id }?.name ?: id
}

/** "38 g", "1,450 mg", "0.4 g". */
fun amount(v: Double, unit: String): String = when {
    v >= 1000 -> "%,.0f %s".format(v, unit)
    v >= 10 -> "%.0f %s".format(v, unit)
    v >= 1 -> "%.1f %s".format(v, unit).replace(".0 ", " ")
    v > 0 -> "%.1f %s".format(v, unit)
    else -> "0 $unit"
}
