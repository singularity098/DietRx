package io.github.singularity098.dietrx

import android.app.Application
import kotlinx.coroutines.launch
import java.io.File
import java.io.PrintWriter
import java.io.StringWriter
import java.time.Instant

/**
 * The process: the engine and the app's state live here, not in the
 * activity, so a rotation or a trip to the camera app finds everything as it was.
 */
class DietRxApplication : Application() {
    lateinit var store: Store
        private set

    override fun onCreate() {
        super.onCreate()
        recordCrashes()
        store = Store(this)
        // Daily exports: keep the job matching the setting, and catch up a missed day now.
        DailyExportWorker.schedule(this, store.settings.value.dailyExport)
        store.scope.launch { store.dailyExportIfDue() }
    }

    /**
     * A crash ends the process, which on a phone looks like the app just closing. Keep what went
     * wrong, so the next launch can show it and it can be copied into a bug report.
     */
    private fun recordCrashes() {
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, e ->
            try {
                val trace = StringWriter().also { e.printStackTrace(PrintWriter(it)) }
                crashFile().writeText(
                    "DietRx ${BuildConfig.VERSION_NAME} · " +
                        "Android ${android.os.Build.VERSION.RELEASE} · ${android.os.Build.MODEL}\n" +
                        "${Instant.now()} · thread ${thread.name}\n\n$trace"
                )
            } catch (_: Throwable) {
            }
            previous?.uncaughtException(thread, e)
        }
    }

    fun crashFile() = File(filesDir, "last-crash.txt")
}
