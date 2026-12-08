# Rheosync

[English](README.md) | Português (Brasil)

App desktop leve que sincroniza seus arquivos com o Google Drive: uma alternativa mais leve ao cliente oficial, com filtros de exclusão configuráveis e dois modelos de sincronização por conta e pasta.

<p align="center"><img src="assets/screenshots/rheosync-pt-BR.png" alt="Tela de boas-vindas do Rheosync" width="860"></p>

## Por quê

O cliente oficial do Google Drive é pesado e dá pouco controle sobre o que é sincronizado. O Rheosync é um app nativo pequeno (Tauri v2 e Rust) movido pelo [rclone](https://rclone.org/). Você escolhe, por pasta, o que deixar de fora, e decide entre um Drive Virtual que monta sob demanda e um espelho bidirecional de uma pasta local.

Não há servidor do Rheosync, telemetria nem analytics: seus arquivos vão direto entre o seu computador e o seu Drive.

> Versão `1.0.0`, distribuída apenas como código-fonte. Nenhum instalador ou release é publicado: você compila o app e usa o seu próprio client OAuth do Google (veja [Instalação](#instalação)).

## Funcionalidades

**Sincronização**
- **Drive Virtual:** uma unidade por conta, montada com `rclone mount` (cache VFS `full`) e desmontada ao sair.
- **Espelhamento:** sincronização bidirecional entre uma pasta local e uma pasta do Drive com `rclone bisync`, com monitoramento em tempo real ou agendamento (a cada hora, 6 horas, diário, semanal) que desliga o monitoramento.
- Pausa global e por pasta, modo somente leitura e sincronização opcional ao abrir o app.
- Lixeira local com retenção configurável (30 dias por padrão).
- Política de conflito por pasta e uma tela para resolver arquivos em conflito.
- Sincronização seletiva de subpastas e pré-visualização da primeira sincronização.
- Criptografia opcional por pasta e aviso de duplicados por hash.

**Filtros**
- Três camadas (por pasta, global e por extensão), convertidas em arquivos de filtro do rclone.
- Sugestões de exclusão ao adicionar uma pasta.
- Arquivos que costumam guardar segredos (`.env`, chaves privadas, credenciais) ficam fora das pastas espelhadas por padrão.

**Offline e compartilhamento**
- Deixe um arquivo ou pasta do Drive disponível offline.
- Abra no Google Drive ou crie um link público, opcionalmente pelo menu de clique direito do Explorer (no Windows 11, em "Mostrar mais opções").

**Visibilidade e rede**
- Início com progresso em tempo real, histórico, resolução de conflitos, itens offline e exportação de diagnóstico.
- Configuração de proxy, limite de banda (opcionalmente diferente por horário) e pausa em conexão limitada ou bateria baixa.

**Acessibilidade**
- Um menu na barra de título, também em Configurações > Geral: alto contraste, tamanho do texto, filtros de cor para daltonismo, movimento reduzido, destaque de links e controles, espaçamento do texto e seleção de texto.
- Alto contraste, movimento reduzido e seleção de texto ligam sozinhos quando o sistema pede, até você mudar algo. As preferências são salvas entre as sessões.

**Integração com o sistema**
- Bandeja (status, pausar, configurações, sair), notificações nativas, autostart e tema claro, escuro ou do sistema.
- Interface em inglês e português (pt-BR), seguindo o idioma do sistema por padrão.
- Auto-update, se você publicar os seus próprios releases (veja [Auto-update](#auto-update)).
- **CLI:** `rheosync` e `rs` falam com o app em execução (veja [CLI](#cli)).

### Pastas criptografadas

A criptografia é escolhida ao adicionar a pasta e não pode ser alterada depois. A senha fica só no cofre de credenciais do sistema: **se você a perder, os arquivos no Drive não poderão ser lidos.** O Drive Virtual e o site do Google Drive mostram nomes embaralhados.

## Instalação

Não há instalador nem release público: o projeto é distribuído apenas como código-fonte. Compile você mesmo e configure o seu próprio client OAuth.

**Requisitos**
- **Para executar:** Windows 10/11 x64. O Drive Virtual precisa do [WinFsp](https://github.com/winfsp/winfsp), que o instalador traz e instala em modo silencioso se faltar (exige administrador). No macOS, o macFUSE é instalação manual.
- **Para compilar:** Rust (rustup), Node 20+, pnpm e PowerShell (para os scripts de download).
- **Um client OAuth do Google próprio** (veja [Credenciais OAuth](#credenciais-oauth)).

**Passos**
1. Clone o repositório e siga [Compilar a partir do código](#compilar-a-partir-do-código).
2. Crie o seu client OAuth e carregue-o no terminal ([Credenciais OAuth](#credenciais-oauth)).
3. Rode `pnpm tauri build`. O instalador NSIS (por máquina) traz o rclone e o WinFsp e fica em `target/release/bundle/nsis/`.

## Compilar a partir do código

```powershell
pnpm install
./scripts/fetch-rclone.ps1      # rclone com versão + SHA256 fixados
./scripts/fetch-winfsp.ps1      # WinFsp embutido no instalador (Windows)
```

Rode os scripts de download com `pwsh -ExecutionPolicy Bypass -File <script>` se a execução de scripts estiver restrita. Os dois scripts fixam a versão e verificam o SHA256 do que baixam.

### Ciclo de desenvolvimento

```powershell
pnpm tauri dev
cargo test --workspace
pnpm run build                  # checagem de tipos + build do frontend
```

### Release

```powershell
pnpm tauri build                # gera o instalador NSIS
```

Sem a chave de assinatura do updater, valide o build com:

```powershell
pnpm tauri build --config '{"bundle":{"createUpdaterArtifacts":false}}'
```

### Credenciais OAuth

Este repositório não traz instalador nem client OAuth: cada usuário compila o app e usa o seu próprio client.

1. No [Google Cloud Console](https://console.cloud.google.com/), crie um projeto e ative a **Google Drive API**.
2. Em **Google Auth Platform**, configure a tela de consentimento (nome, e-mail de suporte) e adicione o escopo `.../auth/drive`.
3. Em **Clients**, crie um client OAuth do tipo **Desktop app**.
4. Em **Audience**, adicione a sua conta como usuário de teste. No modo Testing o token expira em 7 dias; para evitar, use **Publish app** (sem verificação o app fica "não verificado", limitado a 100 usuários, o que basta para uso pessoal).
5. Informe o client ao app, em runtime ou na compilação. O [`.env.example`](.env.example) lista todas as variáveis; copie-o para `.env` (ignorado pelo Git). O app não lê o `.env` sozinho, então carregue os valores no terminal:

```powershell
$env:RHEOSYNC_DRIVE_CLIENT_ID = "<client id>"
$env:RHEOSYNC_DRIVE_CLIENT_SECRET = "<client secret>"
pnpm tauri dev      # ou pnpm tauri build
```

Em runtime, as variáveis valem para dev e release. Se definidas durante `pnpm tauri build`, o client fica embutido no binário: não distribua esse build, pois o secret pode ser extraído. Nunca versione o ID nem o secret. Sem client próprio, o rclone usa o dele, com cota compartilhada e limitada.

### Auto-update

Só vale se você publicar os seus próprios releases. A chave pública está em `src-tauri/tauri.conf.json`. Gere a chave privada com `pnpm tauri signer generate` e assine os releases com `TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`. O endpoint em `plugins.updater.endpoints` aponta para github.com/AlmeidaaFelipe/rheosync; troque pelo seu repositório.

### CLI

A CLI controla o app em execução por IPC local; falha com "o app Rheosync não está em execução" se o app estiver fechado.

| Comando | O que faz |
|---|---|
| `rs status` | Lista o estado de cada pasta/unidade (sincronizada, enviando, montada) |
| `rs pause <pasta>` | Pausa uma pasta espelhada (caminho ou id) |
| `rs resume <pasta>` | Retoma uma pasta pausada |
| `rs doctor` | Verifica WinFsp/macFUSE, permissões das pastas e conectividade com os provedores em uso |

O `rheosync` aceita os mesmos subcomandos.

## Estrutura do repositório

```text
rheosync/
├── src/            Frontend React + Vite + Tailwind v4 + Radix (telas, páginas de configuração, componentes)
├── src-tauri/      App Tauri (Rust): bandeja, OAuth, runner do rclone, montagens, sync, notificador, servidor IPC
├── crates/
│   ├── core/       rheosync-core: estado, provedores, filtros, agenda, modos de sync, tipos de IPC
│   └── cli/        rheosync-cli: os binários `rheosync` e `rs`
├── scripts/        fetch-rclone.ps1, fetch-winfsp.ps1
├── assets/         Capturas de tela do README
└── .env.example    Modelo das variáveis de ambiente (copie para .env; nunca versione)
```

## Arquitetura em resumo

```mermaid
flowchart LR
  UI[Frontend React] -->|comandos Tauri| App[App Tauri]
  CLI[rs / rheosync] -->|IPC local| App
  App --> Core[rheosync-core]
  App -->|inicia| Rclone[sidecar rclone]
  Rclone -->|mount / bisync| Drive[(Google Drive)]
  App --> Cred[(Cofre de credenciais do sistema)]
```

- O frontend nunca toca em arquivos nem tokens: fala com o app Rust por comandos Tauri.
- O rclone roda como sidecar; as credenciais OAuth chegam a ele por variáveis de ambiente, nunca como argumentos de linha de comando.
- Os tokens ficam no cofre de credenciais do sistema (Gerenciador de Credenciais do Windows / Keychain), nunca em arquivo. As configurações do app ficam em um `state.json` local (escrita atômica), validado ao salvar.

## Status e segurança

- O build suportado é Windows x64; o caminho para macOS existe, mas não foi testado. Só o Google Drive aparece na interface.
- CSP restritiva na webview; o IPC da CLI aceita uma requisição por conexão, limitada a 4 KiB; o rclone só é resolvido por ambiente ou caminhos do repositório em builds de debug.
- Sem servidor, telemetria nem analytics. Veja a [Política de Privacidade](PRIVACY.pt-BR.md).

## Contribuindo

Issues e sugestões são bem-vindas em [github.com/AlmeidaaFelipe/rheosync/issues](https://github.com/AlmeidaaFelipe/rheosync/issues). Antes de abrir um pull request, rode `cargo test --workspace` e `pnpm run build`. Nunca inclua credenciais, tokens ou dados pessoais em issues, logs ou commits.

## Software de terceiros

- [rclone](https://rclone.org/) (MIT), embutido como sidecar.
- WinFsp - Windows File System Proxy, Copyright (C) Bill Zissimopoulos (GPLv3 com exceção FLOSS; o instalador o redistribui sem modificações). Veja [WinFsp](https://github.com/winfsp/winfsp).

## Licença

Licenciado sob [MIT](LICENSE). Veja o [Changelog](CHANGELOG.pt-BR.md).
