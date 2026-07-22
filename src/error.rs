use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum WrapError {
    EmptyWidth,
    WidthTooLarge { actual: usize, max: usize },
    MissingInput,
    MultipleInputs,
    UnknownFlag(String),
    MissingWidthValue,
    InvalidWidth(String),
    Read { path: String, source: io::Error },
    Stdin(io::Error),
}

impl fmt::Display for WrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WrapError::EmptyWidth => write!(f, "width must be at least 1"),
            WrapError::WidthTooLarge { actual, max } => {
                write!(f, "width {} exceeds maximum {}", actual, max)
            }
            WrapError::MissingInput => write!(f, "no input path given; use '-' for stdin"),
            WrapError::MultipleInputs => write!(f, "more than one input path given"),
            WrapError::UnknownFlag(flag) => write!(f, "unknown flag: {}", flag),
            WrapError::MissingWidthValue => write!(f, "--width requires a value"),
            WrapError::InvalidWidth(value) => write!(f, "invalid width: {}", value),
            WrapError::Read { path, source } => write!(f, "failed to read {}: {}", path, source),
            WrapError::Stdin(source) => write!(f, "failed to read stdin: {}", source),
        }
    }
}

impl Error for WrapError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            WrapError::Read { source, .. } => Some(source),
            WrapError::Stdin(source) => Some(source),
            _ => None,
        }
    }
}

impl From<io::Error> for WrapError {
    fn from(source: io::Error) -> Self {
        WrapError::Stdin(source)
    }
}
