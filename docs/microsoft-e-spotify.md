# Ligar a Microsoft e o Spotify

Os dois serviços só aceitam login de um aplicativo registrado por você. É grátis, não tem senha para copiar, e cada um se faz uma vez.

## Microsoft 365 e Outlook

1. Abra <https://entra.microsoft.com/#view/Microsoft_AAD_RegisteredApps/ApplicationsListBlade> e escolha **Novo registro**.
2. Dê o nome `zylos` e, em tipos de conta, marque a opção que inclui **contas pessoais da Microsoft**.
3. Deixe o endereço de redirecionamento vazio e registre.
4. No menu **Manifesto**, em `publicClient`, ponha `"redirectUris": ["http://127.0.0.1/callback"]` e salve. A tela comum não aceita esse endereço, por isso ele entra pelo manifesto.
5. Na **Visão geral**, copie o **ID do aplicativo (cliente)** e guarde em **Preferências → Cofre** com o nome `MICROSOFT_CLIENT_ID`.
6. Na tela **Integrações**, conecte **Microsoft 365 e Outlook**.

Em conta de trabalho, a empresa pode exigir que o administrador libere o aplicativo.

## Spotify

1. Abra <https://developer.spotify.com/dashboard> e escolha **Create app**.
2. Dê o nome `zylos`, ponha `http://127.0.0.1:8000/callback` em **Redirect URIs** e marque **Web API**.
3. Em **Settings**, copie o **Client ID** e guarde em **Preferências → Cofre** com o nome `SPOTIFY_CLIENT_ID`. O Client secret não é usado.
4. Na tela **Integrações**, conecte **Spotify**.

O Spotify só deixa um programa controlar a música em conta Premium.
