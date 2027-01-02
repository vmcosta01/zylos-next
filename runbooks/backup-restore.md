# Runbook: cópia de segurança e volta dos dados do zylos

**Versão:** 2.0 · **Data:** 2027-01-01 · **Código:** `apps/zylos-gateway/src/backup.rs` · **Público:** a pessoa dona do sistema e o agente zylos

## Visão Geral

O zylos já faz a cópia sozinho. De fábrica sai uma cópia a cada 24 horas em `<dados>/backups/`, e ficam os 7 mais novos. Este documento diz
o que vai na cópia, como tirar uma na hora e como voltar atrás.

Para trazer tudo a outra máquina, siga o [POP do computador novo](../playbooks/pop-computador-novo.md).

### Qual é a sua pasta de dados

| Como você usa o zylos | `<dados>` | Os bots e o `provedores.toml` |
|---|---|---|
| App no Windows | `%APPDATA%\Zylos` (ou a pasta escolhida em "Mover dados…") | `%USERPROFILE%\.zylos`; a cópia leva também |
| Serviço (`zylos-daemon`) ou terminal | `~/.zylos`, ou a de `ZYLOS_DADOS` | dentro de `<dados>` |

**Quem usa o app:** a cópia leva também os bots, o `provedores.toml`, os gatilhos e o `agentes_acp.toml` de `%USERPROFILE%\.zylos`, e a volta
põe cada um no lugar. Cópia tirada antes de janeiro de 2027 não tem os bots do app: a volta avisa e deixa os atuais como estão.

No terminal o comando age sobre `~/.zylos`. Para agir sobre os dados do app, abra o PowerShell e, na mesma janela, rode antes:

```powershell
$env:ZYLOS_DADOS = "$env:APPDATA\Zylos"
Set-Alias zylos-gateway "$env:LOCALAPPDATA\Zylos\zylos-gateway.exe"
```

### Trancar as cópias

De fábrica a cópia é um `.zip` aberto: quem pega o arquivo lê as conversas e abre o cofre. Para trancar, vá a Preferências, **Cópia de segurança e resumo da manhã**,
**Trancar as cópias com um código**, anote o código fora do computador e confirme o fim dele.

- As cópias passam a sair como `zylos-AAAAMMDD-HHMMSS.zylos`, cifradas. As abertas que já estão em `<dados>/backups/` são trancadas na próxima cópia da agenda. As que você levou para outro lugar continuam abertas: apague ou troque por uma nova.
- **Neste computador** elas abrem sem pedir nada. **Em outro**, o comando de volta pede o código.
- **Perdeu o computador e o código, a cópia não abre mais.** Ninguém recupera.
- Trocar o código vale para as cópias seguintes. As antigas continuam com o anterior.

## Nível Senior: decisões

| Decisão | Por quê |
|---|---|
| Cada banco sai por `VACUUM INTO` | A cópia fica inteira mesmo com o gateway rodando; copiar o `.db` aberto pode perder páginas do `-wal` |
| A chave das cópias (`<dados>/copia.chave`) nunca vai em claro na cópia | Senão trancar não adiantaria. Ela vai fechada pelo código de recuperação |
| Depois de gravar, cada banco da cópia é aberto e conferido | Cópia estragada é recusada na hora, a anterior fica, e a saúde avisa |
| Voltar uma cópia antiga esquece de novo o que já tinha sido esquecido | Os pedidos ficam em `<dados>/esquecidos.livro`, cifrados, e são refeitos na partida seguinte |
| O `.zip` leva o `cofre.senha`, se a senha não vem de `ZYLOS_COFRE_SENHA` | Sem ela o cofre não abre depois da volta. **Quem tem um `.zip` aberto abre o cofre: tranque as cópias ou guarde-o como se guarda a senha** |
| O `.zip` leva os segredos dos gatilhos e a chave que alguém tenha escrito na pasta de um bot | São arquivos do zylos como os outros; mais um motivo para guardar bem o `.zip` |
| Restaurar troca a pasta inteira e guarda a atual ao lado | Dá para desfazer; nada é apagado |
| Cópia de versão mais nova é recusada | Banco novo em programa velho se corrompe |
| O espelho não aceita pasta que encolheu ou voltou no tempo | Um disco com defeito não estraga a cópia boa |

**O que não vai no `.zip`** (se baixa ou se refaz de novo): `modelos/`, `runtimes/`, `espacos/`, `ambientes/`,
`backups/`, `atualizacao/`, `logs/`, `tmp/`. **Nem** `navegador-bots/`, os sites em que os bots estão
logados: depois da volta, entre de novo.

**O que fica fora porque não mora na pasta de dados:** no app, a `aprovacao.chave` e as buscas de DJEN, processos e jurisprudência feitas pelo terminal; as chaves guardadas no cofre do sistema
(Gerenciador de Credenciais do Windows), a senha do cofre quando ela vem de `ZYLOS_COFRE_SENHA`, e os bancos
que alguma variável `ZYLOS_*_DB` manda para outra pasta.

## Nível Pleno: comandos e ajustes

| Quero | Como |
|---|---|
| Ligar, desligar ou mudar o intervalo | Preferências, **Cópia de segurança e resumo da manhã** |
| O mesmo por variável (manda sobre a tela) | `ZYLOS_BACKUP_A_CADA_HORAS` (1 a 720; `0` desliga), `ZYLOS_BACKUP_MANTER` (quantos ficam) |
| Espelhar em outro disco ou pasta | `ZYLOS_COPIA_SEGURA_DESTINO=<pasta>` |
| Tirar uma cópia agora | `zylos-gateway dados backup [saida.zip]` |
| Ver o que a volta faria, sem mudar nada | `zylos-gateway dados restaurar <arquivo.zip>` |
| Voltar a cópia | `zylos-gateway dados restaurar <arquivo.zip> --sim` |

**Guarde uma cópia fora do computador.** Com tudo no mesmo disco, perder o disco perde as cópias também.

| Sintoma | Causa | O que fazer |
|---|---|---|
| `o gateway está no ar; feche o zylos antes de restaurar` | O zylos está aberto | Feche o app e o serviço (`zylos-daemon parar`) |
| A volta é recusada por versão | A cópia é de um zylos mais novo | Instale essa versão ou a mais nova antes |
| O zylos avisa que a cópia parou | Nenhuma cópia há mais de 8 dias | Rode uma na mão e leia o erro; quase sempre é disco cheio |
| `esta cópia foi trancada com outra chave` | A cópia é de outro computador, ou a `copia.chave` daqui mudou | Digite o código de recuperação quando o comando pedir |
| `o código de recuperação não abre esta cópia` | Código digitado errado, ou trocado depois desta cópia | Use o código que valia no dia dela |
| A tela diz que não consegue ler a chave das cópias | `<dados>/copia.chave` está estragado | Traga o arquivo de volta de uma pasta `.antes-<data>`. Sem ele, apague o arquivo e tranque de novo: as cópias antigas passam a pedir o código |
| `espelho recusado` | A pasta de cópias encolheu | Confira `<dados>/backups/`; a cópia principal foi feita |

## Nível Júnior: voltar uma cópia

1. **Ache a cópia.** Entrada: a pasta `<dados>/backups/`. Os nomes têm a data: `zylos-AAAAMMDD-HHMMSS.zip` (ou `.zylos`, se trancada), na hora de Londres.
2. **Feche o zylos:** saia do app pela bandeja e rode `zylos-daemon parar`, se ele está instalado como serviço.
3. **Veja o que vai mudar** (quem usa o app roda antes as duas linhas de "Qual é a sua pasta de dados"): `zylos-gateway dados restaurar <arquivo.zip>`. Saída: as pastas que serão trocadas (confira se são as suas), a data e a versão da cópia e o
   nome que cada uma vai ganhar. Nada muda ainda.
4. **Portão:** a data é a que você quer? Se não, volte ao passo 1.
5. **Volte a cópia:** o mesmo comando com `--sim`. Saída: `restaurado do backup da versão ...`, com cada pasta trocada e o lugar da anterior.
6. **Abra o zylos** e confira com `zylos-cli doutor`. As migrações que faltam rodam sozinhas.

**Para desfazer:** feche o zylos, tire do caminho o que a volta pôs e devolva a cada `.antes-<data>` o nome original.

## Testar a cópia

Cópia nunca testada é palpite. Uma vez por mês, volte a mais nova numa pasta à parte, sem tocar na sua:

```powershell
$env:ZYLOS_DADOS = "$env:TEMP\prova-da-copia"
zylos-gateway dados restaurar <arquivo.zip> --sim
```

Saída esperada: `restaurado do backup da versão ...` e, embaixo, só a pasta `prova-da-copia`. Os seus bots não são tocados: os da cópia ficam dentro dela. Feche essa janela: a variável só vale nela. Depois apague a pasta: ela tem seus dados e a senha do cofre.

## Referências

- Testes: `cargo test -p zylos-gateway --lib backup`.
- Aviso de cópia velha: `apps/zylos-gateway/src/saude.rs` e o [runbook do Sentinel](sentinel-aiops.md).

## Ver também

- [POP — Política de Retenção de Analytics (Procedimento Operacional Padrão)](../playbooks/pop-analytics-retention-policy.md)
- [POP: trazer o zylos para um computador novo](../playbooks/pop-computador-novo.md)
- [RB-zylos-audit-log: Runbook Operacional](rb-zylos-audit-log.md)
- [Runbook: dados pessoais e privacidade](rb-zylos-dados-pessoais.md)
- [Runbook: Sentinel do zylos — AIOps e detecção de anomalias](sentinel-aiops.md)
- [Runbook: zylos-daemon — Supervisor do Gateway](zylos-daemon.md)
- [POP: o zylos avisou que está com problema](../playbooks/pop-zylos-doente.md)
