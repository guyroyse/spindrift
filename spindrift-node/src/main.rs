mod link;
mod options;
mod random;
mod receive;
mod receiver;
mod send;
mod timing;

use std::fs;
use std::process::ExitCode;

use clap::Parser;
use spindrift_core::transfer::Transfer;

use crate::link::Multicast;
use crate::options::{Command, Options};

fn main() -> ExitCode {
    let options = Options::parse();
    let network = &options.network;
    let link = match Multicast::join(network) {
        Ok(link) => link,
        Err(error) => return failed(&format!("can't join {} on {}: {error}", network.group, network.interface)),
    };
    match options.command {
        Command::Send { file, rate } => {
            let Ok(bytes) = fs::read(&file) else {
                return failed(&format!("can't read {}", file.display()));
            };
            let Some(transfer) = Transfer::sending(&bytes) else {
                return failed(&format!("{} is {} bytes; files must be 1 byte to 1 MiB", file.display(), bytes.len()));
            };
            println!("streaming {} ({} bytes) to [{}]:{} at {rate} packets a second", file.display(), bytes.len(), network.group, network.port);
            match send::stream_forever(transfer, &link, rate) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => failed(&format!("sending failed: {error}")),
            }
        }
        Command::Receive { folder, loss } => {
            println!("listening on [{}]:{}, dropping {loss}% of packets", network.group, network.port);
            match receive::rebuild_into(&folder, &link, loss) {
                Ok(path) => {
                    println!("rebuilt {}", path.display());
                    ExitCode::SUCCESS
                }
                Err(error) => failed(&format!("receiving failed: {error}")),
            }
        }
    }
}

fn failed(message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::FAILURE
}
