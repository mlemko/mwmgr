use std::os::unix::process::CommandExt;
/**
 * Handler for interfacing with the SteamCMD program.
 *
 * The strategy is to build the single command line that'll do all the stuff it needs to do.
 */
use std::path;
use std::process;
use std::sync::LazyLock;

use iced::wgpu::naga::proc;

const DEFAULT_WORKSHOP_DOWNLOAD_PATH: LazyLock<&path::Path> =
    LazyLock::new(|| path::Path::new("./steamcmd_temp"));

const DEFAULT_STEAMCMD_PATH_UNIX: &str = r"./steamcmd.sh";
const DEFAULT_STEAMCMD_PATH_WIN: &str = r".\steamcmd";

#[derive(Debug)]
struct Command {
    command: String,
    args: Vec<String>,
}

#[derive(Debug)]
struct SteamCMDCommandBuilder {
    commands: Vec<Command>,
}

// Relevant commands for using SteamCMD are made here.
impl SteamCMDCommandBuilder {
    fn login_anon(mut self) -> Self {
        self.commands.push(Command {
            command: "login".to_string(),
            args: ["anonymous".to_string()].to_vec(),
        });
        self
    }

    fn force_install_dir(mut self, p: &path::Path) -> Self {
        self.commands.push(Command {
            command: "force_install_dir".to_string(),
            args: [p.to_string_lossy().into_owned()].to_vec(),
        });
        self
    }

    fn workshop_download_item(mut self, app_id: u64, file_id: u64) -> Self {
        self.commands.push(Command {
            command: "workshop_download_item".to_string(),
            args: [app_id.to_string(), file_id.to_string()].to_vec(),
        });
        self
    }

    fn build(self) -> process::Command {
        let mut cmd: process::Command;
        cfg_select! {
                unix => {
                    let mut cmd = process::Command::new(DEFAULT_STEAMCMD_PATH_UNIX);

                },
                windows => {
                    let mut cmd = process::Command::new(DEFAULT_STEAMCMD_PATH_UNIX);
            }
        }
        for command in self.commands {
            cmd.arg(format!("+{}", command.command));
            cmd.args(command.args);
        }
        cmd.arg("+quit"); // add this so anything doesn't hang
        cmd
    }
}

impl Default for SteamCMDCommandBuilder {
    fn default() -> Self {
        Self {
            commands: Vec::new(),
        }
        .force_install_dir(&DEFAULT_WORKSHOP_DOWNLOAD_PATH)
        .login_anon()
    }
}

#[test]
fn construct_builder() {
    println!("{:#?}", SteamCMDCommandBuilder::default());
    println!("{:?}", SteamCMDCommandBuilder::default().build());
    println!("{:?}", SteamCMDCommandBuilder::default().build().status());
}

#[test]
fn print_cwd() {
    println!("{:#?}", process::Command::new("pwd").output());
}

#[test]
fn download_to_temp() {
    println!("{:?}", SteamCMDCommandBuilder::default().workshop_download_item(730, 3822716730).build().status());
}
