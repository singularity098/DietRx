package io.github.singularity098.dietrx.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.SymptomInput
import kotlin.math.roundToInt

/** How you feel: one or more symptoms, each 0–10, at a time. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SymptomDialog(store: Store, onDismiss: () -> Unit) {
    var at by remember { mutableLongStateOf(System.currentTimeMillis()) }
    val picked = remember { mutableStateMapOf<String, Int>() }
    var notes by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("How do you feel?") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text(
                    "Pick what you're feeling and how bad it is. Logging a 0 (\"none\") now and then helps too: it shows what you're fine after.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Catalog.symptoms.forEach { s ->
                        FilterChip(
                            selected = s.id in picked,
                            onClick = { if (s.id in picked) picked.remove(s.id) else picked[s.id] = 5 },
                            label = { Text(s.name) },
                        )
                    }
                }
                picked.toSortedMap().forEach { (id, sev) ->
                    SeverityRow(Catalog.symptomName(id), sev) { picked[id] = it }
                }
                WhenPicker(at, { at = it })
                OutlinedTextField(notes, { notes = it }, label = { Text("Notes (optional)") }, modifier = Modifier.fillMaxWidth())
            }
        },
        confirmButton = {
            TextButton(
                onClick = {
                    store.logSymptoms(picked.map { (id, sev) -> SymptomInput(at, id, sev.toUByte(), notes.trim()) })
                    onDismiss()
                },
                enabled = picked.isNotEmpty(),
            ) { Text("Log") }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text("Cancel") } },
    )
}

@Composable
fun SeverityRow(name: String, sev: Int, onChange: (Int) -> Unit) {
    Column(Modifier.fillMaxWidth()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(name, Modifier.weight(1f), style = MaterialTheme.typography.bodyLarge)
            Text("$sev · ${severityWord(sev)}", style = MaterialTheme.typography.labelLarge, color = severityColor(sev))
        }
        Slider(
            value = sev.toFloat(),
            onValueChange = { onChange(it.roundToInt()) },
            valueRange = 0f..10f,
            steps = 9,
            colors = SliderDefaults.colors(thumbColor = severityColor(sev), activeTrackColor = severityColor(sev)),
        )
    }
}
