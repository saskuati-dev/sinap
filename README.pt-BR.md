# sinap

***S**inap **I**s **N**ot **A** **P**layer*: ele não toca nada, só acompanha quem toca.

Letra sincronizada, capa e controles numa **janela flutuante** ou no terminal,
para **qualquer player** no Linux e no Windows: Spotify, VLC, mpv, Firefox,
Chrome... Feito em Rust.

[English](README.md)

<p align="center">
<img src="docs/themes/vinyl.webp" alt="Vinil" width="32%">
<img src="docs/themes/frutiger-aero.webp" alt="Frutiger Aero" width="32%">
<img src="docs/themes/synthwave.webp" alt="Synthwave" width="32%">
</p>

- Segue sozinho a fonte que começou a tocar por último, ou só a que você fixar.
- Letra fora de sincronia? Um clique troca a fonte; a escolha fica salva por música.
- Tradução opcional embaixo de cada verso (vem desligada).
- Tela cheia: aponte para a capa e clique nas setas.
- Clique num verso para pular até ele (se o player permitir).
- Karaokê palavra por palavra, quando a letra tem esses tempos.
- Cor de destaque tirada da capa, sempre com contraste verificado.
- Atraso da letra ajustável e salvo por música (nos ajustes ou com `+` e `-` no terminal), útil em clipes.
- Arraste a linha do tempo para achar um verso: o tempo e a letra acompanham o mouse.
- [Onze temas](#temas), dois deles se mexem na batida do que está tocando.
- Qualquer tamanho: baixa, a janela mostra só a música e os controles; mais alta,
  aparecem mais versos.

## Temas

Escolha em *Ajustes → Aparência → Tema*. Vários tiram as cores da capa, e o vinil, os
rolos da fita e a cidade do synthwave se mexem enquanto a música toca.

<table>
<tr>
<td align="center" width="33%"><img src="docs/themes/default.webp" alt="Padrão"><br>Padrão</td>
<td align="center" width="33%"><img src="docs/themes/liquid-glass.webp" alt="Liquid glass"><br>Liquid glass</td>
<td align="center" width="33%"><img src="docs/themes/frutiger-aero.webp" alt="Frutiger Aero"><br>Frutiger Aero</td>
</tr>
<tr>
<td align="center" width="33%"><img src="docs/themes/retro-98.webp" alt="Retrô 98"><br>Retrô 98</td>
<td align="center" width="33%"><img src="docs/themes/classic-player.webp" alt="Player clássico"><br>Player clássico</td>
<td align="center" width="33%"><img src="docs/themes/vinyl.webp" alt="Vinil"><br>Vinil</td>
</tr>
<tr>
<td align="center" width="33%"><img src="docs/themes/crt-terminal.webp" alt="Terminal CRT"><br>Terminal CRT</td>
<td align="center" width="33%"><img src="docs/themes/cassette.webp" alt="Fita cassete"><br>Fita cassete</td>
<td align="center" width="33%"><img src="docs/themes/cassette-dark.webp" alt="Fita cassete escura"><br>Fita cassete escura</td>
</tr>
<tr>
<td align="center" width="33%"><img src="docs/themes/synthwave.webp" alt="Synthwave"><br>Synthwave</td>
<td align="center" width="33%"><img src="docs/themes/8-bit.webp" alt="8-bit"><br>8-bit</td>
<td align="center" width="33%"><img src="docs/themes/smallest.webp" alt="No menor tamanho"><br>No menor tamanho</td>
</tr>
</table>

## Instalar

Baixe em [Releases](https://github.com/saskuati-dev/sinap/releases):

| Distro | Comando |
|---|---|
| Fedora, openSUSE | `sudo dnf install ./sinap-*.rpm` (ou `zypper`) |
| Debian 12+, Ubuntu 22.04+ | `sudo apt install ./sinap_*.deb` |
| Arch | `makepkg -si` com o `packaging/PKGBUILD` |
| Qualquer uma (glibc 2.35+) | `chmod +x sinap-*.AppImage` e abra |
| Windows 10 (1809) ou 11 | baixe e abra o `sinap-*-windows-x86_64.exe` |
| Outras (glibc 2.35+) | extraia o `.tar.gz` e copie `sinap` para o seu `PATH` |

O `.exe` não tem assinatura paga, então o Windows pode avisar que não conhece o
autor: *Mais informações → Executar assim mesmo*.

### Atualizações

O `.exe`, o AppImage e o binário solto se atualizam sozinhos: ao abrir e uma vez
por dia, o sinap consulta o GitHub, baixa a versão nova, confere, troca o
arquivo e reabre sozinho já atualizado. Instalado por `.deb`, `.rpm` ou
pacote do Arch, ele só avisa. Para mudar, use os ajustes (sozinho, só avisar ou
nunca). Para procurar na hora: ajustes → *Procurar atualizações*, ou
`sinap --atualizar`.

O sinap se chamava **verso** até a versão 0.7. Os ajustes e os atrasos salvos por
música vêm junto na primeira vez que ele abre.

### Do código-fonte

    rustup target add x86_64-pc-windows-msvc   # só no Linux
    cargo build --release

## Usar

    sinap --janela         janela flutuante, sobre as outras
    sinap                  no terminal
    sinap --fontes         lista as fontes abertas
    sinap --fonte firefox  segue só uma fonte

### Janela

No Linux, abre direto no Wayland com layer-shell (KDE Plasma, Sway, Hyprland,
niri, COSMIC...) e pelo X11 no GNOME e nos ambientes X11.

| Mouse | Ação |
|---|---|
| arrastar | move, inclusive para outro monitor |
| bordas e cantos | redimensiona; o texto acompanha pelos cantos, ou quando já não cabe |
| arrastar com o botão direito | redimensiona pelo canto mais próximo |
| botão do meio | joga para o outro monitor |
| ⇄ | próxima fonte da letra (botão direito: lista) |
| clique num verso | vai para ele |
| clicar ou arrastar a linha do tempo | vai para aquele ponto |
| roda | rola a letra |
| botão direito | ajustes |

### Terminal

| Tecla / mouse | Ação |
|---|---|
| clique num verso | vai para ele |
| clicar ou arrastar a linha do topo | vai para aquele ponto |
| espaço, `n`, `p` | pausa, próxima, anterior |
| ← → | 5 s para trás / frente |
| roda, ↑ ↓ | rola a letra (volta sozinha em 4 s) |
| `+` `-` | atraso da letra |
| Tab | troca ou fixa a fonte |
| `r` / `R` | próxima fonte da letra / anterior |
| `l` | lista das versões da letra |
| `c` | ajustes |
| `?` / `q` | ajuda / sair |

A capa aparece como imagem no kitty, Ghostty e WezTerm, e em blocos coloridos
nos outros terminais.

## Configurar

Quase tudo está nos ajustes (botão ou tecla `c`), divididos em quatro assuntos
(troque pelas setas, ou com `Tab` no terminal), e no arquivo comentado
`~/.config/sinap/config.toml`, que vale assim que é salvo: tela, posição,
tema, opacidade, fundo fosco, cantos, cor de fundo, letra, cor, atraso padrão, ordem
das fontes de letra e players a ignorar.

### Idioma

O sinap segue o idioma do sistema e existe em português, inglês, espanhol, francês,
alemão, italiano, japonês, coreano, chinês e russo. Para trocar: ajustes → *Idioma*.

### Animar com a música

Nos temas *Synthwave* e *Player clássico*, o sinap escuta a saída de som do computador
enquanto a música toca, para seguir a batida. Não usa o microfone, e nada é gravado nem
enviado. No Linux precisa do PipeWire (`pw-record`) e não muda a taxa de amostragem do
player. No Windows, player em modo exclusivo não pode ser ouvido, e a animação segue
sozinha. Para desligar: *Animar com a música*, nos ajustes.

### Liquid glass

Nos ajustes, o tema *Liquid glass* dá à janela aparência de vidro e assume opacidade,
fundo fosco e cantos. Em qualquer sistema vem a borda que pega luz.

No Windows (10 2004 ou mais novo) o fundo também é desfocado e se curva na borda,
como numa lente. Para isso o sinap captura o monitor onde está, só na memória e só
enquanto o vidro está ligado; nada é gravado nem enviado. Nesse tempo a janela não
aparece em prints, gravações nem no compartilhamento de tela, e o Windows 10 pode
mostrar uma borda amarela no monitor.

No KDE Plasma vem o desfoque; para a curva, o KWin precisa de um efeito que
fica em [`kwin/`](kwin) e só age na janela do sinap. Com os pacotes de
desenvolvimento do KWin rode:

```sh
# Arch
sudo pacman -S --needed git base-devel cmake extra-cmake-modules kwin vulkan-headers
# Fedora
sudo dnf install git cmake gcc-c++ extra-cmake-modules kwin-devel

git clone https://github.com/saskuati-dev/sinap
cd sinap
kwin/instalar.sh
```

Depois, reabra o sinap. O KWin só aceita efeitos compilados para a versão exata
dele: quando ele for atualizado, rode o script de novo. Enquanto isso o sinap usa
o desfoque comum. Esse efeito é GPL-2.0-or-later, por derivar do desfoque do KWin.

## Windows

Lê os programas que aparecem nos controles de mídia do sistema (Spotify,
navegadores...). Aberto por um clique, mostra a janela flutuante; chamado
de um terminal, usa o terminal. O arquivo de ajustes fica em
`%APPDATA%\sinap\config.toml`. O fundo só é desfocado com o liquid glass.

## Privacidade

Para achar a letra, título, artista, álbum e duração da música são enviados a
serviços de letras na internet. A busca por atualizações consulta o GitHub e
envia só a versão do programa. As duas coisas podem ser desligadas nos ajustes.
A *Tradução embaixo da letra* vem desligada; ligada, envia a letra ao Google Tradutor.
Contas e endereços próprios ficam em `~/.config/lyricsmpris/config.toml`
(veja `crates/lyricsmpris/README.md`).

## Créditos

O motor de letras é o [LyricsMPRIS-Rust](https://github.com/BEST8OY/LyricsMPRIS-Rust),
de BEST8OY (MIT), incluído em `crates/lyricsmpris`.

Fontes em `assets/fonts` (SIL Open Font License 1.1): Press Start 2P, de CodeMan38,
VT323, de Peter Hull, e Patrick Hand, de Patrick Wagesreiter.

As músicas, capas e letras das imagens são de seus donos e estão ali só para mostrar
o programa.

Licença MIT; o efeito em `kwin/` é GPL-2.0-or-later. Projeto independente, sem
vínculo com os players ou serviços de letras.
