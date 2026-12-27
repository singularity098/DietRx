package io.github.singularity098.dietrx.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import io.github.singularity098.dietrx.core.ConditionInfo
import io.github.singularity098.dietrx.core.Level
import io.github.singularity098.dietrx.core.MealKind
import io.github.singularity098.dietrx.core.MedInfo
import io.github.singularity098.dietrx.core.Motility
import io.github.singularity098.dietrx.core.SymptomInfo
import io.github.singularity098.dietrx.core.conditionCatalog
import io.github.singularity098.dietrx.core.conditionGroups
import io.github.singularity098.dietrx.core.medCatalog
import io.github.singularity098.dietrx.core.symptomCatalog
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.Locale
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
    h < 10 -> "${decimals(h, 1).removeSuffix(".0")} h before"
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

/** A reading's level: fine green, caution amber, avoid red. */
fun levelColor(level: Level): Color = when (level) {
    Level.FINE -> Green
    Level.CAUTION -> Orange
    Level.AVOID -> Red
}

/** Speeds the gut (a warm colour) or slows it (a cool one). */
fun motilityColor(m: Motility): Color = when (m) {
    Motility.SPEEDS -> Color(0xFFFFA45C)
    Motility.SLOWS -> Color(0xFF7FB2FF)
}

fun motilityWord(m: Motility): String = when (m) {
    Motility.SPEEDS -> "speeds up"
    Motility.SLOWS -> "slows down"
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

    /** Medications and supplements to pick from, by group. */
    val meds: List<MedInfo> by lazy { medCatalog() }

    /** The list's entries matching what's typed (name or brand), best first. */
    fun searchMeds(query: String, limit: Int = 30): List<MedInfo> {
        val q = query.trim().lowercase()
        if (q.isEmpty()) return emptyList()
        fun rank(m: MedInfo): Int {
            val names = listOf(m.name) + m.aliases
            return when {
                names.any { it.lowercase() == q } -> 0
                m.name.lowercase().startsWith(q) -> 1
                names.any { it.lowercase().startsWith(q) } -> 2
                names.any { n -> n.lowercase().split(' ', '-', '/').any { it.startsWith(q) } } -> 3
                names.any { it.lowercase().contains(q) } -> 4
                else -> 99
            }
        }
        return meds.map { it to rank(it) }.filter { it.second < 99 }.sortedWith(compareBy({ it.second }, { it.first.name })).take(limit).map { it.first }
    }

    /** The brand names a typed name matched, to show beside it: "Zoloft". */
    fun matchedAlias(m: MedInfo, query: String): String? {
        val q = query.trim().lowercase()
        if (q.isEmpty() || m.name.lowercase().startsWith(q)) return null
        return m.aliases.firstOrNull { a -> a.lowercase().startsWith(q) || a.lowercase().split(' ', '-').any { it.startsWith(q) } }
    }
}

/** A number with a point, as the engine writes them, whatever the phone's language. */
fun decimals(v: Double, places: Int): String = String.format(Locale.US, "%.${places}f", v)

/** "38 g", "1,450 mg", "0.4 g". */
fun amount(v: Double, unit: String): String = when {
    v >= 1000 -> String.format(Locale.US, "%,.0f %s", v, unit)
    v >= 10 -> "${decimals(v, 0)} $unit"
    v >= 0.05 -> "${decimals(v, 1).removeSuffix(".0")} $unit"
    v > 0 -> "<0.1 $unit"
    else -> "0 $unit"
}
