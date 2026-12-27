package io.github.singularity098.dietrx

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.core.content.FileProvider
import io.github.singularity098.dietrx.ui.DietRxRoot
import io.github.singularity098.dietrx.ui.Host
import io.github.singularity098.dietrx.ui.UpdateCheck
import io.github.singularity098.dietrx.ui.PhotoFor
import java.io.File

/**
 * DietRx's one activity: the Compose UI over the engine (which lives in
 * [DietRxApplication], so it outlasts the activity), plus what needs an
 * activity: the camera app, the photo and document pickers, and shares.
 */
class MainActivity : ComponentActivity(), Host {
    private val store get() = (application as DietRxApplication).store

    private var photoFor = PhotoFor.Label
    private var photoUri: Uri? = null
    private var importReplace = false

    private val takePicture = registerForActivityResult(ActivityResultContracts.TakePicture()) { ok ->
        val uri = photoUri
        if (ok && uri != null) handlePhoto(uri)
    }

    // DietRx uses the camera itself (for barcodes), and Android then won't open the
    // camera app for it either until it's been allowed.
    private val askForCamera = registerForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        if (ok) {
            openCamera()
        } else {
            Toast.makeText(this, "DietRx isn't allowed to use the camera: choose a photo instead", Toast.LENGTH_LONG).show()
            choosePhoto(photoFor)
        }
    }

    private val pickPhoto = registerForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
        if (uri != null) handlePhoto(uri)
    }

    private val pickMenuPhotos = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia(MENU_PAGES)) { uris ->
        store.menuPhotos(uris)
    }

    private val pickFolder = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri == null) return@registerForActivityResult
        try {
            contentResolver.takePersistableUriPermission(
                uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION,
            )
        } catch (_: Exception) {
        }
        store.updateSettings { it.copy(exportUri = uri.toString()) }
    }

    private val pickImport = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) store.import(uri, importReplace)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        savedInstanceState?.getString("photoUri")?.let { photoUri = Uri.parse(it) }
        savedInstanceState?.getString("photoFor")?.let { photoFor = PhotoFor.valueOf(it) }
        importReplace = savedInstanceState?.getBoolean("importReplace") ?: false
        setContent { DietRxRoot(store, this) }
        if (savedInstanceState == null) handleShare(intent)
    }

    override fun onResume() {
        super.onResume()
        UpdateCheck.checkIfDue(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleShare(intent)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        photoUri?.let { outState.putString("photoUri", it.toString()) }
        outState.putString("photoFor", photoFor.name)
        outState.putBoolean("importReplace", importReplace)
    }

    /** "Share → DietRx": text is checked as a meal, an image read as a label. */
    private fun handleShare(intent: Intent?) {
        if (intent?.action != Intent.ACTION_SEND) return
        val type = intent.type ?: return
        if (type.startsWith("text/")) {
            val text = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim().orEmpty()
            if (text.isNotEmpty()) store.checkAgain(text, null)
        } else if (type.startsWith("image/")) {
            val uri = if (Build.VERSION.SDK_INT >= 33) intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            else @Suppress("DEPRECATION") intent.getParcelableExtra(Intent.EXTRA_STREAM)
            if (uri != null) store.labelPhoto(uri, keepProduct = false)
        }
    }

    private fun handlePhoto(uri: Uri) {
        when (photoFor) {
            PhotoFor.Barcode -> store.barcodePhoto(uri)
            PhotoFor.Label -> store.labelPhoto(uri, keepProduct = false)
            PhotoFor.AddToLabel -> store.labelPhoto(uri, keepProduct = true)
            PhotoFor.MenuPage -> store.menuPhotos(listOf(uri))
        }
    }

    // ------------------------------------------------------------ Host

    override fun takePhoto(purpose: PhotoFor) {
        photoFor = purpose
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) {
            openCamera()
        } else {
            askForCamera.launch(Manifest.permission.CAMERA)
        }
    }

    private fun openCamera() {
        val dir = File(cacheDir, "photos").apply { mkdirs() }
        // One photo at a time: the last one is replaced.
        dir.listFiles()?.forEach { it.delete() }
        val file = File(dir, "photo-${System.currentTimeMillis()}.jpg")
        val uri = FileProvider.getUriForFile(this, "$packageName.photos", file)
        photoUri = uri
        try {
            takePicture.launch(uri)
        } catch (_: Exception) {
            Toast.makeText(this, "No camera app found: choose a photo instead", Toast.LENGTH_LONG).show()
            choosePhoto(photoFor)
        }
    }

    override fun choosePhoto(purpose: PhotoFor) {
        photoFor = purpose
        try {
            pickPhoto.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
        } catch (_: Exception) {
            Toast.makeText(this, "The photo picker could not be shown", Toast.LENGTH_LONG).show()
        }
    }

    override fun chooseMenuPhotos() {
        try {
            pickMenuPhotos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
        } catch (_: Exception) {
            Toast.makeText(this, "The photo picker could not be shown", Toast.LENGTH_LONG).show()
        }
    }

    override fun pickExportFolder() {
        try {
            pickFolder.launch(store.settings.value.exportUri.takeIf { it.isNotEmpty() }?.let(Uri::parse))
        } catch (_: Exception) {
            Toast.makeText(this, "The folder picker could not be shown", Toast.LENGTH_LONG).show()
        }
    }

    override fun pickImport(replace: Boolean) {
        importReplace = replace
        try {
            pickImport.launch(arrayOf("application/gzip", "application/x-gzip", "application/json", "text/plain", "application/octet-stream", "*/*"))
        } catch (_: Exception) {
            Toast.makeText(this, "The file picker could not be shown", Toast.LENGTH_LONG).show()
        }
    }

    override fun openLink(url: String) {
        try {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }
}

/** The most menu pages chosen at once. */
private const val MENU_PAGES = 20
