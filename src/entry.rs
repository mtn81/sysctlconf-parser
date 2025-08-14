use std::fs;

use crate::{
    config::{ParsedConfig, parse_config},
    error::ParseError,
    schema::parse_schema,
};

/// sysctl 設定ファイルをパースし、オプションでスキーマによるバリデーションを行います。
///
/// # 引数
///
/// * `file_path` - パース対象の sysctl 設定ファイルのパス。
/// * `schema_file_path` - バリデーション用スキーマファイルのパス（オプション）。
///
/// # 戻り値
///
/// 成功時はパース済み設定（`ParsedConfig`）を含む `Result` を返します。
/// ファイルの読み込みやパースに失敗した場合は `ParseError` を返します。
///
/// # エラー
///
/// 設定ファイルまたはスキーマファイルの読み込みに失敗した場合、
/// もしくはパースに失敗した場合にエラーを返します。
pub fn parse_sysctl_conf(
    file_path: &str,
    schema_file_path: Option<&str>,
) -> Result<ParsedConfig, ParseError> {
    let content = fs::read_to_string(file_path)?;

    let schema_def = schema_file_path
        .map(|p| {
            let schema_content = fs::read_to_string(p)?;
            Ok(parse_schema(schema_content)?) as Result<_, ParseError>
        })
        .transpose()?
        .unwrap_or_default();

    Ok(parse_config(content, &schema_def)?)
}
