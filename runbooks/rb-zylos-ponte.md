# Runbook: pontes para programas sem API (`crates/zylos-ponte` e `crates/zylos-bancos-locais`, F73)

## Para que serve

Ler, e só quando dá para provar gravar, os dados de um programa que não tem API. O passo a passo e os limites estão em `crates/zylos-ponte/README.md`; os bancos que se leem, em `crates/zylos-bancos-locais/README.md`.

## Configuração

- Nada para ligar: as ferramentas `ponte.*` já vêm no gateway, na API, no MCP e em `zylos ponte`.
- O estado fica em `pontes/<empresa>/<ponte>/` na pasta de dados. `BRIDGE.md` diz o que está provado, `UNKNOWNS.md` o que falta e `DATA-PROTECTION.md` que dado de pessoa a ponte toca.
- Senha de banco nunca vai no pedido: guarde-a no cofre e passe só o nome dela.
- O caminho de volta das pessoas inventadas fica no cofre separado `cofres-ponte`. Sem ele, a cópia de teste não pode ser desfeita.

## Comandos

- `zylos ponte`: lista os passos.
- `zylos ponte <passo> <ponte> nome=valor …`: roda um passo.

## Problemas comuns

- **"sem autorização gravada".** Rode `autorizar` e aprove. Arquivo fora das pastas autorizadas também é recusado.
- **A ponte parou depois de uma atualização do programa.** É de propósito: a versão ou a tabela mudou. Refaça as provas da tabela (`estrutura`, `codigo`, `fotografar`, `conferir_tela`), depois `mapear` e `gerar`.
- **O usuário do banco foi recusado.** Ele pode escrever. Crie um que só leia; a ponte não aceita outro.
- **A tabela ficou fora do contrato.** Faltou prova. `duvidas` diz qual.
- **A gravação falhou no meio.** Veja o livro de provas: `ponte.gravacao_pedida` sem `ponte.gravacao_feita` quer dizer que o resultado precisa ser conferido no programa antes de tentar de novo. Repetir com a mesma `chave` não grava duas vezes.
- **Restou `foto-antes.json`.** A segunda foto não foi tirada. O arquivo tem dado de verdade: tire a foto de `depois` ou apague-o.
