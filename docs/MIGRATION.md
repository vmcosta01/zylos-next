# Vir do Hermes para o zylos

O zylos substitui o Hermes; os dois não dividem dados e podem ficar instalados juntos, em portas diferentes.

Na primeira abertura, e depois em Preferências, **Assistente inicial**, o app procura o que já existe na máquina e oferece trazer:

| O que acha | O que faz |
|---|---|
| Chaves no `.env` do Hermes | guarda no cofre do sistema |
| Bots do app antigo (`~/Zylos/agents`) | copia para `~/.zylos/bots` |
| Endereço do gateway antigo | usa o mesmo, se não era o padrão |

Nada é apagado nem sobrescrito: bot com nome repetido é pulado. Conversas e memória do Hermes não são trazidas. Skills em `SKILL.md` funcionam na pasta `skills/`.

**Para voltar atrás**, abra o Hermes: ele não foi mexido. Código: `apps/zylos-desktop/src-tauri/src/importar.rs`.

Trocar de versão do zylos não pede migração na mão: os bancos se atualizam ao abrir. O que mudou está em [NOVIDADES.md](NOVIDADES.md).
