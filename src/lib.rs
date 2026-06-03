use std::{env, fs};

use zed::settings::LspSettings;
use zed_extension_api::{
    self as zed,
    serde_json::{json, Value},
    DebugAdapterBinary, DebugTaskDefinition, LanguageServerId, Result,
    StartDebuggingRequestArguments, StartDebuggingRequestArgumentsRequest,
};

const LANGUAGE_SERVER_ID: &str = "ue-angelscript-ls";
const LANGUAGE_SERVER_BINARY: &str = "ue-angelscript-ls";
const LOCAL_LANGUAGE_SERVER: &str = "language-server/dist/server.js";
const EXTENSION_ID: &str = "unreal-angelscript";
const DEBUG_ADAPTER_NAME: &str = "Angelscript";
const LOCAL_DEBUG_ADAPTER: &str = "extension/dist/debugAdapter.js";

struct UnrealAngelscriptExtension;

impl UnrealAngelscriptExtension {
    fn lsp_settings(
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> LspSettings {
        LspSettings::for_worktree(language_server_id.as_ref(), worktree).unwrap_or_default()
    }

    fn command_from_binary_settings(settings: &LspSettings) -> Option<Result<zed::Command>> {
        let binary = settings.binary.as_ref()?;
        let command = match binary.path.as_ref() {
            Some(path) if !path.is_empty() => path.clone(),
            _ => {
                return Some(Err(
                    "Configured binary for ue-angelscript-ls is missing a path".to_string(),
                ))
            }
        };

        let args = binary.arguments.clone().unwrap_or_default();
        let env = binary
            .env
            .clone()
            .map(|env| env.into_iter().collect())
            .unwrap_or_default();

        Some(Ok(zed::Command { command, args, env }))
    }

    fn local_language_server_path() -> Option<String> {
        Self::local_file_path(LOCAL_LANGUAGE_SERVER)
    }

    fn local_debug_adapter_path() -> Option<String> {
        Self::local_file_path(LOCAL_DEBUG_ADAPTER)
    }

    fn local_file_path(relative_path: &str) -> Option<String> {
        let current_dir = env::current_dir().ok()?;
        let candidates = [
            current_dir.join(relative_path),
            current_dir
                .join("..")
                .join("installed")
                .join(EXTENSION_ID)
                .join(relative_path),
            current_dir
                .join("..")
                .join("..")
                .join("installed")
                .join(EXTENSION_ID)
                .join(relative_path),
        ];

        for path in candidates {
            if fs::metadata(&path)
                .map(|metadata| metadata.is_file())
                .unwrap_or(false)
            {
                return Some(path.to_string_lossy().to_string());
            }
        }

        None
    }

    fn parse_debug_configuration(config: &DebugTaskDefinition) -> Result<Value> {
        zed::serde_json::from_str(config.config.as_str())
            .map_err(|error| format!("Invalid Angelscript debug configuration: {error}"))
    }

    fn default_workspace_configuration() -> Value {
        json!({
            "UnrealAngelscript": {
                "insertParenthesisOnFunctionCompletion": false,
                "diagnosticsForUnrealNamingConvention": true,
                "markUnreadVariablesAsUnused": false,
                "mathCompletionShortcuts": true,
                "correctFloatLiteralsWhenExpectingDoublePrecision": false,
                "unrealConnectionPort": 27099,
                "scriptIgnorePatterns": [
                    "**/Saved/**",
                    "**/.plastic/**"
                ],
                "completion": {
                    "dependencyRestrictions": []
                },
                "inlayHints": {
                    "inlayHintsEnabled": true,
                    "parameterHintsForConstants": true,
                    "parameterHintsForComplexExpressions": true,
                    "parameterReferenceHints": true,
                    "parameterHintsForSingleParameterFunctions": false,
                    "typeHintsForAutos": true,
                    "typeHintsForAutoIgnoredTypes": [],
                    "parameterHintsIgnoredParameterNames": [
                        "Object",
                        "Actor",
                        "FunctionName",
                        "Value",
                        "InValue",
                        "NewValue",
                        "Condition",
                        "Parameters",
                        "Params"
                    ],
                    "parameterHintsIgnoredFunctionNames": []
                },
                "inlineValues": {
                    "showInlineValueForLocalVariables": true,
                    "showInlineValueForParameters": true,
                    "showInlineValueForMemberAssignment": true,
                    "showInlineValueForFunctionThisObject": true
                },
                "codeLenses": {
                    "showCreateBlueprintClasses": [
                        "AActor",
                        "UUserWidget"
                    ]
                },
                "dataBreakpoints": {
                    "cppBreakpoints": {
                        "enable": false,
                        "triggerCount": 1
                    },
                    "asBreakpoints": {
                        "triggerCount": -1
                    }
                },
                "projectCodeGeneration": {
                    "enable": false,
                    "generators": []
                }
            }
        })
    }

    fn merge_json(base: &mut Value, overlay: Value) {
        match (base, overlay) {
            (Value::Object(base), Value::Object(overlay)) => {
                for (key, value) in overlay {
                    Self::merge_json(base.entry(key).or_insert(Value::Null), value);
                }
            }
            (base, overlay) => {
                *base = overlay;
            }
        }
    }
}

impl zed::Extension for UnrealAngelscriptExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        if language_server_id.as_ref() != LANGUAGE_SERVER_ID {
            return Err(format!(
                "Unrecognized language server for Unreal Angelscript: {language_server_id}"
            ));
        }

        let settings = Self::lsp_settings(language_server_id, worktree);
        if let Some(command) = Self::command_from_binary_settings(&settings) {
            return command;
        }

        if let Some(path) = worktree.which(LANGUAGE_SERVER_BINARY) {
            return Ok(zed::Command {
                command: path,
                args: Vec::new(),
                env: worktree.shell_env(),
            });
        }

        if let Some(path) = Self::local_language_server_path() {
            return Ok(zed::Command {
                command: zed::node_binary_path()?,
                args: vec![path],
                env: Default::default(),
            });
        }

        Err(format!(
            "Could not find {LANGUAGE_SERVER_BINARY}. Build the bundled server with \
             `npm run compile:language-server`, install it on PATH, or configure \
             lsp.{LANGUAGE_SERVER_ID}.binary.path in Zed settings."
        ))
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        Ok(Self::lsp_settings(language_server_id, worktree).initialization_options)
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<Value>> {
        let settings = Self::lsp_settings(language_server_id, worktree);
        let mut configuration = Self::default_workspace_configuration();

        if let Some(user_settings) = settings.settings {
            if user_settings.get("UnrealAngelscript").is_some() {
                Self::merge_json(&mut configuration, user_settings);
            } else if let Some(unreal_settings) = configuration.get_mut("UnrealAngelscript") {
                Self::merge_json(unreal_settings, user_settings);
            }
        }

        Ok(Some(configuration))
    }

    fn get_dap_binary(
        &mut self,
        adapter_name: String,
        config: DebugTaskDefinition,
        user_provided_debug_adapter_path: Option<String>,
        worktree: &zed::Worktree,
    ) -> Result<DebugAdapterBinary> {
        if adapter_name != DEBUG_ADAPTER_NAME {
            return Err(format!(
                "Unrecognized debug adapter for Unreal Angelscript: {adapter_name}"
            ));
        }

        let configuration = Self::parse_debug_configuration(&config)?;
        let adapter_path = user_provided_debug_adapter_path
            .or_else(Self::local_debug_adapter_path)
            .ok_or_else(|| {
                "Could not find extension/dist/debugAdapter.js. Build it with \
                 `npm run compile:extension` or set the adapter path in Zed."
                    .to_string()
            })?;

        let cwd = configuration
            .get("cwd")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .unwrap_or_else(|| worktree.root_path());

        let request = self.dap_request_kind(adapter_name, configuration)?;

        Ok(DebugAdapterBinary {
            command: Some(zed::node_binary_path()?),
            arguments: vec![adapter_path],
            cwd: Some(cwd),
            envs: Vec::new(),
            request_args: StartDebuggingRequestArguments {
                request,
                configuration: config.config,
            },
            connection: None,
        })
    }

    fn dap_request_kind(
        &mut self,
        adapter_name: String,
        config: Value,
    ) -> Result<StartDebuggingRequestArgumentsRequest> {
        if adapter_name != DEBUG_ADAPTER_NAME {
            return Err(format!(
                "Unrecognized debug adapter for Unreal Angelscript: {adapter_name}"
            ));
        }

        match config.get("request").and_then(Value::as_str) {
            Some("launch") => Ok(StartDebuggingRequestArgumentsRequest::Launch),
            Some(request) => Err(format!(
                "Unsupported Angelscript debug request `{request}`; use `launch`."
            )),
            None => Err("Missing required Angelscript debug `request` field.".to_string()),
        }
    }
}

zed::register_extension!(UnrealAngelscriptExtension);
