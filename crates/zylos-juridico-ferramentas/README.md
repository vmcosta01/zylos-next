# zylos-juridico-ferramentas

As rotinas jurídicas com rede e disco (DJEN, DataJud, TJES, autos) e as ferramentas que os bots chamam na conversa (F82.7).

As rotinas jurídicas que usam rede e disco (F64.2, F66.3, F78.1) e as ferramentas que os bots chamam na conversa (F82.7). A lógica está em `zylos_juridico`; o `zylos` de linha de comando e os bots usam as mesmas funções daqui.

## O que tem dentro

- `calendario_tjes`: O calendário do TJES no disco (F82.1): a consulta do DJEN o renova uma vez por dia pela página de feriados do tribunal e lista os atos do ano que mexem em prazo.
- `caso`: `juridico.autos` e `juridico.caso` (F82.7): o PDF dos autos e o grafo do caso, dentro do espaço de trabalho do bot.
- `certidao_djen`: A certidão em PDF de cada comunicação do DJEN (F85.4), com o SHA-256 num `.json` ao lado.
- `consulta_djen`: A consulta por período à API pública do DJEN (F85.4).
- `contas`: As ferramentas que só fazem conta ou leem o acervo local (F82.7): conferir citações, estimar o prazo de uma intimação, calcular prescrição e ler a ficha da peça.
- `dia`: O painel do dia do advogado (F85.6): o que chegou do DJEN e do PJe já lido, o prazo sugerido e o que a pessoa conferiu, por tenant, em `<casa>/painel-dia/<tenant>/`.
- `djen`: `zylos djen`: consulta o Diário de Justiça Eletrônico pela OAB e avisa as comunicações novas (F64.2).
- `ficha`: A ficha de um processo (F89.10): partes, fase, prazos, peças e o que falta, montada na hora do que o zylos já leu do PJe, do painel do dia e dos casos.
- `honorarios`: `juridico.honorarios`, `juridico.horas` e `juridico.fatura` (F85.9): o livro de honorários.
- `jurisprudencia`: `zylos jurisprudencia`: busca decisões do TJES com o inteiro teor (F78.1).
- `pdf`: O texto do PDF página por página, com as colunas no lugar.
- `pje`: `juridico.pje` (F85.1 e F85.2): lê o processo no PJe do tribunal pelo MNI, só consulta.
- `processo`: `zylos processo <número>`: acompanha um processo pelo DataJud (F66.3).
- `protocolo`: F86: o lado de disco do protocolo no PJe.
- `publicidade`: `juridico.publicidade` (F93.17): o texto de divulgação do escritório contra o Provimento 205/2021 da OAB.
- `rede`: As ferramentas que consultam tribunais (F82.7)
- `tabela`: A tabela dos autos (85.3)

## Testar

```sh
cargo test -p zylos-juridico-ferramentas
```

## Documentos

- [Runbook: prazos, DJEN, processos, autos, sigilo, prescrição (zylos)](../../runbooks/rb-zylos-prazos-e-processos.md)
- [RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)](../../runbooks/rb-zylos-juridico.md)
- [RB-zylos-pje: ler processos do PJe pelo serviço oficial (85.1 e 85.2)](../../runbooks/rb-zylos-pje.md)
- [Runbook: usar servidores MCP de terceiros (zylos)](../../runbooks/rb-zylos-mcp-cliente.md)
