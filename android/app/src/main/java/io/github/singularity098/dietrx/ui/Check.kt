package io.github.singularity098.dietrx.ui

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.LabelInput
import io.github.singularity098.dietrx.core.MealAnalysis
import io.github.singularity098.dietrx.core.MealInput
import io.github.singularity098.dietrx.core.RecentMeal
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * Check a food before (or after) eating it: type it, scan its barcode or
 * photograph its label, see the score for each condition, and log it.
 */
@Composable
fun CheckScreen(store: Store, host: Host) {
    val menuOpen by store.menuOpen.collectAsStateWithLifecycle()
    if (menuOpen) {
        MenuScreen(store, host)
        return
    }
    val text by store.draftText.collectAsStateWithLifecycle()
    val label by store.draftLabel.collectAsStateWithLifecycle()
    val fromPhoto by store.draftFromPhoto.collectAsStateWithLifecycle()
    val settings by store.settings.collectAsStateWithLifecycle()
    val version by store.version.collectAsStateWithLifecycle()
    var typeBarcode by remember { mutableStateOf(false) }
    var typeIngredients by remember { mutableStateOf(false) }
    var logging by remember { mutableStateOf(false) }

    // Analysed as it's typed, a moment after the typing stops.
    val analysis by produceState<MealAnalysis?>(null, text, label, settings.conditions) {
        if (label == null && text.isBlank()) {
            value = null
            return@produceState
        }
        if (label == null) delay(250)
        val l = label
        value = store.ask { if (l != null) analyzeLabel(l) else analyzeText(text) }
    }
    val recent by produceState(emptyList<RecentMeal>(), version) { value = store.ask { recentMeals(8u) } ?: emptyList() }

    Column(
        Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .imePadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text("Check a food", Modifier.padding(top = 16.dp), style = MaterialTheme.typography.headlineMedium)
        if (label == null) {
            OutlinedTextField(
                value = text,
                onValueChange = { store.draftText.value = it },
                modifier = Modifier.fillMaxWidth(),
                placeholder = { Text("What are you eating? \"2 slices of toast with butter and a coffee\"") },
                minLines = 2,
                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
                trailingIcon = if (text.isNotEmpty()) {
                    { IconButton(onClick = { store.draftText.value = "" }) { Icon(AppIcons.Close, "Clear") } }
                } else null,
            )
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                StackedAction(AppIcons.Barcode, "Barcode", Modifier.weight(1f)) { store.scanning.value = true }
                StackedAction(AppIcons.Camera, "Label", Modifier.weight(1f)) { host.takePhoto(PhotoFor.Label) }
                StackedAction(AppIcons.Menu, "Menu", Modifier.weight(1f)) { store.menuOpen.value = true }
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlineAction(AppIcons.Edit, "Type barcode", Modifier.weight(1f)) { typeBarcode = true }
                OutlineAction(AppIcons.List, "Ingredients", Modifier.weight(1f)) { typeIngredients = true }
            }
            if (text.isBlank() && recent.isNotEmpty()) {
                SectionTitle("Again?", Modifier.padding(start = 0.dp))
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    recent.forEach { r ->
                        AssistChip(
                            onClick = { store.checkAgain(r.text, r.label) },
                            label = { Text(r.name.ifBlank { r.text }, maxLines = 1) },
                            leadingIcon = { ScoreMini(r.overall.toInt()) },
                        )
                    }
                }
            }
            if (text.isBlank()) {
                Hint(
                    "Type it the way you'd say it: amounts are optional (\"a small amount of garlic\", \"2 eggs\", \"a large latte\"). " +
                        "Scanning a barcode looks the product up on Open Food Facts; photographing the label reads its ingredients and nutrition panel on the phone. " +
                        "At a restaurant, Menu reads every page of the menu and sorts its dishes from least to most concern.",
                    Modifier.padding(horizontal = 0.dp),
                )
            }
        } else {
            LabelCard(store, host, label!!, fromPhoto)
        }

        analysis?.let { a ->
            AnalysisView(a, noConditions = settings.conditions.isEmpty(), onChooseConditions = { store.chooseConditions() })
            // A label is worth logging even with only its nutrition panel read.
            if (a.items.isNotEmpty() || label != null) {
                Row(Modifier.fillMaxWidth().padding(vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = { logging = true }, modifier = Modifier.weight(1f)) {
                        Icon(AppIcons.Plus, null, Modifier.size(18.dp))
                        Spacer(Modifier.size(6.dp))
                        Text("Log it")
                    }
                    TextButton(onClick = {
                        store.draftText.value = ""
                        store.draftLabel.value = null
                    }) { Text("Clear") }
                }
            }
        }
        Spacer(Modifier.height(32.dp))
    }

    if (typeBarcode) BarcodeDialog(onDismiss = { typeBarcode = false }, onLookUp = { store.lookUpBarcode(it); typeBarcode = false })
    if (typeIngredients) IngredientsDialog(onDismiss = { typeIngredients = false }) { name, ingredients ->
        store.draftText.value = ""
        store.draftLabel.value = LabelInput(name.ifBlank { "Packaged food" }, "", "", ingredients, io.github.singularity098.dietrx.core.NutritionFacts(null, null, null, null, null, null, null, null, null, null), null, 1.0, emptyList())
        store.draftFromPhoto.value = false
        typeIngredients = false
    }
    if (logging) {
        val a = analysis
        LogMealDialog(
            title = a?.title ?: "",
            onDismiss = { logging = false },
            onSave = { at, kind, name, notes ->
                store.logMeal(MealInput(at, kind, name, if (label == null) text else "", label, notes)) { id ->
                    store.say("Logged")
                    store.draftText.value = ""
                    store.draftLabel.value = null
                    store.showTab.tryEmit(Tab.Today)
                }
                logging = false
            },
        )
    }
}

@Composable
private fun ScoreMini(score: Int) {
    Text("$score", style = MaterialTheme.typography.labelLarge, color = scoreColor(score))
}

/** A packaged food: its name, servings, and its ingredients (editable when they came from a photo). */
@Composable
private fun LabelCard(store: Store, host: Host, label: LabelInput, fromPhoto: Boolean) {
    // Another product starts unopened.
    var editing by rememberSaveable(label.barcode, label.productName) { mutableStateOf(false) }
    Panel(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                PaintedIcon(if (label.barcode.isNotEmpty()) AppIcons.Barcode else AppIcons.List, Modifier.size(24.dp))
                Column(Modifier.padding(start = 12.dp).weight(1f)) {
                    Text(label.productName, style = MaterialTheme.typography.titleMedium)
                    val sub = listOfNotNull(
                        label.brand.takeIf { it.isNotBlank() },
                        label.barcode.takeIf { it.isNotBlank() },
                        label.servingG?.let { "serving ${decimals(it, 0)} g" },
                    ).joinToString(" · ")
                    if (sub.isNotEmpty()) Text(sub, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                IconButton(onClick = { store.draftLabel.value = null }) { Icon(AppIcons.Close, "Clear") }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Servings", Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
                Stepper(
                    decimals(label.servings, 1).removeSuffix(".0"),
                    { d -> store.draftLabel.value = label.copy(servings = (label.servings + d * 0.5).coerceIn(0.5, 20.0)) },
                    "Servings",
                )
            }
            if (label.ingredientsText.isBlank() && !editing) {
                Text("No ingredient list yet.", style = MaterialTheme.typography.bodyMedium, color = scoreColor(5))
                TextButton(onClick = { editing = true }, contentPadding = PaddingValues(0.dp)) { Text("Type the ingredients") }
            } else if (editing || fromPhoto) {
                OutlinedTextField(
                    value = label.ingredientsText,
                    onValueChange = {
                        editing = true // still there with everything deleted, to type it again
                        store.draftLabel.value = label.copy(ingredientsText = it)
                    },
                    modifier = Modifier.fillMaxWidth(),
                    label = { Text("Ingredients") },
                    supportingText = if (fromPhoto) {
                        { Text("Read from the photo: fix anything the camera got wrong.") }
                    } else null,
                    minLines = 3,
                )
            } else {
                Text(
                    "Ingredients: " + label.ingredientsText,
                    Modifier.padding(top = 2.dp),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 6,
                )
                TextButton(onClick = { editing = true }, contentPadding = PaddingValues(0.dp)) { Text("Edit ingredients") }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlineAction(AppIcons.Camera, if (label.ingredientsText.isBlank()) "Photograph ingredients" else "Add a photo") {
                    host.takePhoto(PhotoFor.AddToLabel)
                }
            }
        }
    }
}

@Composable
internal fun BarcodeDialog(onDismiss: () -> Unit, onLookUp: (String) -> Unit) {
    var code by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Type the barcode") },
        text = {
            OutlinedTextField(
                value = code,
                onValueChange = { v -> code = v.filter(Char::isDigit).take(14) },
                label = { Text("The number under the bars") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            )
        },
        confirmButton = { TextButton(onClick = { onLookUp(code) }, enabled = code.length >= 6) { Text("Look up") } },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}

@Composable
private fun IngredientsDialog(onDismiss: () -> Unit, onDone: (String, String) -> Unit) {
    var name by remember { mutableStateOf("") }
    var list by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Ingredient list") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(name, { name = it }, label = { Text("Product (optional)") }, singleLine = true)
                OutlinedTextField(
                    list,
                    { list = it },
                    label = { Text("Ingredients, as on the label") },
                    placeholder = { Text("Water, tomato paste, sugar, salt, yeast extract…") },
                    minLines = 4,
                )
            }
        },
        confirmButton = { TextButton(onClick = { onDone(name.trim(), list.trim()) }, enabled = list.isNotBlank()) { Text("Check") } },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}

/** When it was eaten, which meal, a name and notes. */
@Composable
fun LogMealDialog(
    title: String,
    onDismiss: () -> Unit,
    onSave: (Long, io.github.singularity098.dietrx.core.MealKind, String, String) -> Unit,
    initialAt: Long = System.currentTimeMillis(),
    initialKind: io.github.singularity098.dietrx.core.MealKind? = null,
    initialName: String = "",
    initialNotes: String = "",
    confirm: String = "Log it",
) {
    var at by remember { mutableLongStateOf(initialAt) }
    var kind by remember { mutableStateOf(initialKind ?: kindFor(initialAt)) }
    var kindTouched by remember { mutableStateOf(initialKind != null) }
    var name by remember { mutableStateOf(initialName) }
    var notes by remember { mutableStateOf(initialNotes) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title.ifBlank { "Log it" }, maxLines = 2) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                WhenPicker(at, { at = it; if (!kindTouched) kind = kindFor(it) })
                KindPicker(kind) { kind = it; kindTouched = true }
                OutlinedTextField(name, { name = it }, label = { Text("Name (optional)") }, placeholder = { Text(title) }, singleLine = true, modifier = Modifier.fillMaxWidth())
                OutlinedTextField(notes, { notes = it }, label = { Text("Notes (optional)") }, modifier = Modifier.fillMaxWidth())
            }
        },
        confirmButton = { TextButton(onClick = { onSave(at, kind, name.trim(), notes.trim()) }) { Text(confirm) } },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}
