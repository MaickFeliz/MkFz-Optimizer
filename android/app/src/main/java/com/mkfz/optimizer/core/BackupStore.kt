package com.mkfz.optimizer.core

import com.mkfz.optimizer.model.BackupRecord
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.time.Instant

class BackupStore(private val file: File) {

    @Synchronized
    fun loadAll(): List<BackupRecord> {
        if (!file.exists()) return emptyList()
        return try {
            val raw = file.readText()
            val arr = JSONArray(raw)
            val result = mutableListOf<BackupRecord>()
            for (i in 0 until arr.length()) {
                val obj = arr.getJSONObject(i)
                val prevObj = obj.optJSONObject("previousValues") ?: JSONObject()
                val prevMap = mutableMapOf<String, String>()
                val keys = prevObj.keys()
                while (keys.hasNext()) {
                    val k = keys.next()
                    prevMap[k] = prevObj.optString(k, "")
                }
                result.add(
                    BackupRecord(
                        id = obj.optString("id"),
                        tweakId = obj.optString("tweakId"),
                        tweakName = obj.optString("tweakName"),
                        timestampIso = obj.optString("timestampIso"),
                        previousValues = prevMap
                    )
                )
            }
            result
        } catch (_: Exception) {
            emptyList()
        }
    }

    @Synchronized
    private fun saveAll(records: List<BackupRecord>) {
        file.parentFile?.mkdirs()
        val arr = JSONArray()
        records.forEach { rec ->
            val prevObj = JSONObject()
            rec.previousValues.forEach { (k, v) -> prevObj.put(k, v) }
            val obj = JSONObject().apply {
                put("id", rec.id)
                put("tweakId", rec.tweakId)
                put("tweakName", rec.tweakName)
                put("timestampIso", rec.timestampIso)
                put("previousValues", prevObj)
            }
            arr.put(obj)
        }
        file.writeText(arr.toString(2))
    }

    /**
     * Records the pre-optimization baseline only if no backup already exists for [tweakId].
     */
    @Synchronized
    fun recordIfAbsent(
        tweakId: String,
        tweakName: String,
        previousValues: Map<String, String>
    ): Boolean {
        val current = loadAll().toMutableList()
        if (current.any { it.tweakId == tweakId }) return false
        val now = Instant.now()
        current.add(
            BackupRecord(
                id = "$tweakId-${now.epochSecond}",
                tweakId = tweakId,
                tweakName = tweakName,
                timestampIso = now.toString(),
                previousValues = previousValues
            )
        )
        saveAll(current)
        return true
    }

    fun getForTweak(tweakId: String): BackupRecord? = loadAll().firstOrNull { it.tweakId == tweakId }

    fun hasBackup(tweakId: String): Boolean = loadAll().any { it.tweakId == tweakId }

    @Synchronized
    fun removeForTweak(tweakId: String) {
        val filtered = loadAll().filterNot { it.tweakId == tweakId }
        saveAll(filtered)
    }

    fun getPathDisplay(): String = file.absolutePath
}
