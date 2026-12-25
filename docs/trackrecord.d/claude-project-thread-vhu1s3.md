### 2026-12-25 — F78.6: lista de aplicativos liberados no Windows (defeito 128)

- 🟡 78.6 O teste no PC com modelo real passou (confirmado, incerto e contrariado); a parada da
  sequência foi provada com cliques gravados. O teste achou o defeito 128, corrigido aqui e à
  espera de nova rodada no PC. **128:** a tela pede o nome do programa (`excel`), mas no Windows
  a comparação era com a descrição do arquivo ("Microsoft Excel", "Bloco de notas"), e nada era
  liberado. Agora vale o nome do executável, igual, ou o nome que o sistema mostra, com ou sem o
  fabricante (`word` libera "Microsoft Word").
- A lista ficou mais estreita em dois pontos: o nome casa só como palavra inteira (`notepad` não
  libera o Notepad++), e só o fabricante (`microsoft`, `windows`) não libera nada; a tela recusa
  salvar com um nome desses e diz por quê.
- Limite conhecido: a lista compara nomes, não assinatura (escrito no `SECURITY.md`).
- Testes: regras do controle do computador em Rust; a leitura do nome do executável só roda no
  Windows. Escrito por Claude Opus 5.6, revisado por `gpt-6-astra`.
