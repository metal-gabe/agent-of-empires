//! `agent-of-empires sounds` subcommands implementation

use anyhow::{anyhow, bail, Result};
use clap::Subcommand;

use crate::sound::{self, SoundEvent};

#[derive(Subcommand)]
pub enum SoundsCommands {
    /// Write the bundled CC0 sound pack into the sounds folder, keeping existing files
    Install,

    /// List the custom sounds in the sounds folder
    #[command(alias = "ls")]
    List,

    /// Play a sound on this machine to check that audio works
    Test {
        /// An event (start, running, waiting, idle, error, approval) for its built-in sound, or a file name from the sounds folder. An event name wins over a file of the same name
        #[arg(default_value = "idle")]
        name: String,
    },
}

#[tracing::instrument(target = "cli.session", skip_all)]
pub async fn run(command: SoundsCommands) -> Result<()> {
    match command {
        SoundsCommands::Install => install(),
        SoundsCommands::List => list(),
        SoundsCommands::Test { name } => test_sound(&name),
    }
}

fn sounds_dir() -> Result<std::path::PathBuf> {
    sound::sounds_dir().ok_or_else(|| anyhow!("Could not determine the sounds folder"))
}

fn install() -> Result<()> {
    let dir = sounds_dir()?;
    let written = sound::install_pack(&dir)?;
    if written.is_empty() {
        println!("All bundled sounds are already in {}", dir.display());
    } else {
        println!("Wrote {} to {}", written.join(", "), dir.display());
    }
    Ok(())
}

fn list() -> Result<()> {
    let dir = sounds_dir()?;
    let sounds = sound::list_custom_sounds(&dir);
    if sounds.is_empty() {
        println!("No custom sounds. Add .wav or .ogg files, or run 'aoe sounds install'.");
    } else {
        for name in &sounds {
            println!("{name}");
        }
    }
    println!("Sounds folder: {}", dir.display());
    Ok(())
}

fn test_sound(name: &str) -> Result<()> {
    let volume = crate::session::Config::load()
        .map(|c| c.sound.server_volume)
        .unwrap_or(1.0);
    let announce = || -> Result<()> {
        print!("🔊 Playing '{}' at volume {:.1}... ", name, volume);
        std::io::Write::flush(&mut std::io::stdout())?;
        Ok(())
    };

    let result = match SoundEvent::parse(name) {
        Some(event) => {
            announce()?;
            sound::play_blocking(event, volume)
        }
        None => {
            let dir = sounds_dir()?;
            let Some(path) = sound::find_custom_sound(&dir, name) else {
                bail!(
                    "'{name}' is neither an event nor a readable sound in {}. Run 'aoe sounds list' to see the custom sounds.",
                    dir.display()
                );
            };
            announce()?;
            sound::play_file_blocking(&path, volume)
        }
    };
    match result {
        Ok(()) => {
            println!("✓");
            Ok(())
        }
        Err(e) => {
            println!("✗");
            eprintln!("\n❌ Failed to play sound: {}", e);
            eprintln!("\n💡 Troubleshooting:");
            if cfg!(target_os = "linux") {
                eprintln!("  • Ensure audio tools are installed:");
                eprintln!("    - Debian/Ubuntu: sudo apt install alsa-utils pulseaudio-utils");
                eprintln!("    - Arch: sudo pacman -S alsa-utils pulseaudio");
            }
            eprintln!("  • Check that your audio device is working");
            eprintln!("  • Note: Audio doesn't work over SSH sessions");
            Err(e.into())
        }
    }
}
