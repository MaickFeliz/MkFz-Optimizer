package com.mkfz.optimizer

import android.content.pm.PackageManager
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import com.mkfz.optimizer.ui.MainScreen
import com.mkfz.optimizer.ui.MainViewModel
import com.mkfz.optimizer.ui.theme.MkfzTheme
import rikka.shizuku.Shizuku

class MainActivity : ComponentActivity() {

    private val vm: MainViewModel by viewModels()

    private val shizukuPermissionListener = Shizuku.OnRequestPermissionResultListener { _, grantResult ->
        if (grantResult == PackageManager.PERMISSION_GRANTED) {
            vm.showToast("Shizuku autorizado. Nivel 2 desbloqueado.")
        } else {
            vm.showToast("Permiso de Shizuku denegado.")
        }
        vm.refreshAll()
    }

    private val shizukuBinderReceivedListener = Shizuku.OnBinderReceivedListener {
        vm.refreshAll()
    }

    private val shizukuBinderDeadListener = Shizuku.OnBinderDeadListener {
        vm.refreshAll()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        runCatching {
            Shizuku.addRequestPermissionResultListener(shizukuPermissionListener)
            Shizuku.addBinderReceivedListenerSticky(shizukuBinderReceivedListener)
            Shizuku.addBinderDeadListener(shizukuBinderDeadListener)
        }

        setContent {
            MkfzTheme(themeMode = vm.themeMode) {
                MainScreen(vm = vm)
            }
        }
    }

    override fun onResume() {
        super.onResume()
        vm.refreshAll()
    }

    override fun onDestroy() {
        runCatching {
            Shizuku.removeRequestPermissionResultListener(shizukuPermissionListener)
            Shizuku.removeBinderReceivedListener(shizukuBinderReceivedListener)
            Shizuku.removeBinderDeadListener(shizukuBinderDeadListener)
        }
        super.onDestroy()
    }
}
