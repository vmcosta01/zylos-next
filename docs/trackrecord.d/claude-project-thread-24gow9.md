### 2026-12-27 — C17 (F20): aviso quando o gateway para de dar sinal

- 🟡 **C17** 2 ciclos sem batimento do gateway geram um aviso de prioridade alta, um por episódio.
  - Daemon (`apps/zylos-daemon/src/sentinela.rs`): conta ciclos sem health novo. Avisa também quando o supervisor desiste. O episódio fica em disco, então o daemon reiniciado não repete o aviso, e fecha depois de 30 respostas seguidas. Parada pedida, atualização e primeira subida não avisam.
  - Aviso na tela (`apps/zylos-daemon/src/aviso_sistema.rs`): `WTSSendMessageW` no Windows (o serviço não tem janela), `notify-send` no Linux, `osascript` no macOS. `ZYLOS_AVISO_PARADA=0` desliga.
  - App (`apps/zylos-desktop/src-tauri/src/gateway.rs`): o gateway embutido que vive mas não responde agora avisa (antes só a queda do processo era vista). No externo, uma checagem perdida não derruba mais o estado: cai na segunda.
  - Prova: testes da sentinela, dois testes do app com processo de verdade que cala, e um ensaio no Linux com o daemon real e o gateway de teste (`gateway-falso`): congelado, um aviso; caindo até o supervisor desistir, um aviso, sem repetir ao subir o daemon de novo. O job do Windows congela o gateway do serviço e exige o episódio aberto.
  - aceite: no PC, com o serviço instalado, congelar o gateway e ver a caixa aparecer na tela.
