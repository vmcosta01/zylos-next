### 2026-12-24 — F28 (provedores): a NVIDIA saiu como fornecedora de modelos

- ✅ Pedido do Victor em 24/12. Saíram a ficha de fábrica `nvidia`, o botão dela na tela de provedores e os endereços `nvidia.com` da lista de saída de rede do `zylos-pensar`. O item 77.9 perdeu o Nemotron.
- ✅ Bot, modelo padrão ou ficha própria que ainda aponte para `nvidia.com`: continua na lista e o resto do `provedores.toml` vale; ao usar, a resposta diz que o provedor saiu e pede outro (`ErroPensar::ProvedorRetirado`, HTTP 422 `provedor-retirado`). Testes: `nvidia_saiu_e_so_quem_a_usa_e_avisado`, `ficha_local_chamada_nvidia_vale`, `nao_grava_ficha_nem_padrao_da_nvidia`, `erros_de_configuracao`.
- A detecção da placa de vídeo (`hardware.rs`) não mudou. Os registros antigos de medições com modelos da NVIDIA ficam como história.
