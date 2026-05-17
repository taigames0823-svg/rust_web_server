package com.example.rustapiclient

import android.os.Bundle
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody

class MainActivity : AppCompatActivity() {
    private val client = OkHttpClient()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)

        val baseUrlInput = findViewById<EditText>(R.id.baseUrlInput)
        val messageInput = findViewById<EditText>(R.id.messageInput)
        val output = findViewById<TextView>(R.id.outputView)
        val healthButton = findViewById<Button>(R.id.healthButton)
        val echoButton = findViewById<Button>(R.id.echoButton)

        healthButton.setOnClickListener {
            val url = "${baseUrlInput.text}/api/v1/health"
            Thread {
                val req = Request.Builder().url(url).get().build()
                runCatching { client.newCall(req).execute().use { it.body?.string().orEmpty() } }
                    .onSuccess { runOnUiThread { output.text = it } }
                    .onFailure { runOnUiThread { output.text = it.message } }
            }.start()
        }

        echoButton.setOnClickListener {
            val url = "${baseUrlInput.text}/api/v1/echo"
            val json = "{\"message\":\"${messageInput.text}\"}"
            Thread {
                val req = Request.Builder()
                    .url(url)
                    .post(json.toRequestBody("application/json".toMediaType()))
                    .build()
                runCatching { client.newCall(req).execute().use { it.body?.string().orEmpty() } }
                    .onSuccess { runOnUiThread { output.text = it } }
                    .onFailure { runOnUiThread { output.text = it.message } }
            }.start()
        }
    }
}
