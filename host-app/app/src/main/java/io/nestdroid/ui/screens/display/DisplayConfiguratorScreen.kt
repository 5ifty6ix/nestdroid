package io.nestdroid.ui.screens.display

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

data class DisplayConfig(val width: Int, val height: Int, val dpi: Int)

private val presets = listOf(
    DisplayConfig(1080, 1920, 160),
    DisplayConfig(720, 1280, 120),
    DisplayConfig(1440, 2560, 240)
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DisplayConfiguratorScreen() {
    var selected by remember { mutableStateOf(presets[0]) }

    Scaffold(topBar = { TopAppBar(title = { Text("Virtual Display") }) }) { padding ->
        Column(modifier = Modifier.fillMaxSize().padding(padding).padding(24.dp)) {
            Text("Resolution & DPI", style = MaterialTheme.typography.titleMedium)
            Spacer(Modifier.height(16.dp))
            presets.forEach { config ->
                ListItem(
                    headlineContent = { Text("${config.width} x ${config.height}") },
                    supportingContent = { Text("${config.dpi} DPI") },
                    trailingContent = {
                        RadioButton(selected = selected == config, onClick = { selected = config })
                    }
                )
            }
            Spacer(Modifier.height(24.dp))
            Text(
                "This configuration will drive the guest OS virtual display in a later phase.",
                style = MaterialTheme.typography.bodySmall
            )
        }
    }
}
