### 2026-12-26 — F34: tela dos gatilhos (34.12), tela de memória e velocidade (34.13) e ação do GitHub (34.5)

- 🟡 **34.12 — gatilhos na tela e assinatura do GitHub.** Preferências › Gatilhos cria, edita, liga,
  desliga e apaga gatilhos de cada pasta aprovada; `crates/zylos-fluxos/src/gatilhos_editar.rs` muda
  só a entrada pedida e guarda comentários e o resto do arquivo. O endereço do GitHub agora confere a
  assinatura `X-Hub-Signature-256` do corpo. Evidência: `gatilhos_tela` (assinatura certa, errada e
  ausente) e `gatilhos_tipos`, que dispara cada tipo de ponta a ponta com um modelo falso; arquivo
  vigiado acorda o bot em menos de 2 s. Falta: um webhook real do GitHub e o arquivo vigiado no Windows.
- 🟡 **34.13 — memória e velocidade.** Preferências › Memória e velocidade mostra a memória do processo e
  das sessões, fecha as paradas, mede a primeira tecla (30 letras, mediana e p95) e muda as metas.
  Evidência: testes de `hibernacao` e `desempenho_api`, e as duas telas abertas no Chromium pelo
  `zylos-cockpit-navegador`. Limite conhecido: a memória de cada página aberta é uma estimativa fixa de
  40 MB, então com página aberta a tela diz "Fora da meta" mesmo quando o consumo real é menor.
  Falta: medir no desktop.
- 🟡 **34.5 — ação composta do GitHub.** `integracoes/github-action/` instala o binário, sobe um gateway só
  para o job e chama `zylos-cli github atender`: responde a `@zylos` em PR e issue com comentário de
  progresso e saída em JSON, e propõe correção de CI vermelho no ramo do PR. Só atende quem tem escrita no
  repositório, só responde (sem mudar nada) em PR de fork, recusa rodar se o checkout deixou credencial e não envia mudança em
  `.git` nem em workflow. `ZYLOS_PASTAS_DESCARTAVEIS` diz ao gateway que o checkout do job é descartável.
  Uso em `docs/github-action.md`. Evidência: `apps/zylos-cli/tests/github_acao.rs` roda os scripts da ação
  com os binários reais, GitHub e modelo falsos e um repositório git em disco, do comentário ao commit no
  ramo do PR. Falta: o aceite com 20 execuções vermelhas reais e uma versão publicada que tenha o comando.
