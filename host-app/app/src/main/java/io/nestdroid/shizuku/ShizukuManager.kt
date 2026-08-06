package io.nestdroid.shizuku

import android.content.pm.PackageManager
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import rikka.shizuku.Shizuku

enum class ShizukuState(val label: String) {
    NOT_INSTALLED("Shizuku not installed"),
    NOT_RUNNING("Shizuku not running"),
    NOT_GRANTED("Permission not granted"),
    GRANTED("Connected & authorized")
}

object ShizukuManager {

    private const val REQUEST_CODE = 1000

    private val _state = MutableStateFlow(ShizukuState.NOT_RUNNING)
    val state: StateFlow<ShizukuState> = _state

    private val binderReceivedListener = Shizuku.OnBinderReceivedListener {
        refreshState()
    }

    private val binderDeadListener = Shizuku.OnBinderDeadListener {
        _state.value = ShizukuState.NOT_RUNNING
    }

    private val permissionResultListener = Shizuku.OnRequestPermissionResultListener { _, grantResult ->
        _state.value = if (grantResult == PackageManager.PERMISSION_GRANTED) {
            ShizukuState.GRANTED
        } else {
            ShizukuState.NOT_GRANTED
        }
    }

    fun init() {
        Shizuku.addBinderReceivedListenerSticky(binderReceivedListener)
        Shizuku.addBinderDeadListener(binderDeadListener)
        Shizuku.addRequestPermissionResultListener(permissionResultListener)
        refreshState()
    }

    private fun refreshState() {
        _state.value = try {
            if (!Shizuku.pingBinder()) {
                ShizukuState.NOT_RUNNING
            } else if (Shizuku.checkSelfPermission() == PackageManager.PERMISSION_GRANTED) {
                ShizukuState.GRANTED
            } else {
                ShizukuState.NOT_GRANTED
            }
        } catch (e: Exception) {
            ShizukuState.NOT_RUNNING
        }
    }

    fun requestPermission() {
        if (Shizuku.isPreV11()) return
        Shizuku.requestPermission(REQUEST_CODE)
    }
}
