package io.nestdroid.diagnostics

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

object DiagnosticLogBuffer {
    private val _log = MutableStateFlow(
        buildString {
            appendLine("NestDroid diagnostic log")
            appendLine("Host app version: 0.1.0-alpha")
            appendLine("---")
        }
    )
    val log: StateFlow<String> = _log

    fun append(tag: String, message: String) {
        val timestamp = SimpleDateFormat("HH:mm:ss.SSS", Locale.US).format(Date())
        _log.value = _log.value + "\n[$timestamp] [$tag] $message"
    }
}
