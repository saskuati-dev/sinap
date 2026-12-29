Cópia de https://github.com/BEST8OY/LyricsMPRIS-Rust (MIT, © 2025 BEST8OY),
a partir do commit b3af553c8e4283fd7de68c6e634028999763cdc4.

Mudanças feitas aqui:

- Os módulos e `Config` saíram de `main.rs` para `lib.rs`, para o Sinap usar o
  motor de letras como biblioteca.
- `Update` informa todas as versões de letra encontradas (`sources`), e
  `UiCommand::Show` escolhe uma. A escolha do usuário não é mais trocada por
  uma versão que chegue depois.
- Uma letra que a própria fonte marcou como de outra música nunca aparece: antes, um
  vídeo comum ganhava a letra do primeiro resultado da busca.
- Leitura do player no Windows (`src/mpris/windows.rs`); D-Bus só no Linux.
