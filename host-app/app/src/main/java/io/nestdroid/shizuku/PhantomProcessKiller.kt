package io.nestdroid.shizuku

/**
 * Disables Android 12+'s Phantom Process Killer via the documented
 * global setting `settings_enable_monitor_phantom_procs`. This is the
 * same toggle referenced in AOSP's ActivityManagerConstants
 * (KEY_MONITOR_PHANTOM_PROCS_TOGGLE) and requires shell-level privilege
 * (granted here via Shizuku) to write.
 */
object PhantomProcessKiller {
    private const val CMD_DISABLE = "settings put global settings_enable_monitor_phantom_procs false"
    private const val CMD_ENABLE = "settings put global settings_enable_monitor_phantom_procs true"
    private const val CMD_CHECK = "settings get global settings_enable_monitor_phantom_procs"

    fun isDisabled(): Boolean {
        val result = ShizukuShell.exec(CMD_CHECK)
        return result.stdout == "false"
    }

    fun disable(): ShellResult = ShizukuShell.exec(CMD_DISABLE)
    fun reEnable(): ShellResult = ShizukuShell.exec(CMD_ENABLE)
}
