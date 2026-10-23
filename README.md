<p align="center">
  <img src="frontend/public/anibr-icon.png" alt="Ícone AniBR" width="88" />
</p>

# AniBR

### Catálogo, biblioteca pessoal e reprodução · Desktop e CLI

Projeto em português do Brasil desenvolvido por **Angelo Neri**, disponível como **aplicativo desktop em Rust, Tauri 2 e TypeScript** e **CLI em Go com interface interativa no terminal**. Reúne descoberta de animes, organização pessoal e reprodução, com dados pessoais armazenados localmente.

**[Conhecer o projeto e assistir à apresentação ↗](http://173.212.251.120:8085/)** · **[Baixar para Windows](http://173.212.251.120:8085/#download)** · **[Como adicionar fontes](http://173.212.251.120:8085/#fontes)** · **[LinkedIn](https://www.linkedin.com/in/angelo-neri-3921a72b9/)**

![AniBR — catálogo com busca e filtros](website/dist/assets/catalog.jpg)

## O projeto

O AniBR começou como AniPT e hoje mantém duas formas de uso: **desktop e terminal**, ambas com o nome AniBR. A CLI em Go continua disponível com pesquisa, favoritos, histórico e reprodução por mpv/VLC. O desktop oferece uma interface visual própria e player integrado.

| Versão | Interface e reprodução | Como iniciar |
| --- | --- | --- |
| Desktop | Interface gráfica; player integrado, HLS e torrents | [Instalador ou portátil Windows](http://173.212.251.120:8085/#download) |
| CLI | Terminal interativo em Go; player externo mpv/VLC | [`AniBR.bat`](AniBR.bat) no Windows ou comando `anibr` |

As duas versões têm integrações próprias; os addons e o motor torrent documentados abaixo pertencem ao desktop. Consulte o [guia da CLI](docs/CLI.md) para os comandos e provedores do terminal.

Trabalhei tanto na interface quanto na integração com serviços externos, persistência, reprodução e distribuição para Windows. O catálogo utiliza metadados do AniList; as fontes de reprodução são instaladas pela pessoa e têm sua disponibilidade verificada separadamente.

O site público apresenta as funcionalidades, um vídeo de 30 segundos e os downloads. A experiência completa de reprodução funciona no aplicativo desktop.

## Funcionalidades

| Área | Recursos implementados |
| --- | --- |
| Descoberta | Destaques, busca em janela sobre a página, buscas recentes e filtros aplicados com chips removíveis e indicação de alterações pendentes |
| Novidades | Exibições recentes na Home e lista paginada de novos episódios, sem corte de 72 horas |
| Detalhes | Sinopse, gêneros, relações entre obras e trailer quando informado pelo AniList |
| Episódios | Até 15 por página, busca e imagens com fallback para banner ou capa |
| Filmes | Identificação própria da obra e reprodução sem temporada/episódio artificiais |
| Biblioteca pessoal | Favoritos e lista com Quero assistir, Assistindo, Concluído, Pausado e Abandonado |
| Histórico | Retomada do ponto salvo, busca, agrupamento por data, edição do progresso e remoção com opção de desfazer |
| Player | Centralizado, tela cheia opcional, controles retráteis, filtros de diretos/torrents e escolha manual preservada |
| Torrents | Motor integrado, identificação automática do episódio, prioridade por seeds entre torrents e escolha manual preservada, quota e limpeza do cache |
| Legendas | ASS/SSA/UTF-8 embutidas em MKV torrent, PT automático, idioma, desativação, atraso, tamanho e posição |
| Preferências | Categorias Perfil, Aparência, Reprodução, Fontes, Armazenamento e Dados |
| Dados locais | Backup JSON de lista, favoritos, progresso e sinopses, com importação por identidade |
| Agenda | Horários locais e avisos opcionais enquanto o aplicativo está aberto |

Na seleção automática, o player tenta vídeos diretos compatíveis primeiro e depois os torrents com mais seeds. Ao escolher um servidor manualmente, a escolha é mantida; uma falha oferece retentativa ou troca pela pessoa.

A sinopse original pode receber tradução PT-BR sob demanda pelo MyMemory ou revisão manual. A tradução automática envia a sinopse pública selecionada ao serviço; o texto revisado fica salvo localmente.

## Uma primeira interação própria

![AniBR — apresentação inicial com lettering Olá](website/dist/assets/intro-ola.png)

A apresentação combina lettering SVG animado com escrita e retração em loop e um mosaico de cenas revelado em faixas que acompanham o cursor. As faixas compartilham um único vídeo, com pausa na inatividade e liberação dos recursos ao sair da tela.

Na primeira tela, **Explorar agora** abre o app diretamente e registra a conclusão com perfil local anônimo. **Personalizar meu perfil** mantém o nome opcional; no formulário, **Explorar sem informar meu nome** também entra diretamente. Em **Configurações → Perfil**, é possível editar ou apagar o nome e rever a apresentação. A saudação respeita movimento reduzido e permite ativar as animações por escolha explícita.

## Stack e arquitetura

| Camada | Tecnologias |
| --- | --- |
| Interface desktop | TypeScript, Vite, HTML, CSS e SVG |
| Aplicativo nativo | Rust e Tauri 2 |
| CLI e terminal interativo | Go, Cobra, Bubble Tea, Lipgloss e Viper |
| Persistência | SQLite, configuração YAML e armazenamento local do WebView |
| Catálogo e identificação | AniList e correspondência de identidade com Kitsu |
| Reprodução | HTML5 Video, hls.js, matroska-subtitles, JASSUB/libass e WebView2 no Windows |
| Torrents | librqbit, Tokio e servidor local com Axum |
| Site de apresentação | HTML, CSS e JavaScript; Nginx e Docker Compose na VPS |
| Vídeo de apresentação | Composição editável em HyperFrames |

```mermaid
flowchart LR
    AniList["AniList · metadados"] --> UI["Interface · TypeScript"]
    UI <-->|comandos Tauri| Core["Núcleo · Rust"]
    Core <--> DB[(SQLite e configuração local)]
    UI <--> Local["Perfil e biblioteca no WebView"]
    Core <-->|manifest e episódio| Addons["Fontes instaladas"]
    Core --> Torrent["librqbit · streaming local"]
    Torrent --> Player["Player integrado"]
    Addons -->|vídeo direto ou HLS| Player
```

### Decisões de implementação

- **Identidade do episódio:** a correspondência entre obra, temporada e IDs das fontes é conferida antes da reprodução. O ID do episódio deve concordar com o número e a temporada local dos metadados. Na Fenix, a conversão explícita por episódio para série IMDb, temporada e episódio também cobre a primeira parte; respostas com coordenadas ou nomes de temporada conflitantes são descartadas. Uma rota canônica alternativa só é consultada quando o mapeamento confirma coordenadas idênticas da primeira parte, sem prequela. Playlists HLS sem extensão são identificadas pela resposta da mídia. A temporada mostrada na interface é separada do índice interno da fonte.
- **Identidade de filmes:** metadados explicitamente tipados como filme mantêm o ID Kitsu canônico e consultam o recurso movie com IMDb sem sufixo de episódio. Torrents de filmes têm resolução própria por nome real da obra, sem aceitar episódio de série, trailer ou amostra.
- **Persistência local:** histórico e favoritos usam SQLite; perfil e recursos da interface usam armazenamento local. Não há cadastro obrigatório.
- **Escolha automática:** vídeos diretos compatíveis têm prioridade; depois, torrents pelos seeds informados. Os arquivos precisam identificar a obra e o episódio; nomes de derivados e temporadas conflitantes são rejeitados. Em modo automático, opções ambíguas ou com falha dão lugar à próxima fonte. A escolha manual não é trocada silenciosamente.
- **Streaming interno:** torrents são servidos por loopback, com token por processo e suporte a requisições Range para navegação no vídeo. Upload está desativado na compilação.
- **Carregamento da reprodução:** fontes compatíveis chegam progressivamente ao player; cancelar interrompe a busca nativa e a preparação de torrent associadas. Estados de conexão, carregamento e recuperação orientam a pessoa, preservando a posição nas retentativas e respeitando a escolha manual.
- **Uso de recursos:** o mosaico inicial utiliza um único decodificador; sair da apresentação remove vídeo, máscaras e eventos.
- **Backup delimitado:** o JSON exporta a biblioteca pessoal e as sinopses. URLs privadas das fontes precisam ser reinstaladas e não acompanham o backup.

## Instalar e experimentar

Versão desktop disponível: **0.3.12 · Cinema OS**, para **Windows 64 bits**.

- **[Instalador Windows](http://173.212.251.120:8085/downloads/AniBR-Cinema-OS-0.3.12-Setup.exe)** — instalação assistida.
- **[Versão portátil ZIP](http://173.212.251.120:8085/downloads/AniBR-Cinema-OS-0.3.12-Portable.zip)** — extraia todo o ZIP, entre na pasta `Portable` e execute `AniBR.exe`.
- **[SHA-256 dos arquivos](http://173.212.251.120:8085/downloads/SHA256SUMS.txt)** — conferência dos downloads.

Ambas as versões utilizam WebView2 e os dados locais do perfil do Windows. O portátil dispensa a instalação do aplicativo, mas seus dados não ficam isolados dentro do ZIP.

Para adicionar uma fonte, abra **Configurações → Fontes**, cole em **Link de instalação da fonte** e selecione **Verificar e adicionar**. Links `stremio://` são aceitos diretamente. Use **Testar conexão** para consultar os recursos da fonte; a disponibilidade do vídeo é verificada por episódio. O [guia ilustrado no site](http://173.212.251.120:8085/#fontes) mostra o processo e o acesso ao catálogo comunitário de addons.

## Executar o desktop localmente

Pré-requisitos: **Node.js 20+**, npm, Rust estável e ambiente nativo do Tauri. No Windows, instale as ferramentas C++ do Visual Studio Build Tools e o WebView2.

```powershell
git clone https://github.com/AngeLZinS2/AniPT.git
cd AniPT
npm ci
npm --prefix frontend ci
npm run dev
```

Para abrir somente a interface no navegador, execute `npm --prefix frontend run dev`. A instalação de fontes, o motor torrent e os comandos nativos exigem o aplicativo desktop.

### Testes e compilação

```powershell
npm --prefix frontend test
npm --prefix frontend run build
cargo test --manifest-path src-tauri/Cargo.toml --lib
npm run build
```

Os instaladores são gerados em `src-tauri/target/release/bundle/` e o executável em `src-tauri/target/release/anipt.exe`. O nome visível é AniBR; o identificador `br.com.anipt.desktop` preserva a continuidade dos dados locais.

Na entrega 0.3.9, o primeiro acesso e os filtros foram conferidos em Chromium headless: entrada anônima, personalização do nome, movimento reduzido, filtros pendentes e aplicados, remoção de chips, limites numéricos e navegação por teclado. Esses testes locais não representam medição de desempenho ou disponibilidade de servidores públicos.

Validação0.3.12: **128 testes frontend**, **103 testes Rust** e build Windows aprovados; oito testes de serviços públicos são opcionais.

A versão 0.3.12 acrescenta a conferência da duração real das mídias dos filmes. A Fenix retornava vídeos de YAIBA com o título de Infinity Castle; agora durações claramente incompatíveis são descartadas antes da reprodução. O player também confere os metadados antes de iniciar ou salvar progresso, inclusive na retomada. Teste real manteve o filme de aproximadamente155 minutos e descartou três episódios de24 minutos. Your Name e A Viagem de Chihiro também mantiveram mídias com duração coerente. Duração compatível elimina essa contradição e não comprova sozinha toda a identidade audiovisual. Não representa reprodução nativa integral dos filmes. Busca em janela, versão no rodapé, CLI e melhorias anteriores foram preservadas.

## Usar a CLI AniBR

No Windows, mantenha `AniBR.bat` e `anibr.exe` da raiz na mesma pasta e abra o launcher. Para reproduzir vídeos, instale mpv ou VLC. Os atalhos que ainda usam `AniPT.bat` encaminham para o launcher AniBR.

Com **Go 1.24+**, é possível executar e compilar a CLI sem instalar Node.js ou Rust:

```powershell
go run ./cmd/anibr --help
go run ./cmd/anibr
go build -o anibr.exe ./cmd/anibr
.\anibr.exe search "naruto"
```

No Linux/macOS, compile com `go build -o bin/anibr ./cmd/anibr` e execute `./bin/anibr`. Verificações da CLI: `go test ./...` e `go vet ./...`.

O nome exibido e o comando passam a ser AniBR/`anibr`. Os caminhos `anipt/config.yaml`, `anipt.db` e as variáveis `ANIPT_` são preservados para compatibilidade com configurações, favoritos e histórico existentes. Veja o [guia completo da CLI](docs/CLI.md).

## Estrutura do repositório

```text
frontend/               Interface, recursos visuais e testes
src-tauri/              Núcleo Rust, banco, fontes, player e torrents
content/                Conteúdo compartilhado e decisões de arquitetura
website/                Site estático e configuração de publicação na VPS
videos/anibr-showcase/  Projeto editável do vídeo de apresentação
scripts/                Preparação de mídia e prévia local do site
docs/                   Guias, créditos e documentação do projeto
cmd/anibr/ e internal/  CLI AniBR em Go e interface de terminal
cmd/anipt/              Entrada compatível com comandos de desenvolvimento antigos
```

Prévia local do site: `node scripts/serve-anibr-site.mjs`, em `http://127.0.0.1:5180/`. O código estático está em `website/dist/` e não precisa de build. Os instaladores ficam fora do Git; veja [preparação dos downloads e publicação](website/deploy/README.md).

Guias: [primeiro acesso](docs/PRIMEIRO_ACESSO.md), [provedores da CLI](docs/PROVIDERS.md), [CLI AniBR](docs/CLI.md) e [apresentação para LinkedIn](docs/LINKEDIN.md). O `anibr.exe` da raiz é a CLI; os pacotes desktop estão nos downloads acima.

## Integrações e limites

A reprodução depende de addons compatíveis, da correspondência de IDs e da disponibilidade dos servidores ou peers. Qualidades e faixas de idioma são aquelas fornecidas pela fonte. Codecs dependem do WebView2; o app não realiza transcodificação de MKV/HEVC. Durante P2P, peers e trackers podem visualizar o IP da conexão.

Metadados de exibição no catálogo não comprovam que um vídeo esteja disponível. O AniBR não hospeda episódios e não exige conta própria; suas integrações de catálogo, tradução e reprodução utilizam serviços externos.

## Créditos e licença

O código do projeto utiliza a [licença MIT](LICENSE). O botão adaptado do Uiverse mantém sua [atribuição e licença](docs/UIVERSE_LICENSE.md); a fonte Manrope do site acompanha o [aviso OFL](website/dist/assets/Manrope-OFL.txt).

Imagens, obras e trailers pertencem aos respectivos titulares. A licença do código não transfere os direitos dessas mídias. A procedência do mosaico está registrada em [WELCOME_MEDIA_SOURCES.json](docs/WELCOME_MEDIA_SOURCES.json). Projeto independente, sem afiliação oficial com AniList, Kitsu ou os titulares das obras apresentadas.

O player de legendas utiliza JASSUB/libass e matroska-subtitles, com licenças próprias (incluindo LGPL-2.1+ nos componentes WebAssembly). As [licenças e instruções de código-fonte](frontend/public/licenses/LEIA-ME.txt) acompanham o instalador e o portátil.

## Autor

**Angelo Neri** · [GitHub: AngeLZinS2](https://github.com/AngeLZinS2) · [LinkedIn](https://www.linkedin.com/in/angelo-neri-3921a72b9/)

[Conhecer a apresentação](http://173.212.251.120:8085/) · [Código e decisões técnicas](https://github.com/AngeLZinS2/AniPT) · [Texto para LinkedIn](docs/LINKEDIN.md)

A0.3.12 mantém a reprodução durante indisponibilidade do AniList usando vínculos explícitos AniList/Kitsu, metadados canônicos e conversão de episódio verificada. Listas recuperadas exigem data de lançamento passada. O catálogo/agenda continuam com seus dados salvos enquanto o AniList não retorna; não são inventados lançamentos nem temporadas por similaridade. HTTP403/429/5xx e falhas de rede têm controle compartilhado de consultas. Testes reais foram executados com a API AniList desativada, incluindo Boku T1/T3 e filmes.


### Cinema OS — edição visual 0.3.12

Interface criada no Antigravity e integrada à base desktop: navegação lateral, temas, destaque com artes e miniaturas, dossiê das obras e perfil local. Mantém CLI e backend de reprodução da 0.3.12. Build Windows (NSIS/MSI) e 131 testes frontend aprovados. Downloads Cinema OS possuem nomes próprios; pacotes anteriores continuam disponíveis.
