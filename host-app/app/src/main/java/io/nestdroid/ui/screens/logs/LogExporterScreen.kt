package io.nestdroid.ui.screens.logs

import android.content.Intent
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.core.content.FileProvider
import java.io.File

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LogExporterScreen() {
    val context = LocalContext.current
    var logText by remember {
        mutableStateOf(
            "NestDroid diagnostic log\n" +
            "Host app version: 0.1.0-alpha\n" +
            "No native engine logs yet (native engine arrives in a later phase)\n"
        )
    }

    Scaffold(topBar = { TopAppBar(title = { Text("Diagnostic Logs") }) }) { padding ->
        Column(modifier = Modifier.fillMaxSize().padding(padding).padding(16.dp)) {
            Card(modifier = Modifier.weight(1f).fillMaxWidth()) {
                Text(logText, modifier = Modifier.padding(16.dp), style = MaterialTheme.typography.bodySmall)
            }
            Spacer(Modifier.height(16.dp))
            Button(onClick = {
                val logFile = File(context.cacheDir, "nestdroid_log.txt")
                logFile.writeText(logText)
                val uri = FileProvider.getUriForFile(context, "${context.packageName}.fileprovider", logFile)
                val shareIntent = Intent(Intent.ACTION_SEND).apply {
                    type = "text/plain"
                    putExtra(Intent.EXTRA_STREAM, uri)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                context.startActivity(Intent.createChooser(shareIntent, "Export Log"))
            }) {
                Text("Export / Share Log")
            }
        }
    }
}
