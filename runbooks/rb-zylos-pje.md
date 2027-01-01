# RB-zylos-pje: ler processos do PJe pelo serviço oficial (85.1 e 85.2)

**Versão:** 1.0
**Data:** 2026-12-25
**Fase:** F85, itens 85.1 e 85.2
**Componentes:** `crates/zylos-juridico/src/mni.rs`, `crates/zylos-juridico-ferramentas/src/pje/`, `apps/zylos-gateway/src/pje_api.rs`, `apps/zylos-cockpit/src/components/pje_cartao.rs`
**Status:** provado só contra um servidor simulado. A leitura num tribunal de verdade fica para o fim do projeto.

---

## 1. O que é

- **`juridico.pje` (85.1).** O bot lê a capa, as partes, as movimentações e os documentos de um
  processo pelo MNI, o serviço que o tribunal oferece para sistemas externos.
- **`juridico.autos` com `processo` (85.2).** Os documentos lidos entram no índice dos autos. A
  busca devolve o trecho com o documento, a página e a linha, sem voltar ao tribunal. Consultar de
  novo só baixa o que ainda não entrou, até 20 documentos por vez. Para ler peça por peça, conferir
  o que ficou sem leitura e montar a ordem de leitura, veja a seção 9 do `rb-zylos-juridico.md`.

O que ele não faz, de propósito: listar avisos, abrir o teor de intimação e protocolar. Essas
operações não existem no código. Documento cujo nome parece uma intimação ou citação aparece na
lista, mas não é baixado: abra no PJe.

## 2. Configurar

Na aba **Tokens e cofre**, cartão **Processos do PJe**:

| Chave no cofre | O que é |
|---|---|
| `PJE_CPF` | o CPF do acesso ao PJe |
| `PJE_SENHA` | a senha do PJe |
| `PJE_URL_1G` | o endereço do serviço MNI do 1º grau, informado pelo tribunal |
| `PJE_URL_2G` | o do 2º grau |

O zylos não traz endereço de fábrica. No TJES, a descrição do serviço abria sem senha em 25/12/2026
em `https://pje.tjes.jus.br/pje/intercomunicacao` (1º grau) e `https://pje.tjes.jus.br/pje2g/intercomunicacao`
(2º grau); a consulta com senha ainda não foi feita. Só vale endereço `https` terminado em
`.jus.br`, e o tribunal do número tem de ser o do endereço.

Dê ao bot as ferramentas `juridico.pje` e `juridico.autos`.

## 3. Quando algo para

1. **"O tribunal recusou o CPF ou a senha."** O zylos faz uma tentativa e para, para o acesso não
   ser bloqueado. Nenhum bot consegue tentar de novo. Confira os dados no cofre e aperte **Tentar de
   novo**. A trava fica em `<dados do zylos>/pje/<tenant>/trava.json`.
2. **"Consulta travada."** É a mesma trava, ainda ligada. Nada saiu para o tribunal.
3. **O processo é sigiloso, ou o tribunal não informou o nível.** Libere aquele número no cartão,
   com o motivo. Fica registrado quem liberou e quando. **Revogar** fecha o acesso também ao que já
   foi guardado. O texto que vai a um modelo passa pela máscara do sigilo (66.11).
4. **"O tribunal respondeu uma página comum, não o serviço."** Não é erro de senha: é bloqueio de
   acesso ou manutenção. Peça ao tribunal o
   credenciamento. O zylos não contorna bloqueio. Certificado digital na conexão ainda não é aceito.
5. **"O tribunal não listou documento nenhum."** Há versões do PJe que não mandam a lista. Não conclua que
   o processo não tem documentos.
6. **Documento sem texto.** É imagem ou digitalização: foi guardado, mas a busca não o alcança.
   Um PDF guardado sem texto numa versão antiga do zylos é relido ao ler o processo de novo, sem
   baixar outra vez.
7. **"63.10" ao mandar o texto ao modelo.** Regra que já existia: número de processo que não corre em
   segredo só vai a modelo que roda no computador. No sigiloso liberado, o número, as partes e a OAB
   vão trocados por marcas. Nome de uma palavra só (algumas empresas) a máscara não reconhece.

## 4. Onde ficam os dados

`<dados do zylos>/pje/<tenant>/processos/<número>/<grau>g/`, fora do espaço de trabalho dos bots.
As liberações e revogações ficam em `liberacoes.json` e no histórico `liberacoes.log.jsonl`. Para
apagar um processo lido, apague a pasta do número.

## 5. Conferir

```bash
cargo test -p zylos-juridico mni
cargo test -p zylos-juridico-ferramentas pje
cargo test -p zylos-gateway --lib pje_api
cargo test -p zylos-agente --lib mascara_provedor
```

## Ver também

- [RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)](rb-zylos-juridico.md)
- [Runbook: prazos, DJEN, processos, autos, sigilo, prescrição (zylos)](rb-zylos-prazos-e-processos.md)
