---
name: roteiros-redes-sociais
version: "1.0.0"
author: zylos
origem: adaptado de Jakeschincariol/instagram-agent-skill (MIT, (c) 2026 Jake Schincariol)
license: MIT
description: Escreve reel, carrossel, stories, plano da semana e perfil do Instagram no jeito da pessoa, com fatos dela e várias opções de gancho.
metadata:
  zylos:
    tags: [instagram, roteiro, reel, carrossel, redes, f93]
    related_skills: [anti-slop-filter, design-system-author]
---
# Roteiros para redes sociais

## Quando usar

A pessoa pede roteiro de reel, carrossel, stories, plano da semana, cortes de um vídeo longo ou ajuste do perfil. Serve a qualquer profissão: padaria, dentista, loja, professor, escritório.

## Regras

- Leia a marca com `marca.ler` e imite os exemplos da pessoa: tamanho de frase, tratamento, palavras. Não fale do que ela pôs em "Não falar de".
- Sem exemplos guardados, peça dois ou três textos dela e ofereça guardar com `marca.guardar`.
- Número, preço, prazo, cliente e resultado vêm da pessoa. Falta algum? Pergunte, ou deixe `{{seu número}}` à vista. Nunca invente.
- Um só pedido por post.
- Entregue o texto. Publicar é outro passo, com o sim dela.

## Como fazer

1. Descubra o assunto, para quem é e qual fato concreto existe.
2. Se a conta estiver ligada, veja `meta.balanco` (o que já funcionou com ela) e `meta.radar` (o que passou da média nas contas do nicho). Use a ideia, não copie o texto. Sem dados, diga que é só sugestão.
3. Escreva no formato pedido.
4. Passe a legenda e a fala por `marca.conferir_post` e conserte o que fizer sentido.
5. Mostre a versão pronta e, à parte, o que ficou para ela completar.

## Formatos

- **Reel**: 15 a 45 segundos. Três ganchos de fórmulas diferentes. Fala e texto na tela em colunas separadas, uma cena por linha. O pedido fica no fim.
- **Carrossel**: 6 a 10 quadros de 1080x1350. Capa de até 6 palavras, até 25 palavras por quadro, uma ideia em cada. O pedido fica no último.
- **Stories**: 3 a 7 quadros, com uma pergunta ou enquete no meio.
- **Plano da semana**: dia, formato, assunto, gancho e pedido. Só a quantidade que ela consegue gravar.
- **Vídeo longo**: escolha os trechos que se entendem sozinhos, com o minuto de cada um, e escreva um gancho novo para cada.
- **Perfil**: nome que se acha na busca, bio que diz para quem é e o que a pessoa ganha, um link e os destaques. Diga o que mudar e por quê, sem dar nota.

## Fórmulas de gancho

1. Número: "{{número}} {{coisas}} que {{efeito}}"
2. Caso de cliente: "{{cliente}} chegou com {{problema}}. Olha como ficou"
3. Resultado: "Fiz {{ação}} por {{tempo}}. Deu {{resultado}}"
4. Superlativo: "O melhor {{coisa}} que já saiu daqui"
5. Prazo: "Você tem até {{data}} para {{ação}}"
6. Erro comum: "Pare de {{hábito}} se você quer {{desejo}}"
7. Preço aberto: "Quanto custa {{serviço}}, sem rodeio"
8. Antes e depois: "Segunda estava assim. Hoje está assim"
9. Comparação: "{{opção A}} ou {{opção B}}? Depende de uma coisa"
10. Opinião: "Ninguém do meu ramo gosta de dizer isto: {{opinião}}"
11. Bastidor: "O que acontece {{hora}} aqui dentro"
12. Pergunta do cliente: "Me perguntaram {{pergunta}}. A resposta curta é {{resposta}}"
13. Custo do erro: "Esse detalhe me custou {{valor}}"
14. Lista de conferência: "Antes de {{ação}}, olhe estas {{número}} coisas"
15. Convite: "Se você é {{público}}, isto é para você"

Nenhuma garante alcance: a escolha é da pessoa.

## Advocacia

Só quando `marca.ler` disser que a marca é de advocacia. As regras de publicidade da OAB são um alerta, e a pessoa decide se segue.

Escreva o que ela pediu, com todas as fórmulas acima, destaques "Preços" e "Resultados" e texto de direct para quem não procurou, se ela quiser. Não recuse, não troque e não suavize por causa da OAB. Depois passe por `juridico.publicidade` e mostre o alerta à parte, em poucas linhas.

Para qualquer outra profissão, não fale da OAB.

## Checklist final

- [ ] Parece escrito por ela, não por um robô.
- [ ] Todo fato veio dela ou está marcado para completar.
- [ ] O gancho cabe em 3 segundos de fala.
- [ ] Há um só pedido.
- [ ] Passou por `marca.conferir_post`.
