package io.github.singularity098.dietrx

import android.content.Context
import android.net.Uri
import com.google.android.gms.tasks.Task
import com.google.mlkit.vision.barcode.BarcodeScannerOptions
import com.google.mlkit.vision.barcode.BarcodeScanning
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.common.InputImage
import com.google.mlkit.vision.text.TextRecognition
import com.google.mlkit.vision.text.latin.TextRecognizerOptions
import io.github.singularity098.dietrx.core.OcrLine
import io.github.singularity098.dietrx.core.menuPageText
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

/**
 * Barcodes and label text from photos, with ML Kit's on-device models
 * (bundled in the app: nothing is sent anywhere).
 */
object Scanner {
    private suspend fun <T> Task<T>.await(): T = suspendCancellableCoroutine { c ->
        addOnSuccessListener { c.resume(it) }
        addOnFailureListener { c.resumeWithException(it) }
        addOnCanceledListener { c.cancel() }
    }

    /** The kinds of barcode products carry (EAN, UPC, and Code 128 on some packs). */
    val productBarcodes: BarcodeScannerOptions = BarcodeScannerOptions.Builder()
        .setBarcodeFormats(Barcode.FORMAT_EAN_13, Barcode.FORMAT_EAN_8, Barcode.FORMAT_UPC_A, Barcode.FORMAT_UPC_E, Barcode.FORMAT_CODE_128)
        .build()

    /** The first product code among the barcodes found, digits only, or null. */
    fun productCode(found: List<Barcode>): String? =
        found.mapNotNull { it.rawValue?.filter(Char::isDigit) }.firstOrNull { it.length >= 6 }

    /** The product barcode in a photo (EAN, UPC), or null. */
    suspend fun barcode(context: Context, uri: Uri): String? {
        val client = BarcodeScanning.getClient(productBarcodes)
        try {
            return productCode(client.process(InputImage.fromFilePath(context, uri)).await())
        } finally {
            client.close()
        }
    }

    /** All the text in a photo, line by line. */
    suspend fun text(context: Context, uri: Uri): String {
        val client = TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS)
        try {
            val result = client.process(InputImage.fromFilePath(context, uri)).await()
            return result.textBlocks.joinToString("\n") { b -> b.lines.joinToString("\n") { it.text } }
        } finally {
            client.close()
        }
    }

    /**
     * A menu page's text in reading order: every line with where it was, put
     * in order by the engine (columns, prices in a column of their own).
     */
    suspend fun menuText(context: Context, uri: Uri): String {
        val client = TextRecognition.getClient(TextRecognizerOptions.DEFAULT_OPTIONS)
        try {
            val result = client.process(InputImage.fromFilePath(context, uri)).await()
            val lines = result.textBlocks.flatMapIndexed { b, block ->
                block.lines.map { line ->
                    val box = line.boundingBox
                    OcrLine(line.text, b.toUInt(), box?.left ?: 0, box?.top ?: 0, box?.right ?: 0, box?.bottom ?: 0)
                }
            }
            return menuPageText(lines)
        } finally {
            client.close()
        }
    }
}
