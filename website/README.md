# Site de apresentação do AniBR

HTML/CSS/JS em dist/, sem build. Página PT-BR responsiva, identidade roxa, recursos reais, FAQ, instalador e ZIP portátil Windows 64 bits 0.3.9.

Vídeo: dist/assets/anibr-showcase.mp4, H.264, 1920×1080, 30 fps, 30 segundos, sem áudio; legendas opcionais em demo-pt.vtt. A imagem intro-ola.png fornecida pelo usuário é a capa e a abertura do vídeo. Projeto editável HyperFrames: ../videos/anibr-showcase/.

Produção pública na VPS: http://173.212.251.120:8085/ . Serviço e atualização documentados em deploy/README.md. Autoplay silencioso ativado e validado sem clicar em play.

Prévia local a partir da raiz do repositório: `node scripts/serve-anibr-site.mjs` (porta 5180). Os arquivos HTML/CSS/JS em `dist/` são o código-fonte estático deste site e são versionados. Metadados locais de hospedagem e instaladores não acompanham o Git; veja `deploy/README.md` para preparar os downloads.

Validação: HyperFrames sem erros/avisos, runtime/layout/contraste aprovados; reprodução real a 1080p, abas por teclado e FAQ conferidos; 390 px e 1440 px sem rolagem horizontal. Instalador 0.3.2 SHA-256: 37d65387b009840c2d7b30acd3fae9bd223b4765bde71a6009577ee1a5bae540.

Fonte Manrope local, licença em dist/assets/Manrope-OFL.txt. Imagens de animes pertencem aos respectivos titulares. Nenhuma telemetria adicionada.

Atualização 0.3.1: instalador e ZIP portátil separados, instruções de extração e guia em #fontes. O guia inclui o catálogo comunitário https://stremio-addons.net/addons?query=anime, adaptação do prefixo stremio:// para https://, caminho Configurações → Fontes instaladas e diagnóstico Testar fonte. Exemplo de URL usa o domínio reservado addon.example. Tamanhos e SHA-256 em dist/downloads/SHA256SUMS.txt; ZIP contém somente AniBR.exe, instruções e licenças, sem dados pessoais.

Atualização 0.3.2: instalador e portátil incluem o filtro de fontes que identificam outra temporada e a correção de numeração exibida nos episódios. Publicação na VPS validada com hashes, tamanhos e assinatura do ZIP; versões anteriores permanecem disponíveis para links antigos.

Atualização 0.3.9: novos pacotes com melhorias de navegação, biblioteca, configurações e início da reprodução. Guia alinhado a Configurações → Fontes, Verificar e adicionar e Testar conexão; links stremio:// aceitos diretamente. Extraia o ZIP inteiro e abra Portable/AniBR.exe. Hashes atuais em dist/downloads/SHA256SUMS.txt.

Publicação 0.3.9: release VPS `20261016T174929Z`, serviço saudável; os dois pacotes foram baixados pelo endereço público e seus SHA-256 comparados ao manifesto. Downloads anteriores preservados.

Atualização0.3.12: busca sobre a página, filmes com identificação própria e versão no rodapé. Inclui as melhorias de experiência/reprodução da0.3.9. Novos downloads Windows e hashes em dist/downloads/SHA256SUMS.txt; extraia o ZIP e abra Portable/AniBR.exe.

Correção0.3.12: mídias de filmes são conferidas pela duração real antes de reproduzir. Três opções da Fenix que entregavam episódios de YAIBA com rótulo de Infinity Castle foram rejeitadas; o filme de155 minutos foi preservado. A reprodução também é validada no player, sem alterar uma escolha manual silenciosamente.

Correção0.3.12: identificação e lista de episódios recuperam dados canônicos Kitsu quando o AniList está temporariamente indisponível. Bibliotecas/dados locais preservados; fontes e rede continuam determinando disponibilidade de mídia.
