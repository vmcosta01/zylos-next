package dev.zylos.celular

import android.os.Build
import android.service.quicksettings.TileService

/** Botão do painel rápido: abre uma conversa nova. Não aprova nem liga nada (ADR-F29-12). */
class Botao : TileService() {
  override fun onClick() {
    if (isLocked) unlockAndRun { abrir() } else abrir()
  }

  @Suppress("DEPRECATION", "StartActivityAndCollapseDeprecated")
  private fun abrir() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      CelularPlugin.abrirApp(this, CelularPlugin.CONVERSA)?.let { startActivityAndCollapse(it) }
    } else {
      CelularPlugin.intentDoApp(this, CelularPlugin.CONVERSA)?.let { startActivityAndCollapse(it) }
    }
  }
}
