use std::collections::HashMap;

use crate::{
    config::ParsedValue,
    error::{ConfigParseError, SchemaParseError, SchemaParseErrors},
};

pub(crate) fn parse_schema(content: String) -> Result<SchemaDef, SchemaParseErrors> {
    let lines = content
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty());

    let mut output: SchemaDef = HashMap::new();
    let mut errors = Vec::new();
    for (index, line) in lines.enumerate() {
        if let Err(e) = parse_line(&mut output, line) {
            errors.push((index + 1, e));
        }
    }

    if errors.is_empty() {
        Ok(output)
    } else {
        Err(SchemaParseErrors(errors))
    }
}

fn parse_line(output: &mut SchemaDef, line: &str) -> Result<(), SchemaParseError> {
    let pairs = line.split("->").collect::<Vec<_>>();
    if pairs.len() != 2 || pairs[0].trim().is_empty() || pairs[1].trim().is_empty() {
        return Err(SchemaParseError::InvalidSchemaFormat(
            "schema line format is invalid: key -> value".into(),
        ));
    }

    let key = pairs[0].trim();
    let value = pairs[1].trim();

    output.insert(key.to_string(), SchemaType::try_from(value)?);

    Ok(())
}

pub(crate) type SchemaDef = HashMap<String, SchemaType>;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SchemaType {
    String,
    Boolean,
    Integer,
}

impl TryFrom<&str> for SchemaType {
    type Error = SchemaParseError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "string" => Ok(SchemaType::String),
            "boolean" => Ok(SchemaType::Boolean),
            "integer" => Ok(SchemaType::Integer),
            _ => Err(SchemaParseError::InvalidSchemaFormat(format!(
                "unknown schema type: {}",
                value
            ))),
        }
    }
}

impl SchemaType {
    pub fn parse(&self, value: &str) -> Result<ParsedValue, ConfigParseError> {
        match self {
            SchemaType::String => Ok(ParsedValue::String(value.into())),
            SchemaType::Boolean => value.parse().map(ParsedValue::Boolean).map_err(|_| {
                ConfigParseError::InvalidValue(format!("invalid boolean value: {}", value))
            }),
            SchemaType::Integer => value.parse().map(ParsedValue::Integer).map_err(|_| {
                ConfigParseError::InvalidValue(format!("invalid integer value: {}", value))
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_schema() {
        let result = parse_schema(
            r#"
            aaa -> string
            bbb -> boolean
            ccc -> integer
            "#
            .into(),
        )
        .unwrap();

        assert_eq!(result.get("aaa").unwrap(), &SchemaType::String);
        assert_eq!(result.get("bbb").unwrap(), &SchemaType::Boolean);
        assert_eq!(result.get("ccc").unwrap(), &SchemaType::Integer);
    }
    #[test]
    fn test_invalid_schema_format_of_line() {
        let result = parse_schema(
            r#"
            aaa > string
            "#
            .into(),
        );

        assert!(matches!(result,
            Err(SchemaParseErrors(errors)) if {
                errors.len() == 1
                && matches!(errors[0].1, SchemaParseError::InvalidSchemaFormat(_))
                && errors[0].0 == 1
            }
        ));
    }
    #[test]
    fn test_invalid_schema_format_of_unsupported_type() {
        let result = parse_schema(
            r#"
            aaa -> int
            "#
            .into(),
        );

        assert!(matches!(result,
            Err(SchemaParseErrors(errors)) if {
                errors.len() == 1
                && matches!(errors[0].1, SchemaParseError::InvalidSchemaFormat(_))
                && errors[0].0 == 1
            }
        ));
    }

    #[test]
    fn test_multiple_error() {
        let result = parse_schema(
            r#"
            aaa > int
            bbb -> xxx
            "#
            .into(),
        );

        assert!(matches!(result,
            Err(SchemaParseErrors(errors)) if {
                errors.len() == 2
                && matches!(errors[0].1, SchemaParseError::InvalidSchemaFormat(_))
                && errors[0].0 == 1
                && matches!(errors[1].1, SchemaParseError::InvalidSchemaFormat(_))
                && errors[1].0 == 2
            }
        ));
    }

    #[test]
    fn test_parse_schema_type() {
        assert_eq!(
            SchemaType::String.parse("test").unwrap(),
            ParsedValue::String("test".into())
        );
        assert_eq!(
            SchemaType::Boolean.parse("true").unwrap(),
            ParsedValue::Boolean(true)
        );
        assert_eq!(
            SchemaType::Integer.parse("10").unwrap(),
            ParsedValue::Integer(10)
        );
    }

    #[test]
    fn test_parse_schema_type_error() {
        assert!(matches!(
            SchemaType::Boolean.parse("1"),
            Err(ConfigParseError::InvalidValue(_))
        ));
        assert!(matches!(
            SchemaType::Integer.parse("a"),
            Err(ConfigParseError::InvalidValue(_))
        ));
    }
}
