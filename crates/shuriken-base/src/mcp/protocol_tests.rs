use super::*;

#[test]
fn issue_790_load_uses_process_cwd_while_unbound_load_for_dir_does_not() {
    let _guard = crate::storage::lock_test_env();
    let original_cwd = std::env::current_dir().expect("current cwd");
    let previous_home = std::env::var_os("SHURIKEN_HOME");
    let home = tempfile::tempdir().expect("home tempdir");
    let project = tempfile::tempdir().expect("project tempdir");
    let other_project = tempfile::tempdir().expect("other project tempdir");
    crate::env::set_var("SHURIKEN_HOME", home.path());
    std::env::set_current_dir(project.path()).expect("set project cwd");
    std::fs::write(
        project.path().join(".mcp.json"),
        r#"{"mcpServers":{"cwd-only":{"command":"cwd-server"}}}"#,
    )
    .expect("write project MCP config");
    std::fs::write(
        other_project.path().join(".mcp.json"),
        r#"{"mcpServers":{"other-cwd-only":{"command":"other-cwd-server"}}}"#,
    )
    .expect("write other project MCP config");

    let result = std::panic::catch_unwind(|| {
        let unbound = McpConfig::load_for_dir(None);
        assert!(!unbound.servers.contains_key("cwd-only"));

        let default = McpConfig::load();
        assert!(default.servers.contains_key("cwd-only"));
        assert!(!default.servers.contains_key("other-cwd-only"));

        std::env::set_current_dir(other_project.path()).expect("set other project cwd");
        let other_default = McpConfig::load();
        assert!(!other_default.servers.contains_key("cwd-only"));
        assert!(other_default.servers.contains_key("other-cwd-only"));

        let bound = McpConfig::load_for_dir(Some(project.path()));
        assert!(bound.servers.contains_key("cwd-only"));
        assert!(!bound.servers.contains_key("other-cwd-only"));
    });

    std::env::set_current_dir(original_cwd).expect("restore cwd");
    if let Some(previous_home) = previous_home {
        crate::env::set_var("SHURIKEN_HOME", previous_home);
    } else {
        crate::env::remove_var("SHURIKEN_HOME");
    }
    result.expect("MCP cwd isolation assertions");
}

#[test]
fn test_json_rpc_request_serialization() {
    let request = JsonRpcRequest::new(1, "tools/list", None);
    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("\"jsonrpc\":\"2.0\""));
    assert!(json.contains("\"id\":1"));
    assert!(json.contains("\"method\":\"tools/list\""));
}

#[test]
fn test_json_rpc_notification_serialization_omits_id() {
    let notification = JsonRpcNotification::new("notifications/initialized", None);
    let value = serde_json::to_value(notification).unwrap();
    assert_eq!(value["jsonrpc"], "2.0");
    assert_eq!(value["method"], "notifications/initialized");
    assert!(value.get("id").is_none());
    assert!(value.get("params").is_none());
}

#[test]
fn test_json_rpc_response_deserialization() {
    let json = r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[]}}"#;
    let response: JsonRpcResponse = serde_json::from_str(json).unwrap();
    assert_eq!(response.id, Some(1));
    assert!(response.result.is_some());
    assert!(response.error.is_none());
}

#[test]
fn test_json_rpc_error_response() {
    let json = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32600,"message":"Invalid Request"}}"#;
    let response: JsonRpcResponse = serde_json::from_str(json).unwrap();
    assert!(response.error.is_some());
    let err = response.error.unwrap();
    assert_eq!(err.code, -32600);
    assert_eq!(err.message, "Invalid Request");
}

#[test]
fn test_mcp_config_deserialization() {
    let json = r#"{
            "servers": {
                "test-server": {
                    "command": "/usr/bin/test-mcp",
                    "args": ["--port", "8080"],
                    "env": {"API_KEY": "secret"}
                }
            }
        }"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert_eq!(config.servers.len(), 1);
    let server = config.servers.get("test-server").unwrap();
    assert_eq!(server.command, "/usr/bin/test-mcp");
    assert_eq!(server.args, vec!["--port", "8080"]);
    assert_eq!(server.env.get("API_KEY"), Some(&"secret".to_string()));
}

#[test]
fn test_mcp_config_timeout_secs_defaults_to_none_and_accepts_override() {
    // Issues #802 / #1174: per-server reply timeout. Absent keeps the 30s
    // default; an explicit value is honored.
    let json = r#"{
            "mcpServers": {
                "fast": {"command": "fast-mcp"},
                "slow": {"command": "slow-mcp", "timeout_secs": 120}
            }
        }"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    let fast = config.servers.get("fast").unwrap();
    let slow = config.servers.get("slow").unwrap();
    assert_eq!(fast.timeout_secs, None);
    assert_eq!(slow.timeout_secs, Some(120));
    assert_eq!(
        crate::mcp::request_timeout_for(fast),
        crate::mcp::DEFAULT_MCP_REQUEST_TIMEOUT
    );
    assert_eq!(
        crate::mcp::request_timeout_for(slow),
        std::time::Duration::from_secs(120)
    );
    // Zero is treated as "unset" rather than an instant timeout.
    let zero = McpServerConfig {
        timeout_secs: Some(0),
        ..slow.clone()
    };
    assert_eq!(
        crate::mcp::request_timeout_for(&zero),
        crate::mcp::DEFAULT_MCP_REQUEST_TIMEOUT
    );
}

#[test]
fn test_mcp_config_empty() {
    let json = r#"{}"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert!(config.servers.is_empty());
}

#[test]
fn test_mcp_config_accepts_claude_mcp_servers_key() {
    // Claude Code uses `mcpServers`, not `servers`.
    let json = r#"{
            "mcpServers": {
                "claude-server": {
                    "command": "npx",
                    "args": ["-y", "some-mcp"]
                }
            }
        }"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert_eq!(config.servers.len(), 1);
    let server = config.servers.get("claude-server").unwrap();
    assert_eq!(server.command, "npx");
    assert!(server.is_stdio());
}

#[test]
fn test_mcp_http_server_is_not_stdio() {
    let json = r#"{
            "mcpServers": {
                "remote": {
                    "type": "http",
                    "url": "https://example.com/mcp"
                }
            }
        }"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    let server = config.servers.get("remote").unwrap();
    assert!(!server.is_stdio());
    assert_eq!(server.url.as_deref(), Some("https://example.com/mcp"));
    assert!(server.is_runnable());
    assert_eq!(
        server.remote_transport(),
        Some(RemoteTransport::StreamableHttp)
    );
}

#[test]
fn remote_transport_inference_respects_explicit_type() {
    let parse = |value| serde_json::from_value::<McpServerConfig>(value).unwrap();
    assert_eq!(
        parse(serde_json::json!({"url": "https://example.com/mcp"})).remote_transport(),
        Some(RemoteTransport::StreamableHttp)
    );
    assert_eq!(
        parse(serde_json::json!({"type": " SSE ", "url": "https://example.com/mcp"}))
            .remote_transport(),
        Some(RemoteTransport::LegacySse)
    );
    for kind in ["stdio", "websocket", "unknown"] {
        let config = parse(serde_json::json!({"type": kind, "url": "https://example.com/mcp"}));
        assert!(!config.is_runnable(), "explicit {kind} must not infer HTTP");
        assert!(config.remote_transport().is_none());
    }
    let unknown = parse(serde_json::json!({"type": "unknown", "command": "do-not-spawn"}));
    assert!(!unknown.is_runnable());
    let local =
        parse(serde_json::json!({"command": "local-server", "url": "https://example.com/mcp"}));
    assert!(local.is_stdio());
    assert!(local.remote_transport().is_none());
    assert!(!parse(serde_json::json!({"type": "http"})).is_runnable());
}

#[test]
fn remote_display_target_does_not_expose_url_credentials() {
    let config: McpServerConfig = serde_json::from_value(serde_json::json!({
        "url": "https://user:secret@example.com/mcp?token=secret#secret",
    }))
    .unwrap();
    assert_eq!(config.display_target(), "http https://example.com/mcp");
    let opaque: McpServerConfig = serde_json::from_value(serde_json::json!({
        "url": "mailto:user:secret@example.com?token=secret",
    }))
    .unwrap();
    assert_eq!(opaque.display_target(), "http [invalid URL]");
}

#[test]
fn merged_config_retains_remote_servers_and_expands_headers() {
    let _guard = crate::storage::lock_test_env();
    let previous_home = std::env::var_os("SHURIKEN_HOME");
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    crate::env::set_var("SHURIKEN_HOME", home.path());
    std::fs::write(project.path().join(".mcp.json"), r#"{
        "mcpServers": {
            "remote-http": {"url": "https://example.com/mcp", "headers": {"Authorization": "Bearer ${MCP_TEST_TOKEN_MISSING:-fixture-token}"}},
            "remote-sse": {"type": "sse", "url": "https://example.com/events"},
            "unknown": {"type": "websocket", "url": "https://example.com/ws"},
            "missing-url": {"type": "http"}
        }
    }"#).unwrap();
    let config = McpConfig::load_for_dir(Some(project.path()));
    match previous_home {
        Some(value) => crate::env::set_var("SHURIKEN_HOME", value),
        None => crate::env::remove_var("SHURIKEN_HOME"),
    }
    assert_eq!(config.servers.len(), 2);
    assert!(config.servers["remote-http"].is_remote());
    assert_eq!(
        config.servers["remote-http"].headers["Authorization"],
        "Bearer fixture-token"
    );
    assert_eq!(
        config.servers["remote-sse"].remote_transport(),
        Some(RemoteTransport::LegacySse)
    );
}

#[test]
fn environment_expansion_matches_claude_syntax_across_config_fields() {
    let json = r#"{
        "mcpServers": {
            "probe": {
                "command": "${BIN_DIR}/probe",
                "args": ["--token=${TOKEN:-fallback-token}", "${MISSING_DEFAULT:-fallback}", "${MISSING}"],
                "env": {
                    "PROBE_PATH": "${BIN_DIR}/marker",
                    "STILL_MISSING": "prefix-${MISSING}"
                },
                "type": "http",
                "url": "${BASE_URL:-https://example.test}/mcp",
                "headers": {"Authorization": "Bearer ${TOKEN}"}
            }
        }
    }"#;
    let mut config: McpConfig = serde_json::from_str(json).unwrap();

    let warnings = config.expand_environment_variables_with(|variable| match variable {
        "BIN_DIR" => Some("/opt/tools".to_string()),
        "TOKEN" => Some("secret-token".to_string()),
        _ => None,
    });

    let server = config.servers.get("probe").unwrap();
    assert_eq!(server.command, "/opt/tools/probe");
    assert_eq!(
        server.args,
        vec!["--token=secret-token", "fallback", "${MISSING}"]
    );
    assert_eq!(server.env["PROBE_PATH"], "/opt/tools/marker");
    assert_eq!(server.env["STILL_MISSING"], "prefix-${MISSING}");
    assert_eq!(server.url.as_deref(), Some("https://example.test/mcp"));
    assert_eq!(server.headers["Authorization"], "Bearer secret-token");
    assert_eq!(
        warnings,
        vec![UnresolvedEnvironmentVariable {
            server: "probe".to_string(),
            variable: "MISSING".to_string(),
        }],
        "an unresolved variable is preserved and warned once per server"
    );
}

#[test]
fn environment_expansion_preserves_malformed_and_unclosed_expressions() {
    let mut unresolved = std::collections::BTreeSet::new();
    let expanded = expand_environment_string(
        "${1INVALID} ${:-no} ${UNCLOSED",
        &|_| Some("unexpected".to_string()),
        &mut unresolved,
    );

    assert_eq!(expanded, "${1INVALID} ${:-no} ${UNCLOSED");
    assert!(unresolved.is_empty());
}

#[test]
fn expansion_after_merge_ignores_shadowed_references() {
    let mut merged = McpConfig::default();
    merged.servers.insert(
        "same-name".to_string(),
        serde_json::from_value(serde_json::json!({"command": "${SHADOWED}"})).unwrap(),
    );
    let incoming = serde_json::from_value(serde_json::json!({
        "same-name": {"command": "${WINNER}"}
    }))
    .unwrap();
    McpConfig::merge_servers_preferring_runnable(&mut merged.servers, incoming);

    let warnings = merged.expand_environment_variables_with(|variable| {
        (variable == "WINNER").then(|| "winning-command".to_string())
    });

    assert_eq!(merged.servers["same-name"].command, "winning-command");
    assert!(warnings.is_empty(), "shadowed definitions must not warn");
}

#[test]
fn load_for_dir_expands_the_winning_merged_definition() {
    let _guard = crate::storage::lock_test_env();
    let previous_home = std::env::var_os("SHURIKEN_HOME");
    let previous_value = std::env::var_os("SHURIKEN_MCP_EXPANSION_TEST_VALUE");
    let home = tempfile::tempdir().expect("home tempdir");
    let project = tempfile::tempdir().expect("project tempdir");
    crate::env::set_var("SHURIKEN_HOME", home.path());
    crate::env::set_var("SHURIKEN_MCP_EXPANSION_TEST_VALUE", "expanded-value");

    std::fs::write(
        home.path().join("mcp.json"),
        r#"{"mcpServers":{"same-name":{"command":"${SHADOWED_MISSING}"}}}"#,
    )
    .unwrap();
    std::fs::write(
        project.path().join(".mcp.json"),
        r#"{"mcpServers":{"same-name":{"command":"project-bin","args":["${SHURIKEN_MCP_EXPANSION_TEST_VALUE}"]}}}"#,
    )
    .unwrap();

    let result = std::panic::catch_unwind(|| {
        let config = McpConfig::load_for_dir(Some(project.path()));
        let server = &config.servers["same-name"];
        assert_eq!(server.command, "project-bin");
        assert_eq!(server.args, ["expanded-value"]);
    });

    match previous_home {
        Some(value) => crate::env::set_var("SHURIKEN_HOME", value),
        None => crate::env::remove_var("SHURIKEN_HOME"),
    }
    match previous_value {
        Some(value) => crate::env::set_var("SHURIKEN_MCP_EXPANSION_TEST_VALUE", value),
        None => crate::env::remove_var("SHURIKEN_MCP_EXPANSION_TEST_VALUE"),
    }
    result.expect("merged config expansion assertions");
}

#[test]
fn expanded_values_invalidate_schema_cache_fingerprint() {
    let raw = r#"{"mcpServers":{"srv":{"command":"node","args":["${SCRIPT}"],"env":{"TOKEN":"${TOKEN}"}}}}"#;
    let mut first: McpConfig = serde_json::from_str(raw).unwrap();
    first.expand_environment_variables_with(|variable| match variable {
        "SCRIPT" => Some("first.js".to_string()),
        "TOKEN" => Some("token-one".to_string()),
        _ => None,
    });
    let mut second: McpConfig = serde_json::from_str(raw).unwrap();
    second.expand_environment_variables_with(|variable| match variable {
        "SCRIPT" => Some("second.js".to_string()),
        "TOKEN" => Some("token-two".to_string()),
        _ => None,
    });

    assert_ne!(
        crate::mcp::schema_cache::fingerprint_config(&first.servers["srv"]),
        crate::mcp::schema_cache::fingerprint_config(&second.servers["srv"]),
        "changing expanded environment values must invalidate cached schemas"
    );
}

#[test]
fn test_load_project_locals_resolves_against_given_dir_not_cwd() {
    // Issue #420: remote/client sessions must load project-local MCP config
    // from the session working directory, not the server process cwd.
    let temp = tempfile::tempdir().expect("tempdir");
    let project = temp.path().join("client-project");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(
        project.join(".mcp.json"),
        r#"{"mcpServers":{"example-server":{"command":"npx","args":["-y","some-mcp-server"]}}}"#,
    )
    .unwrap();

    // The process cwd (this repo) is unrelated to `project`; resolution must
    // come from the explicit path.
    let config = McpConfig::load_project_locals(&project);
    assert_eq!(config.servers.len(), 1);
    let server = config.servers.get("example-server").unwrap();
    assert_eq!(server.command, "npx");
    assert!(server.is_stdio());

    // A directory with no project-local config yields nothing.
    let empty = temp.path().join("empty-project");
    std::fs::create_dir_all(&empty).unwrap();
    assert!(McpConfig::load_project_locals(&empty).servers.is_empty());
}

#[test]
fn test_load_project_locals_merge_order() {
    // `.shuriken/mcp.json` loads first, then `.mcp.json` overrides same-named
    // servers.
    let temp = tempfile::tempdir().expect("tempdir");
    let project = temp.path();
    std::fs::create_dir_all(project.join(".shuriken")).unwrap();
    std::fs::write(
        project.join(".shuriken/mcp.json"),
        r#"{"servers":{"shared-name":{"command":"shuriken-bin"},"shuriken-only":{"command":"a"}}}"#,
    )
    .unwrap();
    std::fs::write(
        project.join(".mcp.json"),
        r#"{"mcpServers":{"shared-name":{"command":"claude-bin"}}}"#,
    )
    .unwrap();

    let config = McpConfig::load_project_locals(project);
    assert_eq!(config.servers.len(), 2);
    assert_eq!(
        config.servers.get("shared-name").unwrap().command,
        "claude-bin",
        ".mcp.json must override .shuriken/mcp.json for same-named servers"
    );
    assert!(config.servers.contains_key("shuriken-only"));
}

#[test]
fn test_server_enabled_defaults_true() {
    // Existing configs without the flag keep current behavior (issue #436).
    let json = r#"{"servers":{"srv":{"command":"bin"}}}"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert!(config.servers.get("srv").unwrap().is_enabled());
}

#[test]
fn test_server_enabled_false_opencode_style() {
    let json = r#"{"servers":{"srv":{"command":"bin","enabled":false}}}"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert!(!config.servers.get("srv").unwrap().is_enabled());
}

#[test]
fn test_server_disabled_true_claude_style() {
    let json = r#"{"mcpServers":{"srv":{"command":"bin","disabled":true}}}"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert!(!config.servers.get("srv").unwrap().is_enabled());
}

#[test]
fn test_server_disabled_wins_over_enabled() {
    // `disabled` (Claude Code style) wins when both spellings are present.
    let json = r#"{"servers":{"srv":{"command":"bin","enabled":true,"disabled":true}}}"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert!(!config.servers.get("srv").unwrap().is_enabled());

    let json = r#"{"servers":{"srv":{"command":"bin","enabled":false,"disabled":false}}}"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    assert!(config.servers.get("srv").unwrap().is_enabled());
}

#[test]
fn test_disabled_server_survives_save_roundtrip() {
    // Disabled servers must stay in config (kept, not spawned), including
    // through a save/load cycle.
    let json = r#"{"servers":{"off":{"command":"bin","enabled":false}}}"#;
    let config: McpConfig = serde_json::from_str(json).unwrap();
    let temp = tempfile::tempdir().expect("tempdir");
    let path = temp.path().join("mcp.json");
    config.save_to_file(&path).unwrap();
    let reloaded = McpConfig::load_from_file(&path).unwrap();
    assert!(!reloaded.servers.get("off").unwrap().is_enabled());
}

#[test]
fn test_tool_def_deserialization() {
    let json = r#"{
            "name": "read_file",
            "description": "Read a file from disk",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string"}
                },
                "required": ["path"]
            }
        }"#;
    let tool: McpToolDef = serde_json::from_str(json).unwrap();
    assert_eq!(tool.name, "read_file");
    assert_eq!(tool.description, Some("Read a file from disk".to_string()));
}

#[test]
fn test_tool_call_result_text() {
    let json = r#"{
            "content": [{"type": "text", "text": "File contents here"}],
            "isError": false
        }"#;
    let result: ToolCallResult = serde_json::from_str(json).unwrap();
    assert!(!result.is_error);
    assert_eq!(result.content.len(), 1);
    match &result.content[0] {
        ContentBlock::Text { text, .. } => assert_eq!(text, "File contents here"),
        _ => panic!("Expected text block"),
    }
}

#[test]
fn test_tool_call_result_error() {
    let json = r#"{
            "content": [{"type": "text", "text": "File not found"}],
            "isError": true
        }"#;
    let result: ToolCallResult = serde_json::from_str(json).unwrap();
    assert!(result.is_error);
}

#[test]
fn test_initialize_result() {
    let json = r#"{
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {"listChanged": true}
            },
            "serverInfo": {
                "name": "test-server",
                "version": "1.0.0"
            }
        }"#;
    let result: InitializeResult = serde_json::from_str(json).unwrap();
    assert_eq!(result.protocol_version, "2024-11-05");
    assert!(result.server_info.is_some());
}

#[test]
fn http_entry_does_not_displace_a_working_stdio_server_of_the_same_name() {
    // A `type: http` entry from a lower-precedence config used to overwrite the
    // stdio definition and then get dropped by the non-stdio filter, silently
    // losing a working server (issue #653).
    let temp = tempfile::tempdir().expect("tempdir");
    let project = temp.path();
    std::fs::create_dir_all(project.join(".shuriken")).unwrap();
    std::fs::write(
        project.join(".shuriken/mcp.json"),
        r#"{"servers":{"github":{"type":"stdio","command":"npx","args":["-y","mcp-remote"]}}}"#,
    )
    .unwrap();
    std::fs::write(
        project.join(".mcp.json"),
        r#"{"mcpServers":{"github":{"type":"http","url":"https://api.githubcopilot.com/mcp/"}}}"#,
    )
    .unwrap();

    let config = McpConfig::load_project_locals(project);
    let github = config
        .servers
        .get("github")
        .expect("stdio github server must survive the http entry");
    assert_eq!(github.command, "npx");
    assert!(github.is_stdio());
}

#[test]
fn stdio_entry_still_overrides_an_existing_http_entry() {
    // The precedence guard is one-directional: a runnable stdio definition must
    // still win over a non-runnable http one from an earlier config.
    let temp = tempfile::tempdir().expect("tempdir");
    let project = temp.path();
    std::fs::create_dir_all(project.join(".shuriken")).unwrap();
    std::fs::write(
        project.join(".shuriken/mcp.json"),
        r#"{"servers":{"github":{"type":"http","url":"https://example.invalid/mcp/"}}}"#,
    )
    .unwrap();
    std::fs::write(
        project.join(".mcp.json"),
        r#"{"mcpServers":{"github":{"type":"stdio","command":"npx"}}}"#,
    )
    .unwrap();

    let config = McpConfig::load_project_locals(project);
    assert_eq!(config.servers.get("github").unwrap().command, "npx");
}

#[test]
fn stdio_entry_of_same_transport_still_overrides_by_precedence() {
    // Same-transport collisions keep the existing last-writer-wins behavior.
    let temp = tempfile::tempdir().expect("tempdir");
    let project = temp.path();
    std::fs::create_dir_all(project.join(".shuriken")).unwrap();
    std::fs::write(
        project.join(".shuriken/mcp.json"),
        r#"{"servers":{"github":{"command":"old-bin"}}}"#,
    )
    .unwrap();
    std::fs::write(
        project.join(".mcp.json"),
        r#"{"mcpServers":{"github":{"command":"new-bin"}}}"#,
    )
    .unwrap();

    let config = McpConfig::load_project_locals(project);
    assert_eq!(config.servers.get("github").unwrap().command, "new-bin");
}

#[test]
fn codex_import_preserves_enabled_false() {
    let _guard = crate::storage::lock_test_env();
    let previous_home = std::env::var_os("SHURIKEN_HOME");
    let home = tempfile::tempdir().expect("home tempdir");
    crate::env::set_var("SHURIKEN_HOME", home.path());

    let codex_dir = home.path().join("external").join(".codex");
    std::fs::create_dir_all(&codex_dir).expect("create codex config dir");
    std::fs::write(
        codex_dir.join("config.toml"),
        r#"[mcp_servers.disabled_one]
command = "disabled-bin"
enabled = false

[mcp_servers.active_one]
command = "active-bin"
"#,
    )
    .expect("write Codex config");

    let result = std::panic::catch_unwind(|| {
        let config = McpConfig::load_for_dir(None);
        let disabled = config
            .servers
            .get("disabled_one")
            .expect("disabled server is still imported");
        assert!(
            !disabled.is_enabled(),
            "enabled = false must survive the import instead of silently activating the server"
        );
        assert!(
            config
                .servers
                .get("active_one")
                .expect("default-enabled server")
                .is_enabled()
        );

        let snapshot =
            std::fs::read_to_string(home.path().join("mcp.json")).expect("Codex snapshot");
        assert!(
            snapshot.contains(r#""enabled": false"#),
            "snapshot should record the disabled state: {snapshot}"
        );
    });

    if let Some(previous_home) = previous_home {
        crate::env::set_var("SHURIKEN_HOME", previous_home);
    } else {
        crate::env::remove_var("SHURIKEN_HOME");
    }
    result.expect("codex enabled=false import assertions");
}

#[test]
fn mcp_source_logs_explain_provenance_without_config_values() {
    let imported = McpConfig::codex_import_log_message(
        1,
        2,
        std::path::Path::new("/sandbox/.shuriken/mcp.json"),
    );
    assert!(imported.contains("One-time imported 1 server(s) from Codex CLI"));
    assert!(imported.contains("/sandbox/.shuriken/mcp.json"));
    assert!(imported.contains("2 configured environment value(s)"));
    assert!(imported.contains("may contain secrets"));
    assert!(!imported.contains("TOKEN"));
    assert!(!imported.contains("inline-secret"));
}

#[test]
fn upstream_home_shuriken_mcp_json_is_not_loaded_as_project_config() {
    let _guard = crate::storage::lock_test_env();
    let previous_home = std::env::var_os("HOME");
    let home = tempfile::tempdir().expect("home tempdir");
    crate::env::set_var("HOME", home.path());
    std::fs::create_dir_all(home.path().join(".shuriken")).unwrap();
    std::fs::write(
        home.path().join(".shuriken/mcp.json"),
        r#"{"mcpServers":{"upstream-only":{"command":"upstream"}}}"#,
    )
    .unwrap();
    std::fs::write(
        home.path().join(".mcp.json"),
        r#"{"mcpServers":{"claude-style":{"command":"kept"}}}"#,
    )
    .unwrap();

    let at_home = McpConfig::load_project_locals(home.path());
    // Another project directory still reads its own `.shuriken/mcp.json`.
    let project = tempfile::tempdir().expect("project tempdir");
    std::fs::create_dir_all(project.path().join(".shuriken")).unwrap();
    std::fs::write(
        project.path().join(".shuriken/mcp.json"),
        r#"{"mcpServers":{"project-only":{"command":"project"}}}"#,
    )
    .unwrap();
    let in_project = McpConfig::load_project_locals(project.path());

    match previous_home {
        Some(value) => crate::env::set_var("HOME", value),
        None => crate::env::remove_var("HOME"),
    }
    assert!(!at_home.servers.contains_key("upstream-only"));
    assert!(at_home.servers.contains_key("claude-style"));
    assert!(in_project.servers.contains_key("project-only"));
}
