package io.github.singularity098.dietrx

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import java.util.concurrent.TimeUnit

/**
 * The daily export, run by WorkManager whether or not the app is open. It runs every few hours
 * and writes an export only when the day doesn't have one yet (see [Store.dailyExportIfDue]),
 * so a day is never missed because the phone was asleep at one set time.
 */
class DailyExportWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
    override suspend fun doWork(): Result {
        val store = (applicationContext as DietRxApplication).store
        return if (store.dailyExportIfDue()) Result.success() else Result.retry()
    }

    companion object {
        private const val NAME = "daily-export"

        fun schedule(context: Context, on: Boolean) {
            val wm = WorkManager.getInstance(context)
            if (on) {
                val request = PeriodicWorkRequestBuilder<DailyExportWorker>(6, TimeUnit.HOURS).build()
                wm.enqueueUniquePeriodicWork(NAME, ExistingPeriodicWorkPolicy.KEEP, request)
            } else {
                wm.cancelUniqueWork(NAME)
            }
        }
    }
}
