# Perguntas frequentes

**O que é o zylos?** Um programa de agentes de IA que roda no seu computador: app, painel web, linha de comando e celular. Veja o [README](../README.md).

**Por onde começo?** [Instalar](DEPLOYMENT.md) e depois [o primeiro agente](primeiro-agente.md).

**Preciso de Docker?** Não. O código dos bots roda também no sandbox do próprio sistema: [execucao-codigo.md](execucao-codigo.md).

**Posso usar modelo que roda na minha máquina?** Sim: [provedores-locais.md](provedores-locais.md).

**Onde ficam os meus dados?** Depende de como você usa o zylos: [qual é a sua pasta de dados](../runbooks/backup-restore.md). O que sai do computador está em [dados pessoais e privacidade](../runbooks/rb-zylos-dados-pessoais.md).

**Como faço cópia de segurança?** Ela já sai sozinha uma vez por dia: [cópia e volta dos dados](../runbooks/backup-restore.md).

**Troquei de computador. E agora?** [POP do computador novo](../playbooks/pop-computador-novo.md).

**O zylos avisou que está com problema.** [POP do aviso](../playbooks/pop-zylos-doente.md). Para olhar por conta própria: `zylos-cli doutor`.

**A conversa parou ou repete.** [POP da conversa parada](../playbooks/pop-conversa-parada.md).

**Abri o painel e ele diz que não achou o gateway.** O gateway não está rodando: abra o app, ou `zylos-daemon iniciar`.

**Como abro o zylos para outros aparelhos da rede?** [seguranca.md](seguranca.md). Para o celular, use o pareamento: [celular.md](celular.md).

**Vim do Hermes.** [MIGRATION.md](MIGRATION.md).

**O que mudou?** [NOVIDADES.md](NOVIDADES.md).

**Como contribuo ou compilo?** [CONTRIBUTING.md](CONTRIBUTING.md) e [DEVELOPMENT.md](DEVELOPMENT.md).

**Achei uma falha de segurança.** [SECURITY.md](../SECURITY.md).

**Qual é a licença?** MIT ou Apache-2.0, à sua escolha: [LICENSE](../LICENSE).
