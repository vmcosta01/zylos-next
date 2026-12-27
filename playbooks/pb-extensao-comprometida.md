# Playbook: extensão do navegador fez ou mostrou algo estranho

## Quando usar

Use quando a extensão do navegador fez ou mostrou algo estranho: arquivo
alterado, ordem escondida numa página, site liberado por engano ou outra
extensão tentando falar com a ponte.

## Primeiros 5 minutos

1. Nas Preferências, clique em "Desligar e parar tudo".
2. Não apague nada ainda. Guarde o que viu na tela.
3. Não clique em link nem em botão da página estranha.

## Descobrir o que houve

### Arquivo alterado

O painel mostra "Os arquivos da extensão mudaram. Reinstale pelo zylos."
Isso quer dizer que a impressão não bate. Um arquivo foi trocado.

### Ordem escondida numa página

A página anexada pode ter trazido uma ordem escondida. A pergunta roda sem
ferramenta nenhuma e a página vai cercada como dado, não como ordem. Se a
resposta citou algo que não está na página, há um aviso de citação.

### Site liberado por engano

O painel só lê site que a pessoa liberou. Se um site foi liberado por engano,
confira a lista de sites nas Preferências e veja qual foi liberado.

### Outra extensão tentando falar com a ponte

A ponte `com.zylos.ponte` repassa só as rotas da lista. Confira se outra
extensão está tentando falar com ela e se o zylos está aberto.

## Resolver

### Arquivo alterado

Reinstale pelas Preferências. Isso refaz os arquivos e a impressão.

### Ordem escondida numa página

Não use a página de novo. Pergunte de novo sem anexar a página.

### Site liberado por engano

Remova o site liberado por engano nas Preferências.

### Outra extensão tentando falar com a ponte

Desligue a outra extensão. Se o problema continuar, reinstale a extensão do
zylos pelas Preferências.

## Depois

Registre o que aconteceu, sem dado pessoal nem texto da página. Anote:

- o que o painel mostrou;
- qual caso foi: arquivo alterado, ordem escondida, site liberado por engano
  ou outra extensão falando com a ponte;
- o que foi feito para resolver;
- se o zylos voltou a funcionar.

Cite `zylos-extensao` e `zylos-extensao-ponte` no registro.
