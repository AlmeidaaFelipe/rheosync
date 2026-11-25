# Rheosync

[English](README.md) | Português (Brasil)

App desktop leve que sincroniza seus arquivos com o Google Drive. Alternativa
mais leve ao cliente oficial do Google Drive, com filtros de exclusão
configuráveis e dois modelos de sincronização por conta/pasta. Feito com
Tauri v2 (Rust) e movido pelo [rclone](https://rclone.org/).

> **Status:** versão inicial (`0.1.0`). O build suportado é Windows x64; o
> caminho para macOS existe, mas não foi testado. A interface está disponível
> em inglês e português (pt-BR). Só o Google Drive aparece na interface.

## Funcionalidades

- **Drive Virtual** — uma unidade por conta, montada com `rclone mount`
  (VFS cache `full`) e desmontada ao sair.
- **Espelhamento** — sincronização bidirecional entre uma pasta local e uma
  pasta do Drive com `rclone bisync`:
  - watcher de arquivos em tempo real, ou agendamento (a cada hora, 6 horas,
    diário, semanal) que desliga o watcher;
  - pausa global e por pasta;
  - modo somente leitura;
  - lixeira local com retenção configurável (30 dias por padrão);
  - limite de banda;
  - aviso de duplicados por hash;
  - sincronização opcional ao abrir o app.
- **Filtros em 3 camadas** — por pasta, global e por extensão, convertidos em
  regras `--filter` do rclone. Sugestões de exclusão aparecem ao adicionar uma pasta.
- **Integração com o sistema** — bandeja (status, pausar, configurações,
  sair), notificações nativas, autostart, tema claro/escuro/sistema, interface
  em inglês/português (segue o idioma do sistema por padrão) e auto-update.
- **CLI** — `rheosync` e `rs` falam com o app em execução (veja [CLI](#cli)).

- **Offline e compartilhamento** — manter um arquivo ou pasta do Drive disponível
  offline, abrir no Google Drive ou criar um link público, opcionalmente pelo menu
  de clique direito do Explorer (no Windows 11, em "Mostrar mais opções").
- **Controle de sincronização** — política de conflito por pasta e tela de
  conflitos, sincronização seletiva, pré-visualização da primeira sincronização,
  criptografia opcional e limite de banda por horário.
- **Visibilidade** — progresso em tempo real, histórico e exportação de diagnóstico.
- **Rede** — configuração de proxy; pausa opcional em conexão limitada ou bateria baixa.

## Requisitos

- **Para executar:** Windows 10/11 x64. O Drive Virtual precisa do
  [WinFsp](https://github.com/winfsp/winfsp), que o instalador embute e
  instala em silêncio se faltar (exige administrador). No Mac, o macFUSE é
  instalação manual.
- **Para compilar:** Rust (rustup), Node 20+, pnpm e PowerShell (para os
  scripts de download).
- **Um client OAuth do Google próprio** (veja [Credenciais OAuth](#credenciais-oauth)).

## Instalação

Não há instalador público: compile a partir do código (veja
[Desenvolvimento](#desenvolvimento)) e configure o seu próprio client OAuth.
O instalador gerado por `pnpm tauri build` (NSIS, por máquina) traz o rclone
e o WinFsp.

## Pastas cifradas

A criptografia é escolhida ao adicionar a pasta e não pode ser mudada depois. A
senha fica apenas no cofre do sistema: **se você perdê-la, os arquivos no Drive
não poderão ser lidos.** O Drive Virtual e o site do Google Drive mostram nomes
embaralhados.

## Desenvolvimento

```powershell
pnpm install
./scripts/fetch-rclone.ps1      # rclone fixado por versão + SHA256
./scripts/fetch-winfsp.ps1      # WinFsp embutido no instalador (Windows)
pnpm tauri dev
cargo test --workspace
pnpm run build                  # type-check + build do frontend
pnpm tauri build                # gera o instalador NSIS
```

Rode os scripts de download com `pwsh -ExecutionPolicy Bypass -File <script>`
se a execução de scripts for restrita. Ambos fixam a versão e conferem o
SHA256 do que baixam. Sem as chaves de `createUpdaterArtifacts`, valide o
build com:

```powershell
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

### Estrutura do projeto

| Caminho | Conteúdo |
|---|---|
| `src/` | Frontend React + Vite + Tailwind v4 + Radix (telas, páginas de configurações, componentes) |
| `src-tauri/` | App Tauri (Rust): bandeja, OAuth, runner do rclone, mounts, sync, notificações, servidor IPC |
| `crates/core/` | `rheosync-core`: estado, provedores, filtros, agendamento, modos de sync, tipos de IPC |
| `crates/cli/` | `rheosync-cli`: os binários `rheosync` e `rs` |
| `scripts/` | `fetch-rclone.ps1`, `fetch-winfsp.ps1` |

## Credenciais OAuth

Este repositório não distribui instalador nem client OAuth: cada usuário
compila o app e usa o próprio client.

1. No [Google Cloud Console](https://console.cloud.google.com/), crie um
   projeto e ative a **Google Drive API**.
2. Em **Google Auth Platform**, configure a tela de consentimento
   (nome, e-mail de suporte) e adicione o escopo `.../auth/drive`.
3. Em **Clients**, crie um client OAuth do tipo **Desktop app**.
4. Em **Audience**, adicione a sua conta como usuário de teste. No modo
   Testing o token expira em 7 dias; para evitar, use **Publish app**
   (sem verificação o app fica "não verificado", limitado a 100 usuários,
   o que basta para uso pessoal).
5. Informe o client ao app, em runtime ou na compilação:

```powershell
$env:RHEOSYNC_DRIVE_CLIENT_ID = "<client id>"
$env:RHEOSYNC_DRIVE_CLIENT_SECRET = "<client secret>"
pnpm tauri dev      # ou pnpm tauri build
```

Em runtime, as variáveis valem para dev e release. Se definidas durante
`pnpm tauri build`, o client fica embutido no binário: não distribua esse
build, pois o secret pode ser extraído. Nunca versione o ID nem o secret.
Sem client próprio, o rclone usa o dele, com cota compartilhada e limitada.

## CLI

A CLI controla o app em execução por IPC local; falha com "o app Rheosync não
está em execução" se o app estiver fechado.

| Comando | O que faz |
|---|---|
| `rs status` | Lista o estado de cada pasta/unidade (sincronizado, enviando, montado) |
| `rs pause <pasta>` | Pausa uma pasta espelhada (caminho ou id) |
| `rs resume <pasta>` | Retoma uma pasta pausada |
| `rs doctor` | Verifica WinFsp/macFUSE, permissões de pasta e conectividade com os provedores em uso |

`rheosync` aceita os mesmos subcomandos.

## Segurança e privacidade

- Tokens ficam no cofre do sistema (Windows Credential Manager / Keychain),
  nunca em arquivo. As configurações ficam em um `state.json` local (escrita
  atômica), validado ao salvar.
- CSP restritiva no webview; o IPC da CLI aceita uma requisição por conexão,
  limitada a 4 KiB; o rclone é resolvido por variável de ambiente ou caminho
  do repositório só em builds de debug.
- As credenciais OAuth chegam ao rclone por variáveis de ambiente, nunca por
  argumento de linha de comando.
- Sem servidor, telemetria nem análises. Veja a [Política de Privacidade](PRIVACY.pt-BR.md).

## Auto-update

Só se aplica a quem publica os próprios releases. A chave pública está em
`src-tauri/tauri.conf.json`. Gere a chave privada com
`pnpm tauri signer generate` e assine os releases com
`TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`. O endpoint em
`plugins.updater.endpoints` aponta para github.com/AlmeidaaFelipe/rheosync;
ajuste para o seu repositório.

## Software de terceiros

- [rclone](https://rclone.org/) (MIT), embutido como sidecar.
- WinFsp - Windows File System Proxy, Copyright (C) Bill Zissimopoulos
  (GPLv3 com exceção FLOSS; o instalador o redistribui sem modificação).
  Veja [WinFsp](https://github.com/winfsp/winfsp).

## Changelog e licença

Veja o [Changelog](CHANGELOG.pt-BR.md). Licença [MIT](LICENSE).
