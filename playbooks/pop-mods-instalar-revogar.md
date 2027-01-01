# POP — Instalar, conferir permissões, desligar e revogar um mod (Procedimento Operacional Padrão)
**Versão:** 1.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/README.md`](./README.md)
**Runbook Relacionado:** [`runbooks/zylos-cli.md`](../runbooks/zylos-cli.md)
**Público:** a dona do zylos e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 10–20 minutos

## Objetivo
Padronizar a instalação de um mod (pasta com `mod.toml` e `mod.wasm`) no zylos, a revisão e aprovação das permissões que ele pede, e a desligada e revogação quando você não quer mais que ele rode.

## Pré-Condições
Checklist obrigatório antes de iniciar:
- [ ] O gateway está de pé: rode `zylos-cli diagnostico` ou confira `GET http://127.0.0.1:3000/api/v1/health`. **Output esperado:** resposta com estado saudável.
- [ ] O mod está numa pasta com `mod.toml` e `mod.wasm` válidos (ou você vai instalar de um catálogo assinado).
- [ ] Você sabe ler a lista de permissões (`rede`, `ler`, `estado`, `tela`, `comandos`, `ferramentas`, `memoria_mb`) que o `mod.toml` declara.
- [ ] Se o mod veio de outra pessoa, a assinatura dele foi conferida (`zylos mods validar` ou chaves confiáveis em `mods-chaves.txt`).
- [ ] Nenhuma janela de manutenção é necessária: instalar, desligar e revogar não reiniciam o gateway.
- [ ] Não há backup a fazer: um mod revogado pode ser aprovado de volta a qualquer momento.

**Regra:** se qualquer item falhar, não continue. Resolva o item primeiro.

## Procedimento

### Passo 1: Ver o que já está instalado (2 min)
```bash
zylos mods listar
```
**Output esperado:** a lista dos mods instalados, dos desligados (arquivo `mods-desligados.txt`) e dos avisos de carregamento.
**Se falhar:** confira que a pasta de mods existe em `~/.zylos/mods/` e rode de novo; se continuar falhando, vá para § Rollback.

### Passo 2 (opcional): Instalar de um catálogo assinado (5 min)
```bash
zylos mods catalogo catalogo.json
zylos mods instalar <nome>
```
**Output esperado:** o catálogo lista os mods disponíveis e a instalação baixa os arquivos conferindo o hash SHA-256 de cada um. **Importante:** instalar NUNCA aprova as permissões; a aprovação continua sendo sua, no Passo 4.
**Se falhar:** confira que existe um arquivo `.assinatura.json` ao lado do catálogo e que a chave está em `mods-chaves.txt`; não baixe de fonte que não assina.

### Passo 3: Validar o mod (3 min)
```bash
zylos mods validar <nome>
```
**Output esperado:** confirmação de que o pacote (`mod.toml`), a assinatura, o wasm, as permissões e a aprovação passaram na checagem.
**Se falhar:** leia o erro. Se for de assinatura, rode `zylos mods chave` para ver a chave pública desta máquina e, só se você confiar no mod, `zylos mods assinar <pasta>`. Em caso de dúvida, não instale.

### Passo 4: Conferir e aprovar as permissões (5 min — o passo mais importante)
Antes de aprovar, leia o que o mod pede. Cada permissão é uma frase no `mod.toml`:
- `rede` — para quais sites ele pode falar (um site liberado não pode mandar o mod para outro endereço);
- `ler` — o que ele pode ler;
- `estado` — se guarda dados entre chamadas;
- `tela` — onde aparece no cockpit (`painel`, `faixa`, `pensando`);
- `comandos` e `ferramentas` — o que ele expõe;
- `memoria_mb` — memória da caixa de areia wasm (padrão 64 MB).

```bash
zylos mods aprovar <nome>
```
**Output esperado:** a aprovação fica registrada em `mods-aprovados.json` com a situação `Aprovado`, e o mod passa a rodar.
**Se falhar:** se o comando pedir confirmação, responda; não use a opção de não perguntar se você não leu as permissões.

### Passo 5: Conferir que o mod está vivo (2 min)
```bash
zylos mods status
zylos mods comandos
```
**Output esperado:** o status mostra o mod ligado e, se ele declara tela `status`, o texto que ele publicou; os comandos listam o que ele oferece (ex.: `oi`). Pelo cockpit, `GET /mods` e `GET /mods/status` dão a mesma visão.
**Se falhar:** rode `zylos mods listar` e leia os avisos; um mod que responde errado fica de fora com aviso.

### Passo 6 (opcional): Testar um comando do mod (1 min)
```bash
zylos mods comando <comando> "<argumentos>"
```
**Output esperado:** a resposta do mod, rodado dentro da caixa de areia wasm (sem rede, a menos que você tenha liberado um site em `rede`).

### Passo 7: Desligar o mod quando precisar de uma pausa (1 min)
```bash
zylos mods desligar <nome>
```
**Output esperado:** o nome entra em `mods-desligados.txt` e o mod para de rodar na hora. Para voltar: `zylos mods ligar <nome>`. Também funciona para recursos nativos do zylos (`zylos mods desligar nativo:<nome>`; veja a lista com `zylos mods nativos`).
**Se falhar:** confira o nome exato com `zylos mods listar`.

### Passo 8: Revogar a aprovação quando não confia mais (2 min)
```bash
zylos mods revogar <nome>
```
**Output esperado:** a situação do mod em `mods-aprovados.json` passa a revogada e ele para de rodar mesmo que não esteja na lista de desligados. Diferença para o Passo 7: desligar é uma pausa sua; revogar é retirar o consentimento das permissões — para rodar de novo, é preciso aprovar de novo (Passo 4).
**Se falhar:** vá para § Rollback.

### Passo 9 (opcional): Modo seguro em emergência (1 min)
```bash
zylos mods modo-seguro ligar
```
**Output esperado:** nenhum mod roda enquanto o modo seguro estiver ligado (também controlado por `ZYLOS_MODS_MODO_SEGURO` ou pelo arquivo `mods-modo-seguro`). Para voltar: `zylos mods modo-seguro desligar`.
**Se falhar:** se nada mais funcionar, mantenha o modo seguro ligado e investigue depois.

## Validação Pós-Execução
- [ ] `zylos mods listar` mostra o estado que você espera (ligado, desligado ou revogado).
- [ ] `GET http://127.0.0.1:3000/api/v1/health` segue saudável.
- [ ] `GET /mods` no cockpit reflete o mesmo estado da CLI.
- [ ] Se revogou: o mod não aparece rodando em `GET /mods/status`.
- [ ] Se aprovou: os comandos dele aparecem em `zylos mods comandos` e as telas em `GET /mods/telas?lugar=painel` (se ele pediu tela).
- [ ] Nenhum aviso novo inesperado na lista de `zylos mods listar`.

## Rollback
Acione o rollback quando: aprovou um mod com permissão que não deveria, um mod se comporta estranho, ou revogou/desligou por engano.
1. Se aprovou sem querer: `zylos mods revogar <nome>` — reverte a aprovação (Passo 8).
2. Se desligou por engano: `zylos mods ligar <nome>` e o gerente recarrega do disco — reverte o desligamento.
3. Se ligou o modo seguro sem querer: `zylos mods modo-seguro desligar`.
4. Se instalou da fonte errada: apague a pasta do mod em `~/.zylos/mods/<nome>/` manualmente e rode `zylos mods listar` para confirmar que sumiu.
5. Valide com `zylos mods status` e `GET /mods`.
6. Aviso obrigatório: não há notificação externa para ninguém (você é a única pessoa); apenas confira o estado antes de seguir usando o sistema.

## Quando NÃO Usar Este POP
- Criar ou compilar um mod novo do zero → use `zylos mods novo` e `zylos mods compilar` e siga a documentação de `crates/zylos-mods/src/criar.rs`.
- Investigar um problema de saúde geral do sistema → use o procedimento de diagnóstico (`zylos-cli diagnostico`, `zylos-cli doutor`).
- Instalar skills (não mods) → veja `crates/zylos-skills` e as rotas `/skills/instaladas`.
- Configurar ganchos do laço do agente (regras do dono, não mods) → veja `crates/zylos-ganchos` e as rotas `/ganchos/aprovar` e `/ganchos/remover`.

## Notas de segurança (por que as permissões importam)
O mod roda numa caixa de areia wasm (`crates/zylos-mods/src/caixa.rs`): memória limitada, sem rede por padrão (`SemRede`), HTTP só para os sites em `rede` e sem seguir redirecionamento. As permissões aprovadas viram um hash SHA-256 em `mods-aprovados.json`; se o `mod.toml` mudar as permissões, a situação volta a pedir sua aprovação. Revogar é sempre seguro: o pior efeito é o mod parar de funcionar.

## Ver também

- [Runbook: mods do zylos (zylos)](../runbooks/rb-zylos-mods.md)
