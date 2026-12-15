# Achitek

A fast and flexible project scaffolding tool written in Rust. `achitek` allows you to quickly bootstrap new projects from templates stored in git repositories or local directories.

> **achitèk** (pronounced "ah-shee-tek") is Haitian Creole for "architect"

## Usage

```sh
achitek new <source> [--template <name>] [--destination <path>]
```

The source is a Git repository or local directory containing `blueprints.toml`.
If you omit the template or destination, Achitek asks for it.
The destination must not already exist.

```sh
# Select a template and destination interactively
achitek new gh:account/templates

# Select a destination interactively
achitek new gh:account/templates --template rust

# Use a local collection and supply both inputs
achitek new ./templates --template rust --destination ./my-app

# Select a template interactively for a known destination
achitek new ./templates --destination ./my-app
```

Supplying both flags skips only the template and destination questions.
Achitek still asks the template questions, previews the files, and asks before creating the project.
If you decline confirmation, Achitek creates no project files.

Run `achitek new --help` for source formats and examples.
The `copy` command is removed. Use `new` with `--template` and `--destination` instead.


