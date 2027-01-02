//! Ferramentas de desenvolvimento do zylos-next, no padrão xtask (regra 7: tudo em Rust).
//!
//! `cargo xtask <comando> [argumentos]`. Cada comando substitui um script antigo em Python ou
//! JavaScript; `cargo xtask ajuda` lista todos.

#![forbid(unsafe_code)]

mod aneis;
mod capturas;
mod casos;
mod celular_android;
mod cobertura;
mod deriva;
mod docs;
mod documentos_por_item;
mod dubles;
mod estado_real;
mod extensao;
mod guardas;
mod icones;
mod imagem_diff;
mod leituras;
mod manifesto;
mod notas_pr;
mod novidades;
mod olhar;
mod orcamento;
mod origem;
#[cfg(test)]
mod pausas;
mod piso_elf;
mod plugins;
mod proibidos;
mod provas;
mod quarentena;
mod rodaram;
mod saidas;
mod simulados;
mod skills;
mod soltas;
mod telas_mobile;
#[cfg(test)]
mod temporarios;
mod trackrecord;
mod trava_tela;
mod travas;
mod variaveis;
mod wasm_peso;

use std::path::PathBuf;

use anyhow::{bail, Context, Result};

const AJUDA: &str = "\
cargo xtask <comando>

  telas-mobile [--fonte ARQ.ttf] [--conferir]
      Gera evals/mobile/telas/<nome>.xml e .png a partir de telas.yaml (F29, 29.D1). Com
      --conferir, falha se os arquivos estiverem desatualizados.

  migrar-skills [--saida skills/index.json] <pasta>...
      Varre SKILL.md nas pastas, lê o frontmatter YAML e grava o index.json do zylos-skills.
      Substitui scripts/migrate_skills.py.

  icones [--conferir]
      Gera apps/zylos-cockpit/fonts/phosphor.css e phosphor-subset.woff2 só com os ícones de
      apps/zylos-cockpit/icones/lista.txt. Com --conferir, falha se os arquivos estiverem
      desatualizados. Substitui apps/zylos-cockpit/scripts/build-icons.py.

  wasm-peso <arquivo.wasm> [--top N]
      Quanto cada crate pesa no .wasm (corpo das funções, agrupado pelo crate dono).
      Substitui scripts/wasm-size.mjs.

  capturas [--url URL] [--saida PASTA] [--api URL] [--saude-falsa] [--navegador CAMINHO]
             [--dist PASTA] [--comparar PASTA [--aprovar] [--imprimir-novas] [--do-log ARQUIVO]
             [--execucao N]]
      Capturas de tela do cockpit pelo Chrome (CDP): uma sem gateway e uma por aba.
      --aprovar e --do-log exigem --execucao (número da execução do CI que vira foto aprovada).
      Substitui docs/assets/screenshots/capture-cockpit-screenshots.js.
      Pega a trava de tela antes (ver trava-tela).

  trava-tela [--nome X] [--espera SEGUNDOS] -- COMANDO ARGS...
      Trava de tela no PC (F59.10): roda o COMANDO só quando nenhum outro teste que abre janela
      está rodando; quem espera vê uma vez 'esperando o teste X'; trava de processo morto é
      tomada. Ex.: cargo xtask trava-tela --nome desktop-e2e -- cargo run -p zylos-desktop-e2e

  orcamento [--orcamentos ARQ] [--tsv ARQ] [--gateway BIN] [--daemon BIN] [--rapido]
      Orçamento de desempenho (F59.2): mede gateway e daemon de fora do processo, compara
      com docs/orcamentos.toml, acrescenta ao TSV e falha se passou do limite.
  orcamento --antes PASTA --depois PASTA [--rodadas N] [--rapido]
      Compara duas versões (F62.8): rodadas alternadas, diferença contra o ruído da máquina.

  extensao [--saida PASTA]
      Confere e monta a extensão do navegador (F87) em target/extensao/pasta, pronta para
      instalar. Precisa do wasm-bindgen-cli na versão do Cargo.lock.

  plugins [--conferir]
      Compila os plugins de skill de exemplo (crates/zylos-sandbox/plugins/*) para
      wasm32-unknown-unknown e grava o componente em crates/zylos-sandbox/tests/plugins/.

  celular-android
      Acerta o projeto Android gerado pelo `cargo tauri android init` (29.E1): sem backup, sem
      tráfego em claro para fora do aparelho, filtros de compartilhar e de assistente.

  links
      Procura links relativos quebrados em todos os .md (também roda em `cargo test -p xtask`).

  indice [--conferir]
      Gera docs/INDICE.md com todos os documentos do repositório, por seção. Com --conferir,
      falha se o índice estiver desatualizado.

  deriva [--base] [--relatorio ARQ.md] [--json ARQ.json]
      Auditor de deriva entre documento e código (F33, 33.16): caminhos, linhas, pacotes,
      binários, comandos do xtask, rotas do gateway e referências dos runbooks YAML. Falha se
      aparecer erro que não está em docs/deriva/base.txt; --base regrava a linha de base.

  trackrecord [--gerar] [--base]
      Confere o docs/TRACKRECORD.md (F59, 59.1): linha quebrada, status fora da lista, 🟡 sem
      local do código ou sem «aceite:», ✅ sem evidência, ⬜ mexido sem bloqueio, resumo diferente
      da soma das linhas. Linhas antigas em docs/deriva/trackrecord-base.txt (catraca). --gerar
      regrava o resumo a partir das linhas; --base regrava a lista.

  cobertura [--base]
      Todo pacote de crates/ e apps/ precisa ser citado por um documento de runbooks/,
      playbooks/ ou docs/soar/; exceções com motivo em docs/deriva/sem-runbook.txt (catraca).
      Também roda em `cargo test -p xtask`. --base regrava a lista.

  documentos
      Todo item do TRACKRECORD com código, e todo item entregue em docs/trackrecord.d/, aponta em
      docs/deriva/documentos-por-item.txt o runbook, playbook, POP, POT ou SOAR que o explica,
      e o documento cita o item. Também roda em `cargo test -p xtask`.

  quarentena --base <Cargo.lock antigo> [--lock Cargo.lock]
      Falha se uma versão de dependência que entrou no Cargo.lock foi publicada no
      crates.io há menos de 72 h (F35.11). Exceções com motivo em quarentena.toml.

  aneis [--base]
      Anéis de confiança entre crates (F58.6): o anel 0 de aneis.toml só pode depender da
      base, sem dependência de git nem proc-macro ou build.rs novos. --base regrava as listas.

  guardas [--rodar] [--so NOME] [--relatorio ARQ.md]
      Catálogo de guardas (guardas.toml) para teste de mutação (F58.8). Sem --rodar, confere que
      cada trecho do catálogo existe; com --rodar, aplica cada mutação, roda os testes do crate e
      lista as guardas mortas (mutação que nenhum teste pegou).

  piso-elf --alvo NOME [--piso ARQ] BINARIO...
      O programa de Linux não exige glibc, libstdc++ nem libgcc mais novas que o piso
      declarado em `deploy/piso-linux.toml`.
  rodaram --log ARQ [--minimos ARQ] [--sobras PASTA]
      O log dos testes prova que as suítes de `docs/testes-minimos.toml` rodaram de verdade
      e, com --sobras, que a rodada não deixou lixo na pasta temporária.
  estado
      `docs/estado.toml` aponta código e provas que existem, e nenhuma área diz faltar o
      que o TRACKRECORD já dá por pronto.
  novidades [--conferir]
      Copia as entradas mais novas de `docs/NOVIDADES.md` para o README e o guia inicial.
  simulados [--abertas ARQ]
      Todo `// SIMULADO:` em apps/*/src e crates/*/src cita a issue (#N) que tira a simulação
      (CÓRTEX C9). Com --abertas (um número por linha, do noturno), a issue tem de estar aberta.
      Simulação só de teste usa `SIMULADO(teste):`.

  manifesto [--base]
      Manifesto SHA-256 dos arquivos críticos em .github/manifesto.sha256 e ações presas por
      SHA nos workflows que rodam no PC (F58.7). --base regrava o manifesto.

  olhar --corpo ARQ --base REF [--exigir]
      Confere o bloco «o que o Victor precisa olhar» no corpo do PR (F58.3) contra os
      arquivos mudados desde REF.

  proibidos [--base REF]
      As linhas acrescentadas desde REF (padrão: origin/$GITHUB_BASE_REF ou origin/master)
      não podem ter termo de .github/proibidos.sha256 (F45.7); mostra só arquivo:linha.

  casos [--desde <ref>] [--json]
      Os casos ao vivo (examples/NN_*) tocados pelo diff desde <ref> (padrão origin/master),
      pelos crates que cada um usa e as dependências deles (F57.16).
      `casos --normalizar <arquivo>` mostra a saída com data, hora, PID, caminho e id
      trocados por marcas (`<sid:1>` pela ordem).

  travas [--corpo ARQ]
      Bug em duas fases (F58.10): marcas trava, trava-teste e raiz-teste (prefixo zylos:,
      com o número da issue). Toda trava tem issue e teste; com o corpo do PR, «Mitiga» exige
      a trava e o teste, e «Corrige» exige que a trava saia e o teste vire raiz-teste.

  provas --base REF    a especificação formal de zylos-provado não fica mais fraca (F58.14)

  variaveis [--base]
      toda ZYLOS_ do código está no registro do que nasce desligado
      (apps/zylos-gateway/recursos.toml) ou em docs/deriva/variaveis-fora-da-tela.txt
      com o motivo (90.5). `--base` acrescenta o que falta para você escrever o motivo.
  leituras [--gravar]
      Varre os .rs do git fora de tests/, examples/, benches/, arquivo/ e xtask/ e confere as
      leituras de ambiente e de pasta pessoal contra .github/leituras.txt (75.14). Com
      --gravar, reescreve a lista com o que há hoje.

  soltas [--base] [--desde REF]
      Trava de peça que ninguém usa (F90, 90.1): função ou constante pública que só aparece na
      própria definição, em teste ou em exemplo reprova. As antigas ficam em
      docs/deriva/pecas-soltas.txt, que só encolhe: --base tira as resolvidas e --desde reprova
      linha que não estava em REF. De propósito: `// peça solta: motivo` acima dela.

  saidas [--gravar]
      Função de produção que usa a rede sem deixar recibo reprova, salvo exceção com motivo em
      crates/zylos-egress/saidas-sem-recibo.txt (54.3 e 90.2). A exceção vale para uma função só.
      --gravar tira as que sobraram e acrescenta as que faltam para você escrever o motivo.

  origem [--diff ARQ]
      Tabelas de porte do assimilador (F59.9): confere os PORTE.toml dos plugins e mostra o
      resumo; com o `git diff` do projeto de origem, diz que parte portada cada mudança afeta.

  ajuda
      Mostra esta lista.
";

/// Raiz do repositório (a pasta acima de `xtask/`).
pub(crate) fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Tira `--nome valor` de `args` e devolve o valor.
pub(crate) fn opcao(args: &mut Vec<String>, nome: &str) -> Result<Option<String>> {
    let Some(i) = args.iter().position(|a| a == nome) else {
        return Ok(None);
    };
    if i + 1 >= args.len() {
        bail!("{nome} precisa de um valor");
    }
    let v = args.remove(i + 1);
    args.remove(i);
    Ok(Some(v))
}

/// Tira a chave `--nome` de `args` e diz se ela estava lá.
pub(crate) fn chave(args: &mut Vec<String>, nome: &str) -> bool {
    match args.iter().position(|a| a == nome) {
        Some(i) => {
            args.remove(i);
            true
        }
        None => false,
    }
}

fn main() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print!("{AJUDA}");
        return Ok(());
    }
    let comando = args.remove(0);
    match comando.as_str() {
        "migrar-skills" => skills::rodar(args),
        "icones" => icones::rodar(args),
        "wasm-peso" => wasm_peso::rodar(args),
        "piso-elf" => piso_elf::rodar(args),
        "plugins" => plugins::rodar(args),
        "links" => docs::rodar_links(args),
        "indice" => docs::rodar_indice(args),
        "deriva" => deriva::rodar(args),
        "cobertura" => cobertura::rodar(args),
        "documentos" => documentos_por_item::rodar(),
        "trackrecord" => trackrecord::rodar(args),
        "casos" => casos::rodar(args),
        "celular-android" => celular_android::rodar(args),
        "quarentena" => quarentena::rodar(args),
        "aneis" => aneis::rodar(args),
        "olhar" => olhar::rodar(args),
        "proibidos" => proibidos::rodar(args),
        "travas" => travas::rodar(args),
        "leituras" => leituras::rodar(args),
        "variaveis" => variaveis::rodar(args),
        "soltas" => soltas::rodar(args),
        "saidas" => saidas::rodar(args),
        "origem" => origem::rodar(args),
        "provas" => provas::rodar(args),
        "manifesto" => manifesto::rodar(args),
        "extensao" => extensao::rodar(args),
        "guardas" => guardas::rodar(args),
        "rodaram" => rodaram::rodar(args),
        "simulados" => simulados::rodar(args),
        "estado" => estado_real::rodar(args),
        "novidades" => novidades::rodar(args),
        "telas-mobile" => telas_mobile::rodar(args),
        "trava-tela" => trava_tela::rodar(args),
        "capturas" => tokio::runtime::Runtime::new()
            .context("runtime do tokio")?
            .block_on(capturas::rodar(args)),
        "orcamento" => tokio::runtime::Runtime::new()
            .context("runtime do tokio")?
            .block_on(orcamento::rodar(args)),
        "ajuda" | "help" | "--help" | "-h" => {
            print!("{AJUDA}");
            Ok(())
        }
        outro => bail!("comando desconhecido: {outro}\n\n{AJUDA}"),
    }
}
