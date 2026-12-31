# Auditoria da F29 etapas E a G (app do celular)

**Alvo:** PR #537, código de 24/12/2026 antes das correções abaixo. **Auditor:** Fable 5.2, sem ver a conversa de quem escreveu, só leitura, em 15 partes (um arquivo por vez, com as linhas de `docs/f29-celular/SEGURANCA.md` que valem para ele). **Veredito:** CHANGES_REQUIRED (6 partes aprovadas, 9 com mudança pedida).

O auditor leu cada parte separada, então muita resposta foi "fora do trecho". Por isso cada controle do SEGURANCA.md foi depois conferido no código inteiro, procurando a função e o teste citados. Dois dos defeitos reais (1 e 2) apareceram nessa conferência, e não na resposta do auditor.

## Mudanças obrigatórias

| # | Defeito | Correção | Prova |
|---|---|---|---|
| 1 | **Grave.** Aparelho travado por PIN errado ainda decidia: a camada `so_celular` rodava a decisão e só depois trocava a resposta por 403 | A recusa vem antes de a decisão rodar | `aprovar_pelo_celular_grava_dono_e_aparelho` (falhou antes da correção) |
| 2 | D1 prometia limite de pedidos por aparelho que não existia (o auditor apontou "nenhum limite aparece") | 1.200 pedidos por minuto por aparelho, resposta 429 | `limite_por_aparelho` |
| 3 | S6: a saída de `mobile.*` não era marcada como conteúdo externo | Todas as ferramentas `mobile.*` declaram conteúdo externo | `tela_vai_como_conteudo_externo` |
| 4 | E6: o painel não avisava conexão vinda da internet | O gateway lembra e o painel mostra o aviso | `aviso_origem_publica` |
| 5 | I1 citava um mecanismo que só vale para argumentos, e a coluna Teste citava testes que não existem com aquele nome | Texto e nomes corrigidos | cada nome da coluna Teste existe como função |
| 6 | O controle desligado antes de o aviso fixo aparecer derrubava o app | Parar cedo espera o aviso aparecer | leitura do código; sem teste automático |

## Achados recusados, com o motivo

- **`pendente` sobrescrito por dois pedidos ao mesmo tempo:** os pedidos ao mesmo aparelho passam um por vez pela trava `vez`.
- **Ritmo de 10 ações por segundo não segura:** a conta usa a décima ação anterior; se ela tem menos de um segundo, espera.
- **Id repetido sem resposta, fila cheia:** o gateway cria um id novo por ação e tem prazo; repetir a resposta poderia repetir a ação.
- **Janela de app comum desconhecido não é recusada:** é o combinado. São recusados os proibidos, o que está por cima da tela e as telas sensíveis das Configurações.
- **Biometria contorna o PIN travado ou ausente:** a função confere as duas coisas antes de liberar.
- **Texto livre na notificação do controle:** o texto é fixo, escrito pelo Rust, sem nome de bot nem conteúdo.
- **Aprovação gasta quando a rede cai no meio:** a pessoa confirma de novo; repetir sozinho poderia decidir duas vezes.
