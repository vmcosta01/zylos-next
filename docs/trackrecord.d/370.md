### 2026-12-16 — F50.12: documentação inicial por pasta

| Item | Status | Evidência |
|---|---|---|
| 50.12 Documentação inicial por pasta | 🟡 | `zylos_documentos::doc_pasta`: `pastas_do_projeto` (pastas com arquivo, sem `target`/`node_modules`/ocultas, sem seguir link; subpasta que não deu para varrer entra na lista para aparecer como não lida); `planejar` pergunta antes quando são mais de 15 pastas; `arquivos_da_pasta` (sem ocultos como `.env`, sem links, sem o `_visao.md` gerado, teto por arquivo e por pasta); `Leitor` recebe só o caminho relativo e o texto, sem acesso ao disco; `documentar` marca a pasta como não lida com o motivo (erro de leitura, sem texto, leitor falhou, resposta vazia) e segue com as outras; `relatorio` lista as não lidas no fim; `gravar` escreve `_visao.md` com marca no frontmatter e nunca sobrescreve arquivo escrito à mão nem segue link. 7 testes, incluindo "leitor falhando marca a pasta como não lida". Falta: comando `zylos` que chama com um modelo real e medida no PC. |

Escrita na GhostCLI: rascunho GLM-5.3 (a checagem da marca nunca casava, então o arquivo gerado era tratado como manual; e a checagem de link subia até a raiz do disco; reescrito). Revisão MiMo-V2.6-Pro, 6 achados conferidos:
- Corrigidos: `_visao.md` que é link simbólico seria seguido e escrito fora do projeto; erro de escrita numa pasta parava as outras (agora `Gravacao` com gravadas e puladas); sem teto total por pasta; frontmatter com CRLF deixava de ser reconhecido; subpasta ilegível sumia em silêncio.
- Aceito: janela curta entre conferir e gravar (uso local, um processo só).

Testes: zylos-documentos `doc_pasta` 7/7; clippy `-D warnings` em zylos-documentos limpo.
