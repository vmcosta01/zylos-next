package dev.zylos.celular

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.app.NotificationCompat
import dev.zylos.celular.plugin.R

/** Mantém o app vivo enquanto o controle está ligado, com o Parar sempre à mão. */
class ServicoPrimeiroPlano : Service() {
  companion object {
    @Volatile
    var ligado = false
      private set

    @Volatile
    var aoParar: (() -> Unit)? = null

    /** O Android derruba o app se o serviço for parado antes de mostrar o aviso: parar cedo espera. */
    @Volatile
    private var querido = false

    private const val PARAR = "dev.zylos.celular.PARAR"
    private const val CANAL = "zylos_controle"
    private const val NOTA = 1

    /** Lança se o Android recusar (app em segundo plano). */
    fun ligar(contexto: Context, titulo: String, texto: String) {
      querido = true
      ligado = false
      contexto.startForegroundService(
        Intent(contexto, ServicoPrimeiroPlano::class.java)
          .putExtra("titulo", titulo)
          .putExtra("texto", texto)
      )
    }

    fun desligar(contexto: Context) {
      querido = false
      if (ligado) contexto.stopService(Intent(contexto, ServicoPrimeiroPlano::class.java))
      ligado = false
    }
  }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onStartCommand(intent: Intent?, flags: Int, id: Int): Int {
    if (intent?.action == PARAR) {
      aoParar?.invoke()
      stopSelf()
      return START_NOT_STICKY
    }
    try {
      mostrar(intent?.getStringExtra("titulo") ?: "", intent?.getStringExtra("texto") ?: "")
      ligado = querido
      if (!querido) stopSelf()
    } catch (e: RuntimeException) {
      // Recusado (Android 12 em diante, em segundo plano).
      stopSelf()
    }
    return START_NOT_STICKY
  }

  private fun mostrar(titulo: String, texto: String) {
    val nome = getString(R.string.zylos_canal_controle)
    // Importância normal, mas muda: fica no alto da lista, já aberta com o botão Parar.
    val canal = NotificationChannel(CANAL, nome, NotificationManager.IMPORTANCE_DEFAULT)
    canal.setSound(null, null)
    servicoDoSistema<NotificationManager>().createNotificationChannel(canal)
    val parar = PendingIntent.getService(
      this,
      0,
      Intent(this, ServicoPrimeiroPlano::class.java).setAction(PARAR),
      PendingIntent.FLAG_IMMUTABLE
    )
    val nota = NotificationCompat.Builder(this, CANAL)
      .setSmallIcon(R.drawable.zylos_aviso)
      .setContentTitle(titulo)
      .setContentText(texto)
      .setOngoing(true)
      .setContentIntent(CelularPlugin.abrirApp(this, null))
      .addAction(0, getString(R.string.zylos_parar), parar)
      .build()
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      startForeground(NOTA, nota, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
    } else {
      startForeground(NOTA, nota)
    }
  }

  override fun onDestroy() {
    ligado = false
    super.onDestroy()
  }
}
