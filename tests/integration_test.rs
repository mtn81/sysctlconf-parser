use std::collections::HashMap;

use sysctlconf_parser::{ParsedValue, parse_sysctl_conf};

#[test]
fn test_parse() {
    let result = parse_sysctl_conf("sample.conf", Some("sample.schema")).unwrap();

    assert_eq!(
        result.get("endpoint").unwrap(),
        &ParsedValue::String("localhost:3000".into())
    );
    assert_eq!(result.get("debug").unwrap(), &ParsedValue::Boolean(true));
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
    assert_eq!(result.get("retry").unwrap(), &ParsedValue::Integer(10));
}
