### 2026-12-25 — F85.1/F85.2: ler processos do PJe pelo serviço oficial (MNI), só leitura

- 🟡 **85.1** Ferramenta `juridico.pje`: capa, partes, movimentações e documentos pelo MNI 2.2.2, do 1º e
  do 2º grau. Só existe a operação de consulta; intimação não é aberta nem baixada. Senha recusada
  trava até a pessoa mandar tentar de novo; endereço só `https` em `.jus.br` e do tribunal do número;
  resposta com teto de tamanho, elementos e profundidade; sigiloso só com liberação registrada (quem,
  quando, por quê). Cartão "Processos do PJe" na aba Tokens e cofre e rotas `/api/v1/pje`.
  Evidência: `cargo test -p zylos-juridico mni` (11), `-p zylos-juridico-ferramentas` (43) e
  `-p zylos-gateway --lib pje_api` (4), contra um tribunal simulado. Falta a leitura no TJES de verdade.
- 🟡 **85.2** Os documentos entram no índice dos autos com o texto por página; `juridico.autos` aceita
  `processo` e devolve o trecho com documento, página e linha. Consultar de novo só traz o que é novo
  (teste: 7 pedidos em 4 consultas, conteúdo repetido não entra duas vezes). Falta a leitura no TJES.
- ✅ Defeito achado no caminho: a máscara do sigilo (66.11) lia as mensagens já em JSON e não reconhecia
  "Autor:" no começo de uma linha, então o nome da parte ia ao modelo. O teste
  `partes_uma_por_linha_tambem_sao_escondidas` falhava antes da correção e passa agora.
- Documento: `runbooks/rb-zylos-pje.md`.
