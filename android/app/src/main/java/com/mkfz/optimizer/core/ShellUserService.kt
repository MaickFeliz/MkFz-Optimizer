package com.mkfz.optimizer.core

import androidx.annotation.Keep
import com.mkfz.optimizer.IShellService
import java.io.BufferedReader
import java.io.InputStreamReader
import kotlin.system.exitProcess

/**
 * Runs inside Shizuku's privileged shell process (UID 2000) via official UserService AIDL.
 */
@Keep
class ShellUserService : IShellService.Stub() {

    override fun exec(command: String): String {
        return try {
            val proc = ProcessBuilder("sh", "-c", command)
                .redirectErrorStream(true)
                .start()
            val sb = StringBuilder()
            BufferedReader(InputStreamReader(proc.inputStream)).use { reader ->
                var line = reader.readLine()
                while (line != null) {
                    sb.append(line).append('\n')
                    line = reader.readLine()
                }
            }
            val code = proc.waitFor()
            "EXIT:$code\n${sb.toString().trim()}"
        } catch (e: Exception) {
            "EXIT:1\n${e.message ?: "Error ejecutando comando en Shizuku"}"
        }
    }

    override fun destroy() {
        exitProcess(0)
    }
}
