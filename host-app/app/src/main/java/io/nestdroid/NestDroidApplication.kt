package io.nestdroid

import android.app.Application
import io.nestdroid.shizuku.ShizukuManager
import org.lsposed.hiddenapibypass.HiddenApiBypass

class NestDroidApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        HiddenApiBypass.addHiddenApiExemptions("L")
        ShizukuManager.init()
    }
}
