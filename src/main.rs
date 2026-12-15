use clap::{Parser, Subcommand};
use env_logger::Builder;
use log::LevelFilter;
use std::{error::Error, process::ExitCode};

#[derive(Debug, Clone, Parser)]
#[command(
    about = "Create projects from templates",
    version,
    after_help = r#"
Examples:
  achitek new gh:account/templates
  achitek new ./templates --template rust --destination ./app

Tips:
  A source repository or local directory is required.
  Omit --template or --destination to answer those questions
  interactively.
  Achitek previews the files and asks for confirmation
  before creating them.
  Run achitek new --help for source formats and options.
    "#
)]
struct Cli {
    #[command(subcommand)]
    commands: Commands,
    #[arg(long, short, global = true, help = "Show detailed output")]
    verbose: bool,
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    #[command(
        about = "Create a project from a template",
        long_about = r#"
A fast and flexible project scaffolding tool.
`achitek` allows you to quickly bootstrap new projects from templates stored in git repositories or local directories.

`achitek` (pronounced "ah-shee-tek") is Haitian Creole for "architect"
        "#,
        after_help = r#"
Examples:
  achitek new gh:account/templates
  achitek new gh:account/templates --template rust
  achitek new ./templates --template rust --destination ./my-app
        "#
    )]
    New {
        #[arg(
            help = "Git repository or local directory containing blueprints.toml",
            long_help = r#"
Git repository or local directory containing blueprints.toml

Examples:
  ./templates                - Local directory
  gh:account/repo            - GitHub repository
  gl:account/repo            - GitLab repository
  git@host:account/repo.git   - SSH Git URL
  git+https://example.com/... - HTTPS Git URL
            "#
        )]
        source: String,
        #[arg(
            long,
            value_name = "NAME",
            help = "Template to use; prompt when omitted"
        )]
        template: Option<String>,
        #[arg(
            long,
            value_name = "PATH",
            help = "Project directory to create; prompt when omitted. Must not already exist"
        )]
        destination: Option<String>,
    },
}

fn main() -> ExitCode {
    let args = Cli::parse();

    init_logger(args.verbose);

    let result = match args.commands {
        Commands::New {
            source,
            template,
            destination,
        } => achitek::api::create_new_from(&source, template.as_deref(), destination.as_deref()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            let mut cause = error.source();
            while let Some(source) = cause {
                eprintln!("  caused by: {source}");
                cause = source.source();
            }
            eprintln!("help: {}", error.help());
            ExitCode::FAILURE
        }
    }
}

fn init_logger(verbose: bool) {
    let mut builder = Builder::from_default_env();

    let level = if verbose {
        LevelFilter::Debug
    } else {
        LevelFilter::Warn
    };

    builder.filter(None, level);

    builder.init();
}
