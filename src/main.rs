mod core;
#[cfg(unix)]
mod qobuz;
mod tui;
mod window;

use clap::{CommandFactory, FromArgMatches, Parser};
use core::lang::{t, tf};
use std::io::IsTerminal;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Seguir só esta fonte (parte do nome, ex.: firefox)
    #[arg(long, value_name = "NOME")]
    fonte: Option<String>,
    /// Listar as fontes abertas e sair
    #[arg(long)]
    fontes: bool,
    /// Abrir a janela flutuante
    #[arg(long, conflicts_with = "terminal")]
    janela: bool,
    /// Abrir no terminal (o padrão quando chamado de um)
    #[arg(long)]
    terminal: bool,
    /// Procurar e instalar a versão mais nova
    #[arg(long)]
    atualizar: bool,
    /// Ponte que expõe o Qobuz do Wine ao Linux (usada pelo serviço)
    #[cfg(unix)]
    #[arg(long)]
    ponte_qobuz: bool,
}

/// Aberto por um clique, o Windows cria um terminal só para o programa: dispensa.
#[cfg(windows)]
fn drop_own_console() -> bool {
    use windows::Win32::System::Console::{FreeConsole, GetConsoleProcessList};
    // SAFETY: consulta e solta o terminal deste processo.
    unsafe { GetConsoleProcessList(&mut [0; 2]) == 1 && FreeConsole().is_ok() }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    core::lang::set(&core::settings::language());
    let about = t(env!("CARGO_PKG_DESCRIPTION")).to_string();
    let command = Args::command().about(about).mut_args(|a| {
        let help = a.get_help().map(ToString::to_string).unwrap_or_default();
        a.help(t(&help).to_string())
    });
    let args = Args::from_arg_matches(&command.get_matches())?;
    if args.atualizar {
        println!("{}", core::update::check(true).await?.text());
        return Ok(());
    }
    core::renamed::bring();
    core::lang::set(&core::settings::language());
    #[cfg(windows)]
    core::update::clean();
    #[cfg(unix)]
    tokio::task::spawn_blocking(core::update::clean);
    #[cfg(windows)]
    {
        let clicked = std::env::args_os().len() == 1 && (!std::io::stdout().is_terminal() || drop_own_console());
        if clicked {
            let r = window::run(None).await.and_then(|()| Ok(core::update::reopen(true)?));
            if let Err(e) = &r {
                window::complain(&e.to_string());
            }
            return r;
        }
    }
    #[cfg(unix)]
    if args.ponte_qobuz {
        return qobuz::run().await;
    }
    let players = core::players::list().await;
    if args.fontes {
        for p in &players {
            let state = if p.playing { t("tocando") } else { t("parado") };
            println!("{} [{state}] {} - {} ({})", p.identity, p.artist, p.title, p.service);
        }
        if players.is_empty() {
            println!("{}", t("Nenhum player aberto."));
        }
        return Ok(());
    }
    let pinned = match args.fonte {
        Some(f) => {
            let wanted = f.to_lowercase();
            let found = players
                .iter()
                .find(|p| p.service.to_lowercase().contains(&wanted) || p.identity.to_lowercase().contains(&wanted));
            // Depois de uma atualização, o player pode já ter fechado: segue sem fixar.
            if found.is_none() && core::update::reopened() {
                None
            } else {
                Some(found.ok_or(tf("Nenhuma fonte aberta com \"{}\". Veja: sinap --fontes", &[&f]))?.service.clone())
            }
        }
        None => None,
    };
    let window = args.janela || !(args.terminal || std::io::stdout().is_terminal());
    if window {
        window::run(pinned).await?;
    } else {
        tui::run(pinned).await?;
    }
    Ok(core::update::reopen(window)?)
}
