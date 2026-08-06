package io.nestdroid.ui.screens.settings

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import io.nestdroid.diagnostics.DiagnosticLogBuffer
import io.nestdroid.engine.NativeBridge
import io.nestdroid.shizuku.PhantomProcessKiller
import io.nestdroid.shizuku.ShizukuManager
import io.nestdroid.shizuku.ShizukuShell
import io.nestdroid.shizuku.ShizukuState

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsScreen() {
    val context = LocalContext.current
    val shizukuState by ShizukuManager.state.collectAsState()
    var ppkStatus by remember { mutableStateOf("Unknown") }
    var ppkBusy by remember { mutableStateOf(false) }
    var probeResult by remember { mutableStateOf("Not yet run") }
    var probeBusy by remember { mutableStateOf(false) }
    var supervisorResult by remember { mutableStateOf("Not yet run") }
    var supervisorBusy by remember { mutableStateOf(false) }

    Scaffold(topBar = { TopAppBar(title = { Text("Settings") }) }) { padding ->
        Column(modifier = Modifier.fillMaxSize().padding(padding).padding(24.dp)) {

            Text("Shizuku Connection", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            ListItem(
                headlineContent = { Text(shizukuState.label) },
                trailingContent = {
                    if (shizukuState == ShizukuState.NOT_GRANTED) {
                        Button(onClick = { ShizukuManager.requestPermission() }) { Text("Grant") }
                    }
                }
            )

            Spacer(Modifier.height(24.dp))
            HorizontalDivider()
            Spacer(Modifier.height(24.dp))

            Text("Native Engine Diagnostics", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text("Last capability probe result:")
            Text(probeResult, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(8.dp))
            Row {
                Button(
                    enabled = !probeBusy,
                    onClick = {
                        probeBusy = true
                        val result = NativeBridge.runCapabilityProbe()
                        probeResult = result
                        DiagnosticLogBuffer.append("PROBE", result)
                        probeBusy = false
                    }
                ) { Text("Run Capability Probe") }

                Spacer(Modifier.width(8.dp))

                Button(
                    enabled = shizukuState == ShizukuState.GRANTED,
                    onClick = {
                        val logs = ShizukuShell.exec("logcat -d -s NestDroidNative:V")
                        val text = logs.stdout.ifBlank { "(no matching logcat lines found)" }
                        DiagnosticLogBuffer.append("LOGCAT", text)
                    }
                ) { Text("Fetch Native Logs") }
                
                Spacer(Modifier.width(8.dp))

                Button(
                    enabled = shizukuState == ShizukuState.GRANTED,
                    onClick = {
                        val logs = ShizukuShell.exec("logcat -d -b crash -t 100")
                        val text = logs.stdout.ifBlank { logs.stderr }.ifBlank { "(no crash logs found)" }
                        DiagnosticLogBuffer.append("CRASH LOG", text)
                    }
                ) { Text("Fetch Crash Logs") }
            }

            Spacer(Modifier.height(24.dp))
            HorizontalDivider()
            Spacer(Modifier.height(24.dp))

            Text("Syscall Interception Engine (Phase 4A)", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(
                "Spawns a test binary under supervision, intercepts getuid() and openat(), " +
                "and rewrites both the return value and the file path in-flight.",
                style = MaterialTheme.typography.bodySmall
            )
            Spacer(Modifier.height(8.dp))
            Text("Last result:")
            Text(supervisorResult, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(8.dp))
            Button(
                enabled = !supervisorBusy,
                onClick = {
                    supervisorBusy = true
                    val privateDir = context.filesDir.absolutePath
                    val result = NativeBridge.runSupervisorTest(privateDir)
                    supervisorResult = result
                    DiagnosticLogBuffer.append("SUPERVISOR", result)
                    supervisorBusy = false
                }
            ) { Text("Run Supervisor Test") }
        }
    }
}
