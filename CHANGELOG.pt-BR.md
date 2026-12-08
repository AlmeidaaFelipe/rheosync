# Changelog

[English](CHANGELOG.md) | Português (Brasil)

Formato [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/),
versionamento [SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

## [1.0.0] - 2026-12-08

Primeira versão estável. Distribuída apenas como código-fonte: nenhum instalador ou release é publicado.

### Adicionado
- Menu de acessibilidade na barra de título, também em Configurações > Geral: alto contraste, tamanho do texto (100–150%), filtros de cor (tons de cinza, protanopia, deuteranopia, tritanopia), movimento reduzido, destaque de links e controles, espaçamento do texto e seleção de texto. As preferências são salvas. Alto contraste, movimento reduzido e seleção de texto seguem o sistema até algo ser mudado manualmente.
- A seleção do texto da interface vem bloqueada por padrão e pode ser ligada nas opções de acessibilidade; os campos de entrada continuam sempre editáveis.
- Botões de idioma e acessibilidade na barra de título, também nas telas de login e de boas-vindas.
- `.env.example` documenta as variáveis de ambiente.

- O Início continua mostrando arquivos listados e comparados durante a transferência; o log do rclone de cada pasta é salvo na pasta de dados do app (`logs`), sem tokens.
- Menu lateral com Início, Pastas e Contas; as configurações têm menu próprio com item Voltar.
- Fechar a janela mantém o app na bandeja, com aviso na primeira vez; pode ser desativado em Geral. Minimizar vai para a barra de tarefas.
- Ícones maiores na bandeja e na barra de tarefas.
- O Início mostra quantos arquivos foram listados e comparados antes de o envio começar, e quando está esperando uma sincronização interrompida.
- Página Início: progresso em tempo real (arquivo, velocidade, tempo restante), histórico, resolução de conflitos, itens offline e exportação de diagnóstico.
- Uma pasta espelhada recém-adicionada sincroniza assim que é salva.
- É possível adicionar uma unidade inteira (por exemplo `H:`) como pasta espelhada; no Drive ela vira uma pasta com o nome da letra.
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

### Alterado
- O Início mantém o progresso e o status no topo; Conflitos, Disponíveis offline e Histórico viraram cartões que abrem em popup com lista rolável, então a página não rola mais. Os horários da última e da próxima sincronização aparecem no formato local.
- O popup de adicionar/editar pasta usa duas colunas e cabe sem rolagem; a altura mínima da janela agora é 600 px.
- Login e boas-vindas foram redesenhados (três destaques com ícones, passos animados, filtro global em tags).
- README reorganizado (por quê, funcionalidades, instalação, build, arquitetura) com capturas de tela em `assets/screenshots/`.
- O controle segmentado informa a opção selecionada a leitores de tela.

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

### Corrigido
- Chave duplicada na lista de conflitos do Início.
- O menu lateral não corta mais "Configurações" em tamanhos grandes de texto.

- Uma subpasta sem permissão de leitura não faz mais a sincronização listar tudo e abortar para sempre: ela fica de fora e aparece no histórico.
- Remover uma pasta espelhada encerra a sincronização em andamento.

- Pausar a sincronização (bandeja, CLI, conexão limitada ou bateria baixa) agora interrompe a rodada em andamento, não só as próximas.
- Espelhar uma unidade inteira não falha mais com "Acesso negado" na pasta `Config.Msi` do Windows Installer; ela agora é ignorada.
- Atualizar não falha mais com o app aberto: o instalador fecha o Rheosync e os processos rclone dele antes, o rclone não sobrevive mais ao app e uma sincronização interrompida se recupera sozinha.
- Os limites de upload e download estavam trocados.
- Um erro temporário podia disparar `--resync`, que pode trazer arquivos apagados de volta.
- A primeira sincronização de uma pasta que não existia no Drive falhava.
- Arquivos antigos movidos para a lixeira podiam ser apagados na hora, em vez de após o prazo de retenção.
- Mudanças nas exclusões agora são percebidas pelo motor de sincronização (arquivo de filtros), sem tratar itens excluídos como apagados.
- Erros ao salvar as configurações agora aparecem no app.
- Mudar o limite de banda agora vale para as unidades já montadas (elas são remontadas).

### Segurança
- Arquivos sigilosos (`.env`, chaves privadas, certificados, `.ssh`, `.aws`, arquivos de credenciais e tokens) ficam fora das pastas espelhadas por padrão; dá para liberar arquivos específicos ou desligar a proteção em Filtros. O que já está no Drive não é removido.

- A exportação de diagnóstico remove tokens, segredos, e-mails e a pasta do usuário.
- Argumentos vindos do menu do Explorer são validados e nunca agem sem um clique.
- CSP restritiva no webview; `vite` 7.3.7 e override de `source-map-js` (`pnpm audit` limpo).
- `fetch-rclone.ps1` fixa versão e confere SHA256; `rclone` por env/caminho de repo só em debug.
- IPC da CLI: uma thread por conexão e requisição limitada a 4 KiB.
- `save_state` valida pastas (caminho absoluto, sem `-` inicial, conta existente).
