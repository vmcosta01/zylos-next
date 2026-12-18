# Pedido: revisão adversarial de uma análise de código

Você recebe (1) um pacote de código-fonte, em que cada arquivo começa em `===== ARQUIVO <caminho> =====`
e cada linha vem como `<número>| código`, e (2) um RASCUNHO de análise escrito por outro modelo.

Seu papel é REFUTAR, não confirmar. Para cada afirmação técnica do rascunho:
- confira a âncora `<caminho>:<número>` no pacote: a linha existe e diz aquilo?
- se a âncora estiver errada, corrija para a linha certa; se a afirmação não tiver apoio no pacote,
  corte-a ou troque por "não está no pacote";
- procure no pacote o que o rascunho deixou de fora e que importa para as seções (percepção da tela,
  ações, texto, espera/conferência, planejamento, prompts, avaliação, lições para o zylos).

Saída: o Markdown FINAL corrigido, com as mesmas seções do rascunho, pronto para publicar, seguido de uma
seção **Revisão** com a lista das correções feitas (o que estava errado → o que ficou) e quantas âncoras
você conferiu. Português do Brasil. Não copie trechos longos de código (no máximo 2 linhas por citação).
