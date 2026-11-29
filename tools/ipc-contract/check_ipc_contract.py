"""Check the primary Tauri configuration against the SystemWorks IPC contract."""

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

HISTORICAL_COMMANDS = {"scan", "history", "recovery_status", "repair_history"}
ACCOUNT_COMMAND = "account"
EDITION_COMMANDS = {"performance_sample", "optimization_snapshot", "dns_repair"}
MONITORING_COMMANDS = {"monitoring", "trial"}
MAINTENANCE_COMMANDS = {"service_repair", "cleanup_staging"}

CSP_SOURCES = {
    "default-src": {"'self'"},
    "script-src": {"'self'"},
    "style-src": {"'self'", "'unsafe-inline'"},
    "img-src": {"'self'", "data:"},
    "connect-src": {"'self'", "ipc:", "http://ipc.localhost"},
    "object-src": {"'none'"},
    "frame-src": {"'none'"},
    "base-uri": {"'none'"},
}


def unique_keys(pairs):
    values = {}
    for key, value in pairs:
        if key in values:
            raise ValueError(f"Duplicate JSON key: {key}")
        values[key] = value
    return values


def security_setting(security, name, alias, default):
    if name in security and alias in security:
        raise ValueError(f"Duplicate security setting: {name} and {alias}")
    if alias in security:
        return security[alias]
    return security.get(name, default)


def read_csp(policy):
    directives = {}
    for directive in policy.split(";"):
        parts = directive.split()
        if not parts:
            continue
        name, *sources = parts
        if name in directives:
            raise ValueError(f"Duplicate CSP directive: {name}")
        directives[name] = set(sources)
    return directives


def rust_source(path):
    source = path.read_text(encoding="utf-8")
    return re.sub(r"//[^\n]*|/\*.*?\*/", " ", source, flags=re.DOTALL)


def validate_command_list(path, source, pattern, quoted, expected, errors):
    matches = re.findall(pattern, source, flags=re.MULTILINE)
    if len(matches) != 1:
        errors.append(f"{path.name}: expected exactly one explicit IPC command list")
        return
    token = r'"([a-z_][a-z0-9_]*)"' if quoted else r"([a-z_][a-z0-9_]*)"
    pieces = matches[0].strip().removesuffix(",").split(",")
    commands = []
    for piece in pieces:
        match = re.fullmatch(token, piece.strip())
        if not match:
            errors.append(f"{path.name}: expected plain IPC command names")
            return
        commands.append(match[1])
    if len(commands) != len(expected) or set(commands) != expected:
        errors.append(f"{path.name}: expected exactly the documented IPC commands")


def command_parameters(source, command, errors):
    signatures = re.findall(
        rf"^[ \t]*#\[tauri::command\]\s*(?:async\s+)?fn\s+{command}\s*\(([^)]*)\)",
        source,
        flags=re.MULTILINE,
    )
    if len(signatures) != 1:
        errors.append(f"main.rs: expected one Tauri {command} command")
        return None
    raw = signatures[0].strip().removesuffix(",")
    parameters = [" ".join(part.split()) for part in raw.split(",")] if raw else []
    handles = [
        part for part in parameters if re.fullmatch(r"[a-z_][a-z0-9_]*\s*:\s*tauri::AppHandle", part)
    ]
    if len(handles) > 1:
        errors.append(f"main.rs: {command} must accept at most one injected AppHandle")
        return None
    return [part for part in parameters if part not in handles]


def validate_account_signature(source, errors):
    parameters = command_parameters(source, ACCOUNT_COMMAND, errors)
    if parameters is None:
        return
    json_type = r"serde_json::Value"
    if re.search(r"^[ \t]*use\s+serde_json::Value\s*;", source, flags=re.MULTILINE):
        json_type = r"(?:serde_json::)?Value"
    if len(parameters) != 1 or not re.fullmatch(rf"request\s*:\s*{json_type}", parameters[0]):
        errors.append("main.rs: account must accept only a JSON request and an optional AppHandle")


def validate_edition_signatures(source, errors, monitoring):
    sample = command_parameters(source, "performance_sample", errors)
    if sample is not None:
        if monitoring and (len(sample) != 1 or not re.fullmatch(r"scope\s*:\s*Option\s*<\s*String\s*>", sample[0])):
            errors.append("main.rs: performance_sample must accept only an optional scope string")
        elif not monitoring and sample:
            errors.append("main.rs: performance_sample must accept no frontend arguments")
    if command_parameters(source, "optimization_snapshot", errors):
        errors.append("main.rs: optimization_snapshot must accept no frontend arguments")
    repair = command_parameters(source, "dns_repair", errors)
    if repair is not None and (len(repair) != 1 or not re.fullmatch(r"confirmed\s*:\s*bool", repair[0])):
        errors.append("main.rs: dns_repair must accept only confirmed: bool and an optional AppHandle")


def validate_monitoring_signatures(source, errors):
    for command, argument_type in (("monitoring", "MonitoringRequest"), ("trial", r"(?:serde_json::)?Value")):
        arguments = command_parameters(source, command, errors)
        if arguments is not None and (len(arguments) != 1 or not re.fullmatch(rf"request\s*:\s*{argument_type}", arguments[0])):
            errors.append(f"main.rs: {command} must accept only its request and an optional AppHandle")


def validate_maintenance_signatures(source, errors):
    signatures = {
        "scan": ["level:Option<String>", "groups:Option<Vec<String>>"],
        "service_repair": ["service:String", "exit:u32", "confirmed:bool"],
        "cleanup_staging": ["file:Option<String>", "hash:Option<String>", "confirmed:Option<bool>"],
    }
    for command, expected in signatures.items():
        arguments = command_parameters(source, command, errors)
        if arguments is not None and sorted(arg.replace(" ", "") for arg in arguments) != sorted(expected):
            errors.append(f"main.rs: {command} parameters must match the maintenance contract")


def validate(project, require_account=False, require_editions=False, require_monitoring=False, require_maintenance=False):
    errors = []
    for filename in (
        "tauri.conf.json5",
        "tauri.windows.conf.json",
        "tauri.windows.conf.json5",
        "Tauri.toml",
        "Tauri.windows.toml",
    ):
        if (project / filename).exists():
            errors.append(f"{filename}: alternate Tauri configuration requires review")
    config = json.loads(
        (project / "tauri.conf.json").read_text(encoding="utf-8"),
        object_pairs_hook=unique_keys,
    )
    security = config["app"]["security"]
    commands = HISTORICAL_COMMANDS.copy()
    if require_maintenance:
        commands.update(MAINTENANCE_COMMANDS)
        require_monitoring = True
    if require_account or require_editions or require_monitoring:
        commands.add(ACCOUNT_COMMAND)
    if require_editions or require_monitoring:
        commands.update(EDITION_COMMANDS)
    if require_monitoring:
        commands.update(MONITORING_COMMANDS)
    capabilities = security["capabilities"]
    if not isinstance(capabilities, list) or len(capabilities) != 1:
        errors.append("Expected exactly one explicitly configured capability")
    else:
        capability = capabilities[0]
        if capability.get("identifier") != "main-local":
            errors.append("Expected main-local capability")
        if (
            capability.get("windows") != ["main"]
            or capability.get("local", True) is not True
            or "webviews" in capability
            or "remote" in capability
        ):
            errors.append("IPC must be scoped to the local main window")
        declared = capability.get("permissions", [])
        if not isinstance(declared, list) or any(
            not isinstance(permission, str) for permission in declared
        ):
            errors.append("Capability permissions must be plain identifiers")
        else:
            if "allow-account" in declared:
                commands.add(ACCOUNT_COMMAND)
            if any(f"allow-{command.replace('_', '-')}" in declared for command in EDITION_COMMANDS):
                commands.add(ACCOUNT_COMMAND)
                commands.update(EDITION_COMMANDS)
            if any(f"allow-{command}" in declared for command in MONITORING_COMMANDS):
                commands.add(ACCOUNT_COMMAND)
                commands.update(EDITION_COMMANDS | MONITORING_COMMANDS)
            if any(f"allow-{command.replace('_', '-')}" in declared for command in MAINTENANCE_COMMANDS):
                commands.add(ACCOUNT_COMMAND)
                commands.update(EDITION_COMMANDS | MONITORING_COMMANDS | MAINTENANCE_COMMANDS)
            permissions = {f"allow-{command.replace('_', '-')}" for command in commands}
            if len(declared) != len(permissions) or set(declared) != permissions:
                errors.append("Capability must allow exactly the documented IPC commands")

    directives = read_csp(security["csp"])
    for name in sorted(directives.keys() | CSP_SOURCES.keys()):
        if directives.get(name) != CSP_SOURCES.get(name):
            errors.append(f"Unexpected CSP sources for {name}")
    disable_csp_modification = security_setting(
        security,
        "dangerousDisableAssetCspModification",
        "dangerous-disable-asset-csp-modification",
        False,
    )
    asset_protocol = security_setting(security, "assetProtocol", "asset-protocol", {})
    if disable_csp_modification is not False:
        errors.append("Tauri asset CSP modification must remain enabled")
    if asset_protocol.get("enable", False) is not False:
        errors.append("The asset protocol must remain disabled")

    directory = project / "permissions"
    generated = directory / "autogenerated"
    expected_files = {generated / f"{command}.toml" for command in commands}
    for path in sorted(directory.rglob("*")):
        if path.is_symlink():
            errors.append(f"Symbolic link in permissions: {path.relative_to(project)}")
        elif (
            path.is_file()
            and path.suffix in {".json", ".toml"}
            and path.parent.name != "schemas"
            and path not in expected_files
        ):
            errors.append(f"Unexpected permission file: {path.relative_to(project)}")
    for command in sorted(commands):
        path = generated / f"{command}.toml"
        if not path.is_file():
            errors.append(f"Missing permission file for {command}")
            continue
        suffix = command.replace("_", "-")
        with path.open("rb") as file:
            data = tomllib.load(file)
        definitions = data["permission"]
        if set(data) != {"permission"} or len(definitions) != 2:
            errors.append(f"{path.name}: expected only the generated allow and deny entries")
        for operation in ("allow", "deny"):
            identifier = f"{operation}-{suffix}"
            matches = [row for row in definitions if row.get("identifier") == identifier]
            if len(matches) != 1 or matches[0].get("commands") != {operation: [command]}:
                errors.append(f"{identifier} must map exclusively to {command}")
            elif "scope" in matches[0]:
                errors.append(f"{identifier} must remain unscoped")

    manifest_path = project / "build.rs"
    validate_command_list(
        manifest_path,
        rust_source(manifest_path),
        r"^[ \t]*let manifest\s*=\s*tauri_build::AppManifest::new\(\)"
        r"\s*\.commands\s*\(\s*&\s*\[([^\]]*)\]\s*\)",
        True,
        commands,
        errors,
    )
    main_path = project / "src" / "main.rs"
    main_source = rust_source(main_path)
    validate_command_list(
        main_path,
        main_source,
        r"^[ \t]*\.invoke_handler\s*\(\s*tauri::generate_handler!\s*\[([^\]]*)\]\s*\)",
        False,
        commands,
        errors,
    )
    if ACCOUNT_COMMAND in commands:
        validate_account_signature(main_source, errors)
    if EDITION_COMMANDS <= commands:
        validate_edition_signatures(main_source, errors, MONITORING_COMMANDS <= commands)
    if MONITORING_COMMANDS <= commands:
        validate_monitoring_signatures(main_source, errors)
    if MAINTENANCE_COMMANDS <= commands:
        validate_maintenance_signatures(main_source, errors)
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path, help="SystemWorks source directory")
    parser.add_argument(
        "--require-account",
        action="store_true",
        help="Require the account-enabled contract instead of accepting the historical contract",
    )
    parser.add_argument(
        "--require-editions",
        action="store_true",
        help="Require account and all three native edition commands in every IPC declaration",
    )
    parser.add_argument(
        "--require-monitoring", action="store_true",
        help="Require the monitoring, trial and earlier IPC command groups",
    )
    parser.add_argument(
        "--require-maintenance", action="store_true",
        help="Require all twelve IPC commands and the maintenance signatures",
    )
    args = parser.parse_args()
    try:
        errors = validate(args.project, args.require_account, args.require_editions, args.require_monitoring, args.require_maintenance)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        errors = [f"Unreadable or invalid IPC configuration: {error}"]
    if errors:
        for error in errors:
            print(error, file=sys.stderr)
        return 1
    print("IPC capability, CSP, permissions, manifest and handler match the contract.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
