package io.github.singularity098.dietrx.ui

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import android.util.Size
import android.view.HapticFeedbackConstants
import android.view.ViewGroup
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ExperimentalGetImage
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.TorchState
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.view.CameraController
import androidx.camera.view.LifecycleCameraController
import androidx.camera.view.PreviewView
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size as GeoSize
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.google.mlkit.vision.barcode.BarcodeScanning
import com.google.mlkit.vision.common.InputImage
import io.github.singularity098.dietrx.Scanner
import java.util.concurrent.Executors

/**
 * The live barcode scanner: the camera's view, read frame by frame on the
 * phone (ML Kit, as for photos), closing by itself on the first barcode it
 * reads twice in a row. A photo or typing the number are the ways out when
 * it can't read one (dim light, a crumpled pack).
 */
@Composable
fun BarcodeScanner(
    onCode: (String) -> Unit,
    onPhoto: () -> Unit,
    onType: () -> Unit,
    onClose: () -> Unit,
) {
    val context = LocalContext.current
    var granted by remember { mutableStateOf(hasCamera(context)) }
    var refused by rememberSaveable { mutableStateOf(false) }
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        granted = ok
        refused = !ok
    }
    LaunchedEffect(Unit) { if (!granted) ask.launch(Manifest.permission.CAMERA) }
    // Back from "Allow in settings".
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { granted = hasCamera(context) }

    Dialog(
        onDismissRequest = onClose,
        properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
    ) {
        Box(Modifier.fillMaxSize().background(Color.Black)) {
            var torchOn by remember { mutableStateOf(false) }
            var hasTorch by remember { mutableStateOf(false) }
            var setTorch by remember { mutableStateOf<(Boolean) -> Unit>({}) }
            if (granted) {
                CameraView(
                    onCode = onCode,
                    onTorch = { available, on, set -> hasTorch = available; torchOn = on; setTorch = set },
                )
                Viewfinder()
            }
            Column(Modifier.fillMaxSize().safeDrawingPadding().padding(16.dp)) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    IconButton(onClick = onClose) { Icon(AppIcons.Close, "Close", tint = Color.White) }
                    Spacer(Modifier.weight(1f))
                    if (granted && hasTorch) {
                        IconButton(onClick = { setTorch(!torchOn) }) {
                            if (torchOn) PaintedIcon(AppIcons.Flash, Modifier.size(24.dp), "Light off")
                            else Icon(AppIcons.Flash, "Light on", tint = Color.White)
                        }
                    }
                }
                Spacer(Modifier.weight(1f))
                if (!granted) {
                    Text(
                        if (refused) "DietRx needs the camera to read barcodes live. You can allow it, or take a photo or type the number instead."
                        else "Asking for the camera…",
                        Modifier.fillMaxWidth(),
                        color = Color.White,
                        textAlign = TextAlign.Center,
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    if (refused) {
                        TextButton(onClick = { openAppSettings(context) }, Modifier.align(Alignment.CenterHorizontally)) {
                            Text("Allow in settings")
                        }
                    }
                    Spacer(Modifier.weight(1f))
                } else {
                    Text(
                        "Point the camera at the barcode: it's read by itself.",
                        Modifier.fillMaxWidth(),
                        color = Color.White,
                        textAlign = TextAlign.Center,
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    Spacer(Modifier.height(16.dp))
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ActionButton(AppIcons.Camera, "Take a photo", Modifier.weight(1f), onPhoto)
                    ActionButton(AppIcons.Edit, "Type it", Modifier.weight(1f), onType)
                }
            }
        }
    }
}

private fun hasCamera(context: Context) =
    ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED

private fun openAppSettings(context: Context) {
    try {
        context.startActivity(
            Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        )
    } catch (_: Exception) {
    }
}

/** The camera's preview, with each frame searched for a product barcode. */
@Composable
private fun CameraView(
    onCode: (String) -> Unit,
    onTorch: (available: Boolean, on: Boolean, set: (Boolean) -> Unit) -> Unit,
) {
    val context = LocalContext.current
    val owner = LocalLifecycleOwner.current
    val view = LocalView.current
    val latestOnCode by rememberUpdatedState(onCode)
    val latestOnTorch by rememberUpdatedState(onTorch)
    val camera = remember { LifecycleCameraController(context) }

    DisposableEffect(owner) {
        val executor = Executors.newSingleThreadExecutor()
        val analyzer = BarcodeAnalyzer { code ->
            view.performHapticFeedback(
                if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.CONFIRM else HapticFeedbackConstants.VIRTUAL_KEY
            )
            latestOnCode(code)
        }
        camera.cameraSelector = CameraSelector.DEFAULT_BACK_CAMERA
        camera.setEnabledUseCases(CameraController.IMAGE_ANALYSIS)
        // Big enough for a barcode held at arm's length, small enough to keep up.
        camera.imageAnalysisResolutionSelector = ResolutionSelector.Builder()
            .setResolutionStrategy(
                ResolutionStrategy(Size(1280, 720), ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER)
            )
            .build()
        camera.imageAnalysisBackpressureStrategy = ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST
        camera.setImageAnalysisAnalyzer(executor, analyzer)
        camera.bindToLifecycle(owner)
        val torch = androidx.lifecycle.Observer<Int> { state ->
            latestOnTorch(
                camera.cameraInfo?.hasFlashUnit() == true,
                state == TorchState.ON,
            ) { on -> camera.enableTorch(on) }
        }
        camera.torchState.observe(owner, torch)
        onDispose {
            camera.torchState.removeObserver(torch)
            camera.clearImageAnalysisAnalyzer()
            camera.unbind()
            analyzer.close()
            executor.shutdown()
        }
    }

    AndroidView(
        factory = { ctx ->
            PreviewView(ctx).apply {
                layoutParams = ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT)
                // A TextureView: it draws correctly inside the dialog's window.
                implementationMode = PreviewView.ImplementationMode.COMPATIBLE
                scaleType = PreviewView.ScaleType.FILL_CENTER
                controller = camera
            }
        },
        modifier = Modifier.fillMaxSize(),
    )
}

/** A frame to aim with, the rest of the view dimmed. */
@Composable
private fun Viewfinder() {
    val look = LocalLook.current
    Canvas(Modifier.fillMaxSize()) {
        val w = size.width * 0.8f
        val h = w * 0.6f
        val topLeft = Offset((size.width - w) / 2, (size.height - h) / 2.4f)
        val radius = CornerRadius(16.dp.toPx())
        val hole = Path().apply {
            fillType = PathFillType.EvenOdd
            addRect(androidx.compose.ui.geometry.Rect(Offset.Zero, size))
            addRoundRect(RoundRect(topLeft.x, topLeft.y, topLeft.x + w, topLeft.y + h, radius))
        }
        drawPath(hole, Color.Black.copy(alpha = 0.45f))
        drawRoundRect(
            brush = look.paint(topLeft, Offset(topLeft.x + w, topLeft.y + h)),
            topLeft = topLeft,
            size = GeoSize(w, h),
            cornerRadius = radius,
            style = Stroke(3.dp.toPx()),
        )
    }
}

/**
 * Reads each camera frame for a product barcode. A code counts once it's
 * been read in two frames running, so one misread frame can't look up the
 * wrong product; then it reports it once and stops.
 */
private class BarcodeAnalyzer(private val onCode: (String) -> Unit) : ImageAnalysis.Analyzer {
    private val client = BarcodeScanning.getClient(Scanner.productBarcodes)
    private var last: String? = null // Only touched on the main thread, where ML Kit's results arrive.
    @Volatile private var done = false

    @androidx.annotation.OptIn(ExperimentalGetImage::class)
    override fun analyze(proxy: ImageProxy) {
        val media = proxy.image
        if (media == null || done) {
            proxy.close()
            return
        }
        client.process(InputImage.fromMediaImage(media, proxy.imageInfo.rotationDegrees))
            .addOnSuccessListener { found ->
                val code = Scanner.productCode(found)
                if (code != null && code == last && !done) {
                    done = true
                    onCode(code)
                }
                last = code
            }
            .addOnCompleteListener { proxy.close() }
    }

    fun close() = client.close()
}
