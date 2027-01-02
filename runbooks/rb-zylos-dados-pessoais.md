# Runbook: dados pessoais e privacidade

**Versão:** 1.0 · **Data:** 2027-01-01 · **Público:** quem usa o zylos com dados de clientes · Diz o que o programa faz; não é parecer jurídico.

## Visão Geral

Os dados ficam no seu computador e o zylos não envia telemetria. O que sai é o que os bots mandam aos serviços que você
ligou, e o principal é o modelo de IA: **o texto da conversa e dos documentos que o bot lê vai para o serviço do modelo**, a não ser
que o modelo rode na sua máquina.

## Nível Senior: o que fica e o que sai

| Dado | Onde fica | Até quando |
|---|---|---|
| Conversas e histórico dos bots | bancos em `<dados>` ([qual é a sua](backup-restore.md)) | até você apagar |
| Páginas do caderno e anexos | `<dados>/cerebro/` (`ZYLOS_CEREBRO_DIR`) | até você apagar |
| Lembranças dos bots e memória dos projetos | `<dados>` | até você apagar |
| Atas e gravações de reunião | `<dados>/salas/` | para sempre, ou `ZYLOS_SALA_GUARDA_DIAS` |
| Imagens de tela que os bots viram | `<dados>` | nenhuma depois da tarefa, ou `ZYLOS_GUARDAR_IMAGENS_DIAS` |
| Avisos e erros do próprio zylos | `<dados>/avisos-do-sistema.jsonl` | os 500 mais novos |
| Cópias de segurança | `<dados>/backups/` | as 7 mais novas |
| Chaves dos serviços | cofre do sistema e cofre do zylos | até você apagar |

| Sai para | O quê |
|---|---|
| Serviço do modelo de IA | o pedido, o que o bot leu e o resultado das ferramentas |
| Telegram e outros canais ligados | as mensagens e os avisos |
| Serviços que o bot consulta (busca, tribunais, GitHub, Google) | o que foi pesquisado ou enviado |

**O que o zylos faz sozinho:** troca CPF, cartão e chave por marcas antes de mandar ao modelo e devolve o valor só na sua
máquina (ligado de fábrica; `ZYLOS_MASCARAR_PROVEDOR=0` desliga); segura chave e senha na saída; não manda processo sigiloso ao modelo nas ferramentas jurídicas; guarda um recibo do que foi
decidido em cada envio.

**O que ele não faz:** a máscara padrão deixa passar **nome, e-mail, telefone e o assunto do caso**. Para nada sair da máquina ou da rede de
casa, use `sigilo = true` em `[modelos]` no bot, com um modelo local: provedor de fora é recusado.

## Nível Pleno: o pedido do titular

| Pedido | Como atender |
|---|---|
| Ver o que há sobre a pessoa | Caderno, **Esquecer um cliente ou uma pessoa**, escreva o nome e **Ver o que sai**. Nada muda: é a lista |
| Receber os dados | Caderno, **Levar embora**, **Baixar tudo** (só as páginas); uma conversa por vez pela tela dela |
| Corrigir | Edite a página no caderno e diga ao bot o certo; ele troca a lembrança |
| Apagar | Os passos abaixo |

Só dono e administrador apagam.

## Nível Júnior: apagar uma pessoa

1. Abra o **Caderno**, **Esquecer um cliente ou uma pessoa**. Entrada: o nome e as outras formas dele, separadas por vírgula.
2. **Ver o que sai.** Saída: páginas, anexos, conversas, lembranças e trabalhos em que o nome aparece. Desmarque o que precisa ficar.
3. **Portão:** existe dever de guardar (processo em andamento, prazo, imposto)? Se sim, pare e decida antes. **Não tem volta.**
4. Marque que entendeu e confirme. Saída: `Pronto, esquecido.` e a lista dos arquivos em que o nome ainda aparece.
5. Abra os arquivos dessa lista e trate um por um.
6. **Cópias de segurança não são mexidas.** Se uma antiga voltar neste computador, o zylos esquece de novo sozinho ao abrir; o nome, porém, continua dentro do arquivo dela. Tire uma nova (`zylos-gateway dados backup`) e apague as antigas de `<dados>/backups/`, da pasta de `ZYLOS_COPIA_SEGURA_DESTINO` e de onde mais você as guardou.
7. O que já saiu não volta: peça a exclusão ao serviço que recebeu (modelo, Telegram, Google) e guarde a resposta.

## Se dados vazarem

1. Pare o bot e anote a execução. 2. Troque as chaves envolvidas. 3. Siga o
[playbook de incidente de segurança](../playbooks/pb-incidente-seguranca.md). 4. Feche com o
[relatório pós-incidente](../playbooks/modelo-pos-incidente.md), que tem o quadro de quem foi atingido. Avisar titulares e a autoridade é decisão sua, não do zylos.

## Referências

- Código: `apps/zylos-gateway/src/cerebro_esquecer.rs`, `sala_guarda.rs`, `limpeza_imagens.rs`, `crates/zylos-egress/src/mascara.rs`, `crates/zylos-pensar/src/sigilo.rs`.

## Ver também

- [Playbook: o que a IA pode fazer no jurídico, sigilo e conferência humana](../playbooks/pb-uso-juridico.md)
- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](../playbooks/pb-incidente-seguranca.md)
- [Modelo: relatório pós-incidente](../playbooks/modelo-pos-incidente.md)
- [Runbook: cópia de segurança e volta dos dados do zylos](backup-restore.md)
