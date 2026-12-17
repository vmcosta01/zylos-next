<!-- modelo: claude-fable-5.2 -->
## 1. O que este arquivo faz de verdade
Nada de inferência. É um **runbook operacional** (playbook de 7 passos) para um agente de código instalar um pack pronto num Android. Não há classes nem kernels: só *nomes* de scripts invocado por shell — `probe/probe.sh` (gera `devices/<phone>.yaml`), `pack/fetch.sh` (baixa + confere sha256 do `manifest.json`), `phone/push.sh` + `phone/mkargs.py` (gera `engine.args`), `phone/tune.sh` (governador performance, swap off), `gate/check.sh`. O código real não está no trecho.

## 2. Quantização, calibração, formato, métricas, velocidade
**Ausentes.** Não há esquema de bits, calibração, KL-divergence, holdout, nem formato de arquivo. A instrução é explícita: *"You never rebuild it on the person's machine… that's in `docs/PIPELINE.md`"* — ou seja, exatamente a parte que te interessa está fora deste arquivo. O único sinal de quantização é indireto: pack de ~24 GB para 56,8 B parâmetros ⇒ ~3,4 bits effective ⇒ **não é 4-bit uniforme, é misto por tensor**.
## 3. CPU vs GPU
Só CPU: inferência inteira em ARM64 com kernels que exigem `dotprod` (ARMv8.2). **Nenhum caminho de GPU/NPU.** Toda a gestão é CPU+flash: número de experts residentes na RAM, núcleos pinados, `CTX=`, governor, swap off, `mlock` implícito via root.

## 4. Números concretos
12 GB RAM testados end-to-end; `mkargs.py` **aborta abaixo de ~10 GB**; pack **~24 GB**, pede **30 GB livres**; `CTX` padrão vs `CTX=65536` (menos experts residentes, respostas mais lentas); gate = **8 prompts** comparados *palavra por palavra* + medição de velocidade + corte acima de **46 °C** (throttle ~45 °C); primeira resposta ~1 min (load); API OpenAI-compat em `:8080/v1`; Snapdragon 730/855+, Exynos 9820+, Tensor.

## 5. Para o zylos
**Copiar (ideias/protocolos, não código):**- **Separação pack imutável / device profile em YAML.** Um pack único, e um perfil por máquina que declara RAM livre, NVMe livre, VRAM, ISA (`dotprod` → `avx2`/`avx512`/`vnni`). Isso é exatamente o que o zylos precisa e é a melhor ideia do arquivo.
- **`mkargs.py` como curva de trade-off declarada:** "mantém os experts que o dispositivo precisa para a velocidade alvo e dá o resto da RAM ao contexto". Fórmula copiável: `RAM_experts = RAM_livre − KV(CTX)` e o inverso para escolher CTX. No seu alvo (23,7 GB < 24 GB de pack) o pack **nunca** fica residente: isso vira streaming de experts por NVMe→PCIe, e a decisão vira orçamento por camada.
- **Gate com determinismo + gate térmico.** Palabra-por-palabra detecta regressão de kernel; o corte por temperatura é ouro num laptop (RTX 3050 throttla). Adapte para °C da GPU e TDP.
- **Perfil + args regeneráveis** (`engine.args`) permite trocar de máquina sem rebuild.

**Não serve:** tudo Android (root, bootloader, Magisk/LineageOS, `su -c`, wake lock); a exigência de `dotprod`; a ausência de tiering VRAM/SSD (aqui não há como copiar heterogeneidade); e o arquivo não traz **nada** sobre quantizar ou "melhorar" o modelo — para isso você precisa do `PIPELINE.md` (ou nada: este trecho é só infraestrutura de deployment).

— claude-fable-5.2 via GhostCLI · entrada 1677 / saída 2011 tokens
