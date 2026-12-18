# Pedido: análise de um agente de celular pelo CÓDIGO

Você recebe um pacote com o código-fonte de um projeto de agente que controla Android (ou parte dele).
Cada arquivo começa em `===== ARQUIVO <caminho> =====` e cada linha vem como `<número>| código`.
A âncora de uma afirmação é `<caminho>:<número>` (ou `<caminho>:<início>-<fim>`).

Regras:
- Responda **só pelo código do pacote**. Toda afirmação técnica leva âncora. Se algo não está no pacote,
  escreva "não está no pacote" — não invente, não use o que você lembra do projeto.
- Português do Brasil, direto. Não copie trechos longos de código (no máximo 2 linhas por citação).
- Saída: um Markdown com exatamente estas seções:

1. **Resumo** (3 a 5 linhas: o que é, linguagem, licença se aparecer no pacote).
2. **Percepção da tela** — de onde vem a árvore de elementos (uiautomator dump? serviço de acessibilidade
   no aparelho? outro?), se usa captura de tela, imagem com marcações (set-of-marks), OCR, coordenadas;
   como filtra/formatada a árvore para o modelo; o que faz quando a árvore não sai ou a tela não assenta.
3. **Espaço de ações** — lista das ações/ferramentas; se tem shell/adb direto, intent, abrir app,
   deep link; como toca (por índice, por texto, por coordenada).
4. **Texto** — como digita, como APAGA/limpa um campo, teclado próprio (IME) ou `input text`, Unicode.
5. **Espera e conferência** — como espera a tela assentar antes/depois de agir; como confere que a ação
   funcionou; como se recupera de erro (repetir, voltar, replanejar).
6. **Planejamento, memória e reflexão** — agentes/papéis, planejador, verificador/refletor, memória,
   como decide que terminou, como responde perguntas (extração de dados da tela).
7. **Prompts-chave** — onde estão e as 3 a 6 regras mais importantes (parafraseadas, com âncora).
8. **Avaliação** — se o pacote tem harness de benchmark (AndroidWorld ou outro): como roda as tarefas,
   como pontua; números declarados só se estiverem no pacote.
9. **Lições para o zylos** — veja o contexto abaixo; para cada falha real do zylos, diga o que este projeto
   faz que resolveria (com âncora) ou "não ajuda".

## Contexto: o zylos e as falhas reais da nossa rodada (emulador Android 14)

O zylos é um agente em Rust que controla o celular por `adb`: lê a árvore com `uiautomator dump`, cai para
captura + OCR local quando a árvore não sai, toca por índice/texto/coordenada, tem modo rápido e modo
cuidadoso (um segundo modelo confere cada ação). Falhas observadas:
- **Árvore que não sai:** em várias telas de Configurações o `uiautomator dump` responde "could not get
  idle state" (tela que não para de animar).
- **09 (versão do Android):** o agente achou "Android version" pelo OCR, mas o valor "14" ficava abaixo da
  borda ou era cortado pelo filtro `contendo` da leitura; acabou respondendo "16" pela imagem.
- **03 (desligar rotação automática):** em Configurações > Tela não achou o interruptor (aparelho com
  rotação por postura) e não tentou o painel rápido.
- **05 (renomear aparelho):** não conseguia limpar o campo de texto; depois do OK aparece um segundo
  diálogo (aviso) que também pede OK.
- **02 (tempo limite da tela):** o agente afirmou que fez sem ter feito (o verificador não pegou).
