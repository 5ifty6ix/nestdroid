package io.nestdroid.engine

object NativeBridge {
    init {
        System.loadLibrary("nestdroid")
    }

    external fun runCapabilityProbe(): String
}
