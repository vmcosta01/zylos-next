# Protocolo de petições no PJe do TJES: o que as regras permitem (25/12/2026, virou a F86)

Leitura das páginas oficiais do CNJ e do TJES, sem login. Nenhuma operação do serviço do tribunal foi chamada, e o PJe não foi aberto.

## O que as regras dizem

- **Assinar e protocolar são atos do advogado.** O protocolo é feito "diretamente por aquele que tenha capacidade postulatória" (Resolução CNJ 185, art. 22). Ele responde pela "guarda, sigilo e utilização da assinatura digital", sem poder alegar uso indevido (art. 4º, § 2º).
- **Consulta automática deve usar o serviço oficial (MNI).** É o que dizem o art. 29, § 3º, da Resolução e os Atos Normativos 064/2021 e 083/2022 do TJES. O texto fala de consultas. Não achei norma que autorize nem que proíba um programa de preencher a tela na sessão do advogado.
- **Uso que derrube ou sobrecarregue o sistema pode bloquear o usuário**, com comunicação à OAB (art. 29). O CNJ também avisa que várias tentativas de entrada sem sucesso desativam a conta.
- **O código do autenticador é obrigatório** para advogados, mesmo com certificado (CNJ, desde 03/11/2025).

**Dá para enviar petição pelo MNI?** O serviço do TJES tem essa operação, mas a página oficial só fala em consultas e não diz se advogado pode usá-la nem com qual credencial. Ela tem um campo para a senha de quem peticiona, o que contraria a regra de a senha não passar pelo zylos. Por isso fica fora.

## Tamanho e formato no TJES

| Arquivo | Limite achado | Fonte |
|---|---|---|
| Petição principal enviada direto em PDF | 1,5 MB | comunicado do TJES de 13/09/2022 |
| PDF, na forma com o editor de texto | 3 MB | mesmo comunicado e FAQ do TJES (sem data) |
| Vídeo (mp4 ou ogg) e áudio (mp3) | 10 MB | FAQ do TJES |

São antigos, e não achei o ato que os fixa. Por isso os limites ficam numa configuração com fonte e data, e a pessoa confere o número atual na tela do PJe antes do primeiro uso. Pode haver quantos anexos forem precisos, se cada um respeitar o limite (Resolução CNJ 185, art. 13, § 4º).

## Dois cuidados

- **Rascunho no PJe.** Pelos manuais de outros tribunais, a petição precisa ser salva como minuta antes de receber anexos. Ela não entra no processo sem a assinatura, mas fica gravada no PJe. Na etapa 2, o zylos salvaria essa minuta.
- **Assinatura pelo zylos.** O Victor escolheu, em 25/12/2026, que o zylos assine e envie com o sim dele para cada petição (86.8). O ato continua sendo do advogado, que responde por ele (Resolução CNJ 185, arts. 4º e 4º-B), e não achei norma que autorize nem que proíba. Por isso o sim é por petição, vale só para os arquivos conferidos e fica registrado com o recibo.
- **Resposta a intimação.** No PJe da Justiça do Trabalho, a opção "Responder" vem marcada e fecha o expediente quando se assina. Pode haver algo parecido no TJES. O zylos avisa e deixa essa escolha com a pessoa.

## Com a extensão do navegador (F87), aprovada em 25/12/2026

- **Não mudam:** 86.1 a 86.5. Podem começar já.
- **Mudam o 86.6 e o 86.8:** o preenchimento e a assinatura com o sim acontecem no navegador que a pessoa já usa, sem a janela própria e sem apagar a sessão. As travas continuam iguais, e a extensão só age na tela de juntar petição.
- **O 86.7 é aproveitado:** o PJe simulado serve para testar os dois caminhos.

Por isso a etapa 2 espera a etapa 1 da F87, para não construir a mesma coisa duas vezes. O PJe simulado do 86.7 pode vir antes.

## O que fica fora

- Verificação de imagem, senha do token e código do Google: ficam com a pessoa.
- Assinar ou enviar sem o sim da pessoa para aquela petição.
- Abrir intimações ou dar ciência.
- Enviar petição pelo MNI.
- Ação nova: a primeira versão só atende processo em andamento.

**Alternativa para a etapa 2.** O TJES também recebe petição em processo em andamento pelo portal Jus.br, desde o aviso de 07/01/2025. O manual do portal descreve anexos e rascunho numa tela só. O 86.6 começa comparando as duas telas e escolhe uma.

## Consulta ao TJES, a enviar pelo advogado

> Sou advogado e uso um programa próprio, no meu computador, para organizar petições. Consulto:
>
> 1. É permitido que o programa preencha a tela de juntada do PJe (tipo, descrição e anexos) na sessão que eu mesmo abri, com meu certificado e meu código?
> 2. É permitido que, depois de eu conferir e confirmar cada petição, o mesmo programa acione a assinatura e o envio nessa sessão, com a senha do certificado digitada por mim?
> 3. A operação entregarManifestacaoProcessual do MNI está disponível para advogados? Com qual cadastro e credencial?
> 4. Qual é o limite atual de tamanho por arquivo e qual ato o define?

A página do TJES sobre acesso automatizado não traz contato, então falta descobrir o canal certo. A etapa 1 não espera por isso.

## Fontes

- [Resolução CNJ 185, texto compilado](https://atos.cnj.jus.br/files/compilado1333052025112469245e9143629.pdf)
- [TJES: acesso automatizado por sistemas externos](https://www.tjes.jus.br/portal-transparencia/tecnologia-da-informacao-e-comunicacao/acesso-automatizado-por-sistemas-externos/)
- [TJES: Ato Normativo 064/2021](https://www.tjes.jus.br/corregedoria/2021/07/27/ato-normativo-no-064-2021-disp-27-07-2021/) e [083/2022](https://www.tjes.jus.br/corregedoria/2022/06/30/ato-normativo-no-083-2022-disp-30-06-2022/)
- [TJES: comunicados a usuários externos](https://www.tjes.jus.br/pje/ajuda/comunicados/usuarios-externos/) e [FAQ do PJe](https://www.tjes.jus.br/wp-content/uploads/ANEXO-12-FAQ-PJe-NOVO.docx)
- [CNJ: bloqueio de acessos à PDPJ](https://www.cnj.jus.br/cnj-informa-sobre-bloqueio-de-acessos-aos-sistemas-pdpj/) e [autenticação em dois fatores](https://www.cnj.jus.br/em-combate-ao-golpe-do-falso-advogado-cnj-inicia-autenticacao-em-dois-fatores-para-usuarios-do-pje/)
- [Manual do Portal de Serviços do Jus.br](https://docs.pdpj.jus.br/assets/files/Manual_PortalExterno-cfc4a04b8dbcf71ac13a6c90078a758b.pdf) e [guia de petição do TRT-2](https://ww2.trt2.jus.br/fileadmin/pje/guias/GuiaPratico-AdvP_IntermediariaEAvulsa.pdf)
