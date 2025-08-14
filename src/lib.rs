use std::{collections::HashMap, fs};

const SYSCTL_CONF_IGNORE_PATTERNS: &[&str] = &["#", ";"];

pub fn parse_sysctl_conf(file_path: &str) -> Result<ParsedObject, ParseError> {
    let content = fs::read_to_string(file_path)?;
    parse_content(content)
}

fn parse_content(content: String) -> Result<ParsedObject, ParseError> {
    let lines = content.lines().map(|line| line.trim()).filter(|line| {
        !line.is_empty()
            && !SYSCTL_CONF_IGNORE_PATTERNS
                .iter()
                .any(|p| line.starts_with(p))
    });

    let mut output: ParsedObject = HashMap::new();
    for line in lines {
        parse_line(&mut output, line)?;
    }

    Ok(output)
}

fn parse_line(output: &mut ParsedObject, line: &str) -> Result<(), ParseError> {
    let ignore_fail = line.starts_with("-");
    let line = if ignore_fail { &line[1..] } else { line };

    let pairs = line.split("=").collect::<Vec<_>>();
    let key = pairs[0].trim();
    let value = pairs[1].trim();

    if pairs.len() != 2 || key.is_empty() || value.is_empty() {
        if ignore_fail {
            return Ok(());
        } else {
            return Err(ParseError::InvalidFormat(
                "line format is invalid: key = value".into(),
            ));
        }
    }

    let key_parts = pairs[0].split(".").map(|s| s.trim()).collect::<Vec<_>>();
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
                Err(ParseError::InvalidFormat(
                    "line format is invalid: uncopatible key types".into(),
                ))
            }
        } else {
            acc
        }
    });

    if ignore_fail && target_object.is_err() {
        return Ok(());
    }

    target_object?.insert(last_key.to_string(), ParsedValue::String(value.to_string()));

    Ok(())
}

pub type ParsedObject = HashMap<String, ParsedValue>;

#[derive(Debug, Clone, PartialEq)]
pub enum ParsedValue {
    String(String),
    Object(ParsedObject),
}

#[derive(Debug, derive_more::From)]
pub enum ParseError {
    IoError(std::io::Error),
    InvalidFormat(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_content() {
        let result = parse_content(
            r#"
            hoge = aaa
            "#
            .into(),
        )
        .unwrap();

        assert_eq!(
            result.get("hoge").unwrap(),
            &ParsedValue::String("aaa".into())
        );
    }
    #[test]
    fn test_parse_content_nested() {
        let result = parse_content(
            r#"
            eee.fff = XXX
            aaa.bbb.ccc = AAA
            eee.ggg = YYY
            aaa.bbb.ddd = BBB
            "#
            .into(),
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
        let result = parse_content(
            r#"
            aaa = bbb = ccc
            "#
            .into(),
        );

        assert!(match result {
            Err(ParseError::InvalidFormat(_)) => true,
            _ => false,
        });
    }
    #[test]
    fn test_invalid_format2() {
        let result = parse_content(
            r#"
                = bbb
            "#
            .into(),
        );

        assert!(match result {
            Err(ParseError::InvalidFormat(_)) => true,
            _ => false,
        });
    }
    #[test]
    fn test_invalid_format3() {
        let result = parse_content(
            r#"
            aaa = "a"
            aaa.bbb = "b"
            "#
            .into(),
        );

        assert!(match result {
            Err(ParseError::InvalidFormat(_)) => true,
            _ => false,
        });
    }

    #[test]
    fn test_ignore() {
        let result = parse_content(
            r#"
            # aaa = bbb
            ; ccc = ddd
            "#
            .into(),
        );

        assert_eq!(result.unwrap(), HashMap::new());
    }
    #[test]
    fn test_ignore_fail() {
        let result = parse_content(
            r#"
            - aaa = bbb = ccc
            ppp = P
            "#
            .into(),
        );

        assert_eq!(
            result.unwrap(),
            HashMap::from_iter(vec![("ppp".into(), ParsedValue::String("P".into())),])
        );
    }

    #[test]
    fn test_parse() {
        let result = parse_sysctl_conf("sample.conf").unwrap();

        assert_eq!(
            result.get("endpoint").unwrap(),
            &ParsedValue::String("localhost:3000".into())
        );
        assert_eq!(
            result.get("debug").unwrap(),
            &ParsedValue::String("true".into())
        );
        assert_eq!(
            result.get("log").unwrap(),
            &ParsedValue::Object(HashMap::from_iter(vec![
                (
                    "file".into(),
                    ParsedValue::String("/var/log/console.log".into())
                ),
                ("name".into(), ParsedValue::String("default.log".into())),
            ]))
        );
    }
}
