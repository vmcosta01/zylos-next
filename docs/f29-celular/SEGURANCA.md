# Segurança — F29 Celular (camada zero)

**Versão:** 1.0 · **Data:** 2026-12-01 · Escrito **antes** do código (conceito 12).

## 1. Ativos

| Ativo | Por que importa |
|---|---|
| Token do aparelho (`zyl_cel_…`) | Aprova execuções e conversa com os bots em nome do Victor |
| Porta do celular (3918) | Primeira porta do zylos exposta na rede local |
| Controle do celular | Um toque pode mandar mensagem, pagar, apagar |
| Tela do celular (capturas, árvore) | Mensagens, códigos de 2 fatores, dados pessoais |
| Certificado e chave TLS do gateway | Quem tem a chave se passa pelo PC |

## 2. Ameaças (STRIDE) e controles

| # | Ameaça | Controle | Teste |
|---|---|---|---|
| S1 | Alguém na mesma Wi-Fi tenta usar a API | Porta desligada por padrão; ligada, **toda** rota pede `zyl_cel_` válido, exceto `POST /celular/parear` | `porta_do_celular_sem_token_da_401` |
| S2 | Força bruta no código de pareamento | Código de 40 bits, 5 min, uso único; 10 erros seguidos fecham o pareamento por 5 min (resposta 429) e registram na auditoria | `pareamento_fecha_depois_de_10_erros` |
| S3 | Homem no meio na Wi-Fi | TLS 1.3 com certificado próprio; o app fixa o SHA-256 lido no QR e recusa qualquer outro | `app_recusa_certificado_trocado` (unitário do verificador + E2E com certificado trocado) |
| T1 | Celular tenta rota administrativa (provedores, cofre, regras, MCP, controle do PC) | Lista de rotas do celular na camada `so_celular`; o resto dá 403 mesmo que a identidade permitiria | `rota_fora_da_lista_da_403` (percorre o roteador inteiro e confere que só a lista passa) |
| T2 | Token roubado do celular | Token só no keystore e no lado Rust (nunca na WASM); revogar no desktop vale na hora; `last_seen` e IP no painel | `token_revogado_da_401` |
| R1 | "Não fui eu que aprovei" | Decisão grava autoria (`sub` de quem pareou) **e** `aparelho` na evidência do livro (hash encadeado) | `decisao_pelo_celular_grava_aparelho` |
| I1 | Captura da tela do celular vaza para fora | `mobile.captura`/`mobile.tela` marcadas `campos_sensiveis`; o egress do F14 trata como sensível; capturas ficam no espaço da execução | teste de perfil em `referencia_ferramentas` |
| I2 | Notificação mostra dado sensível na tela bloqueada | Notificação mostra só "Pedido de aprovação de <bot>", detalhes só dentro do app; visibilidade `PRIVATE` | revisão manual + teste do texto |
| D1 | Celular inunda o gateway | Limite de taxa por aparelho (60 pedidos/min; canal: 10 ações/s) | `limite_por_aparelho` |
| E1 | Bot age no celular sem o Victor saber | Família `mobile.*` desligada por padrão no bot; aparelho real pede aprovação por ação; no app, chave "Deixar o zylos controlar este celular" desligada por padrão; serviço de acessibilidade precisa ser ligado à mão nas Configurações do Android | `aparelho_real_pede_aprovacao`, E2E com a chave desligada |
| E2 | Bot abre app de banco/senhas | Lista de apps proibidos padrão no celular (bancos BR comuns, gerenciadores de senha, Configurações > Segurança) conferida antes de cada ação pelo pacote em primeiro plano; editável só no próprio celular | `app_proibido_recusa_acao` (Kotlin chama o Rust, teste no Rust) |
| E3 | Ação descontrolada | Botão Parar na notificação fixa e no app; Parar recusa tudo em ≤ 1 s até religar; o gateway cancela a ação em curso | E2E `parar_interrompe` |
| E4 | `adb` por Wi-Fi deixado aberto | `mobile.parear_wifi` com aprovação sempre; docs mandam desligar a depuração por Wi-Fi depois; `mobile.dispositivos` mostra aparelhos por Wi-Fi com aviso | teste do perfil |

## 3. Regras de acesso (conceito 13)

| Quem | Pode | Não pode |
|---|---|---|
| Dono/admin no desktop | Ligar a porta, gerar QR, ver e revogar aparelhos, liberar "bots usam este celular" | — |
| Aparelho pareado | O que a identidade de quem pareou permite, **dentro** da lista de rotas do celular | Rotas fora da lista; parear outro aparelho; mudar regras de aprovação |
| Bot | `mobile.*` só se a família estiver no bot **e** o aparelho estiver liberado no desktop **e** (no app) a chave do celular ligada | Agir sem aprovação num aparelho real (sem regra explícita do Victor) |

Tudo conferido no gateway (servidor). O app nunca é a única trava.

## 4. Segredos

- Nada de segredo no código. Chave de assinatura do APK só como segredo do repositório (`ZYLOS_ANDROID_KEYSTORE`, `ZYLOS_ANDROID_KEYSTORE_SENHA`).
- `~/.zylos/celular/chave.pem` com permissão 0600 (Windows: ACL só do usuário, igual ao cofre).
- Logs nunca imprimem token, código de pareamento ou capturas.

## 5. Exceção à regra do Rust

Kotlin só em `apps/zylos-celular/plugin-acessibilidade/android/src/main/java/dev/zylos/celular/{Plugin,ServicoAcessibilidade,ServicoPrimeiroPlano}.kt`. Toda decisão (pode agir? app proibido? parado?) é feita no Rust; o Kotlin só traduz chamadas do Android. Teste de arquitetura `so_kotlin_permitido` falha com qualquer outro `.kt`/`.java` no repositório fora do `gen/` gerado pelo Tauri.
