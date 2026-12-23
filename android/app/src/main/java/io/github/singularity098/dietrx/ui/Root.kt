package io.github.singularity098.dietrx.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.singularity098.dietrx.DietRxApplication
import io.github.singularity098.dietrx.Store
import io.github.singularity098.dietrx.core.Contrast
import kotlinx.coroutines.launch

enum class Tab(val label: String, val icon: ImageVector) {
    Today("Today", AppIcons.Home),
    Check("Check", AppIcons.Search),
    Journal("Journal", AppIcons.Book),
    Insights("Insights", AppIcons.Bulb),
    Calendar("Calendar", AppIcons.Calendar),
    Settings("Settings", AppIcons.Gear),
}

enum class PhotoFor { Barcode, Label, AddToLabel, MenuPage }

/** What only the activity can do. */
interface Host {
    fun takePhoto(purpose: PhotoFor)
    fun choosePhoto(purpose: PhotoFor)
    /** Several photos at once (a menu's pages). */
    fun chooseMenuPhotos()
    fun pickExportFolder()
    fun pickImport(replace: Boolean)
    fun openLink(url: String)
}

@Composable
fun DietRxRoot(store: Store, host: Host) {
    val settings by store.settings.collectAsStateWithLifecycle()
    DietRxTheme(lookNamed(settings.theme), settings.contrast) {
        val look = LocalLook.current
        val pages = Tab.entries
        val pager = rememberPagerState { pages.size }
        var tab by rememberSaveable { mutableStateOf(Tab.Today) }
        var openMeal by rememberSaveable { mutableStateOf<String?>(null) }
        var openSymptom by rememberSaveable { mutableStateOf<String?>(null) }
        var openMed by rememberSaveable { mutableStateOf<String?>(null) }
        var openReading by rememberSaveable { mutableStateOf<String?>(null) }
        fun openInJournal(o: JournalOpen) {
            openMeal = o.meal
            openSymptom = o.symptom
            openMed = o.med
            openReading = o.reading
        }
        var logSymptom by rememberSaveable { mutableStateOf(false) }
        var logMed by rememberSaveable { mutableStateOf(false) }
        var logReading by rememberSaveable { mutableStateOf(false) }
        val snackbar = remember { SnackbarHostState() }
        val busy by store.busy.collectAsStateWithLifecycle()
        val notFound by store.notFound.collectAsStateWithLifecycle()
        val scanning by store.scanning.collectAsStateWithLifecycle()
        var typeBarcode by rememberSaveable { mutableStateOf(false) }

        LaunchedEffect(tab) {
            val i = pages.indexOf(tab)
            if (pager.currentPage != i) pager.animateScrollToPage(i)
        }
        LaunchedEffect(pager) {
            snapshotFlow { pager.settledPage }.collect { p -> tab = pages[p] }
        }
        LaunchedEffect(Unit) {
            store.messages.collect { m ->
                launch {
                    snackbar.currentSnackbarData?.dismiss()
                    snackbar.showSnackbar(m)
                }
            }
        }
        LaunchedEffect(Unit) { store.showTab.collect { tab = it } }
        LaunchedEffect(Unit) {
            store.showMeal.collect {
                openInJournal(JournalOpen(meal = it))
                tab = Tab.Journal
            }
        }
        LaunchedEffect(Unit) {
            store.showSymptom.collect {
                openInJournal(JournalOpen(symptom = it))
                tab = Tab.Journal
            }
        }
        LaunchedEffect(Unit) {
            store.showMed.collect {
                openInJournal(JournalOpen(med = it))
                tab = Tab.Journal
            }
        }
        LaunchedEffect(Unit) {
            store.showReading.collect {
                openInJournal(JournalOpen(reading = it))
                tab = Tab.Journal
            }
        }
        BackHandler(enabled = tab != Tab.Today) { tab = Tab.Today }

        Scaffold(
            containerColor = MaterialTheme.colorScheme.background,
            snackbarHost = { SnackbarHost(snackbar) },
            bottomBar = {
                Column {
                    UpdateNotice()
                    NavigationBar(containerColor = MaterialTheme.colorScheme.surfaceContainerLow, tonalElevation = 0.dp) {
                        Tab.entries.forEach { t ->
                            NavigationBarItem(
                                selected = tab == t,
                                onClick = {
                                    // Tapping Journal again goes back to its list.
                                    if (tab == t && t == Tab.Journal) openInJournal(JournalOpen())
                                    tab = t
                                },
                                icon = {
                                    if (tab == t) PaintedIcon(t.icon, Modifier.size(24.dp), t.label)
                                    else Icon(t.icon, t.label, Modifier.size(24.dp))
                                },
                                label = { Text(t.label, fontSize = 10.sp, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                                colors = NavigationBarItemDefaults.colors(
                                    indicatorColor = look.paintC.copy(alpha = 0.22f),
                                    selectedTextColor = look.accent,
                                ),
                            )
                        }
                    }
                }
            },
        ) { padding ->
            Box(
                Modifier
                    .fillMaxSize()
                    .background(MaterialTheme.colorScheme.background)
                    .background(
                        // A glow of the theme behind everything, as in Evolve (fainter with more contrast).
                        Brush.radialGradient(
                            listOf(look.paintC.copy(alpha = if (LocalContrast.current == Contrast.STANDARD) 0.10f else 0.05f), Color.Transparent),
                            radius = 1400f,
                        )
                    )
                    .padding(padding),
            ) {
                HorizontalPager(state = pager, beyondViewportPageCount = 0, key = { pages[it].name }) { i ->
                    when (pages[i]) {
                        Tab.Today -> TodayScreen(
                            store,
                            host,
                            onLogSymptom = { logSymptom = true },
                            onLogMed = { logMed = true },
                            onLogReading = { logReading = true },
                        )
                        Tab.Check -> CheckScreen(store, host)
                        Tab.Journal -> JournalScreen(
                            store,
                            open = JournalOpen(openMeal, openSymptom, openMed, openReading),
                            onOpen = { openInJournal(it) },
                            onLogSymptom = { logSymptom = true },
                        )
                        Tab.Insights -> InsightsScreen(store, onLogSymptom = { logSymptom = true })
                        Tab.Calendar -> CalendarScreen(store)
                        Tab.Settings -> SettingsScreen(store, host)
                    }
                }
                busy?.let { text ->
                    Row(
                        Modifier
                            .align(Alignment.TopCenter)
                            .padding(top = 48.dp)
                            .background(MaterialTheme.colorScheme.surfaceContainerHighest, MaterialTheme.shapes.large)
                            .padding(horizontal = 16.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp)
                        Text(text, Modifier.padding(start = 10.dp), style = MaterialTheme.typography.bodyMedium)
                    }
                }
            }
        }
        if (logSymptom) SymptomDialog(store, onDismiss = { logSymptom = false })
        if (logMed) MedDialog(store, onDismiss = { logMed = false })
        if (logReading) ReadingDialog(store, onDismiss = { logReading = false })
        if (scanning) {
            BarcodeScanner(
                onCode = { store.scanning.value = false; store.lookUpBarcode(it) },
                onPhoto = { store.scanning.value = false; host.takePhoto(PhotoFor.Barcode) },
                onType = { store.scanning.value = false; typeBarcode = true },
                onClose = { store.scanning.value = false },
            )
        }
        if (typeBarcode) BarcodeDialog(onDismiss = { typeBarcode = false }, onLookUp = { store.lookUpBarcode(it); typeBarcode = false })
        notFound?.let { code ->
            AlertDialog(
                onDismissRequest = { store.notFound.value = null },
                title = { Text("Product not found") },
                text = { Text("Open Food Facts doesn't know barcode $code yet. Take a photo of the ingredient list (and the nutrition panel) and DietRx will read it instead.") },
                confirmButton = {
                    TextButton(onClick = {
                        store.notFound.value = null
                        host.takePhoto(PhotoFor.Label)
                    }) { Text("Photograph the label") }
                },
                dismissButton = { TextButton(onClick = { store.notFound.value = null }) { Text("Cancel") } },
            )
        }
        if (!settings.onboarded) WelcomeDialog(store)
        LastCrash()
    }
}

/** What went wrong the last time the app crashed, if it did: shown once, to copy. */
@Composable
private fun LastCrash() {
    val app = LocalContext.current.applicationContext as DietRxApplication
    val file = remember { app.crashFile() }
    var report by remember { mutableStateOf(try { file.takeIf { it.exists() }?.readText() } catch (_: Exception) { null }) }
    val text = report ?: return
    val clipboard = LocalClipboardManager.current
    val close = {
        file.delete()
        report = null
    }
    AlertDialog(
        onDismissRequest = close,
        title = { Text("DietRx closed unexpectedly") },
        text = {
            Column {
                Text("The app crashed last time. Copy this and send it along so it can be fixed.")
                SelectionContainer(Modifier.padding(top = 12.dp).heightIn(max = 320.dp).verticalScroll(rememberScrollState())) {
                    Text(text, fontFamily = FontFamily.Monospace, fontSize = 11.sp, lineHeight = 14.sp)
                }
            }
        },
        confirmButton = {
            TextButton(onClick = {
                clipboard.setText(AnnotatedString(text))
                close()
            }) { Text("Copy and close") }
        },
        dismissButton = { TextButton(onClick = close) { Text("Close") } },
    )
}
