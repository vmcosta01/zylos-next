# Provedores locais e fichas prontas

Uma **ficha** diz ao zylos como falar com um provedor: `nome`, `lingua` (`openai_chat` ou
`anthropic_messages`), `endereco` (com `/v1`) e, se o provedor pede, `nome_chave` (o NOME da
variável no `.env` do Hermes, nunca o valor). As fichas de fábrica estão abaixo; o arquivo
`~/.zylos/provedores.toml` (ou `ZYLOS_PROVEDORES`) acrescenta outras e, com o mesmo nome,
**substitui** a de fábrica.

## Fichas de fábrica

| Nome | Endereço | Chave | Observação |
|---|---|---|---|
| `openai-api` | `https://api.openai.com/v1` | `OPENAI_API_KEY` | ferramentas nativas |
| `anthropic` | `https://api.anthropic.com/v1` | `ANTHROPIC_API_KEY` | língua `anthropic_messages`, ferramentas nativas |
| `groq` | `https://api.groq.com/openai/v1` | `GROQ_API_KEY` | compatível com OpenAI |
| `together` | `https://api.together.xyz/v1` | `TOGETHER_API_KEY` | compatível com OpenAI |
| `mistral` | `https://api.mistral.ai/v1` | `MISTRAL_API_KEY` | compatível com OpenAI |
| `gemini` | `https://generativelanguage.googleapis.com/v1beta/openai` | `GEMINI_API_KEY` | endpoint compatível com OpenAI do Gemini |
| `openrouter` | `https://openrouter.ai/api/v1` | `OPENROUTER_API_KEY` | |
| `ghostcli` | `https://ghostcli.cloud/v1` | `GHOSTCLI_API_KEY` | compatível com OpenAI, ferramentas nativas. Modelos (ids de `GET /v1/models`, 2026-11-30): `claude-opus-5-5`, `claude-sonnet-5`, `claude-sonnet-5-5`, `claude-fable-5.2`, `gpt-6-astra`, `z-ai/glm-5.3`, `z-ai/glm-5.3-flash`, `tencent/Hy4-preview`, `deepseek-ai/DeepSeek-V4.1-Flash-1017`, `XiaomiMiMo/MiMo-V2.6-Pro`. A chave pode ser presa a IPs autorizados |
| `ollama` | `http://localhost:11434/v1` | — | `ollama serve` |
| `lmstudio` | `http://localhost:1234/v1` | — | "Start Server" no LM Studio |
| `vllm` | `http://localhost:8000/v1` | — | `vllm serve <modelo>`; com `--api-key`, crie a ficha com `nome_chave` |
| `llamacpp` | `http://localhost:8080/v1` | — | `llama-server -m modelo.gguf --jinja` (o `--jinja` liga ferramentas) |
| `jan` | `http://localhost:1337/v1` | — | servidor local do Jan |
| `localai` | `http://localhost:8080/v1` | — | mesma porta do llama.cpp; com `API_KEY`, crie a ficha com `nome_chave` |

A ficha `nvidia` saiu em 2026-12-24: o zylos não usa mais os modelos da NVIDIA. Bot, modelo padrão
ou ficha própria que ainda aponte para `nvidia.com` continua na lista, mas ao usar responde que o
provedor saiu e pede outro. Nada é apagado do seu computador. A placa de vídeo da NVIDIA segue
valendo para modelos locais.

Sem `nome_chave`, o pedido vai **sem** `Authorization`. A gambiarra antiga `OLLAMA_KEY=x` não
é mais necessária (e uma ficha antiga com ela continua funcionando).

## Outro computador da rede (`rede_interna`)

`http://` e `https://` para IP privado ou nome interno também precisam de `rede_interna = true`.
Para um Ollama em `http://192.168.0.10:11434/v1`, a ficha precisa dizer `rede_interna = true`:

```toml provedores
[[provedor]]
nome = "ollama-sala"
lingua = "openai_chat"
endereco = "http://192.168.0.10:11434/v1"
rede_interna = true
modelo_padrao = "llama3.2"
```

- Aceita IP privado (10/8, 172.16/12, 192.168/16), 100.64/10 do Tailscale, IPv6 local
  (`fe80::/10`, `fc00::/7`) e nomes `.local`, `.lan`, `.home.arpa`, `.internal` ou sem ponto.
  169.254/16 (metadados de nuvem) fica de fora.
- Um NOME é resolvido na hora de cada conexão; se algum IP não for da rede interna, o pedido é
  recusado, e a conexão fica presa ao IP conferido (sem troca de DNS no meio).
- Para a rede interna o zylos não usa proxy.
- **Aviso:** o tráfego vai sem criptografia na sua rede. A lista de provedores (`GET
  /api/v1/provedores`, `zylos-cli provedores listar`) mostra esse aviso.
- Com `https://` para IP privado ou nome interno, a marca `rede_interna = true` também é
  obrigatória: sem ela, o zylos recusa a ficha e diz isso no erro. Sem a marca, o zylos não
  confere para que IP o nome apontava.

## Achar e cadastrar sozinho

```bash
zylos-cli provedores descobrir            # só nesta máquina
zylos-cli provedores descobrir --rede     # também o /24 da rede local
zylos-cli provedores descobrir --rede --adicionar   # grava as fichas novas
```

A varredura tenta as portas padrão (11434, 1234, 8000, 8080, 1337) e pergunta `GET /v1/models`
a cada porta aberta. Não usa mDNS: nenhum desses servidores se anuncia por mDNS. Pela API:
`GET /api/v1/provedores/descobrir?rede=true` e `POST /api/v1/provedores` (corpo = a ficha).

## Capacidades do modelo

| Campo | Valores | Efeito |
|---|---|---|
| `suporta_ferramentas` | `true`, `false`, `"auto"` (padrão) | `false` = **ferramentas por texto**; `"auto"` = sonda na primeira conversa com ferramentas |
| `suporta_visao` | `true`/`false` | `false` = no lugar da imagem vai o aviso de que o modelo não enxerga; sem o campo, o zylos manda a imagem e, se o modelo recusar, refaz o pedido sem ela e lembra |
| `devolve_raciocinio` | `true`/`false` | `true` = o raciocínio do modelo volta para ele na mesma conversa; se o serviço recusar, o pedido é refeito sem ele e o zylos lembra. Sem o campo, não volta: na medição da F80.8 o bot acertou menos com ele ligado |
| `suporta_streaming` | `true`/`false` | `true` = a resposta chega aos pedaços, e o zylos para de ler quando o modelo trava repetindo o mesmo trecho (F109.1; `ZYLOS_PENSAR_PARAR_REPETICAO=0` desliga) |
| `janela_contexto` | tokens | o laço compacta antes de passar dela (padrão 100 mil) |
| `temperatura` | de 0 a 2 | quanto o modelo varia ao escolher as palavras; sem o campo, vale o padrão do servidor. Com `0.7`, o Qwen4 comprimido (Q2_K_XL) no llama.cpp escolheu a ferramenta certa em 12 de 12 vezes, contra 3 de 7 no padrão (amostra pequena). Há modelos de nuvem que recusam o campo: use só nos que aceitam |
| `pedidos_por_minuto` | número | ritmo (F61.7): o pedido espera a vez do lado de cá, com aviso `ritmo` no cartão de espera, em vez de levar 429 |
| `tokens_por_minuto` | número | ritmo (F61.7): soma a entrada estimada (~4 caracteres por token) e a saída pedida numa janela de 60 s |

`suporta_ferramentas` também pode ir no `bot.toml` e vence o da ficha (o mesmo Ollama serve
modelos com e sem ferramentas).

### Ferramentas por texto

Para modelos sem chamada de ferramentas nativa, as ferramentas vão descritas no prompt de
sistema e o modelo responde com um bloco JSON:

```json
{"ferramenta": "matematica.calcular", "argumentos": {"expressao": "2+2"}}
```

O zylos extrai o bloco, valida contra o esquema da ferramenta (o mesmo das chamadas nativas) e,
se vier quebrado, pede UMA vez ao modelo para consertar explicando o erro. Aprovação, limites,
rastro e custo funcionam igual. É menos confiável que o nativo; prefira modelos com ferramentas.

Com `"auto"`, a primeira conversa com ferramentas faz uma sondagem barata (uma ferramenta `eco`,
até 64 tokens). Chamou = nativo; respondeu em texto ou recusou por causa de `tools` (o Ollama
responde 400 "does not support tools") = por texto. O resultado fica guardado por endereço e
modelo enquanto o gateway roda e aparece em `GET /api/v1/provedores` (campo `sondagens`).
