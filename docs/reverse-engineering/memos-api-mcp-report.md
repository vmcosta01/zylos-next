# Relatório de engenharia reversa por leitura: MemTensor/memos-api-mcp
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação
| Campo | Valor |
|---|---|
| repo | MemTensor/memos-api-mcp |
| commit e data | 4878ae8150718f33bd1bf641aeecbff7790640e8 2026-05-11 |
| licença | Apache 2.0 (LICENSE:1) |
| linguagens | TypeScript, JavaScript |
| arquivos versionados | 8 |

Repo trivial: sim. Prova: 8 arquivos no total, apenas 1 arquivo fonte (src/index.ts), sem testes, sem CI, sem mecanismos complexos, apenas um wrapper HTTP.
Árvore:
.gitignore
README.md
build/index.js
package.json
pnpm-lock.yaml
src/index.ts
tsconfig.json

## 2. Propósito e público
Propósito: Wrapper MCP (Model Context Protocol) para a API HTTP do serviço de memória em nuvem MemOS.
Público: Clientes MCP que desejam conectar LLMs ao SaaS MemOS.
A rodada esperava "MCP de um serviço de memória na nuvem". O código confirma: é um cliente MCP que faz proxy para https://memos.memtensor.cn/api/openmem/v1 (`src/index.ts:45`). A rodada disse "fora do escopo", o que se sustenta, pois o zylos foca em infraestrutura local e soberana, não em clientes para SaaS de terceiros.

## 3. Arquitetura e stack
Arquitetura: Single-file MCP server usando StdioServerTransport (`src/index.ts:2`).
Stack: Node.js >=18, TypeScript, @modelcontextprotocol/sdk, zod, ts-md5, dayjs. express está no package.json (`package.json:31`) mas não é importado nem usado em src/index.ts.
Mecanismo: Recebe chamadas MCP via stdio, valida com Zod, e faz POST HTTP para a API externa usando fetch global ou fallback para node:https (`src/index.ts:158-218`).

## 4. Funcionalidades principais
- add_message: Salva histórico. Gera conversation_id via MD5 de MEMOS_USER_ID + '\n' + conversation_first_message (`src/index.ts:266`). Chama POST /add/message (`src/index.ts:276`).
- search_memory: Busca memórias. Chama POST /search/memory (`src/index.ts:431`). Inclui prompt embutido com "Four-Step Judgment" (`src/index.ts:314-333`) instruindo o LLM a filtrar alucinações, opiniões do assistente e ruído.
- usage-guide: Prompt MCP (`src/index.ts:60-151`) que força o cliente a chamar search_memory antes de toda resposta e add_message depois.
- delete_memory, add_feedback, get_user_profile, create_knowledge_base, remove_knowledge_base, add_kb_document, get_kb_documents, delete_kb_documents: Listados no README e iniciados no código (`src/index.ts:448`), mas o corpo da implementação está cortado na evidência [NÃO-VERIFICADO].

## 5. Modelo de extensão / integrações / APIs expostas
Expõe 10 ferramentas MCP e 1 prompt (usage-guide).
Integração única: API HTTP REST do MemOS. Autenticação via header Authorization: Token ${apiKey} (`src/index.ts:170`).
Não há plugins, hooks ou webhooks. O canal de origem é validado contra uma lista branca de 12 strings (`src/index.ts:49`).

## 6. Estado, persistência, memória
O repo é stateless. Toda persistência é delegada ao SaaS MemOS.
O estado de sessão é derivado deterministicamente no cliente: conversation_id é o MD5 do user_id concatenado com a primeira mensagem da thread (`src/index.ts:266`). Não há banco de dados local, cache ou fila.

## 7. Segurança
- Chave API lida de process.env.MEMOS_API_KEY (`src/index.ts:253`).
- MEMOS_USER_ID exigido (`src/index.ts:257`). O README sugere SHA-256 do email para evitar PII, mas o código só valida se a env var existe, não valida o formato (`src/index.ts:257-259`).
- Validação de canal: MEMOS_CHANNEL deve estar numa lista branca (`src/index.ts:48`, 261).
- Sem sanitização de entrada além do Zod schema. O payload é serializado direto para JSON (`src/index.ts:159`).
- Risco de privacidade: Envia todo o histórico do chat e preferências para um servidor de terceiro sem criptografia de ponta a ponta no cliente.

## 8. Build, testes, CI
- Build: tsc via npm run build (`package.json:9`). Adiciona shebang #!/usr/bin/env node no pós-build (`package.json:10`).
- Testes: Nenhum. Não há pasta test, nem scripts de teste, nem dependências de teste no package.json.
- CI: Não há pasta .github/workflows na árvore de arquivos [NÃO-VERIFICADO].

## 9. Pontos de atenção e riscos
- Licença: Apache 2.0. Permite uso comercial e modificação.
- Risco de SaaS: Depende 100% de disponibilidade da API memos.memtensor.cn.
- Risco de Privacidade: Dados sensíveis trafegam para infraestrutura de terceiro.
- Código trivial: É basicamente um proxy HTTP. Qualquer mudança na API do MemOS quebra o cliente.
- A rodada disse "fora do escopo" porque o zylos-next foca em soberania de dados e execução local, enquanto este repo é um cliente para SaaS fechado.

## 10. Escopo da leitura
Lido: src/index.ts (parcial, até linha 450), package.json, README.md, LICENSE.
Fora: O restante de src/index.ts (implementação de delete_memory em diante) e build/index.js (gerado).

## 11. Para o zylos-next (F34)
Repo trivial confirmado: 8 arquivos, 1 fonte, sem testes, sem mecanismos próprios, apenas proxy HTTP.
O que construir: Nada de infraestrutura. O zylos já tem memória local soberana (zylos-memory-system), sincronização cross-harness (zylos-memory-sync) e persistência SQLite. A ideia de "Four-Step Judgment" (`src/index.ts:314-333`) para o LLM filtrar memórias irrelevantes ou alucinações do próprio assistente é valiosa.
Como (em Rust): Implementar um filtro de relevância e verificação de fonte (User vs Assistant opinion) dentro do zylos-memory-system ou como instrução de sistema no zylos-agente antes de injetar o contexto na janela.
Por que: Evita loops de alucinação onde o LLM trata suposições passadas como fatos absolutos.
O que o zylos já tem: zylos-memory-system (ContextGraph, 4-scope isolation), zylos-rag (busca por significado), zylos-verification (Ground, Proof).
Veredito final: SÓ IDEIA (34.20 memória em três camadas), motivo: o repo é proxy de SaaS externo (fora do escopo de infraestrutura local), mas o protocolo de "Four-Step Judgment" para filtrar ruído e opiniões do assistente deve ser portado como guardrail de contexto no zylos-agente.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 21 |
| Corretas de primeira | 21 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
