package io.nestdroid.ui.navigation

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.BugReport
import androidx.compose.material.icons.filled.FolderOpen
import androidx.compose.material.icons.filled.Monitor
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Settings
import androidx.compose.ui.graphics.vector.ImageVector

sealed class NestDestination(val route: String, val label: String, val icon: ImageVector) {
    object Profiles : NestDestination("profiles", "Profiles", Icons.Default.Person)
    object Importer : NestDestination("importer", "Import ROM", Icons.Default.FolderOpen)
    object Display :  NestDestination("display", "Display", Icons.Default.Monitor)
    object Logs : NestDestination("logs", "Logs", Icons.Default.BugReport)
    object Settings : NestDestination("settings", "Settings", Icons.Default.Settings)

    companion object {
        val all = listOf(Profiles, Importer, Display, Logs, Settings)
    }
}
