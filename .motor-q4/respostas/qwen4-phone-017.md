<!-- modelo: claude-fable-5.2 -->
## 1. O que este código faz de verdadeÉ **harness de gate de release**, não motor de inferência. Fluxo:

- Parseia `devices/<id>.yaml` com `awk` extraindo `adb_serial`, `wifi_ip`, `skin_sensor`.
- Um `curl` para `http://$IP:8080/v1/chat/completions` com `gate/rl/hi.json` — **warmup/paginação de pesos** antes de medir.
- Loop sobre 8 prompts fixos: `code1 g1 g3 g5 g7 g13 t1 t3`.
- Antes de cada prompt: `adb shell cat $SK/temp | tr -dc 0-9` → guarda térmica; se `> 46000`, `exit 3` ("let it cool").
- `curl` do prompt → `gate/out-check/$p.json`; depois um `python3` heredoc compara `choices[0].message.content` com `gate/golden/$p.txt` por **igualdade exata de string** e imprime `timings.predicted_per_second`.- `bad=1` → `FAIL`, senão `PASS`.

Não há quantização, calibração, alocação de bits nem formato de arquivo neste trecho. É só teste de regressão + velocidade.

## 2. Algoritmos / métricasNenhum de quantização. As únicas medidas são **match exato (greedy determinístico)** e **tok/s vindos do próprio servidor** (campo `timings`). Sem KL, sem holdout, sem perplexidade, sem variância, sem TTFT, sem separação prefill/decode.

## 3. CPU vs GPU

O script é **CPU-only e trivial** (awk/curl/python), roda no host. Toda inferência acontece **do lado do servidor** (`:8080`), que é quem decide CPU/RAM/GPU. Nada aqui toca acelerador.

## 4. Números concretos
8 prompts; timeout **900 s** por request (inclusive warmup); porta **8080**; limiar térmico **46000 → 46 °C** (imprime `$((k/1000))`); exit code **3**; tok/s com `%5.2f`; 1 request de aquecimento.

## 5. O que o zylos copia / não copia
**Copiar:**
- **Golden + igualdade exata sob decoding greedy.** Após re-quantizar, é o teste mais barato de "não quebrei nada". Rode antes/depois do mesmo binário.
- **Guard térmico por prompt com abort e cooldown** — crítico num i5-13420H + RTX 3050 Laptop que vai ficar saturado. Adapte: `nvidia-smi --query-gpu=temperature,utilization.gpu` e temperatura de pacote via hwmon/LibreHardwareMonitor.
- **Warmup antes de cronometrar** — no seu caso é obrigatório: a primeira passada é a leitura de ~28–32 GB do NVMe, e sem warmup você mede disco, não inferência.
- Logs por prompt em JSON.

**Não serve:**
- **Igualdade exata como critério geral.** Só vale re-executando o mesmo artefato na mesma máquina. Ao mudar quantização/bit-alocação, troque por métrica fuzzy (F1 por token, distância de edição) **ou KL/perplexidade contra o FP16 em holdout** — que é o que de fato mede "a quantização piorou".
- **Medição de amostra única.** Rode N≥5 e reporte mediana/p95; prefill e decode separados (o offload de SSD castiga prefill muito mais que decode, e um MoE de 3B ativos é dominado por decode).
- `adb_serial`, `skin_sensor`, HTTP via Wi-Fi no LAN (use `127.0.0.1`).
- **Fail-open:** se `cat $SK/temp` falha, `k` vazio → `0` → nunca aborta. E não há `-f`/checagem de HTTP no curl: warmup que falha passa silencioso.
- `bad=1` só imprime `FAIL`; **não seta exit code** — inútil em CI.
- **Falta o gate que o zylos mais precisa:** orçamento de memória (VRAM 6 GB + RAM + mmap NVMe), risco de OOM/thrash e TTFT em cada camada alocada.

— claude-fable-5.2 via GhostCLI · entrada 842 / saída 2251 tokens
