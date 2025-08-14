use std::collections::HashMap;

use crate::{
    error::{ConfigParseError, ConfigParseErrors},
    schema::SchemaDef,
};

const SYSCTL_CONF_IGNORE_PATTERNS: &[&str] = &["#", ";"];

pub(crate) fn parse_config(
    content: String,
    schema_def: &SchemaDef,
) -> Result<ParsedConfig, ConfigParseErrors> {
    let lines = content.lines().map(|line| line.trim()).filter(|line| {
        !line.is_empty()
            && !SYSCTL_CONF_IGNORE_PATTERNS
                .iter()
                .any(|p| line.starts_with(p))
    });

    let mut output = HashMap::new();
    let mut errors = Vec::new();
    for (index, line) in lines.enumerate() {
        if let Err(e) = parse_line(&mut output, line, schema_def) {
            errors.push((index + 1, e));
        }
    }

    if errors.is_empty() {
        Ok(output)
    } else {
        Err(ConfigParseErrors(errors))
    }
}

fn parse_line(
    output: &mut ParsedConfig,
    line: &str,
    schema_def: &SchemaDef,
) -> Result<(), ConfigParseError> {
    let ignore_fail = line.starts_with("-");
    let line = if ignore_fail { &line[1..] } else { line };

    let pairs = line.split("=").collect::<Vec<_>>();
    if pairs.len() != 2 || pairs[0].trim().is_empty() || pairs[1].trim().is_empty() {
        if ignore_fail {
            return Ok(());
        } else {
            return Err(ConfigParseError::InvalidFormat(
                "line format is invalid: key = value".into(),
            ));
        }
    }

    let key = pairs[0].trim();
    let value = pairs[1].trim();

    let parsed_value = if let Some(schema_type) = schema_def.get(key) {
        schema_type.parse(value)?
    } else {
        ParsedValue::String(value.to_string())
    };

    let key_parts = key.split(".").map(|s| s.trim()).collect::<Vec<_>>();
    let (last_key, heading_key_parts) =
        key_parts.split_last().expect("key_parts must not be empty");

    let target_object = heading_key_parts.iter().fold(Ok(output), |acc, key| {
        if let Ok(acc) = acc {
            if !acc.contains_key(*key) {
                acc.insert(key.to_string(), ParsedValue::Object(HashMap::new()));
            }
            if let ParsedValue::Object(obj) = acc.get_mut(*key).unwrap() {
                Ok(obj)
            } else {
                Err(ConfigParseError::InvalidFormat(
                    "line format is invalid: incompatible key types".into(),
                ))
            }
        } else {
            acc
        }
    });

    if ignore_fail && target_object.is_err() {
        return Ok(());
    }

    target_object?.insert(last_key.to_string(), parsed_value);

    Ok(())
}

pub type ParsedConfig = HashMap<String, ParsedValue>;

#[derive(Debug, Clone, PartialEq)]
pub enum ParsedValue {
    String(String),
    Boolean(bool),
    Integer(i64),
    Object(ParsedConfig),
}

#[cfg(test)]
mod tests {
    use crate::schema::SchemaType;

    use super::*;

    #[test]
    fn test_parse_config() {
        let result = parse_config(
            r#"
            hoge = aaa
            "#
            .into(),
            &HashMap::new(),
        )
        .unwrap();

        assert_eq!(
            result.get("hoge").unwrap(),
            &ParsedValue::String("aaa".into())
        );
    }
    #[test]
    fn test_parse_config_nested() {
        let result = parse_config(
            r#"
            eee.fff = XXX
            aaa.bbb.ccc = AAA
            eee.ggg = YYY
            aaa.bbb.ddd = BBB
            "#
            .into(),
            &HashMap::new(),
        )
        .unwrap();

        assert_eq!(
            result.get("eee").unwrap(),
            &ParsedValue::Object(HashMap::from_iter(vec![
                ("fff".into(), ParsedValue::String("XXX".into())),
                ("ggg".into(), ParsedValue::String("YYY".into())),
            ]))
        );
        assert_eq!(
            result.get("aaa").unwrap(),
            &ParsedValue::Object(HashMap::from_iter(vec![(
                "bbb".into(),
                ParsedValue::Object(HashMap::from_iter(vec![
                    ("ccc".into(), ParsedValue::String("AAA".into())),
                    ("ddd".into(), ParsedValue::String("BBB".into())),
                ]))
            ),]))
        );
    }
    #[test]
    fn test_invalid_format() {
        let result = parse_config(
            r#"
            aaa = bbb = ccc
            "#
            .into(),
            &HashMap::new(),
        );

        assert!(matches!(result,
            Err(ConfigParseErrors(errors)) if {
                errors.len() == 1
                && matches!(errors[0].1, ConfigParseError::InvalidFormat(_))
                && errors[0].0 == 1
            }
        ));
    }
    #[test]
    fn test_invalid_format2() {
        let result = parse_config(
            r#"
                = bbb
            "#
            .into(),
            &HashMap::new(),
        );

        assert!(matches!(result,
            Err(ConfigParseErrors(errors)) if {
                errors.len() == 1
                && matches!(errors[0].1, ConfigParseError::InvalidFormat(_))
                && errors[0].0 == 1
            }
        ));
    }
    #[test]
    fn test_invalid_format3() {
        let result = parse_config(
            r#"
            aaa = "a"
            aaa.bbb = "b"
            "#
            .into(),
            &HashMap::new(),
        );

        assert!(matches!(result,
            Err(ConfigParseErrors(errors)) if {
                errors.len() == 1
                && matches!(errors[0].1, ConfigParseError::InvalidFormat(_))
                && errors[0].0 == 2
            }
        ));
    }

    #[test]
    fn test_ignore() {
        let result = parse_config(
            r#"
            # aaa = bbb
            ; ccc = ddd
            "#
            .into(),
            &HashMap::new(),
        );

        assert_eq!(result.unwrap(), HashMap::new());
    }
    #[test]
    fn test_ignore_fail() {
        let result = parse_config(
            r#"
            - aaa = bbb = ccc
            ppp = P
            "#
            .into(),
            &HashMap::new(),
        );

        assert_eq!(
            result.unwrap(),
            HashMap::from_iter(vec![("ppp".into(), ParsedValue::String("P".into())),])
        );
    }

    #[test]
    fn test_parse_config_with_schema() {
        let result = parse_config(
            r#"
            hoge = aaa
            foo = true
            "#
            .into(),
            &HashMap::from_iter(vec![
                ("hoge".into(), SchemaType::String),
                ("foo".into(), SchemaType::Boolean),
            ]),
        )
        .unwrap();

        assert_eq!(
            result.get("hoge").unwrap(),
            &ParsedValue::String("aaa".into())
        );
        assert_eq!(result.get("foo").unwrap(), &ParsedValue::Boolean(true));
    }

    #[test]
    fn test_schema_value_error() {
        let result = parse_config(
            r#"
            hoge = aaa
            "#
            .into(),
            &HashMap::from_iter(vec![("hoge".into(), SchemaType::Integer)]),
        );

        assert!(matches!(result,
            Err(ConfigParseErrors(errors)) if {
                errors.len() == 1
                && matches!(errors[0].1, ConfigParseError::InvalidValue(_))
                && errors[0].0 == 1
            }
        ));
    }

    #[test]
    fn test_multiple_errors() {
        let result = parse_config(
            r#"
            aaa == bbb
            hoge = aaa
            "#
            .into(),
            &HashMap::from_iter(vec![("hoge".into(), SchemaType::Integer)]),
        );

        assert!(matches!(result,
            Err(ConfigParseErrors(errors)) if {
                errors.len() == 2
                && matches!(errors[0].1, ConfigParseError::InvalidFormat(_))
                && errors[0].0 == 1
                && matches!(errors[1].1, ConfigParseError::InvalidValue(_))
                && errors[1].0 == 2
            }
        ));
    }
}
