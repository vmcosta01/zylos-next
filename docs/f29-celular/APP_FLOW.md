# APP_FLOW — F29 Celular

**Versão:** 1.2 · **Data:** 2026-12-01 (achados da [revisão A](./REVISAO-A.md)) · Tokens visuais: [DESIGN_SYSTEM.md](../../DESIGN_SYSTEM.md) (sem cor nova). Alvos de toque ≥ 44 px, rótulo em todo botão.

Estados: **C** carregando · **V** vazio · **E** erro · **S** sucesso · **Va** validação · **D** desabilitado.

## 1. Desktop — Preferências › Celular

| Tela / ação | Resposta | Estados |
|---|---|---|
| Abrir Celular | Chave "Permitir acesso do celular" (desligada), lista de aparelhos | C: esqueleto da lista · V: "Nenhum celular pareado" + botão Parear (D enquanto a chave está desligada, com o motivo) · E: "Não deu para ler os aparelhos" + Tentar de novo |
| Ligar a chave | Reinicia o gateway com a porta 3918; mostra os endereços | C: "Ligando…" · E: porta ocupada ("A porta 3918 está em uso por outro programa") · S: "Acesso ligado em 192.168.0.10" |
| Parear | QR + código `ABCD-EFGH` + contagem de 5 min | C · E (QR falhou) · S (aparelho chegou: QR some e o aparelho aparece) · vencido: "O código venceu" + Gerar outro |
| Aparelho pendente | "Pixel 8 quer parear — confira o número 4821 no celular" + Confirmar / Recusar | S: vira aparelho ativo · vencido (2 min): some com "O pedido venceu" · D: botões enquanto envia |
| Trocar identidade do PC | Confirmação "Todos os celulares vão precisar de QR novo" | S: aparelhos zerados, QR novo · E |
| Aparelho na lista | Nome, Android/iOS, online/offline, última vez; chave "Bots podem usar este celular"; Revogar | D: chave de bots desabilitada se o app não tem o serviço de acessibilidade ("Ligue no celular primeiro") · Revogar pede confirmação · S: "Revogado" |

## 2. Celular — primeira abertura

| Tela | Ação | Estados |
|---|---|---|
| Boas-vindas | "Ler QR do PC" (pede câmera) ou "Digitar código" | E câmera negada: "Sem câmera, digite o código" |
| Lendo QR | Câmera | Va: QR que não é do zylos ("Esse QR não é de um PC com zylos") |
| Conectando | Tenta cada endereço do QR | C: "Procurando o PC… (2 de 3)" · E: nenhum respondeu ("Celular e PC estão na mesma rede? Fora de casa, use o Tailscale"; com "Usar fora de casa" ligado e o app pronto, segue pela internet) · E: certificado diferente ("O PC respondeu com outra identidade. Gere um QR novo") |
| Digitar código | Campo de 8 letras ou números (com ou sem hífen, maiúsculas ou não; 0/O e 1/I aceitos e normalizados) | Va: formato · E: "Código errado ou vencido" · E 429: "Muitas tentativas. Espere 5 minutos" |
| Confirme no PC | Mostra o número de conferência e espera o desktop | C: "Confirme no PC: 4821" · E: recusado no PC ("O PC recusou o pareamento") · E: venceu (2 min) |
| Criar PIN do zylos | 6 dígitos, duas vezes; oferece ligar a biometria | Va: PINs diferentes, sequência óbvia (123456, 000000) recusada · S |
| Pareado | Vai para Conversar; pede permissão de notificação | S: "Ligado ao PC <nome>" |

## 3. Celular — uso diário (barra inferior)

| Aba | Conteúdo | Estados |
|---|---|---|
| Conversar | Escolhe o bot, manda mensagem, resposta ao vivo | C (resposta chegando) · V ("Comece uma conversa") · E (PC offline: banner fixo "PC fora do alcance — tentando de novo") · D (bot sem permissão de executar) |
| Execuções | Lista ao vivo, abre detalhe com passos | C · V · E · S · passo recusado no celular: "O celular recusou: app proibido na tela (Nubank)" |
| Aprovações | Pedidos pendentes com a ação normalizada (ferramenta, alvo, app), Aprovar (pede biometria forte ou PIN do zylos) / Recusar / Responder | C · V ("Nada esperando você") · E · S ("Aprovado") · D (botões enquanto envia) · E 409 ("Alguém já decidiu este pedido") · E biometria falhou: oferece o PIN do zylos · E 5 PINs errados: "Aprovações pelo celular travadas. Destrave no PC" |
| Celular | Chave "Deixar o zylos controlar este celular" (desligada), status do serviço de acessibilidade, apps proibidos (os fixos aparecem travados), Parar, Desparear (revoga também no PC) | E: serviço de acessibilidade desligado pelo Android depois de ligado: banner "O Android desligou o controle" + Abrir Configurações; ações chegando nesse estado voltam ao bot como `recusado_no_aparelho {servico_desligado}` · D: chave desabilitada até o serviço de acessibilidade estar ligado, com botão "Abrir Configurações" · S |

## 4. Notificações

| Evento | Notificação | Toque |
|---|---|---|
| Pareado | Notificação fixa "zylos ligado ao PC" com botão **Parar** | abre a aba Celular |
| Pedido de aprovação | "Pedido de aprovação de <bot>" (sem detalhes na tela bloqueada) | abre o pedido |
| Bot agindo no celular | A notificação fixa muda para "zylos está usando o celular" + **Parar** | abre a aba Celular |
| PC fora do alcance por > 5 min | "PC fora do alcance" (uma vez) | abre o app |

## 5. Recuperação

- Abrindo o app: "Abrindo…" até a sessão local existir; um 401 da sessão local nunca desconecta o aparelho.
- Token revogado ou vencido: qualquer chamada dá 401 → a conversa em curso mostra "Desconectado do PC" sem perder o texto digitado, e o app volta para Boas-vindas com "Este celular foi desconectado do PC".
- PC trocou de identidade: fingerprint diferente → "O PC trocou de identidade. Leia o QR novo" (nunca aceita sozinho).
- PC trocou de IP: o app tenta os outros endereços do QR e o último que funcionou; se nenhum, pede um QR novo.
- Gateway reiniciou: o canal reconecta sozinho com espera exponencial (1 s a 60 s).
