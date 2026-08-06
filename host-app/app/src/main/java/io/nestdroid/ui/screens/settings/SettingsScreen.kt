package io.nestdroid.ui.screens.settings

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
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
    val shizukuState by ShizukuManager.state.collectAsState()
    var ppkStatus by remember { mutableStateOf("Unknown") }
    var ppkBusy by remember { mutableStateOf(false) }
    var probeResult by remember { mutableStateOf("Not yet run") }
    var probeBusy by remember { mutableStateOf(false) }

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
            Divider()
            Spacer(Modifier.height(24.dp))

            Text("Phantom Process Killer", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(
                "Disabling PPK prevents the host OS from killing background guest processes.",
                style = MaterialTheme.typography.bodySmall
            )
            Spacer(Modifier.height(8.dp))
            Text("Status: $ppkStatus")
            Spacer(Modifier.height(8.dp))
            Button(
                enabled = shizukuState == ShizukuState.GRANTED && !ppkBusy,
                onClick = {
                    ppkBusy = true
                    val result = PhantomProcessKiller.disable()
                    ppkStatus = if (result.exitCode == 0) "Disabled" else "Failed: ${result.stderr}"
                    ppkBusy = false
                }
            ) {
                Text("Disable Phantom Process Killer")
            }

            Spacer(Modifier.height(24.dp))
            Divider()
            Spacer(Modifier.height(24.dp))

            Text("Native Engine Diagnostics", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(8.dp))
            Text(
                "One-time feasibility test: confirms this app is permitted to use ptrace() and SECCOMP-BPF on this device.",
                style = MaterialTheme.typography.bodySmall
            )
            Spacer(Modifier.height(8.dp))
            Text("Last result:")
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
                ) {
                    Text("Run Capability Probe")
                }

                Spacer(Modifier.width(8.dp))

                Button(
                    enabled = shizukuState == ShizukuState.GRANTED,
                    onClick = {
                        val logs = ShizukuShell.exec("logcat -d -s NestDroidNative:V")
                        val text = logs.stdout.ifBlank { "(no matching logcat lines found)" }
                        DiagnosticLogBuffer.append("LOGCAT", text)
                    }
                ) {
                    Text("Fetch Native Logs")
                }
            }

            Spacer(Modifier.height(24.dp))
            Divider()
            Spacer(Modifier.height(24.dp))
            Text("About", style = MaterialTheme.typography.titleMedium)
            Text("NestDroid v0.1.0-alpha")
            Text("Apache License 2.0")
        }
    }
}
