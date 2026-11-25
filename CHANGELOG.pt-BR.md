# Changelog

[English](CHANGELOG.md) | Português (Brasil)

Formato [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/),
versionamento [SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado
- Página Atividade: progresso em tempo real (arquivo, velocidade, tempo restante), histórico, resolução de conflitos, itens offline e exportação de diagnóstico.
- Política de conflito por pasta (padrão: manter os dois) e sincronização seletiva de subpastas.
- Pré-visualização da primeira sincronização de uma pasta (envios, downloads, exclusões) sem alterar nada.
- Ações de compartilhamento: abrir no Google Drive, ou criar link público após confirmação.
- Itens offline: manter uma cópia sincronizada de um arquivo ou pasta do Drive.
- Menu opcional de clique direito no Explorer (abrir no Drive, link público, disponível offline).
- Criptografia opcional por pasta (rclone `crypt`); a senha fica no cofre do sistema e não pode ser recuperada.
- Configuração de proxy (sistema, direto, manual), limite de banda por horário e pausa em conexão limitada ou bateria baixa.
- Persistência do estado do app (`state.json`, escrita atômica).
- OAuth via `rclone authorize`; tokens no cofre do sistema (`keyring`).
- Drive Virtual por conta (`rclone mount`, VFS cache `full`), desmontado ao sair.
- Espelhamento bidirecional (`rclone bisync`) com watcher em tempo real,
  agendamento (desliga o watcher), pausa global/por pasta, somente leitura,
  lixeira local, limite de banda e aviso de duplicados por hash.
- Filtros em 3 camadas convertidos para `--filter` do rclone.
- Modais de adicionar conta e adicionar/editar pasta (diálogo nativo, sugestões de exclusão).
- Bandeja (status, pausar, configurações, sair), notificações nativas, autostart, auto-update.
- CLI `rs`/`rheosync`: `status`, `pause`, `resume` (IPC com o app) e `doctor` real.
- Interface em inglês e português (pt-BR): configuração de idioma em Geral (Sistema/English/Português), aplicada à interface, menu da bandeja, notificações e mensagens de erro.
- Opções do Drive Virtual em Avançado: tempo e limite de tamanho do cache; letra da unidade por conta (Windows); proteção contra exclusão em massa configurável (`bisync --max-delete`, 50% por padrão).
- `LICENSE` (MIT) e `PRIVACY.md` (política de privacidade), em inglês e pt-BR.

### Segurança
- A exportação de diagnóstico remove tokens, segredos, e-mails e a pasta do usuário.
- Argumentos vindos do menu do Explorer são validados e nunca agem sem um clique.
- CSP restritiva no webview; `vite` 7.3.7 e override de `source-map-js` (`pnpm audit` limpo).
- `fetch-rclone.ps1` fixa versão e confere SHA256; `rclone` por env/caminho de repo só em debug.
- IPC da CLI: uma thread por conexão e requisição limitada a 4 KiB.
- `save_state` valida pastas (caminho absoluto, sem `-` inicial, conta existente).

### Corrigido
- Os limites de upload e download estavam trocados.
- Um erro temporário podia disparar `--resync`, que pode trazer arquivos apagados de volta.
- A primeira sincronização de uma pasta que não existia no Drive falhava.
- Arquivos antigos movidos para a lixeira podiam ser apagados na hora, em vez de após o prazo de retenção.
- Mudanças nas exclusões agora são percebidas pelo motor de sincronização (arquivo de filtros), sem tratar itens excluídos como apagados.
- Erros ao salvar as configurações agora aparecem no app.
- Mudar o limite de banda agora vale para as unidades já montadas (elas são remontadas).

### Alterado
- Ao refazer a base de sincronização, vence a versão mais nova do arquivo (antes vencia sempre a local). Pastas existentes a refazem uma vez após esta atualização.
- O cache do Drive Virtual agora mantém arquivos por 24 horas (até 10 GB) em vez de 1 hora, o padrão do rclone.
- Mensagens e ajuda da CLI (`rs`/`rheosync`) agora em inglês.
- App só Google Drive na interface (backend ainda suporta os demais).
- Instalador Windows (NSIS, por máquina) embute e instala o WinFsp em silêncio; `scripts/fetch-winfsp.ps1` (versão + SHA256). Atribuição do WinFsp no README (Sobre aponta para o repositório).
- Client OAuth do Google por usuário (`RHEOSYNC_DRIVE_CLIENT_*`, em runtime ou na compilação); o projeto não distribui instalador nem client embutido. O README documenta como criar o client.
- Documentação agora em inglês (padrão) e pt-BR (`*.pt-BR.md`); seções de instalação e OAuth do README reescritas, typo corrigido.
- Detecção do WinFsp confere `winfsp-x64.dll`.
- URL do repositório (updater e changelog) → github.com/AlmeidaaFelipe/rheosync.
- Crate `rheosync-cli` agora expõe `lib` com dois binários finos.
- Design system migrado para os tokens do projeto dock (Fluent 2, accent vermelho `#fc0e47`, raios 6/8px, fonte Segoe UI Variable).
- Login OAuth: credenciais vão por variável de ambiente do `rclone` (não mais por argumento), com timeout de 5 min e mensagens de erro tratadas.
- Salvar estado recusa duas pastas com o mesmo nome-base na mesma conta.
- `mounts.rs`: `map_or` simplificado (`is_ok_and`), clippy limpo.
