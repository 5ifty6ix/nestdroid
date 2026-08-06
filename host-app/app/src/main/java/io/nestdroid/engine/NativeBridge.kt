package io.nestdroid.engine

object NativeBridge {
    init {
        System.loadLibrary("nestdroid")
    }

    external fun runCapabilityProbe(): String
    external fun runSupervisorTest(privateDir: String): String
    external fun runElfExecutionProbe(nativeLibDir: String, filesDir: String): String
}
