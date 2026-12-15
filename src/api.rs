use crate::{
    prompt,
    source::{self, Source},
    template,
};
use std::path::{Path, PathBuf};

/// Errors returned by Achitek's public API operations.
#[derive(Debug, thiserror::Error)]
pub enum AchitekError {
    /// The requested template name does not exist in the configured source.
    #[error("Template not found with name: {name}")]
    TemplateNotFound { name: String },

    /// The requested destination path already exists on disk.
    #[error("Destination already exists: {path}")]
    DestinationAlreadyExists { path: PathBuf },

    /// The template collection could not be read or cloned.
    #[error("could not load the template source")]
    SourceLoadFailed {
        #[source]
        source: anyhow::Error,
    },

    /// The template collection's manifest could not be parsed.
    #[error("invalid template source configuration")]
    SourceConfigurationInvalid {
        #[source]
        source: anyhow::Error,
    },

    /// Template questions could not be loaded or parsed.
    #[error("could not load the template questions")]
    TemplateQuestionsInvalid {
        #[source]
        source: anyhow::Error,
    },

    /// An interactive question or confirmation could not be completed.
    #[error("could not complete an interactive prompt")]
    PromptFailed {
        #[source]
        source: anyhow::Error,
    },

    /// Project files could not be rendered or written.
    #[error("could not generate the project files")]
    ProjectGenerationFailed {
        #[source]
        source: anyhow::Error,
    },
}

impl AchitekError {
    /// Returns recovery guidance for this error, without a `help:` prefix.
    pub fn help(&self) -> &'static str {
        match self {
            Self::TemplateNotFound { .. } => {
                "Check the template name or run `achitek new <source>` to select an available template."
            }
            Self::DestinationAlreadyExists { .. } => {
                "Choose a different destination or remove the existing path."
            }
            Self::SourceLoadFailed { .. } => {
                "For a local source, check the path and access to blueprints.toml. For Git, check the repository URL, network connection, and credentials."
            }
            Self::SourceConfigurationInvalid { .. } => {
                "Fix blueprints.toml using the reported parse error. Each template needs a path entry."
            }
            Self::TemplateQuestionsInvalid { .. } => {
                "Check that the template has a readable Achitekfile, then fix any reported syntax or prompt dependency errors."
            }
            Self::PromptFailed { .. } => {
                "Run this command in an interactive terminal. If you canceled a prompt, run the command again when ready."
            }
            Self::ProjectGenerationFailed { .. } => {
                "Use the reported cause to locate the failing template or file operation. Check template syntax, generated paths, and destination write permissions."
            }
        }
    }
}

impl From<source::SourceError> for AchitekError {
    fn from(source: source::SourceError) -> Self {
        match source {
            source::SourceError::ParseToml { .. } => Self::SourceConfigurationInvalid {
                source: anyhow::Error::new(source),
            },
            source => Self::SourceLoadFailed {
                source: anyhow::Error::new(source),
            },
        }
    }
}

impl From<template::TemplateError> for AchitekError {
    fn from(source: template::TemplateError) -> Self {
        match source {
            template::TemplateError::ProjectNotFound { name } => Self::TemplateNotFound { name },
            template::TemplateError::Prompt(source) => source.into(),
            source => Self::ProjectGenerationFailed {
                source: anyhow::Error::new(source),
            },
        }
    }
}

impl From<prompt::PromptError> for AchitekError {
    fn from(source: prompt::PromptError) -> Self {
        match source {
            prompt::PromptError::Prompt { .. } => Self::PromptFailed {
                source: anyhow::Error::new(source),
            },
            source => Self::TemplateQuestionsInvalid {
                source: anyhow::Error::new(source),
            },
        }
    }
}

#[doc(hidden)]
fn ensure_destination_available(destination: &str) -> Result<(), AchitekError> {
    let path = Path::new(destination);
    if path.exists() {
        return Err(AchitekError::DestinationAlreadyExists {
            path: path.to_path_buf(),
        });
    }

    Ok(())
}

/// Creates a project, prompting for an omitted template or destination.
///
/// `src` is a Git repository reference or a local directory containing `blueprints.toml`.
/// Supplied inputs skip only their selection prompts. Template questions, the file preview,
/// and confirmation still run. Declining confirmation returns success without creating files.
///
/// # Errors
///
/// Returns an [`AchitekError`] if the source cannot be loaded, the template does not exist,
/// a prompt fails, the destination already exists, or rendering or writing files fails.
///
/// # Examples
///
/// This example requires a local template collection and an interactive terminal.
///
/// ```no_run
/// achitek::api::create_new_from("./templates", Some("rust"), Some("./my-app"))?;
/// # Ok::<(), achitek::api::AchitekError>(())
/// ```
pub fn create_new_from(
    src: &str,
    template: Option<&str>,
    destination: Option<&str>,
) -> Result<(), AchitekError> {
    if let Some(destination) = destination {
        ensure_destination_available(destination)?;
    }

    let source = Source::build_from(src)?;
    let template = match template {
        Some(name) => name.to_owned(),
        None => prompt::get_project(source.clone())?,
    };
    if !source.blueprints.contains_key(&template) {
        return Err(AchitekError::TemplateNotFound { name: template });
    }
    let destination = match destination {
        Some(path) => path.to_owned(),
        None => prompt::get_destination()?,
    };

    ensure_destination_available(&destination)?;
    template::try_render(source, &template, &destination)?;

    Ok(())
}
