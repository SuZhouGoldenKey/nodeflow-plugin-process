//! Built-in Process Nodes for NodeFlow.
//!
//! All subprocess and environment access goes through `process-client` (the
//! `process` capability). Every node is uncached.

use std::collections::HashMap;
use std::result::Result;

use flow_core::*;
use node_support::*;
use serde_json::json;

pub struct ProcessPlugin;

impl NodePlugin for ProcessPlugin {
    fn manifest(&self) -> NodePluginManifest {
        NodePluginManifest::new(
            "builtin.process",
            env!("CARGO_PKG_VERSION"),
            "Built-in Process Nodes",
            ["process", "command"],
        )
        .with_domain("process")
        .compatible_with_workflows_from("0.1.0")
        .compatible_with_workflows_from("0.1.1")
        .compatible_with_workflows_from("0.1.2")
        .with_i18n_json(include_str!("../i18n.json"))
        .requiring("process")
    }

    fn register(&self, registry: &mut NodeRegistry) -> flow_core::Result<()> {
        if !process_client::available() {
            return Ok(());
        }
        registry.register(exec_def(), fn_processor_uncached(exec_cmd))?;
        registry.register(which_def(), fn_processor_uncached(which_cmd))?;
        registry.register(env_get_def(), fn_processor_uncached(env_get_cmd))?;
        Ok(())
    }
}

fn require_string(inputs: &HashMap<String, Value>, key: &str) -> Result<String, String> {
    match inputs.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(other) => Err(format!(
            "input '{key}' expects string, got {:?}",
            other.port_type()
        )),
        None => Err(format!("missing required input '{key}'")),
    }
}

fn opt_string(inputs: &HashMap<String, Value>, key: &str) -> Result<Option<String>, String> {
    match inputs.get(key) {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(other) => Err(format!(
            "input '{key}' expects string, got {:?}",
            other.port_type()
        )),
    }
}

/// Optional `Array` input: absent yields `None`, any other type is an error.
fn opt_array(inputs: &HashMap<String, Value>, key: &str) -> Result<Option<Value>, String> {
    match inputs.get(key) {
        None => Ok(None),
        Some(v @ Value::Array(_)) => Ok(Some(v.clone())),
        Some(other) => Err(format!(
            "input '{key}' expects array, got {:?}",
            other.port_type()
        )),
    }
}

fn json_type_name(v: &serde_json::Value) -> &'static str {
    match v {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "boolean",
        serde_json::Value::Number(_) => "number",
        serde_json::Value::String(_) => "string",
        serde_json::Value::Array(_) => "array",
        serde_json::Value::Object(_) => "object",
    }
}

/// Non-negative integer param; absent or `null` yields `default`.
fn u64_param(params: &serde_json::Value, key: &str, default: u64) -> Result<u64, String> {
    match params.get(key) {
        None | Some(serde_json::Value::Null) => Ok(default),
        Some(v) => v.as_u64().ok_or_else(|| {
            format!(
                "param '{key}' expects a non-negative integer, got {}",
                json_type_name(v)
            )
        }),
    }
}

/// Boolean param; absent or `null` yields `default`.
fn bool_param(params: &serde_json::Value, key: &str, default: bool) -> Result<bool, String> {
    match params.get(key) {
        None | Some(serde_json::Value::Null) => Ok(default),
        Some(serde_json::Value::Bool(b)) => Ok(*b),
        Some(other) => Err(format!(
            "param '{key}' expects boolean, got {}",
            json_type_name(other)
        )),
    }
}

/// String param; absent or `null` yields `None`.
fn opt_str_param<'a>(params: &'a serde_json::Value, key: &str) -> Result<Option<&'a str>, String> {
    match params.get(key) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(s)) => Ok(Some(s.as_str())),
        Some(other) => Err(format!(
            "param '{key}' expects string, got {}",
            json_type_name(other)
        )),
    }
}

fn exec_def() -> NodeDefinition {
    NodeDefinition {
        kind: "process.command.exec".into(),
        label: "Execute Command".into(),
        category: "Command".into(),
        description: "Run an external executable directly without an implicit shell.".into(),
        inputs: vec![
            PortSpec::input("program", PortType::String),
            PortSpec::input_optional("args", PortType::Array),
            PortSpec::input_optional("cwd", PortType::String),
            PortSpec::input_optional("stdin", PortType::String),
        ],
        outputs: vec![
            PortSpec::output("exit_code", PortType::Number),
            PortSpec::output("stdout", PortType::String),
            PortSpec::output("stderr", PortType::String),
            PortSpec::output("ok", PortType::Bool),
        ],
        params_schema: json!({
            "type": "object",
            "properties": {
                "timeout_ms": { "type": "integer", "minimum": 100, "maximum": 3600000, "title": "Timeout ms", "default": 30000 },
                "fail_on_nonzero": { "type": "boolean", "title": "Fail on Non-Zero Exit", "default": false },
                "env_json": { "type": "string", "title": "Extra Env (JSON Object)", "default": "" }
            }
        }),
    }
}

fn exec_cmd(
    inputs: &HashMap<String, Value>,
    params: &serde_json::Value,
) -> Result<OutputMap, String> {
    let program = require_string(inputs, "program")?;
    let args = opt_array(inputs, "args")?;
    let cwd = opt_string(inputs, "cwd")?;
    let stdin = opt_string(inputs, "stdin")?;
    let timeout_ms = u64_param(params, "timeout_ms", 30_000)?;
    let fail_on_nonzero = bool_param(params, "fail_on_nonzero", false)?;
    let env_json = opt_str_param(params, "env_json")?.filter(|s| !s.trim().is_empty());

    let res = process_client::exec(
        &program,
        args,
        cwd.as_deref(),
        stdin.as_deref(),
        env_json,
        timeout_ms,
    )?;

    if res.timed_out {
        return Err(format!(
            "command '{program}' timed out after {timeout_ms} ms"
        ));
    }
    let ok = res.exit_code == 0.0;
    if fail_on_nonzero && !ok {
        return Err(format!(
            "command '{program}' failed with exit code {}: {}",
            res.exit_code as i32,
            res.stderr.trim()
        ));
    }

    let mut out = OutputMap::new();
    out.insert("exit_code".into(), Value::Number(res.exit_code));
    out.insert("stdout".into(), Value::String(res.stdout));
    out.insert("stderr".into(), Value::String(res.stderr));
    out.insert("ok".into(), Value::Bool(ok));
    Ok(out)
}

fn which_def() -> NodeDefinition {
    NodeDefinition {
        kind: "process.command.which".into(),
        label: "Find Executable".into(),
        category: "Command".into(),
        description: "Locate an executable on PATH.".into(),
        inputs: vec![PortSpec::input("program", PortType::String)],
        outputs: vec![
            PortSpec::output("path", PortType::String),
            PortSpec::output("found", PortType::Bool),
        ],
        params_schema: json!({ "type": "object", "properties": {} }),
    }
}

fn which_cmd(
    inputs: &HashMap<String, Value>,
    _params: &serde_json::Value,
) -> Result<OutputMap, String> {
    let program = require_string(inputs, "program")?;
    let (path, found) = process_client::which(&program)?;
    let mut out = OutputMap::new();
    out.insert("path".into(), Value::String(path));
    out.insert("found".into(), Value::Bool(found));
    Ok(out)
}

fn env_get_def() -> NodeDefinition {
    NodeDefinition {
        kind: "process.env.get".into(),
        label: "Get Environment Variable".into(),
        category: "Environment".into(),
        description: "Read a process environment variable with an optional fallback.".into(),
        inputs: vec![PortSpec::input("name", PortType::String)],
        outputs: vec![
            PortSpec::output("value", PortType::String),
            PortSpec::output("exists", PortType::Bool),
        ],
        params_schema: json!({
            "type": "object",
            "properties": {
                "default_value": { "type": "string", "title": "Default Value", "default": "" }
            }
        }),
    }
}

fn env_get_cmd(
    inputs: &HashMap<String, Value>,
    params: &serde_json::Value,
) -> Result<OutputMap, String> {
    let name = require_string(inputs, "name")?;
    let default_value = opt_str_param(params, "default_value")?;
    let (value, exists) = process_client::env_get(&name, default_value)?;
    let mut out = OutputMap::new();
    out.insert("value".into(), Value::String(value));
    out.insert("exists".into(), Value::Bool(exists));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_declares_domain_requirement_and_i18n() {
        let m = ProcessPlugin.manifest();
        assert_eq!(m.id, "builtin.process");
        assert_eq!(m.domain, "process");
        assert_eq!(m.requires, vec!["process".to_string()]);
        assert!(m.i18n.is_some());
    }

    #[test]
    fn register_without_capability_succeeds_with_zero_nodes() {
        let mut reg = NodeRegistry::new();
        ProcessPlugin.register(&mut reg).unwrap();
        assert!(reg.definitions().is_empty());
    }

    #[test]
    fn input_validation_checks_required_and_optional_strings() {
        let mut inputs = HashMap::new();
        assert!(require_string(&inputs, "program").is_err());
        assert_eq!(opt_string(&inputs, "cwd").unwrap(), None);
        inputs.insert("cwd".into(), Value::Bool(true));
        assert!(opt_string(&inputs, "cwd").is_err());
        inputs.insert("cwd".into(), Value::String(".".into()));
        assert_eq!(opt_string(&inputs, "cwd").unwrap().as_deref(), Some("."));
        assert_eq!(opt_array(&inputs, "args").unwrap(), None);
        inputs.insert("args".into(), Value::String("not-an-array".into()));
        assert!(opt_array(&inputs, "args").is_err());
        inputs.insert(
            "args".into(),
            Value::array(vec![Value::String("-v".into())]),
        );
        assert!(opt_array(&inputs, "args").unwrap().is_some());
        assert!(exec_cmd(&HashMap::new(), &json!({})).is_err());
        assert!(env_get_cmd(&HashMap::new(), &json!({})).is_err());
    }

    #[test]
    fn param_helpers_apply_defaults_for_absent_and_null() {
        assert_eq!(u64_param(&json!({}), "timeout_ms", 30_000).unwrap(), 30_000);
        assert_eq!(
            u64_param(&json!({"timeout_ms": null}), "timeout_ms", 30_000).unwrap(),
            30_000
        );
        assert_eq!(
            u64_param(&json!({"timeout_ms": 5000}), "timeout_ms", 30_000).unwrap(),
            5000
        );

        assert!(!bool_param(&json!({}), "fail_on_nonzero", false).unwrap());
        assert!(!bool_param(&json!({"fail_on_nonzero": null}), "fail_on_nonzero", false).unwrap());
        assert!(bool_param(&json!({"fail_on_nonzero": true}), "fail_on_nonzero", false).unwrap());

        assert_eq!(opt_str_param(&json!({}), "env_json").unwrap(), None);
        assert_eq!(
            opt_str_param(&json!({"env_json": null}), "env_json").unwrap(),
            None
        );
        assert_eq!(
            opt_str_param(&json!({"env_json": "{}"}), "env_json").unwrap(),
            Some("{}")
        );
    }

    #[test]
    fn param_validation_rejects_wrong_types_with_clear_errors() {
        let mut exec_inputs = HashMap::new();
        exec_inputs.insert("program".into(), Value::String("echo".into()));

        for bad_timeout in [
            json!("30000"),
            json!(-1),
            json!(12.5),
            json!(true),
            json!([]),
        ] {
            let err = exec_cmd(&exec_inputs, &json!({ "timeout_ms": bad_timeout })).unwrap_err();
            assert!(
                err.contains("timeout_ms") && err.contains("integer"),
                "unexpected error: {err}"
            );
        }

        for bad_bool in [json!("true"), json!(1), json!([]), json!({})] {
            let err = exec_cmd(&exec_inputs, &json!({ "fail_on_nonzero": bad_bool })).unwrap_err();
            assert!(
                err.contains("fail_on_nonzero") && err.contains("boolean"),
                "unexpected error: {err}"
            );
        }

        for bad_env in [json!(123), json!(true), json!({"A": "1"})] {
            let err = exec_cmd(&exec_inputs, &json!({ "env_json": bad_env })).unwrap_err();
            assert!(
                err.contains("env_json") && err.contains("string"),
                "unexpected error: {err}"
            );
        }

        let mut bad_args_inputs = exec_inputs.clone();
        bad_args_inputs.insert("args".into(), Value::String("a b".into()));
        let err = exec_cmd(&bad_args_inputs, &json!({})).unwrap_err();
        assert!(
            err.contains("args") && err.contains("array"),
            "unexpected error: {err}"
        );

        let mut env_inputs = HashMap::new();
        env_inputs.insert("name".into(), Value::String("PATH".into()));
        for bad_default in [json!(42), json!(false), json!([])] {
            let err =
                env_get_cmd(&env_inputs, &json!({ "default_value": bad_default })).unwrap_err();
            assert!(
                err.contains("default_value") && err.contains("string"),
                "unexpected error: {err}"
            );
        }
    }
}
