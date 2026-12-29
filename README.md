# sinap

***S**inap **I**s **N**ot **A** **P**layer*: it plays nothing, it follows whatever does.

Synced lyrics, cover art and controls in a **floating window** or in your
terminal, for **any media player** on Linux and Windows: Spotify, VLC, mpv,
Firefox, Chrome... Written in Rust.

[Português](README.pt-BR.md)

<p align="center">
<img src="docs/themes/vinyl.webp" alt="Vinyl" width="32%">
<img src="docs/themes/frutiger-aero.webp" alt="Frutiger Aero" width="32%">
<img src="docs/themes/synthwave.webp" alt="Synthwave" width="32%">
</p>

- Follows whatever started playing last, or only the source you pin.
- Lyrics out of sync? One click switches the lyrics source, and the choice is
  remembered per song.
- Optional translation below each line (off by default).
- Fullscreen: point at the cover and click the arrows.
- Click a line to jump to it (if the player allows seeking).
- Word-by-word karaoke, when the lyrics carry those timings.
- Accent color taken from the cover, always checked for contrast.
- Adjustable lyrics delay, saved per song (in the settings, or `+` and `-` in the terminal). Handy for music videos.
- Drag the progress bar to find a line: time and lyrics follow the mouse.
- [Eleven themes](#themes), two of which move to the beat of whatever is playing.
- Any size: made low, the window keeps only the song and the controls; made taller,
  more lines appear.

## Themes

Pick one in *Settings → Appearance → Theme*. Several take their colors from the
cover, and the vinyl, the tape reels and the synthwave skyline move while the song plays.

<table>
<tr>
<td align="center" width="33%"><img src="docs/themes/default.webp" alt="Default"><br>Default</td>
<td align="center" width="33%"><img src="docs/themes/liquid-glass.webp" alt="Liquid glass"><br>Liquid glass</td>
<td align="center" width="33%"><img src="docs/themes/frutiger-aero.webp" alt="Frutiger Aero"><br>Frutiger Aero</td>
</tr>
<tr>
<td align="center" width="33%"><img src="docs/themes/retro-98.webp" alt="Retro 98"><br>Retro 98</td>
<td align="center" width="33%"><img src="docs/themes/classic-player.webp" alt="Classic player"><br>Classic player</td>
<td align="center" width="33%"><img src="docs/themes/vinyl.webp" alt="Vinyl"><br>Vinyl</td>
</tr>
<tr>
<td align="center" width="33%"><img src="docs/themes/crt-terminal.webp" alt="CRT terminal"><br>CRT terminal</td>
<td align="center" width="33%"><img src="docs/themes/cassette.webp" alt="Cassette tape"><br>Cassette tape</td>
<td align="center" width="33%"><img src="docs/themes/cassette-dark.webp" alt="Dark cassette tape"><br>Dark cassette tape</td>
</tr>
<tr>
<td align="center" width="33%"><img src="docs/themes/synthwave.webp" alt="Synthwave"><br>Synthwave</td>
<td align="center" width="33%"><img src="docs/themes/8-bit.webp" alt="8-bit"><br>8-bit</td>
<td align="center" width="33%"><img src="docs/themes/smallest.webp" alt="Shrunk to the smallest size"><br>Shrunk to the smallest size</td>
</tr>
</table>

## Install

Get it from [Releases](https://github.com/saskuati-dev/sinap/releases):

| System | How |
|---|---|
| Fedora, openSUSE | `sudo dnf install ./sinap-*.rpm` (or `zypper`) |
| Debian 12+, Ubuntu 22.04+ | `sudo apt install ./sinap_*.deb` |
| Arch | `makepkg -si` with `packaging/PKGBUILD` |
| Any distro (glibc 2.35+) | `chmod +x sinap-*.AppImage` and open it |
| Windows 10 (1809) or 11 | download and open `sinap-*-windows-x86_64.exe` |
| Other (glibc 2.35+) | extract the `.tar.gz` and copy `sinap` to your `PATH` |

The `.exe` is not signed, so Windows may warn that it does not know the author:
*More info → Run anyway*.

### Updates

The `.exe`, the AppImage and the standalone binary update themselves: on start
and once a day, sinap asks GitHub for a newer version, downloads it, verifies it,
replaces the file and reopens itself in the new version. When installed from a
`.deb`, `.rpm` or Arch package, it only tells you. You can change this in the settings (*Update sinap*: automatic, notify only or
never). To check right away, use *Check for updates* in the settings or run
`sinap --atualizar`.

sinap was called **verso** up to version 0.7. Your settings and the delays saved per
song come along the first time it opens.

### From source

    rustup target add x86_64-pc-windows-msvc   # Linux only
    cargo build --release

## Usage

    sinap --janela         floating window, above the others
    sinap                  in the terminal
    sinap --fontes         list the open sources
    sinap --fonte firefox  follow a single source

### Window

On Linux it runs natively on Wayland with layer-shell (KDE Plasma, Sway, Hyprland,
niri, COSMIC...) and through X11 on GNOME and X11 desktops.

| Mouse | Action |
|---|---|
| drag | move, including to another monitor |
| edges and corners | resize; the text follows from the corners, or when it no longer fits |
| drag with the right button | resize from the nearest corner |
| middle button | send to the other monitor |
| ⇄ | next lyrics source (right button: list) |
| click a line | jump to it |
| click or drag the progress bar | jump to that point |
| wheel | scroll the lyrics |
| right button | settings |

### Terminal

| Key / mouse | Action |
|---|---|
| click a line | jump to it |
| click or drag the bar at the top | jump to that point |
| space, `n`, `p` | pause, next, previous |
| ← → | 5 s back / forward |
| wheel, ↑ ↓ | scroll the lyrics (returns on its own after 4 s) |
| `+` `-` | lyrics delay |
| Tab | switch or pin the source |
| `r` / `R` | next / previous lyrics source |
| `l` | list of lyrics versions |
| `c` | settings |
| `?` / `q` | help / quit |

The cover shows as an image in kitty, Ghostty and WezTerm, and as colored blocks
in other terminals.

## Settings

Almost everything is in the settings (button or `c` key), split into four topics
(switch with the arrows, or `Tab` in the terminal), and in the commented
file `~/.config/sinap/config.toml`, applied as soon as you save it: monitor,
position, theme, opacity, blur, corners, background color, text, color, default delay, order
of the lyrics sources and players to ignore.

### Language

sinap follows the system language and is available in Portuguese, English, Spanish,
French, German, Italian, Japanese, Korean, Chinese and Russian. Change it in *Language*, in the settings.

### Move to the music

With the *Synthwave* and *Classic player* themes, sinap listens to the computer's sound
output while a song plays, to follow the beat. It does not use the microphone, and nothing
is recorded or sent. On Linux this needs PipeWire (`pw-record`) and does not change the
sample rate your player uses. On Windows, players in exclusive mode can't be heard; the
animation then runs on its own. *Move to the music* in the settings turns it off.

### Liquid glass

The *Liquid glass* theme in the settings gives the window a glass look and takes over
opacity, blur and corners. Every system gets the edge that catches the light.

On Windows (10 2004 or newer) the background is also blurred and bends at the
edge, like a lens. To do that, sinap captures the monitor it is on, in memory
only and only while the glass is on; nothing is saved or sent. Meanwhile the
window does not show up in screenshots, recordings or screen sharing, and Windows
10 may draw a yellow border around the monitor.

On KDE Plasma you get the blur; for the bending, KWin needs an effect that lives
in [`kwin/`](kwin) and only acts on sinap's window. With KWin's development
packages installed, run this:

```sh
# Arch
sudo pacman -S --needed git base-devel cmake extra-cmake-modules kwin vulkan-headers
# Fedora
sudo dnf install git cmake gcc-c++ extra-cmake-modules kwin-devel

git clone https://github.com/saskuati-dev/sinap
cd sinap
kwin/instalar.sh
```

Then reopen sinap. KWin only accepts effects built for its exact version, so run
the script again after KWin is updated; until then sinap falls back to the
regular blur.

## Windows

Reads the programs that appear in the system's media controls (Spotify,
browsers...). Opened with a click, it shows the floating window; started from a
terminal, it uses the terminal. The settings file is
`%APPDATA%\sinap\config.toml`. The background is only blurred with liquid glass.

## Privacy

To find the lyrics, the song's title, artist, album and duration are sent to
online lyrics services. The update check contacts GitHub and sends only the
program's version. Both can be turned off in the settings. *Translation below
lyrics* is off by default; when on, the lyrics are sent to Google Translate. Your own accounts and
servers go in `~/.config/lyricsmpris/config.toml` (see
`crates/lyricsmpris/README.md`).

## Credits

The lyrics engine is [LyricsMPRIS-Rust](https://github.com/BEST8OY/LyricsMPRIS-Rust)
by BEST8OY (MIT), included in `crates/lyricsmpris`.

Fonts in `assets/fonts` (SIL Open Font License 1.1): Press Start 2P by CodeMan38,
VT323 by Peter Hull and Patrick Hand by Patrick Wagesreiter.

The songs, covers and lyrics in the pictures belong to their owners and are only
there to show the program.

MIT license; the effect in `kwin/` is GPL-2.0-or-later. Independent project, not
affiliated with any player or lyrics service.
