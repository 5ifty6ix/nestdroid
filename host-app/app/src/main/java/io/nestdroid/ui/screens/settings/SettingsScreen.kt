package io.nestdroid.ui.screens.settings

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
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
    var probeResult by remember { mutableStateOf("Not yet run") }
    var probeBusy by remember { mutableStateOf(false) }
    var supervisorResult by remember { mutableStateOf("Not yet run") }
    var supervisorBusy by remember { mutableStateOf(false) }
    var elfProbeResult by remember { mutableStateOf("Not yet run") }
    var elfProbeBusy by remember { mutableStateOf(false) }
    var rewriteResult by remember { mutableStateOf("Not yet run") }
    var rewriteBusy by remember { mutableStateOf(false) }
    var spoofResult by remember { mutableStateOf("Not yet run") }
    var spoofBusy by remember { mutableStateOf(false) }

    Scaffold(topBar = { TopAppBar(title = { Text("Settings") }) }) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .padding(24.dp)
                .verticalScroll(rememberScrollState())
        ) {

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

            Spacer(Modifier.height(24.dp)); Divider(); Spacer(Modifier.height(24.dp))

            Text("Phantom Process Killer", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text("Status: $ppkStatus")
            Spacer(Modifier.height(8.dp))
            Button(
                enabled = shizukuState == ShizukuState.GRANTED,
                onClick = {
                    val result = PhantomProcessKiller.disable()
                    ppkStatus = if (result.exitCode == 0) "Disabled" else "Failed: ${result.stderr}"
                    DiagnosticLogBuffer.append("PPK", ppkStatus)
                }
            ) { Text("Disable Phantom Process Killer") }

            Spacer(Modifier.height(24.dp)); Divider(); Spacer(Modifier.height(24.dp))

            Text("Native Engine Diagnostics", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(probeResult, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(8.dp))
            Row {
                Button(enabled = !probeBusy, onClick = {
                    probeBusy = true
                    val result = NativeBridge.runCapabilityProbe()
                    probeResult = result
                    DiagnosticLogBuffer.append("PROBE", result)
                    probeBusy = false
                }) { Text("Run Capability Probe") }
                Spacer(Modifier.width(8.dp))
                Button(enabled = shizukuState == ShizukuState.GRANTED, onClick = {
                    val logs = ShizukuShell.exec("logcat -d -s NestDroidNative:V")
                    DiagnosticLogBuffer.append("LOGCAT", logs.stdout.ifBlank { "(none)" })
                }) { Text("Fetch Native Logs") }
            }

            Spacer(Modifier.height(24.dp)); Divider(); Spacer(Modifier.height(24.dp))

            Text("Syscall Interception Engine (Phase 4A)", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(supervisorResult, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(8.dp))
            Button(enabled = !supervisorBusy, onClick = {
                supervisorBusy = true
                val result = NativeBridge.runSupervisorTest(context.filesDir.absolutePath)
                supervisorResult = result
                DiagnosticLogBuffer.append("SUPERVISOR", result)
                supervisorBusy = false
            }) { Text("Run Supervisor Test") }

            Spacer(Modifier.height(24.dp)); Divider(); Spacer(Modifier.height(24.dp))

            Text("ELF Execution Proof (Phase 4A.5)", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(elfProbeResult, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(8.dp))
            Button(enabled = !elfProbeBusy, onClick = {
                elfProbeBusy = true
                val result = NativeBridge.runElfExecutionProbe(
                    context.applicationInfo.nativeLibraryDir,
                    context.filesDir.absolutePath
                )
                elfProbeResult = result
                DiagnosticLogBuffer.append("ELF_PROBE", result)
                elfProbeBusy = false
            }) { Text("Run ELF Execution Probe") }

            Spacer(Modifier.height(24.dp)); Divider(); Spacer(Modifier.height(24.dp))

            Text("Path Rewrite Engine (Phase 4B)", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(
                "Tests prefix-based path rewriting: an in-place rewrite (short target), " +
                "a scratch-memory injection rewrite (long target), and a passthrough " +
                "control case (unmatched path).",
                style = MaterialTheme.typography.bodySmall
            )
            Spacer(Modifier.height(8.dp))
            Text(rewriteResult, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(8.dp))
            Button(enabled = !rewriteBusy, onClick = {
                rewriteBusy = true
                val result = NativeBridge.runRewriteEngineTest(
                    context.applicationInfo.nativeLibraryDir,
                    context.filesDir.absolutePath
                )
                rewriteResult = result
                DiagnosticLogBuffer.append("REWRITE_ENGINE", result)
                rewriteBusy = false
            }) { Text("Run Rewrite Engine Test") }

            Spacer(Modifier.height(24.dp)); Divider(); Spacer(Modifier.height(24.dp))
            Text("UID/GID Spoof Layer (Phase 4C)", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(spoofResult, style = MaterialTheme.typography.bodySmall)
            Spacer(Modifier.height(8.dp))
            Button(enabled = !spoofBusy, onClick = {
                spoofBusy = true
                val result = NativeBridge.runUidSpoofTest(context.applicationInfo.nativeLibraryDir, context.filesDir.absolutePath)
                spoofResult = result
                DiagnosticLogBuffer.append("UID_SPOOF", result)
                spoofBusy = false
            }) { Text("Run UID Spoof Test") }
            Spacer(Modifier.height(24.dp)); Divider(); Spacer(Modifier.height(24.dp))

            Text("About", style = MaterialTheme.typography.titleMedium)
            Text("NestDroid v0.1.0-alpha")
            Text("Apache License 2.0")
        }
    }
}
