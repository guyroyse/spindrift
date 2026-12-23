mod link;
mod node;
mod options;
mod random;
mod run;
mod timing;

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;

use crate::link::Multicast;
use crate::node::Node;
use crate::options::{Command, Options};
use crate::run::Settings;

fn main() -> ExitCode {
    let options = Options::parse();
    let network = &options.network;
    let loss = options.link.loss;
    let (node, folder) = match &options.command {
        Command::Seed { file } => match seed_of(file, loss) {
            Ok(node) => (node, None),
            Err(message) => return failed(&message),
        },
        Command::Join { folder } => (Node::with_loss(loss), Some(folder.clone())),
    };
    let Some(me) = link::ready_link_local_address(&network.interface) else {
        return failed(&format!("{} has no link-local IPv6 address", network.interface));
    };
    let link = match Multicast::join(network, me) {
        Ok(link) => link,
        Err(error) => return failed(&format!("can't join {} on {}: {error}", network.group, network.interface)),
    };
    println!(
        "node {me} on [{}]:{}, sending {} packets a second, dropping {loss}% of what it hears",
        network.group, network.port, options.link.rate
    );
    let settings = Settings { rate: options.link.rate, folder };
    match run::run(node, &link, &settings) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => failed(&format!("the network failed: {error}")),
    }
}

fn seed_of(file: &Path, loss: u8) -> Result<Node, String> {
    let bytes = fs::read(file).map_err(|error| format!("can't read {}: {error}", file.display()))?;
    let node = Node::seeding(&bytes, loss);
    node.ok_or_else(|| format!("{} is {} bytes; files must be 1 byte to 1 MiB", file.display(), bytes.len()))
}

fn failed(message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::FAILURE
}
