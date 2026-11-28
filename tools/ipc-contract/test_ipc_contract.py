import json
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class ContractTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.project = Path(temporary.name)
        baseline = Path(__file__).resolve().parents[2]
        self.config_path = self.project / "tauri.conf.json"
        shutil.copyfile(baseline / "tauri.conf.json", self.config_path)
        shutil.copytree(baseline / "permissions", self.project / "permissions")
        shutil.copyfile(baseline / "build.rs", self.project / "build.rs")
        (self.project / "src").mkdir()
        shutil.copyfile(baseline / "src" / "main.rs", self.project / "src" / "main.rs")
        self.config = json.loads(self.config_path.read_bytes())
        self.security = self.config["app"]["security"]
        self.capability = self.security["capabilities"][0]

    def assert_rejected(self, diagnostic):
        self.config_path.write_text(json.dumps(self.config), encoding="utf-8")
        result = self.run_checker()
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn(diagnostic, result.stderr)

    def run_checker(self):
        return subprocess.run(
            [
                sys.executable,
                str(Path(__file__).with_name("check_ipc_contract.py")),
                str(self.project),
            ],
            capture_output=True,
            text=True,
            check=False,
        )

    def test_baseline_passes(self):
        result = self.run_checker()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_reordered_permissions_and_directives_pass(self):
        self.capability["permissions"].reverse()
        csp = self.security["csp"]
        self.security["csp"] = " ; ".join(reversed(csp.split(";")))
        self.config_path.write_text(json.dumps(self.config), encoding="utf-8")
        result = self.run_checker()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_remote_capability_rejected(self):
        self.capability["remote"] = {"urls": ["https://example.invalid"]}
        self.assert_rejected("local main window")

    def test_additional_window_rejected(self):
        self.capability["windows"].append("secondary")
        self.assert_rejected("local main window")

    def test_additional_permission_rejected(self):
        self.capability["permissions"].append("allow-unexpected")
        self.assert_rejected("exactly the four documented commands")

    def test_unsafe_script_source_rejected(self):
        self.security["csp"] = self.security["csp"].replace(
            "script-src 'self'", "script-src 'self' 'unsafe-inline'"
        )
        self.assert_rejected("Unexpected CSP sources for script-src")

    def test_external_connection_rejected(self):
        self.security["csp"] = self.security["csp"].replace(
            "http://ipc.localhost", "http://ipc.localhost https://example.invalid"
        )
        self.assert_rejected("Unexpected CSP sources for connect-src")

    def test_asset_protocol_rejected(self):
        for key in ("assetProtocol", "asset-protocol"):
            with self.subTest(key=key):
                self.security[key] = {"enable": True}
                self.assert_rejected("asset protocol must remain disabled")
                del self.security[key]

    def test_disabled_csp_modification_rejected(self):
        for key in (
            "dangerousDisableAssetCspModification",
            "dangerous-disable-asset-csp-modification",
        ):
            for value in (True, ["script-src"]):
                with self.subTest(key=key, value=value):
                    self.security[key] = value
                    self.assert_rejected("Tauri asset CSP modification must remain enabled")
                    del self.security[key]

    def test_safe_security_aliases_pass(self):
        self.security["asset-protocol"] = {"enable": False}
        self.security["dangerous-disable-asset-csp-modification"] = False
        self.config_path.write_text(json.dumps(self.config), encoding="utf-8")
        result = self.run_checker()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_semantic_duplicate_asset_protocol_rejected(self):
        self.security["assetProtocol"] = {"enable": False}
        self.security["asset-protocol"] = {"enable": False}
        self.assert_rejected("Duplicate security setting: assetProtocol and asset-protocol")

    def test_semantic_duplicate_csp_modification_rejected(self):
        self.security["dangerous-disable-asset-csp-modification"] = False
        self.security["dangerousDisableAssetCspModification"] = False
        self.assert_rejected(
            "Duplicate security setting: dangerousDisableAssetCspModification "
            "and dangerous-disable-asset-csp-modification"
        )

    def test_permission_command_change_rejected(self):
        path = self.project / "permissions" / "autogenerated" / "history.toml"
        path.write_text(
            path.read_text(encoding="utf-8").replace(
                'commands.allow = ["history"]', 'commands.allow = ["scan"]'
            ),
            encoding="utf-8",
        )
        self.assert_rejected("allow-history must map exclusively to history")

    def test_additional_json_permission_rejected(self):
        path = self.project / "permissions" / "override.json"
        path.write_text(
            '{"permission":[{"identifier":"allow-history","commands":{"allow":["scan"]}}]}',
            encoding="utf-8",
        )
        self.assert_rejected("Unexpected permission file:")

    def test_platform_override_requires_review(self):
        (self.project / "tauri.windows.conf.json").write_text("{}", encoding="utf-8")
        self.assert_rejected("alternate Tauri configuration requires review")

    def test_additional_handler_command_rejected(self):
        path = self.project / "src" / "main.rs"
        path.write_text(
            re.sub(
                r"(tauri::generate_handler!\s*\[)",
                r"\1unexpected, ",
                path.read_text(encoding="utf-8"),
            ),
            encoding="utf-8",
        )
        self.assert_rejected("main.rs: expected exactly the four documented commands")

    def test_manifest_missing_command_rejected(self):
        path = self.project / "build.rs"
        path.write_text(
            path.read_text(encoding="utf-8").replace('"scan",', ""),
            encoding="utf-8",
        )
        self.assert_rejected("build.rs: expected exactly the four documented commands")

    def test_commented_handler_rejected(self):
        path = self.project / "src" / "main.rs"
        path.write_text(
            re.sub(
                r"(\.invoke_handler\s*\(\s*tauri::generate_handler!\s*\[[^\]]*\]\s*\))",
                r"/* \1 */",
                path.read_text(encoding="utf-8"),
            ),
            encoding="utf-8",
        )
        self.assert_rejected("main.rs: expected exactly one explicit IPC command list")


if __name__ == "__main__":
    unittest.main()
