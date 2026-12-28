# Runbook: Logins dos bots no navegador
**Data:** 2026-12-28 · **Escopo:** Dar a um bot o login de um site, numa janela do Chrome só dele (F32.14). Não cobre copiar o login do navegador da pessoa pela extensão, ainda não feito.
**Público:** Quem usa, opera e conserta os logins dos bots.

## Visão Geral

A pessoa escolhe um bot e um site em Preferências, "Logins dos bots". Abre uma janela do Chrome só daquele login; ela entra no site com a própria senha e fecha a janela. Depois, quando aquele bot abre aquele site, a página já vem com o login.

Cada login é uma pasta, `<dados>/navegador-bots/<id>/`, com o registro `login.json` (bot, site e data) e o perfil do Chrome em `chrome/`. `<dados>` é `ZYLOS_DADOS`, senão `~/.zylos`. A pasta `chrome/` tem sessões abertas: quem a copiar entra nos sites. Não mande essa pasta para ninguém.

O login vale no site e nos subdomínios dele. Bancos, cofres de senha, páginas de login de outros serviços e sites `.jus.br` são recusados.

## Nível Senior

| Decisão | O que é | Por quê |
|---|---|---|
| Janela própria, sem copiar do Chrome da pessoa | A pessoa entra de novo, no perfil do bot | O Chrome cifra os logins dele para outro programa não os ler |
| Uma pasta por bot e site | Nada é dividido entre logins | Apagar o login é apagar a pasta, e um site não alcança o outro |
| Janela da pessoa sem porta de depuração | O zylos não se liga à janela em que ela digita a senha | A senha não passa pelo zylos |
| Página presa ao site | Saiu do site, a ação é negada e a página fecha | O login não acompanha o bot a outro lugar |
| Só link comum corre solto | Botão, digitar e Enter pedem aprovação | Com o login aberto, o bot age em nome da pessoa |
| Um dono por pasta | A janela da pessoa tem preferência sobre o bot | Dois Chromes na mesma pasta estragam o perfil |
| Fora da cópia de segurança | `navegador-bots/` não entra no `.zip` | O `.zip` levaria sessões abertas, e o Chrome trava os arquivos em uso |

## Nível Pleno

Peças:

- `crates/zylos-browser/src/janela.rs`: abre a janela da pessoa e marca "Continuar de onde parou" no perfil, sem o que o Chrome esquece login que vale só até fechar.
- `crates/zylos-ferramentas/src/navegador/logins.rs`: guarda, escolhe e apaga logins; controla quem usa cada pasta.
- `crates/zylos-ferramentas/src/navegador.rs`: `conferir_login` (não sair do site) e `risco_no_login` (o que pede aprovação).
- `apps/zylos-gateway/src/logins_dos_bots.rs`: rotas, só para quem administra a instalação.
- `apps/zylos-cockpit/src/components/logins_painel.rs`: a tela.

Rotas:

- GET `/api/v1/navegador/logins`
- POST `/api/v1/navegador/logins` com `{"bot": "...", "site": "..."}`
- DELETE `/api/v1/navegador/logins/:id`

Testar: `cargo test -p zylos-ferramentas --all-features navegador::logins` (usa um Chrome de verdade, com site e cookies de mentira).

## Nível Junior

Dar o login:

1. Abrir Preferências, "Logins dos bots".
2. Escolher o bot, escrever o site (`exemplo.com.br`) e confirmar.
3. Na janela que abrir, entrar no site.
4. Fechar a janela. Enquanto ela estiver aberta, o bot espera.

Entrar de novo, quando o site pedir: na lista, "Entrar de novo".

Tirar o login: na lista, "Apagar". Isso apaga a pasta neste computador; para encerrar também no site, use o "sair de todos os aparelhos" do próprio site.

## Diagnóstico

| Sintoma | Causa provável | Como conferir | O que fazer |
|---|---|---|---|
| "a janela abriu e fechou na mesma hora" | O zylos roda sem tela, ou outro Chrome segura a pasta | Ver se o zylos roda como serviço ou em servidor | Abrir o zylos pelo aplicativo; fechar a outra janela de login |
| "a janela de login de ... está aberta" | A pessoa ainda não fechou a janela | Procurar a janela do Chrome | Terminar de entrar e fechar |
| O bot vê a página sem login | Login vencido, ou site que só lembra até fechar o navegador | "Entrar de novo" e olhar a janela | Entrar de novo, marcando "manter conectado" no site |
| "este login só vale em ..." | O site mandou a página para outro endereço, em geral para entrar de novo | "Entrar de novo" e olhar a janela | Entrar de novo |
| O site é recusado ao criar | Banco, cofre, página de login ou `.jus.br` | `crates/zylos-extensao-nucleo/src/sites.rs` | Não há como liberar; é de propósito |
| O bot ficou sem os logins depois de restaurar uma cópia | A cópia de segurança não leva os logins | Lista vazia em Preferências | Dar os logins de novo |

## Limites conhecidos

- O zylos não enxerga ação que o JavaScript do site prendeu a um link comum.
- No Edge e no Windows, a permanência do login que vale só até fechar o navegador ainda não foi medida.
