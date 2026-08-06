package io.nestdroid.shizuku

import rikka.shizuku.Shizuku
import java.io.BufferedReader
import java.io.InputStreamReader

data class ShellResult(val stdout: String, val stderr: String, val exitCode: Int)

object ShizukuShell {
    fun exec(command: String): ShellResult {
        if (ShizukuManager.state.value != ShizukuState.GRANTED) {
            return ShellResult("", "Shizuku not granted", -1)
        }
        return try {
            // Use reflection to bypass the 'private' visibility of newProcess in Shizuku API v13+
            val clazz = Class.forName("rikka.shizuku.Shizuku")
            val method = clazz.getDeclaredMethod(
                "newProcess",
                Array<String>::class.java,
                Array<String>::class.java,
                String::class.java
            )
            method.isAccessible = true
            val process = method.invoke(null, arrayOf("sh", "-c", command), null, null) as Process
            
            val reader = BufferedReader(InputStreamReader(process.inputStream))
            val errorReader = BufferedReader(InputStreamReader(process.errorStream))
            
            val output = StringBuilder()
            var line: String?
            while (reader.readLine().also { line = it } != null) {
                output.append(line).append("\n")
            }
            
            val error = StringBuilder()
            while (errorReader.readLine().also { line = it } != null) {
                error.append(line).append("\n")
            }
            
            val exitCode = process.waitFor()
            ShellResult(output.toString().trim(), error.toString().trim(), exitCode)
        } catch (e: Exception) {
            ShellResult("", e.message ?: "Unknown error", -1)
        }
    }
}
