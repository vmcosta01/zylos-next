package dev.zylos.celular

import android.inputmethodservice.InputMethodService
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.view.KeyEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import dev.zylos.celular.plugin.R
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit

/**
 * Teclado sem teclas: só escreve o que o serviço pede, onde o `ACTION_SET_TEXT` falha (páginas
 * web, campos próprios do app). Não lê o que a pessoa digita em outro teclado.
 */
class Teclado : InputMethodService() {
  companion object {
    /** Só enquanto há um campo de texto ligado. */
    @Volatile
    var ativo: Teclado? = null
      private set

    private const val ESPERA_S = 3L
    private const val MUITO = 10_000
  }

  override fun onStartInput(campo: EditorInfo?, reiniciando: Boolean) {
    super.onStartInput(campo, reiniciando)
    ativo = this.takeIf { campo != null && campo.inputType != InputType.TYPE_NULL }
  }

  override fun onFinishInput() {
    soltar()
    super.onFinishInput()
  }

  override fun onDestroy() {
    soltar()
    super.onDestroy()
  }

  private fun soltar() {
    if (ativo === this) ativo = null
  }

  override fun onCreateInputView(): View {
    val margem = (16 * resources.displayMetrics.density).toInt()
    return LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      setPadding(margem, margem, margem, margem)
      addView(TextView(context).apply { setText(R.string.zylos_teclado_aviso) })
      addView(
        Button(context).apply {
          setText(R.string.zylos_teclado_trocar)
          setOnClickListener {
            if (!switchToPreviousInputMethod()) {
              servicoDoSistema<InputMethodManager>().showInputMethodPicker()
            }
          }
        }
      )
    }
  }

  fun digitar(texto: String) = noCampo { it.commitText(texto, 1) }

  fun limpar() = noCampo {
    it.performContextMenuAction(android.R.id.selectAll)
    it.commitText("", 1)
    // Campo que ignora o "selecionar tudo": apaga em volta do cursor.
    it.deleteSurroundingText(MUITO, MUITO)
  }

  fun apagar() = noCampo {
    if (it.getSelectedText(0).isNullOrEmpty()) it.deleteSurroundingTextInCodePoints(1, 0) else it.commitText("", 1)
  }

  fun enter() = noCampo {
    val opcoes = currentInputEditorInfo?.imeOptions ?: 0
    val acao = opcoes and EditorInfo.IME_MASK_ACTION
    val semAcao = opcoes and EditorInfo.IME_FLAG_NO_ENTER_ACTION != 0 ||
      acao == EditorInfo.IME_ACTION_NONE || acao == EditorInfo.IME_ACTION_UNSPECIFIED
    if (semAcao) {
      it.sendKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ENTER)) &&
        it.sendKeyEvent(KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ENTER))
    } else {
      it.performEditorAction(acao)
    }
  }

  /** A conexão com o campo só pode ser usada na thread principal; quem chama espera fora dela. */
  private fun noCampo(bloco: (InputConnection) -> Boolean): Boolean {
    val pronto = CompletableFuture<Boolean>()
    Handler(Looper.getMainLooper()).post {
      // Prazo vencido = quem chamou já seguiu por outro caminho: não escreve duas vezes.
      if (!pronto.isDone) {
        pronto.complete(
          try {
            currentInputConnection?.let(bloco) ?: false
          } catch (e: RuntimeException) {
            false
          }
        )
      }
    }
    return try {
      pronto.get(ESPERA_S, TimeUnit.SECONDS)
    } catch (e: Exception) {
      !pronto.complete(false) && pronto.getNow(false)
    }
  }
}
