package io.nestdroid

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import io.nestdroid.ui.navigation.NestDroidApp
import io.nestdroid.ui.theme.NestDroidTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            NestDroidTheme {
                NestDroidApp()
            }
        }
    }
}
