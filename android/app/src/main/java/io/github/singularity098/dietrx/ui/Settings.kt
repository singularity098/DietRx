package io.github.singularity098.dietrx.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.BuildConfig
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.ChosenCondition
import io.github.singularity098.dietrx.core.Counts
import io.github.singularity098.dietrx.core.Strictness
import io.github.singularity098.dietrx.core.foodCount

private enum class SettingsPage { Main, Conditions, Meds }

@Composable
fun SettingsScreen(store: Store, host: Host) {
    var page by rememberSaveable { mutableStateOf(SettingsPage.Main) }
    val want by store.wantConditions.collectAsStateWithLifecycle()
    androidx.compose.runtime.LaunchedEffect(want) {
        if (want) {
            page = SettingsPage.Conditions
            store.wantConditions.value = false
        }
    }
    when (page) {
        SettingsPage.Conditions -> ConditionsPage(store, onClose = { page = SettingsPage.Main })
        SettingsPage.Meds -> MyMedsPage(store, onClose = { page = SettingsPage.Main })
        SettingsPage.Main -> MainSettings(store, host) { page = it }
    }
}

@Composable
private fun NavRow(icon: ImageVector, title: String, detail: String? = null, onClick: () -> Unit) {
    ListItem(
        modifier = Modifier.clickable(onClick = onClick),
        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
        leadingContent = { PaintedIcon(icon) },
        headlineContent = { Text(title) },
        supportingContent = detail?.let { { Text(it) } },
        trailingContent = { Icon(AppIcons.ChevronRight, null) },
    )
}

@Composable
private fun MainSettings(store: Store, host: Host, open: (SettingsPage) -> Unit) {
    val s by store.settings.collectAsStateWithLifecycle()
    val version by store.version.collectAsStateWithLifecycle()
    val counts by produceState<Counts?>(null, version) { value = store.ask { counts() } }
    var importing by remember { mutableStateOf(false) }
    var about by remember { mutableStateOf(false) }

    LazyColumn(Modifier.fillMaxSize().statusBarsPadding(), contentPadding = PaddingValues(bottom = 32.dp)) {
        item { Text("Settings", Modifier.padding(start = 16.dp, top = 16.dp), style = MaterialTheme.typography.headlineMedium) }

        item { SectionTitle("You") }
        item {
            val names = s.conditions.mapNotNull { Catalog.condition(it.id)?.name }
            NavRow(
                AppIcons.Heart,
                "Conditions & diets",
                if (names.isEmpty()) "None chosen yet: choose what to score meals for" else names.joinToString(", "),
            ) { open(SettingsPage.Conditions) }
        }
        item {
            NavRow(
                AppIcons.Pill,
                "Your medications",
                if (s.myMeds.isEmpty()) "The medications and supplements you take routinely" else s.myMeds.joinToString(", ") { it.name },
            ) { open(SettingsPage.Meds) }
        }

        item { SectionTitle("Scanning") }
        item {
            SwitchRow(
                "Look up barcodes online",
                "Ask Open Food Facts (a free, open food database) for a scanned product's ingredients. Only the barcode is sent; products found are kept on the phone.",
                s.onlineLookup,
            ) { on -> store.updateSettings { it.copy(onlineLookup = on) } }
        }

        item { SectionTitle("Look") }
        item { ThemePicker(s.theme) { name -> store.updateSettings { it.copy(theme = name) } } }
        item {
            Column(Modifier.padding(horizontal = 16.dp, vertical = 8.dp)) {
                Text("Contrast", style = MaterialTheme.typography.bodyLarge)
                Text("Brighter text and plainer edges, whatever the theme", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Row(Modifier.padding(top = 6.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ContrastNames.forEach { (c, label) ->
                        FilterChip(s.contrast == c, { store.updateSettings { it.copy(contrast = c) } }, { Text(label) })
                    }
                }
            }
        }

        item { SectionTitle("Your data") }
        item {
            Hint(
                "Everything stays on this phone. ${counts?.let { "${it.meals} meals, ${it.symptoms} symptom entries, ${it.meds} medication doses, ${it.readings} readings and ${it.products} scanned products. " } ?: ""}" +
                    "Export it all to a folder to keep a backup or move to a new phone.",
            )
        }
        item {
            NavRow(
                AppIcons.Export,
                "Export folder",
                if (s.exportUri.isEmpty()) "Not chosen" else android.net.Uri.parse(s.exportUri).lastPathSegment?.substringAfter(':')?.ifBlank { null } ?: "Chosen",
            ) { host.pickExportFolder() }
        }
        item { NavRow(AppIcons.Export, "Export now", "Everything, as one file (.json.gz)") { store.exportNow() } }
        item {
            SwitchRow("Export after every change", "Each change saves a fresh automatic export", s.autoExport) { on ->
                store.updateSettings { it.copy(autoExport = on) }
            }
        }
        item {
            SwitchRow("Export once a day", "Even when DietRx isn't opened; a day missed while the phone was off is caught up", s.dailyExport) { on ->
                store.setDailyExport(on)
            }
        }
        item {
            val keep = s.autoExportKeep.toInt().coerceAtLeast(1)
            StepRow(
                "Backups to keep",
                "$keep",
                "The newest $keep after-change and $keep daily exports are kept; older ones are deleted. Exports made by hand are never deleted.",
            ) { step ->
                store.updateSettings { it.copy(autoExportKeep = (keep + step).coerceIn(1, 99).toUInt()) }
            }
        }
        item { NavRow(AppIcons.Import, "Import", "Add an export's meals and symptoms, or replace everything with it") { importing = true } }

        item { SectionTitle("Updates") }
        item { UpdateSettings() }

        item { NavRow(AppIcons.Info, "About DietRx") { about = true } }
    }

    if (importing) {
        AlertDialog(
            onDismissRequest = { importing = false },
            title = { Text("Import") },
            text = { Text("Add the export's meals, symptoms and products to what's here, or replace everything here with the export?") },
            confirmButton = { TextButton(onClick = { importing = false; host.pickImport(false) }) { Text("Add") } },
            dismissButton = { TextButton(onClick = { importing = false; host.pickImport(true) }) { Text("Replace everything") } },
        )
    }
    if (about) AboutDialog(host, onDismiss = { about = false })
}

@Composable
private fun AboutDialog(host: Host, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Wordmark() },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(BuildConfig.VERSION_LINE, style = MaterialTheme.typography.bodyMedium)
                Text(
                    "DietRx gives general information from published dietary guidance, not medical advice. Food amounts are typical values; your own tolerance may differ. Talk to your doctor or a dietitian before changing your diet, and never rely on it for a severe allergy.",
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    "Scores come from a knowledge base of ${foodCount()} foods, dishes and label ingredients, built from USDA FoodData Central, Monash University's FODMAP research, the SIGHI histamine list, published tyramine, purine and oxalate tables and the clinical guidance for each condition.",
                    style = MaterialTheme.typography.bodySmall,
                )
                Text(
                    "Barcode lookups: Open Food Facts (openfoodfacts.org), under the Open Database Licence. Barcodes and labels are read on the phone with Google ML Kit.",
                    style = MaterialTheme.typography.bodySmall,
                )
                Text("Free software by", Modifier.padding(top = 8.dp), style = MaterialTheme.typography.bodySmall)
                LunarMagmaLogo(Modifier.width(210.dp))
                Text("DietRx is under the MIT licence. Jost typeface: SIL Open Font Licence.", Modifier.padding(top = 8.dp), style = MaterialTheme.typography.bodySmall)
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text("Close") } },
        dismissButton = { TextButton(onClick = { host.openLink("https://world.openfoodfacts.org") }) { Text("Open Food Facts") } },
    )
}

/** Choosing the conditions and diets, grouped, each with how strict to be. */
@Composable
fun ConditionsPage(store: Store, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val s by store.settings.collectAsStateWithLifecycle()
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PageHeader("Conditions & diets", onBack = onClose)
        LazyColumn(contentPadding = PaddingValues(bottom = 32.dp)) {
            item {
                Hint("Every meal gets a 1–10 score for each one you choose (1: no concern; 10: very likely to cause trouble). Strictness changes how little it takes: Relaxed for a mild sensitivity, Strict for a severe one.")
            }
            Catalog.groups.forEach { group ->
                item(key = "g$group") { SectionTitle(group) }
                Catalog.conditions.filter { it.group == group }.forEach { c ->
                    item(key = c.id) { ConditionRow(store, c.id, c.name, c.about, s.conditions.firstOrNull { it.id == c.id }) }
                }
            }
        }
    }
}

@Composable
private fun ConditionRow(store: Store, id: String, name: String, about: String, chosen: ChosenCondition?) {
    var open by remember { mutableStateOf(false) }
    fun set(on: Boolean) = store.updateSettings { st ->
        st.copy(conditions = if (on) st.conditions.filter { it.id != id } + ChosenCondition(id, Strictness.STANDARD) else st.conditions.filter { it.id != id })
    }
    Column(Modifier.fillMaxWidth().animateContentSize().clickable { set(chosen == null) }.padding(horizontal = 8.dp, vertical = 2.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Checkbox(checked = chosen != null, onCheckedChange = { set(it) })
            Text(name, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
            androidx.compose.material3.IconButton(onClick = { open = !open }) {
                Icon(if (open) AppIcons.ChevronUp else AppIcons.Info, if (open) "Less" else "About $name", tint = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        if (open) {
            Text(about, Modifier.padding(start = 48.dp, end = 16.dp, bottom = 8.dp), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        if (chosen != null) {
            Row(Modifier.padding(start = 48.dp, bottom = 6.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                listOf(Strictness.RELAXED to "Relaxed", Strictness.STANDARD to "Standard", Strictness.STRICT to "Strict").forEach { (st, label) ->
                    FilterChip(chosen.strictness == st, {
                        store.updateSettings { s -> s.copy(conditions = s.conditions.map { if (it.id == id) it.copy(strictness = st) else it }) }
                    }, { Text(label) })
                }
            }
        }
    }
}
