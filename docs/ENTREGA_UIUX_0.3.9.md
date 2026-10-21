# AniBR 0.3.9 — melhorias de experiência e reprodução

Implementação de 16/10/2026. Base: 0.3.8, preservando as validações de identidade, seleção de episódios em torrents, controles e legendas MKV/ASS. Código na branch `codex/app-ux-improvements`, em uma worktree isolada. As alterações anteriores da pasta principal foram preservadas.

## Experiência entregue

- Navegação principal com Início, Explorar e Minha biblioteca visíveis na janela padrão. Minha lista, Favoritos e Histórico ficam agrupados na biblioteca.
- Primeiro acesso com entrada direta, nome opcional e apresentação preservada, inclusive movimento reduzido.
- Orientação dispensável para preparar fontes; Configurações abre diretamente em Fontes quando essa ação é necessária.
- Home com destaque compacto antes da retomada, atalhos por intenção, menos repetição entre vitrines e atualização de cada seção sem remontar toda a página ou reiniciar o carrossel.
- Busca global consistente, buscas recentes locais, teclado e filtros sem herdar critérios ocultos. Catálogo distingue seleção pendente de filtros aplicados, permite remover chips e limpar um resultado vazio.
- Corrigido o reaplicar de filtros numéricos e anos, que não pode deslocar os limites a cada nova aplicação.
- Detalhes destacam continuar/próximo; edição de sinopse e ferramentas de episódios ficam em opções secundárias.
- Biblioteca com progresso real, retomada direta, status rápidos, menus secundários e remoção reversível que restaura a entrada original.
- Histórico com busca, períodos, agrupamento por data e desfazer sem afetar a tela seguinte quando uma operação termina depois de navegar.
- Agenda mantém Somente minha lista, oferece Hoje e destaca o dia atual.
- Configurações em Perfil, Aparência, Reprodução, Fontes, Armazenamento e Dados, com feedback localizado e instruções de instalação de fontes. URLs privadas não aparecem nos erros ou no backup.
- Navegação com History API, links diretos de obras, restauração de filtros/rolagem e proteção contra debounce antigo após Voltar.
- Foco de diálogos inclui summary, devolve foco e respeita menus internos. Link Pular para o conteúdo, placeholders, contraste e movimento reduzido preservados.

## Reprodução e recursos

- Consultas às fontes em fila contínua com concorrência limitada e snapshots cumulativos por Tauri Channel. O primeiro resultado validado pode começar a tocar enquanto as demais fontes continuam chegando.
- Cancelamento real por sessão, inclusive identificação inicial de episódios, consultas e probes internos.
- Preparo torrent libera o mutex durante rede/peers. Uma lease impede limpar o cache enquanto uma preparação está ativa.
- Start/stop de torrents carregam a identidade da tentativa para uma resposta antiga não pausar outra sessão que reutilizou o mesmo infohash.
- Biblioteca HLS é carregada somente quando necessária. O feedback aparece imediatamente após o clique.
- Carregamento termina ao reproduzir; waiting/stalled recebem feedback em vídeo direto, HLS e torrent. Bloqueio de autoplay oferece Reproduzir, sem marcar a fonte como defeituosa.
- Recuperação preserva a última posição, distingue escolha manual de troca automática e limita fontes visitadas. Um watchdog identifica ausência de início/progresso, respeitando pausa e tolerância maior para torrents.
- Atualizar fontes refaz a consulta quando URLs expiraram e preserva o ponto, inclusive sem gravar histórico.
- Próximo episódio automático pode preparar identidade e fontes nos 30 s finais. Não antecipa o download de vídeo; o relatório preparado tem validade curta.

## Validação

- 94 testes frontend aprovados, incluindo regressões de filtros, histórico, rotas, dados pessoais e isolamento de mensagens por sessão.
- 54 testes Rust aprovados; 6 testes de serviços públicos ignorados por dependerem de rede. Cobertura inclui fila progressiva, cancel-before-start, cancelamento HTTP, cache/leases e proteção de owner para o mesmo infohash.
- TypeScript e build Vite aprovados.
- Verificação DOM real do primeiro acesso, filtros/chips, teclado e diálogos feita em Chromium pelo subagente, sem erros de página.
- Verificação visual integrada: Home e Fontes com dados reais do catálogo no navegador; biblioteca com retomada/remover/desfazer, agenda com manutenção de filtro e Hoje, catálogo com alterações pendentes e chips aplicados, e detalhes com ações secundárias em ambiente isolado.
- Layout inspecionado em 800×600 e 1180×760, sem overflow horizontal nas telas verificadas. A página `/tests/responsive.html` permite repetir também em 1920×1080.
- Fixture sintético local: primeiro quadro observado em 403 ms enquanto a fonte lenta só encerrou em 4 s; retomada em 12 s; chegada posterior da segunda fonte; fechamento cancela sessões; bloqueio de autoplay e botão Reproduzir confirmados. Esse resultado é de laboratório e não estima latência de servidores públicos.

Os fixtures `/tests/ux.html` e `/tests/responsive.html` são entradas de desenvolvimento, usam dados isolados e não entram no build de produção. A fonte de vídeo é o MKV sintético já presente no projeto.

## Limites e entrega

A instalação Windows e reprodução nativa de fontes públicas não foram executadas nesta rodada. Disponibilidade, codecs e velocidade dos serviços externos continuam dependendo da mídia, rede e serviço. Os dados nativos do usuário foram preservados. A publicação no site está registrada abaixo.

O Vite mantém o aviso conhecido do chunk HLS acima de 500 kB, carregado sob demanda. Existem dois avisos Rust de funções antigas não utilizadas; não impedem a compilação.

Comandos de reprodução dos checks:

```powershell
npm --prefix frontend test
npm --prefix frontend run build
cargo test --manifest-path src-tauri/Cargo.toml --lib
npm run build
```

## Pacotes Windows gerados

Compilação Tauri release, NSIS e MSI concluída. Executável com ProductVersion 0.3.9. Entrega em `C:/Users/Angelo/Documents/ChatGPT/Anipt/src-tauri/target/release/delivery/AniBR-0.3.9/`: instalador, MSI, ZIP portátil, executável e licenças. O SHA-256 do executável dentro do ZIP confere com o portátil. Os hashes dos pacotes estão em `SHA256SUMS.txt`.

## Publicação no site

Versão 0.3.9 publicada em http://173.212.251.120:8085/#download na release VPS `20261016T174929Z` (16/10/2026, 17:49 UTC). Serviço `anibr-site` saudável. Página, guia de fontes e instruções de extração atualizados; releases anteriores e downloads preservados.

Validação pelo endereço público: página HTTP 200; instalador e ZIP baixados integralmente e comparados por SHA-256, com tamanhos de 19.136.318 e 22.170.542 bytes. Ambos servidos como anexo. Manifesto público com 19 arquivos; todos os hashes validados na VPS antes de ativar. Links antigos 0.3.0/0.3.8 respondem 200; ZIP e vídeo respondem 206 a Range.

- Instalador: `e1ee4d56cde2dd9fb8c4035a9867f72614c51a942b67d5762dd3bb93c69cb83d`.
- Portátil: `4dbf5319659a399dc28ae463edb9e425cd9b90941a20db89f0e5bfe7f401f482`.

Página pública conferida visualmente no navegador, mostrando 0.3.9 e os dois downloads. A pasta `Portable` do ZIP contém o executável e as licenças.
