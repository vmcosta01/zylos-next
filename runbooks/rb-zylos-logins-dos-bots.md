# Runbook: Logins dos bots no navegador
**Data:** 2026-12-28 · **Escopo:** Dar a um bot o login de um site, numa janela do Chrome só dele ou por cópia do navegador da pessoa, pela extensão do zylos (F32.14).
**Público:** Quem usa, opera e conserta os logins dos bots.

## Visão Geral

A pessoa escolhe um bot e um site em Preferências, "Logins dos bots". Abre uma janela do Chrome só daquele login; ela entra no site com a própria senha e fecha a janela. Depois, quando aquele bot abre aquele site, a página já vem com o login.

Quem já entrou no site no próprio Chrome ou Edge pode mandar uma cópia desse login: pede em Preferências e confirma no painel da extensão.

Cada login é uma pasta, `<dados>/navegador-bots/<id>/`, com o registro `login.json` (bot, site e data) e o perfil do Chrome em `chrome/`. `<dados>` é `ZYLOS_DADOS`, senão `~/.zylos`. A pasta `chrome/` tem sessões abertas: quem a copiar entra nos sites. Não mande essa pasta para ninguém.

O login vale no site e nos subdomínios dele. Bancos, cofres de senha, páginas de login de outros serviços e sites `.jus.br` são recusados.

## Nível Senior

| Decisão | O que é | Por quê |
|---|---|---|
| Nunca ler os arquivos do Chrome da pessoa | A pessoa entra de novo na janela do bot, ou a extensão copia com o sim dela | O Chrome cifra os logins dele para outro programa não os ler, e o zylos não contorna isso |
| Dois sins para copiar | O pedido nasce no aplicativo e o clique é no painel, em até 10 minutos | Uma página ou a própria extensão não consegue pedir a cópia sozinha |
| Permissão só durante a cópia | A extensão pede "cookies" e o site no clique e devolve os dois em seguida | No resto do tempo ela não consegue ler login nenhum |
| Cópia com prazo | No máximo 30 dias, mesmo que o site dê mais | Um login esquecido no bot vence sozinho |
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
- `crates/zylos-extensao-nucleo/src/cookies.rs`: o que é do site; a extensão e o servidor usam a mesma regra.
- `apps/zylos-extensao/src/login.rs`: o botão "Copiar login" do painel.
- `apps/zylos-gateway/src/logins_dos_bots.rs`: rotas, só para quem administra a instalação.
- `apps/zylos-cockpit/src/components/logins_painel.rs`: a tela.

Rotas:

- GET `/api/v1/navegador/logins`
- POST `/api/v1/navegador/logins` com `{"bot": "...", "site": "..."}`
- DELETE `/api/v1/navegador/logins/:id`
- POST `/api/v1/navegador/logins/copia` com `{"bot": "...", "site": "..."}`: deixa a cópia esperando a extensão
- GET `/api/v1/extensao/logins`: as cópias que esperam; é o que o painel mostra
- POST `/api/v1/extensao/logins` com `{"id": "...", "cookies": [...]}`: a entrega, aceita uma vez por pedido

Testar: `cargo test -p zylos-ferramentas --all-features navegador::logins` (usa um Chrome de verdade, com site e cookies de mentira). A cópia inteira, do aplicativo ao perfil do bot, está na suíte da extensão (`docs/extensao-navegador.md`, "Testes de ataque").

## Nível Junior

Dar o login:

1. Abrir Preferências, "Logins dos bots".
2. Escolher o bot, escrever o site (`exemplo.com.br`) e confirmar.
3. Na janela que abrir, entrar no site.
4. Fechar a janela. Enquanto ela estiver aberta, o bot espera.

Copiar o login do próprio navegador:

1. Ligar a extensão do zylos, se ainda não estiver ligada.
2. Em "Logins dos bots", escolher o bot, escrever o site e clicar em "Copiar do meu navegador".
3. No painel da extensão, clicar em "Copiar login" e aceitar a pergunta do navegador.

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
| "ligue antes a extensão do zylos" | A extensão não foi ligada | Preferências, "Extensão do navegador" | Instalar e clicar em "Sim, ligar" |
| O painel não mostra "Copiar login" | Passaram os 10 minutos, ou o painel está fechado | Ver se a lista ainda diz "esperando a cópia" | Pedir de novo |
| "não há login de ... para copiar neste navegador" | A pessoa não entrou no site neste navegador | Abrir o site e olhar | Entrar no site e copiar de novo |
| Copiou, mas o bot vê a página sem login | O site prende o login ao navegador de origem | "Entrar de novo" e olhar a janela | Entrar pela janela do bot |
| O bot ficou sem os logins depois de restaurar uma cópia | A cópia de segurança não leva os logins | Lista vazia em Preferências | Dar os logins de novo |

## Limites conhecidos

- O zylos não enxerga ação que o JavaScript do site prendeu a um link comum.
- Cookies que o site guarda separados por página de origem (particionados) não vão na cópia.
- A cópia pela extensão ainda não foi usada no Windows, no Edge nem num site de verdade. No Windows, a janela e a entrega da cópia passaram nos testes com um site de mentira.
- Se o navegador anterior não soltar a pasta em 10 segundos, o zylos tenta abrir assim mesmo e mostra o erro do navegador.

## Ver também

- [Runbook: conversa no cockpit e CLI (zylos)](rb-zylos-chat.md)
- [Runbook: Extensão do zylos no Chrome e no Edge](rb-zylos-extensao.md)
