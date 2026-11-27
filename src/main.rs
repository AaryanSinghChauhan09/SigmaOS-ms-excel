#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-ms-excel", about = "MS Excel workbook and formula engine bridge for SigmaOS")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-ms-excel: no entries configured."),
        Commands::Status => println!("sigmaos-ms-excel: ready."),
    }
}
