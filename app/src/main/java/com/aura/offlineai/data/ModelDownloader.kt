package com.aura.offlineai.data

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL

object ModelDownloader {
    suspend fun download(model: LocalModel, directory: File, onProgress: (Long, Long) -> Unit): File =
        withContext(Dispatchers.IO) {
            val url = requireNotNull(model.url) { "This model is not available for direct download yet." }
            if (!directory.exists()) directory.mkdirs()
            val destination = File(directory, model.fileName)
            if (destination.exists() && destination.length() > 1_000_000L) return@withContext destination
            val partial = File(directory, model.fileName + ".part")
            partial.delete()
            val connection = (URL(url).openConnection() as HttpURLConnection).apply {
                connectTimeout = 20_000
                readTimeout = 60_000
                instanceFollowRedirects = true
                setRequestProperty("User-Agent", "AURA-AI-Android")
            }
            try {
                connection.connect()
                check(connection.responseCode in 200..299) { "Download failed: HTTP ${connection.responseCode}" }
                val total = connection.contentLengthLong
                connection.inputStream.use { input ->
                    FileOutputStream(partial).use { output ->
                        val buffer = ByteArray(256 * 1024)
                        var received = 0L
                        while (true) {
                            val count = input.read(buffer)
                            if (count < 0) break
                            output.write(buffer, 0, count)
                            received += count
                            onProgress(received, total)
                        }
                        output.fd.sync()
                    }
                }
                check(partial.length() > 1_000_000L) { "The downloaded file is too small to be a GGUF model." }
                val magic = ByteArray(4)
                partial.inputStream().use { input ->
                    check(input.read(magic) == 4 && String(magic, Charsets.US_ASCII) == "GGUF") { "This file is not a valid GGUF model." }
                }
                if (total > 0) check(partial.length() == total) { "Download incomplete. Please retry." }
                if (destination.exists()) destination.delete()
                check(partial.renameTo(destination)) { "Could not save model to app storage." }
                destination
            } catch (error: Exception) {
                partial.delete()
                throw error
            } finally {
                connection.disconnect()
            }
        }
}
