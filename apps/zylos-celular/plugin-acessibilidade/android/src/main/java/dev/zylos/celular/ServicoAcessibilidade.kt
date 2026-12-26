package dev.zylos.celular

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Path
import android.graphics.Rect
import android.hardware.display.DisplayManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Base64
import android.util.DisplayMetrics
import android.view.Display
import android.view.KeyEvent
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import java.io.ByteArrayOutputStream
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import org.json.JSONArray
import org.json.JSONObject

/** Mensagem pronta para a pessoa. */
class Recusa(mensagem: String) : Exception(mensagem)

typealias Resposta = (Result<JSONObject?>) -> Unit

/**
 * Lê a tela e executa toques a pedido do núcleo em Rust, que já decidiu se pode. Responde uma
 * vez por ação. Nada do que está na tela vai para o log.
 */
class ServicoAcessibilidade : AccessibilityService() {
  companion object {
    @Volatile
    var ativo: ServicoAcessibilidade? = null
      private set

    @Volatile
    var aoMudar: ((Boolean) -> Unit)? = null

    private const val MAX_NOS = 1500
    private const val MAX_PROFUNDIDADE = 60
    private const val MAX_TEXTO = 500
    private const val TOQUE_MS = 60L
    private const val ESPERA_CAPTURA_MS = 400L
    private const val SEM_CAMPO = "nenhum campo com foco"
  }

  // Uma ação por vez e fora da thread principal: a árvore da tela e o PNG demoram.
  private val fila = Executors.newSingleThreadScheduledExecutor()

  /** Pacote e título da última tela com título, enquanto ela ou uma caixa dela está na frente. */
  private var ultimaTela: Pair<String?, String>? = null

  override fun onServiceConnected() {
    ativo = this
    aoMudar?.invoke(true)
  }

  override fun onUnbind(intent: Intent?): Boolean {
    desligar()
    return super.onUnbind(intent)
  }

  override fun onDestroy() {
    desligar()
    fila.shutdown()
    super.onDestroy()
  }

  private fun desligar() {
    if (ativo === this) {
      ativo = null
      aoMudar?.invoke(false)
    }
  }

  override fun onAccessibilityEvent(event: AccessibilityEvent?) {
    tituloAtivo()
  }

  override fun onInterrupt() {}

  fun janelas(responder: Resposta) = naFila(responder) {
    val titulo = tituloAtivo()
    val lista = JSONArray()
    for (janela in windows) {
      lista.put(
        JSONObject()
          .put("pacote", janela.root?.packageName?.toString() ?: "")
          .put(
            "tipo",
            when (janela.type) {
              AccessibilityWindowInfo.TYPE_APPLICATION -> "app"
              AccessibilityWindowInfo.TYPE_INPUT_METHOD -> "teclado"
              AccessibilityWindowInfo.TYPE_SYSTEM -> "sistema"
              else -> "sobreposicao"
            }
          )
      )
    }
    responder(Result.success(JSONObject().put("janelas", lista).put("titulo_ativo", titulo)))
  }

  /**
   * Caixas de diálogo não têm título, e o Android não mostra a tela de trás. Só a caixa que pede um
   * texto herda o título dela: as de confirmação (dar controle total a um app) seguem sem título,
   * e o núcleo as recusa nas Configurações.
   */
  @Synchronized
  private fun tituloAtivo(): String? {
    esquecerCopia()
    val ativa = windows.firstOrNull { it.isActive } ?: return null
    val titulo = ativa.title?.toString()?.takeIf { it.isNotBlank() }
    val raiz = ativa.root
    // No meio de uma troca, ou com o painel do Android aberto, a tela de trás continua a mesma.
    if (raiz == null || ativa.type != AccessibilityWindowInfo.TYPE_APPLICATION) return titulo
    val pacote = raiz.packageName?.toString()
    if (titulo != null || ultimaTela?.first != pacote) {
      ultimaTela = titulo?.let { pacote to it }
      return titulo
    }
    val campo = raiz.findFocus(AccessibilityNodeInfo.FOCUS_INPUT)
    return ultimaTela?.second?.takeIf { campo?.isEditable == true && !campo.isPassword }
  }

  /** O Android guarda uma cópia da tela no processo, que pode ficar para trás. */
  private fun esquecerCopia() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) clearCache()
  }

  /** `acao` no formato de `zylos_celular_canal::Acao`; a resposta são os `dados` dela. */
  fun executar(acao: JSONObject, responder: Resposta) = naFila(responder) {
    val feito = { responder(Result.success(null)) }
    when (val tipo = acao.getString("tipo")) {
      "tela" -> responder(Result.success(tela()))
      "tamanho" -> responder(Result.success(tamanho()))
      "captura" -> capturar(true, responder)
      "tocar" -> {
        val ponto = Path().apply { moveTo(acao.getInt("x").toFloat(), acao.getInt("y").toFloat()) }
        gesto(ponto, TOQUE_MS, responder)
      }
      "deslizar" -> {
        val de = acao.getJSONArray("de")
        val para = acao.getJSONArray("para")
        val caminho = Path().apply {
          moveTo(de.getInt(0).toFloat(), de.getInt(1).toFloat())
          lineTo(para.getInt(0).toFloat(), para.getInt(1).toFloat())
        }
        gesto(caminho, acao.getLong("ms"), responder)
      }
      "digitar" -> {
        digitar(acao.getString("texto"))
        feito()
      }
      "limpar_campo" -> {
        if (Teclado.ativo?.limpar() != true) escrever(campo(), "")
        feito()
      }
      "tecla" -> {
        tecla(acao.getInt("codigo"))
        feito()
      }
      "abrir_app" -> {
        val pacote = acao.getString("pacote")
        abrir(packageManager.getLaunchIntentForPackage(pacote) ?: throw Recusa("o app $pacote não está instalado"))
        feito()
      }
      "abrir_url" -> {
        abrir(Intent(Intent.ACTION_VIEW, Uri.parse(acao.getString("url"))))
        feito()
      }
      "parar_app" -> throw Recusa("o Android não deixa um app encerrar outro")
      else -> throw Recusa("ação desconhecida: $tipo")
    }
  }

  private fun naFila(responder: Resposta, bloco: () -> Unit) {
    val protegido = Runnable {
      try {
        bloco()
      } catch (e: Exception) {
        responder(Result.failure(e as? Recusa ?: Recusa("falha no Android: ${e.javaClass.simpleName}")))
      }
    }
    try {
      fila.execute(protegido)
    } catch (e: java.util.concurrent.RejectedExecutionException) {
      responder(Result.failure(Recusa("serviço de acessibilidade desligado")))
    }
  }

  private fun tela(): JSONObject {
    esquecerCopia()
    val nos = JSONArray()
    // `windows` já vem da janela de cima para a de baixo.
    val raizes = windows.mapNotNull { it.root }
    raizes.forEach { percorrer(it, 0, nos) }
    val retrato = tamanho().put("nos", nos)
    if (raizes.isEmpty()) retrato.put("degradado", "sem árvore")
    return retrato
  }

  private fun percorrer(no: AccessibilityNodeInfo, profundidade: Int, nos: JSONArray) {
    if (nos.length() >= MAX_NOS || profundidade > MAX_PROFUNDIDADE) return
    val r = Rect()
    no.getBoundsInScreen(r)
    if (no.isVisibleToUser && !r.isEmpty) {
      nos.put(
        JSONObject()
          .put("texto", if (no.isPassword) "" else curto(no.text))
          .put("id", no.viewIdResourceName ?: "")
          .put("descricao", curto(no.contentDescription))
          .put("classe", no.className?.toString() ?: "")
          .put("pacote", no.packageName?.toString() ?: "")
          .put("clicavel", no.isClickable)
          .put("ativo", no.isEnabled)
          .put("marcado", no.isChecked)
          .put("senha", no.isPassword)
          .put("focado", no.isFocused)
          .put("limites", JSONArray(listOf(r.left, r.top, r.right, r.bottom)))
      )
    }
    for (i in 0 until no.childCount) {
      no.getChild(i)?.let { percorrer(it, profundidade + 1, nos) }
    }
  }

  private fun curto(texto: CharSequence?) = texto?.take(MAX_TEXTO)?.toString() ?: ""

  /** Tela inteira, já na orientação atual. */
  @Suppress("DEPRECATION")
  private fun tamanho(): JSONObject {
    val m = DisplayMetrics()
    servicoDoSistema<DisplayManager>().getDisplay(Display.DEFAULT_DISPLAY).getRealMetrics(m)
    return JSONObject().put("largura", m.widthPixels).put("altura", m.heightPixels)
  }

  private fun gesto(caminho: Path, ms: Long, responder: Resposta) {
    val g = GestureDescription.Builder()
      .addStroke(GestureDescription.StrokeDescription(caminho, 0, ms))
      .build()
    val cancelado = Recusa("o Android cancelou o gesto")
    val aceito = dispatchGesture(
      g,
      object : GestureResultCallback() {
        override fun onCompleted(gesto: GestureDescription?) = responder(Result.success(null))
        override fun onCancelled(gesto: GestureDescription?) = responder(Result.failure(cancelado))
      },
      null
    )
    if (!aceito) throw cancelado
  }

  private fun campo(): AccessibilityNodeInfo =
    findFocus(AccessibilityNodeInfo.FOCUS_INPUT)?.takeIf { it.isEditable } ?: throw Recusa(SEM_CAMPO)

  private fun digitar(texto: String) {
    if (Teclado.ativo?.digitar(texto) == true) return
    val c = campo()
    // O Android não mostra o que já há num campo de senha: ali o texto troca o anterior.
    val antes = if (c.isPassword || c.isShowingHintText) "" else c.text?.toString() ?: ""
    val inicio = c.textSelectionStart
    val fim = c.textSelectionEnd
    val valido = inicio in 0..antes.length && fim in inicio..antes.length
    escrever(c, if (valido) antes.replaceRange(inicio, fim, texto) else antes + texto)
  }

  private fun escrever(c: AccessibilityNodeInfo, texto: String) {
    val args = Bundle().apply {
      putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, texto)
    }
    if (!c.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args)) {
      throw Recusa("o campo não aceitou o texto")
    }
  }

  private fun tecla(codigo: Int) {
    val certo = when (codigo) {
      KeyEvent.KEYCODE_BACK -> performGlobalAction(GLOBAL_ACTION_BACK)
      KeyEvent.KEYCODE_HOME -> performGlobalAction(GLOBAL_ACTION_HOME)
      KeyEvent.KEYCODE_APP_SWITCH -> performGlobalAction(GLOBAL_ACTION_RECENTS)
      KeyEvent.KEYCODE_ENTER ->
        Teclado.ativo?.enter() == true ||
          campo().performAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_IME_ENTER.id)
      KeyEvent.KEYCODE_DEL -> Teclado.ativo?.apagar() == true || apagarUm()
      else -> throw Recusa("a tecla $codigo não existe pelo serviço de acessibilidade")
    }
    if (!certo) throw Recusa("o Android não aceitou a tecla $codigo")
  }

  private fun apagarUm(): Boolean {
    val c = campo()
    if (c.isPassword) throw Recusa("para apagar uma senha, limpe o campo ou use o teclado do zylos")
    val antes = if (c.isShowingHintText) "" else c.text?.toString() ?: ""
    val ate = c.textSelectionStart.takeIf { it in 0..antes.length } ?: antes.length
    if (ate > 0) escrever(c, antes.removeRange(antes.offsetByCodePoints(ate, -1), ate))
    return true
  }

  private fun abrir(intent: Intent) {
    try {
      startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    } catch (e: android.content.ActivityNotFoundException) {
      throw Recusa("nenhum app abre isso")
    }
  }

  private fun capturar(podeRepetir: Boolean, responder: Resposta) {
    takeScreenshot(
      Display.DEFAULT_DISPLAY,
      fila,
      object : TakeScreenshotCallback {
        override fun onSuccess(foto: ScreenshotResult) = naFila(responder) {
          val png = ByteArrayOutputStream()
          foto.hardwareBuffer.use { buffer ->
            val naPlaca = Bitmap.wrapHardwareBuffer(buffer, foto.colorSpace)
              ?: throw Recusa("não consegui ler a imagem da tela")
            naPlaca.copy(Bitmap.Config.ARGB_8888, false).compress(Bitmap.CompressFormat.PNG, 100, png)
          }
          val texto = Base64.encodeToString(png.toByteArray(), Base64.NO_WRAP)
          responder(Result.success(JSONObject().put("png_base64", texto)))
        }

        override fun onFailure(codigo: Int) = naFila(responder) {
          if (codigo == ERROR_TAKE_SCREENSHOT_INTERVAL_TIME_SHORT && podeRepetir) {
            val denovo = Runnable { naFila(responder) { capturar(false, responder) } }
            fila.schedule(denovo, ESPERA_CAPTURA_MS, TimeUnit.MILLISECONDS)
          } else {
            throw Recusa("o Android não deixou capturar a tela (código $codigo)")
          }
        }
      }
    )
  }
}
