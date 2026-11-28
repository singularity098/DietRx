package io.github.singularity098.dietrx.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import io.github.singularity098.dietrx.Store

/** The first launch: what DietRx does, what it isn't, and where to start. */
@Composable
fun WelcomeDialog(store: Store) {
    fun done(toConditions: Boolean) {
        store.updateSettings { it.copy(onboarded = true) }
        if (toConditions) store.chooseConditions()
    }
    AlertDialog(
        onDismissRequest = {},
        title = { Wordmark() },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Point(AppIcons.Heart, "Tell it what you're managing: gluten free, low FODMAP, SIBO, POTS, arrhythmia, migraines, thyroid and more.")
                Point(AppIcons.Search, "Type what you're eating, scan a barcode or photograph a label: every condition gets a 1–10 score, with the reasons, the hidden triggers on the label and what to swap.")
                Point(AppIcons.Book, "Log meals and how you feel, and DietRx points at the likely culprits and finds your patterns.")
                Text(
                    "DietRx is information, not medical advice. Its amounts are typical values and everyone's tolerance differs: check changes with your doctor or dietitian, and never rely on it for a severe allergy.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
        confirmButton = { TextButton(onClick = { done(true) }) { Text("Choose my conditions") } },
        dismissButton = { TextButton(onClick = { done(false) }) { Text("Later") } },
    )
}

@Composable
private fun Point(icon: ImageVector, text: String) {
    Row(verticalAlignment = Alignment.Top) {
        PaintedIcon(icon, Modifier.padding(top = 2.dp).size(20.dp))
        Text(text, Modifier.padding(start = 12.dp), style = MaterialTheme.typography.bodyMedium)
    }
}
