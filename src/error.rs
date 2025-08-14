/// Parse時のエラー
#[derive(Debug)]
pub enum ParseError {
    IoError(std::io::Error),
    ParseConfigFailed(ConfigParseErrors),
    ParseSchemaFailed(SchemaParseErrors),
}

/// config の Parseエラー
///
/// 複数の (行番号, エラー内容)を保持する
#[derive(Debug)]
pub struct ConfigParseErrors(pub Vec<(usize, ConfigParseError)>);

#[derive(Debug)]
pub enum ConfigParseError {
    InvalidFormat(String),
    InvalidValue(String),
}

/// schema の Parseエラー
///
/// 複数の (行番号, エラー内容)を保持する
#[derive(Debug)]
pub struct SchemaParseErrors(pub Vec<(usize, SchemaParseError)>);

#[derive(Debug)]
pub enum SchemaParseError {
    InvalidSchemaFormat(String),
}

impl From<std::io::Error> for ParseError {
    fn from(err: std::io::Error) -> Self {
        ParseError::IoError(err)
    }
}
impl From<ConfigParseErrors> for ParseError {
    fn from(err: ConfigParseErrors) -> Self {
        ParseError::ParseConfigFailed(err)
    }
}
impl From<SchemaParseErrors> for ParseError {
    fn from(err: SchemaParseErrors) -> Self {
        ParseError::ParseSchemaFailed(err)
    }
}
