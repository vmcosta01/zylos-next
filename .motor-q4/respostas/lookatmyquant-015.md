<!-- modelo: claude-fable-5.2 -->
## 1) O que este código faz de verdade

Só duas coisas: a constante `SYMBOLS` (11 caracteres: `+-*/×÷^()%<>`) e a função `kinds_of(ids, tok)`. Ela recebe uma matriz `(B, T)` de ids de token e devolve, para cada posição, um rótulo inteiro 0–3: 0 = dígito, 1 = dígito dentro do resultado de uma conta, 2 = símbolo aritmético, 3 = qualquer outra coisa.
Mecânica: memoiza a decodificação só dos ids únicos (`ids.unique().tolist()`); varre linha a linha com estado booleano `in_result`, ligado quando um token termina em `=` ou `\=`; separadores de formatação (`,`, `.`, `$`, `\,`) fazem `pass` para **herdar** a classe anterior; dígito fora de resultado → 0, dentro → 1; símbolo → 2; resto → 3 (que também é o default de `torch.full`). Retorna `out[:, 1:]` para alinhar "a posição *t* prevê o token *t+1*".

Fragilidades reais: tokens com espaço deixam de passar em `.isdigit()` e caem em 3; o dict `text` só cobre ids presentes no batch; é laço Python puro em `B×T`.

## 2) Quantização, calibração, bits, formato, KL, holdout, velocidade
**Nada disso existe aqui.** Não há imatrix, Hessiana, KL, grupos/block size, arquivo de pesos nem medição de qualidade. O único gancho conceitual: `kinds_of` é a *definição de rótulos* para **pesos por token** — ou seja, a perda/calibração e as métricas podem ser fatiadas por classe (acerto no resultado numérico vs. prosa vs. símbolo). Isso é infraestrutura de *avaliação/calibração ponderada*, não de quantização.

## 3) CPU vs. GPU

Roda 100% em CPU: sem matmul, sem autograd, alocação de `(B,T)` int64 e laço Python. Ficou em `torch` por estar no mesmo script do pipeline; poderia ser NumPy. Não pede GPU e não limita nada.

## 4) Números concretos

4 classes; 11 símbolos; fatia `[:, 1:]` (T−1 posições); memoização por ids únicos. Nenhum threshold, nenhum peso numérico, nenhum valor de bits.

## 5) O que o zylos copia e o que não serve
**Copiar (a ideia, não o código):**
- **Rotular posições do corpus de calibração por função** e usar esse rótulo para (a) ponderar a KLD de calibração e (b) reportar qualidade separada por domínio. Para o zylos: rótulos `prosa`, `código`, `JSON/tool-call`, `matemática`, `contexto longo`.
- **O deslocamento `[:, 1:]`** (alinhamento entrada→previsão) e a **memoização de decode** — ambos baratos e corretos.
- **Peso por token como multiplicador na perda**, para que a escolha de bits por camada/experto otimize a distribuição de uso real do seu workload, não a entropia média.

**Não serve:**
- O laço Python puro (invável para centenas de milhões de tokens) — vetorizar ou pré-gerar o rótulo uma vez e salvar em arquivo binário.
- A heurística "resultado de cálculo" via `=`: quebra com chat templates, tool calls e markdown.
- A dicotomia dígito-fora/resultado: irrelevante para um MoE 35B-A3B; sua sensibilidade está em **camada/experto e escala de ativação**, não em semântica de token.
- Toda a parte de quantização: ela simplesmente não está neste arquivo.

— claude-fable-5.2 via GhostCLI · entrada 624 / saída 1981 tokens
