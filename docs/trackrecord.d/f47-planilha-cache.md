# F47.11 — planilha aberta na memória

- Medido no PC: cada pedido da tela (janela, filtro) relia o `.xlsx` inteiro, uns 7 s numa planilha de 100 mil linhas (build de teste). A rolagem ia engasgar.
- Agora o gateway guarda até 3 planilhas abertas e confere data e tamanho do arquivo antes de reaproveitar. Uma mudança que falha no meio não volta para a memória. O desfazer tira a planilha da memória antes de trocar o arquivo.
- Teste: `cargo test -p zylos-gateway --lib planilhas_api`.
- Revisão: Fable 5.2 (GhostCLI). Aplicados: lock envenenado recuperado, desfazer esquece a cópia.
