package dev.zylos.celular

import android.Manifest
import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.provider.Settings
import android.view.View
import android.view.inputmethod.InputMethodManager
import android.webkit.WebView
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsCompat.Type
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import dev.zylos.celular.plugin.R

internal inline fun <reified T> Context.servicoDoSistema(): T =
  getSystemService(T::class.java) ?: throw Recusa("o Android não tem ${T::class.java.simpleName}")

/** Comandos chamados só pelo Rust do app (`src/lib.rs` do plugin). */
@TauriPlugin(permissions = [Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = "avisos")])
class CelularPlugin(private val activity: Activity) : Plugin(activity) {
  companion object {
    /** Extra com o que abrir: o id de um pedido ou [CONVERSA]. */
    private const val ABRIR = "zylos_abrir"
    const val CONVERSA = "conversa"
    private const val CANAL = "zylos_pedidos"
    private const val MAX_TEXTO = 20_000
    private const val MAX_ID = 200

    fun intentDoApp(contexto: Context, abrir: String?): Intent? =
      contexto.packageManager.getLaunchIntentForPackage(contexto.packageName)
        ?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        ?.putExtra(ABRIR, abrir)

    fun abrirApp(contexto: Context, abrir: String?): PendingIntent? = intentDoApp(contexto, abrir)?.let {
      val opcoes = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
      PendingIntent.getActivity(contexto, abrir.hashCode(), it, opcoes)
    }
  }

  /** Eventos antes de o Rust ouvir (partida a frio): vale o último de cada. Só na thread principal. */
  private val guardados = mutableMapOf<String, JSObject>()

  override fun load(webView: WebView) {
    ServicoAcessibilidade.aoMudar = { ligado -> avisarRust("servico", JSObject().put("ligado", ligado)) }
    ServicoPrimeiroPlano.aoParar = { avisarRust("parar", JSObject()) }
    val historico = activity.intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
    if (!historico) receber(activity.intent)
    activity.runOnUiThread { respeitarBarras() }
  }

  /** O Tauri desenha atrás das barras do Android: as abas ficariam sob os botões e o teclado cobriria o campo. */
  private fun respeitarBarras() {
    val raiz = activity.findViewById<View>(android.R.id.content) ?: return
    ViewCompat.setOnApplyWindowInsetsListener(raiz) { v, insets ->
      val b = insets.getInsets(Type.systemBars() or Type.displayCutout() or Type.ime())
      v.setPadding(b.left, b.top, b.right, b.bottom)
      WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(raiz)
  }

  override fun onNewIntent(intent: Intent) = receber(intent)

  private fun receber(intent: Intent) {
    intent.getStringExtra(ABRIR)?.let {
      avisarRust("abrir", JSObject().put("id", it.take(MAX_ID)))
    }
    if (intent.action == Intent.ACTION_SEND || intent.action == Intent.ACTION_ASSIST) {
      val texto = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.take(MAX_TEXTO)?.toString()
      if (!texto.isNullOrBlank()) avisarRust("compartilhado", JSObject().put("texto", texto))
    }
    // A mesma activity recriada (tela girada) não entrega o texto de novo.
    intent.removeExtra(ABRIR)
    intent.removeExtra(Intent.EXTRA_TEXT)
  }

  private fun avisarRust(evento: String, dados: JSObject) {
    if (hasListener(evento)) trigger(evento, dados) else guardados[evento] = dados
  }

  @Command
  override fun registerListener(invoke: Invoke) {
    super.registerListener(invoke)
    guardados.keys.filter { hasListener(it) }.forEach { evento ->
      guardados.remove(evento)?.let { trigger(evento, it) }
    }
  }

  @Command
  fun estado(invoke: Invoke) {
    val teclados = activity.servicoDoSistema<InputMethodManager>().enabledInputMethodList
    val nosso = teclados.firstOrNull { it.packageName == activity.packageName }?.id
    val atual = Settings.Secure.getString(activity.contentResolver, Settings.Secure.DEFAULT_INPUT_METHOD)
    invoke.resolve(
      JSObject()
        .put("servico", ServicoAcessibilidade.ativo != null)
        .put("teclado_ligado", nosso != null)
        .put("teclado_atual", nosso != null && nosso == atual)
        .put("notificacoes", NotificationManagerCompat.from(activity).areNotificationsEnabled())
        .put("primeiro_plano", ServicoPrimeiroPlano.ligado)
    )
  }

  @Command
  fun janelas(invoke: Invoke) = comServico(invoke) { servico ->
    servico.janelas { r -> r.fold({ invoke.resolve(it?.let(JSObject::fromJSONObject)) }, { invoke.reject(it.message) }) }
  }

  @Command
  fun executar(invoke: Invoke) = comServico(invoke) { servico ->
    servico.executar(invoke.getArgs().getJSONObject("acao")) { r ->
      r.fold({ invoke.resolve(JSObject().put("dados", it)) }, { invoke.reject(it.message) })
    }
  }

  private fun comServico(invoke: Invoke, bloco: (ServicoAcessibilidade) -> Unit) {
    ServicoAcessibilidade.ativo?.let(bloco) ?: invoke.reject("serviço de acessibilidade desligado")
  }

  @Command
  fun abrirAjustes(invoke: Invoke) {
    val intent = when (val qual = invoke.getArgs().getString("qual")) {
      "acessibilidade" -> Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
      "teclado" -> Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)
      "avisos" -> Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
        .putExtra(Settings.EXTRA_APP_PACKAGE, activity.packageName)
      else -> return invoke.reject("ajuste desconhecido: $qual")
    }
    activity.startActivity(intent)
    invoke.resolve()
  }

  @Command
  fun primeiroPlano(invoke: Invoke) {
    val args = invoke.getArgs()
    try {
      if (args.getBoolean("ligar")) {
        ServicoPrimeiroPlano.ligar(activity, args.getString("titulo"), args.getString("texto"))
      } else {
        ServicoPrimeiroPlano.desligar(activity)
      }
      invoke.resolve()
    } catch (e: IllegalStateException) {
      invoke.reject("abra o app do zylos para ligar o controle")
    }
  }

  @Command
  fun avisar(invoke: Invoke) {
    val args = invoke.getArgs()
    val id = args.getString("id")
    if (!NotificationManagerCompat.from(activity).areNotificationsEnabled()) {
      return invoke.resolve(JSObject().put("mostrado", false))
    }
    val gerente = activity.servicoDoSistema<NotificationManager>()
    val canal = activity.getString(R.string.zylos_canal_pedidos)
    gerente.createNotificationChannel(NotificationChannel(CANAL, canal, NotificationManager.IMPORTANCE_HIGH))
    fun nota(texto: String) = NotificationCompat.Builder(activity, CANAL)
      .setSmallIcon(R.drawable.zylos_aviso)
      .setContentTitle(args.getString("titulo"))
      .setContentText(texto)
    // Na tela bloqueada, sem o nome do bot; e nunca um botão de aprovar.
    val publica = nota(activity.getString(R.string.zylos_aviso_publico)).build()
    gerente.notify(
      id,
      0,
      nota(args.getString("texto"))
        .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
        .setPublicVersion(publica)
        .setContentIntent(abrirApp(activity, id))
        .setAutoCancel(true)
        .build()
    )
    invoke.resolve(JSObject().put("mostrado", true))
  }

  @Command
  fun retirarAviso(invoke: Invoke) {
    activity.servicoDoSistema<NotificationManager>().cancel(invoke.getArgs().getString("id"), 0)
    invoke.resolve()
  }
}
