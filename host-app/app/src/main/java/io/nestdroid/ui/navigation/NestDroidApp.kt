package io.nestdroid.ui.navigation

import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.navigation.NavDestination.Companion.hierarchy
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import io.nestdroid.ui.screens.display.DisplayConfiguratorScreen
import io.nestdroid.ui.screens.importer.RomImporterScreen
import io.nestdroid.ui.screens.logs.LogExporterScreen
import io.nestdroid.ui.screens.profiles.ProfileManagerScreen
import io.nestdroid.ui.screens.settings.SettingsScreen

@Composable
fun NestDroidApp() {
    val navController = rememberNavController()
    val items = NestDestination.all

    Scaffold(
        bottomBar = {
            NavigationBar {
                val navBackStackEntry by navController.currentBackStackEntryAsState()
                val currentDestination = navBackStackEntry?.destination
                items.forEach { screen ->
                    NavigationBarItem(
                        icon = { Icon(screen.icon, contentDescription = null) },
                        label = { Text(screen.label) },
                        selected = currentDestination?.hierarchy?.any { it.route == screen.route } == true,
                        onClick = {
                            navController.navigate(screen.route) {
                                popUpTo(navController.graph.findStartDestination().id) {
                                    saveState = true
                                }
                                launchSingleTop = true
                                restoreState = true
                            }
                        }
                    )
                }
            }
        }
    ) { innerPadding ->
        NavHost(
            navController = navController,
            startDestination = NestDestination.Profiles.route,
            modifier = Modifier.padding(innerPadding)
        ) {
            composable(NestDestination.Profiles.route) { ProfileManagerScreen() }
            composable(NestDestination.Importer.route) { RomImporterScreen() }
            composable(NestDestination.Display.route) { DisplayConfiguratorScreen() }
            composable(NestDestination.Logs.route) { LogExporterScreen() }
            composable(NestDestination.Settings.route) { SettingsScreen() }
        }
    }
}
