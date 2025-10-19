use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version="1.0.0", about="A Key-Value storage CLI app")]
pub struct App {
  #[arg(short='l', long="list")]
  pub n: Option<u16>,

  #[command(subcommand)]
  pub command: Option<Commands>
}

#[derive(Subcommand)]
pub enum Commands {
  Add {
    #[arg(short='k', long="key")]
    key: String,
    #[arg(short='v', long="value")]
    value: String
  },

  View {
    #[arg(short='k', long="key")]
    key: String,
  },

  Update {
    #[arg(short='k', long="key")]
    key: String,
    #[arg(short='v', long="value")]
    value: String
  },

  Delete {
    #[arg(short='k', long="key")]
    key: String,
  }
}