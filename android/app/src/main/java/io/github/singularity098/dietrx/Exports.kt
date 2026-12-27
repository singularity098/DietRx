package io.github.singularity098.dietrx

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.util.zip.GZIPInputStream
import java.util.zip.GZIPOutputStream

/** Files in the folder the person chose (a document tree), through the storage framework. */
object Exports {
    private fun parent(tree: Uri): Uri =
        DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))

    fun write(context: Context, tree: Uri, name: String, mime: String, bytes: ByteArray): Boolean {
        val r = context.contentResolver
        val doc = DocumentsContract.createDocument(r, parent(tree), mime, name) ?: return false
        try {
            r.openOutputStream(doc, "wt")?.use { it.write(bytes) } ?: throw IOException("The file could not be written")
        } catch (e: Exception) {
            // Half a backup is worse than none: it would count as one of those to keep.
            try {
                DocumentsContract.deleteDocument(r, doc)
            } catch (_: Exception) {
            }
            throw e
        }
        return true
    }

    /** Deletes all but the newest [keep] files whose names start with [prefix]. */
    fun prune(context: Context, tree: Uri, prefix: String, keep: Int) {
        val r = context.contentResolver
        val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))
        class Backup(val id: String, val name: String, val modified: Long)
        val found = mutableListOf<Backup>()
        r.query(
            children,
            arrayOf(
                DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                DocumentsContract.Document.COLUMN_LAST_MODIFIED,
            ),
            null, null, null,
        )?.use { c ->
            while (c.moveToNext()) {
                val name = c.getString(1) ?: continue
                if (name.startsWith(prefix)) found += Backup(c.getString(0), name, if (c.isNull(2)) 0 else c.getLong(2))
            }
        }
        // The names start with the time to the minute; two in one minute ("… (1)") go by when they were written.
        val stamp = Regex("[0-9][0-9_-]*")
        found.sortedWith(
            compareByDescending<Backup> { stamp.find(it.name, prefix.length)?.value?.trimEnd('-', '_') ?: "" }
                .thenByDescending { it.modified }
                .thenByDescending { it.name },
        ).drop(keep).forEach { old ->
            try {
                DocumentsContract.deleteDocument(r, DocumentsContract.buildDocumentUriUsingTree(tree, old.id))
            } catch (_: Exception) {
            }
        }
    }

    fun gzip(bytes: ByteArray): ByteArray =
        ByteArrayOutputStream().also { out -> GZIPOutputStream(out).use { it.write(bytes) } }.toByteArray()

    /** An export's text: gzipped (as exports are now) or plain JSON (as they were). */
    fun read(context: Context, uri: Uri): String {
        val bytes = context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
            ?: throw IllegalStateException("The file could not be opened")
        val gzipped = bytes.size >= 2 && bytes[0] == 0x1f.toByte() && bytes[1] == 0x8b.toByte()
        val raw = if (gzipped) GZIPInputStream(bytes.inputStream()).use { it.readBytes() } else bytes
        return raw.toString(Charsets.UTF_8)
    }
}
