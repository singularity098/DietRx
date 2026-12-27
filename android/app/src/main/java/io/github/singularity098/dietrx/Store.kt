package io.github.singularity098.dietrx

import android.content.Context
import android.net.Uri
import android.util.Log
import io.github.singularity098.dietrx.core.DietException
import io.github.singularity098.dietrx.core.Engine
import io.github.singularity098.dietrx.core.LabelInput
import io.github.singularity098.dietrx.core.MealInput
import io.github.singularity098.dietrx.core.MedInput
import io.github.singularity098.dietrx.core.Product
import io.github.singularity098.dietrx.core.ReadingInput
import io.github.singularity098.dietrx.core.Settings
import io.github.singularity098.dietrx.core.SymptomInput
import io.github.singularity098.dietrx.core.barcodeSpellings
import io.github.singularity098.dietrx.core.exportFileName
import io.github.singularity098.dietrx.core.labelFromProduct
import io.github.singularity098.dietrx.core.parseLabelText
import io.github.singularity098.dietrx.core.parseOffProduct
import io.github.singularity098.dietrx.ui.Tab
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.flow.updateAndGet
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import java.util.TimeZone
import java.util.concurrent.Executors

/**
 * Things to do once, in order (a message to show, a meal to open). They wait for the
 * screen to be there: text shared to DietRx arrives before its first frame.
 */
class Events<T> {
    private val waiting = Channel<T>(Channel.BUFFERED)

    fun tryEmit(value: T) {
        waiting.trySend(value)
    }

    suspend fun collect(each: suspend (T) -> Unit) = waiting.receiveAsFlow().collect { each(it) }
}

/** What went wrong, in words to show (UniFFI's own message for these is "msg=…"). */
fun explain(t: Throwable): String = when (t) {
    is DietException.Io -> "The phone's storage gave an error (${t.msg})"
    is DietException.BadData -> t.msg
    is DietException.NotFound -> t.msg
    else -> t.message ?: "Something went wrong"
}

/** A barcode with no product to show for it, and why. */
data class NoProduct(val barcode: String, val why: Why) {
    enum class Why { Unknown, Unreachable, LookupsOff }
}

/**
 * The app's state, as the Rust engine last told it, for Compose to show;
 * and the way to the engine. One per process (see [DietRxApplication]).
 *
 * The engine keeps everything in memory and writes each change to disk at
 * once. Changes run in order on a thread of their own; reads that are quick
 * (analysing what's being typed) run where they're asked for.
 */
class Store(private val context: Context) {
    /** The saved data couldn't be read, so this is a new diary: say so. */
    val startedAfresh = MutableStateFlow(false)

    val engine: Engine = openEngine()

    private val io = Executors.newSingleThreadExecutor { r -> Thread(r, "engine-io") }
    private val ioDispatcher = io.asCoroutineDispatcher()
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)

    private val _settings = MutableStateFlow(engine.settings())
    val settings: StateFlow<Settings> = _settings
    /** Goes up with every change to meals and symptoms, for lists to read them again. */
    private val _version = MutableStateFlow(0)
    val version: StateFlow<Int> = _version

    /** Short messages for the snackbar. */
    val messages = Events<String>()
    /** A tab to show. */
    val showTab = Events<Tab>()
    /** A meal or symptom to open in the Journal. */
    val showMeal = Events<String>()
    val showSymptom = Events<String>()
    /** A medication dose or a reading to open in the Journal. */
    val showMed = Events<String>()
    val showReading = Events<String>()

    /** What the Check tab is looking at: typed text, or a packaged food's label. */
    val draftText = MutableStateFlow("")
    val draftLabel = MutableStateFlow<LabelInput?>(null)
    /** The label came from a photo, so its text may need correcting. */
    val draftFromPhoto = MutableStateFlow(false)
    /** Something slow under way ("Reading the label…"), or null. */
    val busy = MutableStateFlow<String?>(null)
    /** The live barcode scanner is open. */
    val scanning = MutableStateFlow(false)
    /** Open Settings on the conditions page (from the welcome, or a prompt elsewhere). */
    val wantConditions = MutableStateFlow(false)
    /** A barcode that couldn't be looked up: offer to photograph the label instead. */
    val notFound = MutableStateFlow<NoProduct?>(null)
    /** The menu scanner is open on the Check tab. */
    val menuOpen = MutableStateFlow(false)
    /** The text of each menu page photographed so far, in order. */
    val menuPages = MutableStateFlow<List<String>>(emptyList())

    private fun openEngine(): Engine {
        val dir = context.filesDir.absolutePath
        return try {
            Engine(dir)
        } catch (e: DietException.BadData) {
            // The engine has set the unreadable file aside; start afresh. Any other
            // failure is let through: the data may be fine, and mustn't be written over.
            Log.e("dietrx", "data unreadable", e)
            startedAfresh.value = true
            Engine(dir)
        }
    }

    fun say(text: String) {
        messages.tryEmit(text)
    }

    /** Makes a change on the engine thread, then shows it (and exports it, with exports after every change on). */
    fun act(f: Engine.() -> Unit) {
        io.execute {
            try {
                engine.f()
                autoExport()
            } catch (t: Throwable) {
                Log.e("dietrx", "engine call failed", t)
                say(explain(t))
            }
            refresh()
        }
    }

    suspend fun <T> ask(f: Engine.() -> T): T? = withContext(ioDispatcher) {
        try {
            engine.f()
        } catch (t: Throwable) {
            Log.e("dietrx", "engine call failed", t)
            say(explain(t))
            null
        }
    }

    fun updateSettings(f: (Settings) -> Settings) {
        val next = _settings.updateAndGet(f)
        io.execute {
            try {
                engine.setSettings(next)
            } catch (t: Throwable) {
                Log.e("dietrx", "settings not saved", t)
                say(explain(t))
                _settings.value = engine.settings()
            }
            refresh()
        }
    }

    /**
     * For lists to read what they show again. Not the settings: this can run while the next
     * change to them is still waiting its turn, and would undo it.
     */
    fun refresh() = _version.update { it + 1 }

    // ------------------------------------------------------------ meals & symptoms

    fun logMeal(input: MealInput, then: (String) -> Unit = {}) {
        scope.launch {
            val id = ask { logMeal(input) } ?: return@launch
            refresh()
            then(id)
            autoExport()
        }
    }

    fun updateMeal(id: String, input: MealInput) = act { updateMeal(id, input) }
    fun deleteMeal(id: String) = act { deleteMeal(id) }

    fun logSymptoms(inputs: List<SymptomInput>) {
        scope.launch {
            ask { inputs.forEach { logSymptom(it) } } ?: return@launch
            refresh()
            say(if (inputs.size == 1) "Logged" else "Logged ${inputs.size} symptoms")
            autoExport()
        }
    }

    fun updateSymptom(id: String, input: SymptomInput) = act { updateSymptom(id, input) }
    fun deleteSymptom(id: String) = act { deleteSymptom(id) }

    // ------------------------------------------------------------ medications & readings

    fun logMeds(inputs: List<MedInput>) {
        if (inputs.isEmpty()) return
        scope.launch {
            ask { logMeds(inputs) } ?: return@launch
            refresh()
            say(if (inputs.size == 1) "Logged ${inputs[0].name}" else "Logged ${inputs.size} medications")
            autoExport()
        }
    }

    fun updateMed(id: String, input: MedInput) = act { updateMed(id, input) }
    fun deleteMed(id: String) = act { deleteMed(id) }

    fun logReading(input: ReadingInput, then: (String) -> Unit = {}) {
        scope.launch {
            val id = ask { logReading(input) } ?: return@launch
            refresh()
            then(id)
            autoExport()
        }
    }

    fun updateReading(id: String, input: ReadingInput) = act { updateReading(id, input) }
    fun deleteReading(id: String) = act { deleteReading(id) }

    /** Opens the Check tab on this meal, to look at it again or log it again. */
    fun checkAgain(text: String, label: LabelInput?) {
        menuOpen.value = false
        draftText.value = if (label == null) text else ""
        draftLabel.value = label
        draftFromPhoto.value = false
        showTab.tryEmit(Tab.Check)
    }

    fun chooseConditions() {
        wantConditions.value = true
        showTab.tryEmit(Tab.Settings)
    }

    // ------------------------------------------------------------ labels & barcodes

    /** A barcode typed in or read from a photo: the product, from the phone or Open Food Facts. */
    fun lookUpBarcode(code: String) {
        val barcode = code.filter(Char::isDigit)
        if (barcode.length < 6) {
            say("That doesn't look like a barcode")
            return
        }
        scope.launch {
            busy.value = "Looking up $barcode…"
            var why = NoProduct.Why.Unknown
            val product = withContext(Dispatchers.IO) {
                val saved = engine.product(barcode)
                // One saved without its ingredients may have them by now.
                if (saved != null && saved.ingredientsText.isNotBlank()) return@withContext saved
                if (!settings.value.onlineLookup) {
                    why = NoProduct.Why.LookupsOff
                    return@withContext saved
                }
                try {
                    fetchProduct(barcode) ?: saved
                } catch (t: Throwable) {
                    Log.w("dietrx", "lookup failed", t)
                    why = NoProduct.Why.Unreachable
                    saved
                }
            }
            busy.value = null
            if (product == null) {
                notFound.value = NoProduct(barcode, why)
                return@launch
            }
            if (product.ingredientsText.isBlank()) {
                say("Open Food Facts has no ingredient list for this one: photograph the label to add it")
            }
            menuOpen.value = false
            draftText.value = ""
            draftLabel.value = labelFromProduct(product, 1.0)
            draftFromPhoto.value = false
            showTab.tryEmit(Tab.Check)
        }
    }

    /** The product from Open Food Facts, or null when it isn't known there. Throws when it can't be reached. */
    private fun fetchProduct(barcode: String): Product? {
        val now = System.currentTimeMillis()
        for (b in barcodeSpellings(barcode)) {
            val json = FoodFacts.fetch(b) ?: continue
            val p = parseOffProduct(json, barcode, now) ?: continue
            try {
                engine.saveProduct(p)
            } catch (_: Throwable) {
            }
            return p
        }
        return null
    }

    fun barcodePhoto(uri: Uri) {
        scope.launch {
            busy.value = "Reading the barcode…"
            val code = try {
                Scanner.barcode(context, uri)
            } catch (t: Throwable) {
                Log.w("dietrx", "barcode failed", t)
                null
            }
            busy.value = null
            if (code == null) {
                say("No barcode found: try again closer, in good light, or type the number")
            } else {
                lookUpBarcode(code)
            }
        }
    }

    /** A photo of a label: its text read on the phone, then its ingredients and nutrition panel. */
    fun labelPhoto(uri: Uri, keepProduct: Boolean = true) {
        scope.launch {
            busy.value = "Reading the label…"
            val text = try {
                Scanner.text(context, uri)
            } catch (t: Throwable) {
                Log.w("dietrx", "ocr failed", t)
                ""
            }
            busy.value = null
            if (text.isBlank()) {
                say("No text found: try again with the label flat and in good light")
                return@launch
            }
            val parsed = parseLabelText(text)
            if (!parsed.foundIngredients && !parsed.foundNutrition) {
                say("Couldn't find an ingredient list or nutrition panel in that photo")
                return@launch
            }
            menuOpen.value = false
            // Adds to a product found by barcode (that had no ingredients, say), or starts afresh.
            val prev = draftLabel.value.takeIf { keepProduct }
            draftText.value = ""
            draftLabel.value = LabelInput(
                productName = prev?.productName?.takeIf { it.isNotBlank() } ?: "Scanned label",
                brand = prev?.brand ?: "",
                barcode = prev?.barcode ?: "",
                ingredientsText = parsed.ingredientsText.ifBlank { prev?.ingredientsText ?: "" },
                nutrition = if (parsed.foundNutrition) parsed.nutrition else prev?.nutrition ?: parsed.nutrition,
                servingG = parsed.servingG ?: prev?.servingG,
                servings = prev?.servings ?: 1.0,
                allergens = (prev?.allergens.orEmpty() + parsed.allergens).distinct(),
            )
            draftFromPhoto.value = true
            showTab.tryEmit(Tab.Check)
            if (!parsed.foundIngredients) say("Found the nutrition panel; add a photo of the ingredients too")
        }
    }

    // ------------------------------------------------------------ menus

    /** Photos of a menu's pages: each one's text read on the phone and added as a page. */
    fun menuPhotos(uris: List<Uri>) {
        if (uris.isEmpty()) return
        scope.launch {
            menuOpen.value = true
            showTab.tryEmit(Tab.Check)
            var empty = 0
            uris.forEachIndexed { i, uri ->
                busy.value = if (uris.size == 1) "Reading the menu…" else "Reading page ${i + 1} of ${uris.size}…"
                val text = try {
                    Scanner.menuText(context, uri)
                } catch (t: Throwable) {
                    Log.w("dietrx", "menu ocr failed", t)
                    ""
                }
                if (text.isBlank()) empty++ else menuPages.value = menuPages.value + text
            }
            busy.value = null
            if (empty > 0) {
                say(if (uris.size == 1) "No text found: try again with the page flat and in good light" else "No text found on $empty of the photos")
            }
        }
    }

    // ------------------------------------------------------------ import/export

    private fun offsetMin(now: Long) = TimeZone.getDefault().getOffset(now) / 60_000

    /** Everything to the export folder, by hand. */
    fun exportNow() {
        if (settings.value.exportUri.isEmpty()) {
            say("Choose an export folder first")
            return
        }
        scope.launch {
            val ok = exportTo("backup")
            say(if (ok) "Exported" else "The export failed: choose the folder again in Settings")
        }
    }

    /**
     * Writes an export named for [kind] ("backup", "auto" or "daily"). Automatic ones are then
     * pruned to the newest few of their kind; exports made by hand are never deleted.
     */
    private suspend fun exportTo(kind: String): Boolean {
        val uri = settings.value.exportUri
        if (uri.isEmpty()) return false
        return withContext(ioDispatcher) {
            try {
                val now = System.currentTimeMillis()
                val json = engine.exportJson(now)
                val name = exportFileName(kind, now, offsetMin(now)) + ".gz"
                // octet-stream, so the folder keeps the name as given (a gzip type can earn a second .gz).
                Exports.write(context, Uri.parse(uri), name, "application/octet-stream", Exports.gzip(json.toByteArray())).also {
                    if (it && kind != "backup") {
                        Exports.prune(context, Uri.parse(uri), "dietrx-$kind-", settings.value.autoExportKeep.toInt().coerceAtLeast(1))
                    }
                }
            } catch (t: Throwable) {
                Log.e("dietrx", "export failed", t)
                false
            }
        }
    }

    private fun autoExport() {
        if (!settings.value.autoExport || settings.value.exportUri.isEmpty()) return
        scope.launch {
            if (!exportTo("auto")) say("The export failed: choose the folder again in Settings")
        }
    }

    private val prefs = context.getSharedPreferences("exports", Context.MODE_PRIVATE)
    /** One daily export at a time: the app starting and the scheduled job can ask together. */
    private val daily = Mutex()

    private fun today(): String = java.time.LocalDate.now().toString()

    /**
     * The day's export, if daily exports are on and today's hasn't been made yet. Run by
     * [DailyExportWorker] and whenever the app starts, so a day the phone was off is caught up.
     * True when there was nothing to do or the export was written.
     */
    suspend fun dailyExportIfDue(): Boolean = daily.withLock {
        val s = settings.value
        if (!s.dailyExport || s.exportUri.isEmpty() || prefs.getString("daily", null) == today()) return true
        val ok = exportTo("daily")
        if (ok) prefs.edit().putString("daily", today()).apply()
        ok
    }

    /** Daily exports on or off: settings, the scheduled job, and today's export if due. */
    fun setDailyExport(on: Boolean) {
        updateSettings { it.copy(dailyExport = on) }
        DailyExportWorker.schedule(context, on)
        if (on) scope.launch { dailyExportIfDue() }
    }

    fun import(uri: Uri, replace: Boolean) {
        scope.launch {
            val r = withContext(ioDispatcher) {
                try {
                    engine.importJson(Exports.read(context, uri), replace).also { _settings.value = engine.settings() }
                } catch (t: Throwable) {
                    Log.e("dietrx", "import failed", t)
                    say("The import failed: ${explain(t)}")
                    null
                }
            }
            refresh()
            // Replacing everything brings the export's settings, daily exports among them.
            DailyExportWorker.schedule(context, settings.value.dailyExport)
            if (r != null) say("Imported ${r.meals} meals, ${r.symptoms} symptom entries, ${r.meds} medication doses and ${r.readings} readings")
        }
    }
}
