# APP_FLOW — F29 Celular

**Versão:** 1.0 · **Data:** 2026-12-01 · Tokens visuais: [DESIGN_SYSTEM.md](../../DESIGN_SYSTEM.md) (sem cor nova). Alvos de toque ≥ 44 px, rótulo em todo botão.

Estados: **C** carregando · **V** vazio · **E** erro · **S** sucesso · **Va** validação · **D** desabilitado.

## 1. Desktop — Preferências › Celular

| Tela / ação | Resposta | Estados |
|---|---|---|
| Abrir Celular | Chave "Permitir acesso do celular" (desligada), lista de aparelhos | C: esqueleto da lista · V: "Nenhum celular pareado" + botão Parear (D enquanto a chave está desligada, com o motivo) · E: "Não deu para ler os aparelhos" + Tentar de novo |
| Ligar a chave | Reinicia o gateway com a porta 3918; mostra os endereços | C: "Ligando…" · E: porta ocupada ("A porta 3918 está em uso por outro programa") · S: "Acesso ligado em 192.168.0.10" |
| Parear | QR + código `ABCD-EFGH` + contagem de 5 min | C · E (QR falhou) · S (aparelho chegou: QR some e o aparelho aparece) · vencido: "O código venceu" + Gerar outro |
| Aparelho na lista | Nome, Android/iOS, online/offline, última vez; chave "Bots podem usar este celular"; Revogar | D: chave de bots desabilitada se o app não tem o serviço de acessibilidade ("Ligue no celular primeiro") · Revogar pede confirmação · S: "Revogado" |

## 2. Celular — primeira abertura

| Tela | Ação | Estados |
|---|---|---|
| Boas-vindas | "Ler QR do PC" (pede câmera) ou "Digitar código" | E câmera negada: "Sem câmera, digite o código" |
| Lendo QR | Câmera | Va: QR que não é do zylos ("Esse QR não é de um PC com zylos") |
| Conectando | Tenta cada endereço do QR | C: "Procurando o PC…" · E: nenhum respondeu ("Celular e PC estão na mesma rede? Fora de casa, use o Tailscale") · E: certificado diferente ("O PC respondeu com outra identidade. Gere um QR novo") |
| Digitar código | Campo de 8 letras | Va: formato · E: "Código errado ou vencido" · E 429: "Muitas tentativas. Espere 5 minutos" |
| Pareado | Vai para Conversar; pede permissão de notificação | S: "Ligado ao PC <nome>" |

## 3. Celular — uso diário (barra inferior)

| Aba | Conteúdo | Estados |
|---|---|---|
| Conversar | Escolhe o bot, manda mensagem, resposta ao vivo | C (resposta chegando) · V ("Comece uma conversa") · E (PC offline: banner fixo "PC fora do alcance — tentando de novo") · D (bot sem permissão de executar) |
| Execuções | Lista ao vivo, abre detalhe com passos | C · V · E · S |
| Aprovações | Pedidos pendentes com o que o bot quer fazer, Aprovar / Recusar / Responder | C · V ("Nada esperando você") · E · S ("Aprovado") · D (botões enquanto envia) · E 409 ("Alguém já decidiu este pedido") |
| Celular | Chave "Deixar o zylos controlar este celular" (desligada), status do serviço de acessibilidade, apps proibidos, Parar, Desparear | D: chave desabilitada até o serviço de acessibilidade estar ligado, com botão "Abrir Configurações" · S |

## 4. Notificações

| Evento | Notificação | Toque |
|---|---|---|
| Pareado | Notificação fixa "zylos ligado ao PC" com botão **Parar** | abre a aba Celular |
| Pedido de aprovação | "Pedido de aprovação de <bot>" (sem detalhes na tela bloqueada) | abre o pedido |
| Bot agindo no celular | A notificação fixa muda para "zylos está usando o celular" + **Parar** | abre a aba Celular |
| PC fora do alcance por > 5 min | "PC fora do alcance" (uma vez) | abre o app |

## 5. Recuperação

- Token revogado: qualquer chamada dá 401 → app volta para Boas-vindas com "Este celular foi desconectado do PC".
- PC trocou de IP: o app tenta os outros endereços do QR e o último que funcionou; se nenhum, pede um QR novo.
- Gateway reiniciou: o canal reconecta sozinho com espera exponencial (1 s a 60 s).
