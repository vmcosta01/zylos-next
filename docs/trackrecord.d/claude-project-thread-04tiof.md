### 2026-12-29 — 90.5: títulos das Preferências na língua da tela (defeito 280)

- Com a tela em inglês, os títulos das 28 seções de Preferências e os cinco rótulos de notificação ficavam em português: o texto ia fixo para o componente. Agora passam por `t!`, em `apps/zylos-cockpit/src/components/preferencias.rs`.
- O teste `textos_da_tela_passam_pela_traducao` não olhava título dado a componente nem rótulo dado a função. Agora olha: contra o arquivo antigo ele acusa os 33 textos, e no resto do cockpit não achou outro.
- Falta ver a tela em inglês no navegador.
