# Política de Privacidade

[English](PRIVACY.md) | Português (Brasil)

Última atualização: 2026-12-03

O Rheosync é um aplicativo de código aberto que roda no seu computador e
sincroniza arquivos com o seu Google Drive. Não existe servidor do Rheosync:
o desenvolvedor não coleta, recebe, armazena nem vende dados de usuários.

**Dados acessados.** Ao autorizar o app com a sua conta Google, ele acessa os
arquivos do seu Drive (escopo `https://www.googleapis.com/auth/drive`) apenas
para listar, baixar, enviar e sincronizar o que você configurar. Também lê o
seu e-mail para identificar a conta no app.

**Como os dados são tratados.**
- A comunicação com o Google acontece diretamente entre o seu computador e a
  API do Google Drive, por meio do [rclone](https://rclone.org/).
- Os tokens de acesso ficam no cofre do sistema (Windows Credential Manager
  ou Keychain), nunca em arquivo de texto.
- As configurações do app ficam em um arquivo local (`state.json`).
- Arquivos que costumam guardar segredos (`.env`, chaves privadas, arquivos de credenciais e tokens) não são sincronizados pelas pastas espelhadas, a menos que você os libere ou desligue isso em Filtros. A identificação é só pelo nome.
- As senhas das pastas cifradas ficam no mesmo cofre de credenciais.
- O histórico de sincronização e os arquivos substituídos (lixeira local) ficam no seu computador.
- Os logs de sincronização, que contêm nomes de arquivos e pastas, ficam no seu computador; os tokens são removidos deles.
- Um link público só é criado quando você confirma; qualquer pessoa com ele abre o item.
- O arquivo de diagnóstico só é gravado quando você o exporta, e nunca é enviado.
- O app não usa telemetria, análises nem publicidade.
- A única outra conexão de rede é a verificação de atualizações, feita no
  GitHub, quando o auto-update está configurado.

**Compartilhamento.** Os dados não são compartilhados com terceiros. O uso e a
transferência das informações recebidas das APIs do Google seguem a
[Política de Dados do Usuário dos Serviços de API do Google](https://developers.google.com/terms/api-services-user-data-policy),
incluindo os requisitos de Uso Limitado.

**Seus controles.** Para revogar o acesso, acesse
[myaccount.google.com/permissions](https://myaccount.google.com/permissions) e
remova o Rheosync. Para apagar os dados locais, remova a conta no app e
desinstale-o.

**Contato.** Abra uma issue em
[github.com/AlmeidaaFelipe/rheosync/issues](https://github.com/AlmeidaaFelipe/rheosync/issues).
