# AniBR 0.3.12 · Cinema OS

Interface desenvolvida pelo usuário com o Antigravity na pasta local `anibr-cinema-edition` e incorporada à base versionada do AniBR. A pasta de trabalho e o executável original foram preservados.

Inclui navegação lateral, temas, artes de catálogo incorporadas, apresentação das obras, ficha técnica e perfil local. O backend Rust foi comparado arquivo a arquivo e é idêntico ao da entrega 0.3.12 anterior; a CLI Go permanece no repositório.

## Validação

- 131 testes frontend aprovados na edição original e na base integrada.
- TypeScript/Vite e build Windows release, NSIS e MSI aprovados.
- Boas-vindas, navegação inicial e rodapé Cinema OS conferidos na prévia web do build.
- ZIP portátil conferido por integridade, licenças e hash do executável; 29 entradas, incluindo a licença Manrope.
- Downloads públicos completos conferidos por tamanho e SHA-256; HEAD 200, attachment e Range 206; 27 entradas no manifesto. Links Cinema OS e autoplay do site confirmados.
- Não foi executada uma nova reprodução nativa integral nesta publicação.

## Distribuição

Site: http://173.212.251.120:8085/

Os novos pacotes têm nomes Cinema OS para preservar os downloads imutáveis da edição 0.3.12 anterior. A versão interna permanece 0.3.12, conforme solicitado.

Release VPS: `20261023T042358Z`. Container `anibr-site` saudável, publicação isolada com backup da release anterior.

- `AniBR-Cinema-OS-0.3.12-Setup.exe`: 21075934 bytes; SHA-256 `7a318d35b6a8f2f96426c68b2a05bca7cb24760a8f11c083b9ffde2e5f2283f2`.
- `AniBR-Cinema-OS-0.3.12-Portable.zip`: 23712375 bytes; SHA-256 `49bed1677e6efdc188e19db17517faaf3f440a68a84bb665f3c4b3072e75daf0`.

Executável portátil: SHA-256 `14827b517f30a1a0b9c266c7951c9ba96c675353d523c877ffc74af403057098`.
