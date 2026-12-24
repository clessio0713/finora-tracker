package it.clessio.finora

import android.graphics.Color
import android.os.Bundle
import android.webkit.WebSettings
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
    // Carica il motore delle pagine prima di Rust: Tauri aspetta le sue risposte 10 secondi, poi si chiude.
    WebSettings.getDefaultUserAgent(this)
    super.onCreate(savedInstanceState)
    // La pagina non deve finire sotto le barre di sistema, il ritaglio dello schermo o la tastiera.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { v, insets ->
      val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
      v.setPadding(b.left, b.top, b.right, b.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
